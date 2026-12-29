//! Keeping the index up to date with the code on disk.
//!
//! One function does both jobs. It walks the scope (cheap), compares the file list with the index, and asks the driver to
//! outline only what needs it: the files the editor said were touched, and files the index has not seen. The driver is the
//! slow part, so nothing else is ever re-outlined.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Instant;

use vnoc_domain::RepoPath;

use super::{Index, anchors_to_check};
use crate::driver_host::{DriverHost, HostError, LanguageState};
use crate::project::Project;
use crate::scan;
use crate::tours::check::stat;
use crate::userdata::UserData;

/// More files than this and the rest are not read (the index says so). A guard, not a design.
const MAX_FILES: usize = 20_000;

/// More touched files of the scan than this (a branch switch) are not worth sorting through one by one: they are treated as `Touched::All`.
/// Only files the scan collects are counted: a build that writes a thousand paths into an ignored folder is not a reason to read anything again.
const TOO_MANY_TOUCHED: usize = 500;

/// Which files the caller knows have changed content (files that are new, or gone, are found by the walk).
pub enum Touched<'a> {
    /// these absolute paths
    Files(&'a [PathBuf]),
    /// read everything again (a rebuild)
    All,
}

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error(transparent)]
    Driver(#[from] HostError),
    #[error("reading the folder failed: {0}")]
    Scan(#[from] tokio::task::JoinError),
    /// Not one driver could be used: why each one could not (or that none was given).
    #[error("{0}")]
    NoDriver(String),
    /// The whole update ran past its limit (the server's): it was stopped where it was, and the next update reads again.
    #[error(
        "reading the project took longer than {0:?}: it was stopped, and the next change reads it again"
    )]
    TooLong(std::time::Duration),
}

/// Why no driver is usable, in words for a person: the reason for each one given, or that none was.
async fn no_driver_reasons(host: &DriverHost) -> String {
    let languages = host.languages().await;
    if languages.is_empty() {
        return HostError::NotConfigured.to_string();
    }
    languages
        .iter()
        .map(|l| match &l.state {
            LanguageState::Failed(why) => format!("`{}`: {why}", l.name),
            LanguageState::Running => format!("`{}` says it owns no files", l.name),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Brings `index` in line with the disk. Returns whether anything changed (the revision then went up by one).
///
/// The index lock is only held to read the current state and, at the end, to apply the result; never across the driver calls.
/// Callers run one refresh at a time (the server holds a mutex), so the state read at the start is still the state at the end.
pub async fn refresh(
    project: &Project,
    host: &DriverHost,
    index: &RwLock<Index>,
    touched: Touched<'_>,
) -> Result<bool, BuildError> {
    let started = Instant::now();
    // every driver starts now, all at once: their handshakes say which files there are to read
    host.start_all().await;
    if host.extensions().is_empty() {
        return Err(BuildError::NoDriver(no_driver_reasons(host).await));
    }
    let walk_project = project.clone();
    let extensions = host.extensions();
    let skip_dirs = host.skip_dirs();
    let scan = tokio::task::spawn_blocking(move || {
        scan::files(&walk_project, &extensions, &skip_dirs, MAX_FILES)
    })
    .await?;
    let walked = started.elapsed();
    let in_scope: BTreeSet<RepoPath> = scan.files.iter().cloned().collect();

    let to_read: Vec<RepoPath> = {
        let known = index.read().unwrap();
        let touched_files: BTreeSet<RepoPath> = match &touched {
            Touched::Files(paths) => paths
                .iter()
                .filter_map(|p| project.repo_path_of(p))
                .filter(|p| in_scope.contains(p))
                .collect(),
            Touched::All => BTreeSet::new(),
        };
        let everything = matches!(touched, Touched::All) || touched_files.len() > TOO_MANY_TOUCHED;
        scan.files
            .iter()
            .filter(|p| everything || touched_files.contains(*p) || !known.knows(p))
            .cloned()
            .collect()
    };

    let mut outlined = Vec::with_capacity(to_read.len());
    let mut looked = Vec::with_capacity(to_read.len());
    for path in to_read {
        // before the driver reads the file, as a check does (`Files::look`): a file edited after this is seen as changed, never as read
        looked.push((path.clone(), stat(&project.git_root().join(path.as_str()))));
        let outcome = match host.outline(project.git_root(), path.as_str()).await {
            Ok(result) => Ok((result.defs, result.file_id)),
            // the driver answered with an error for THIS file: note it, carry on with the others
            Err(HostError::Remote { message, .. }) => Err(message),
            // that file's driver broke (it is started again for the next file of its language): the file shows why, the other languages go on
            Err(e) => Err(e.to_string()),
        };
        outlined.push((path, outcome));
    }

    // `.vnoc/` is small and read from disk every time: a doc added by a teammate's `git pull` is as good as one added here
    let data = UserData::new(project.git_root());
    let report = tokio::task::spawn_blocking(move || data.load_all()).await?;
    // the doc texts: the old ones under the read lock, the disk work with no lock held, the result stored with the rest below
    let held = index.read().unwrap().doc_texts();
    let data = UserData::new(project.git_root());
    let (report, (doc_texts, doc_stats)) = tokio::task::spawn_blocking(move || {
        let texts = data.refresh_doc_texts(&held, &report.records);
        (report, texts)
    })
    .await?;
    for problem in &report.problems {
        tracing::warn!("{}", problem.text);
    }

    // "Missing means looked for": a record whose code the scan did not read is Missing only when its path is gone from disk.
    // What was read: the outlines held or about to be applied, and the folders the walk found.
    let to_check = {
        let known = index.read().unwrap();
        let mut read: BTreeSet<RepoPath> = known
            .outlined_paths()
            .filter(|p| in_scope.contains(*p))
            .cloned()
            .collect();
        for (path, outcome) in &outlined {
            if outcome.is_ok() {
                read.insert(path.clone())
            } else {
                read.remove(path)
            };
        }
        read.extend(scan.folders.iter().map(|f| f.path.clone()));
        anchors_to_check(&report.records, &read)
    };
    let git_root = project.git_root().to_path_buf();
    let on_disk = tokio::task::spawn_blocking(move || {
        to_check
            .into_iter()
            .filter(|p| git_root.join(p.as_str()).symlink_metadata().is_ok())
            .collect::<BTreeSet<_>>()
    })
    .await?;

    let read = outlined.len();
    let changed = {
        let mut index = index.write().unwrap();
        let mut changed = index.retain_only(&in_scope);
        changed |= index.set_records(report);
        // not part of `changed`: a doc body is not a change to the tree (Q2)
        index.set_doc_texts(Arc::new(doc_texts));
        changed |= index.set_on_disk(on_disk);
        changed |= index.set_folders(scan.folders);
        changed |= index.set_truncated(scan.truncated);
        for (path, outcome) in outlined {
            changed |= index.set_outline(path, outcome);
        }
        for (path, stat) in looked {
            index.set_looked(path, stat);
        }
        if changed {
            index.resolve_all();
            index.next_revision();
        }
        changed
    };
    tracing::info!(
        "index: walked {} files in {} ms, read {read} with the driver, {} doc files looked at and {} read, {} ms in all{}",
        in_scope.len(),
        walked.as_millis(),
        doc_stats.stat_count,
        doc_stats.read_count,
        started.elapsed().as_millis(),
        if changed { "" } else { " (nothing changed)" }
    );
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::{Value, json};
    use tokio::sync::mpsc;

    use super::*;
    use crate::driver_host::tests::{connected, preset};

    /// A folder of `.fake` sources with an ignored folder and a tagged cache, a host with a stand-in driver, and the index of it all.
    struct Fixture {
        dir: PathBuf,
        project: Project,
        host: DriverHost,
        index: RwLock<Index>,
        /// the files the stand-in was asked to outline, in order
        asked: mpsc::UnboundedReceiver<String>,
    }

    fn write(dir: &Path, file: &str, text: &str) {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Built once, with `sources` read.
    async fn fixture(label: &str, sources: &[String]) -> Fixture {
        let dir = std::env::temp_dir().join(format!("vnoc-build-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::testdir::remove_at_end(&dir);
        for source in sources {
            write(&dir, source, "x");
        }
        write(&dir, ".gitignore", "ignored/\n");
        write(&dir, "ignored/kept.fake", "x");
        write(
            &dir,
            "target/CACHEDIR.TAG",
            "Signature: 8a477f597d28d172789f06886806bc55\n",
        );
        write(&dir, "target/debug/gen.fake", "x");

        let (client, mut fake) = connected().await;
        let (tell, asked) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            loop {
                let frame: Value = fake.read().await;
                let file = frame["params"]["file"].as_str().unwrap().to_string();
                tell.send(file).unwrap();
                fake.answer(
                    &frame["id"],
                    json!({ "defs": [], "file_id": null, "syntax_errors": [] }),
                )
                .await;
            }
        });
        let host = DriverHost::default();
        preset(&host, vec![client]).await;

        let mut fixture = Fixture {
            project: Project::open(&dir).unwrap(),
            dir,
            host,
            index: RwLock::new(Index::default()),
            asked,
        };
        let (_, read) = fixture.refresh(Touched::All).await;
        assert_eq!(
            read.len(),
            sources.len(),
            "the first build reads each source"
        );
        fixture
    }

    impl Fixture {
        /// Whether anything changed, and what was outlined.
        async fn refresh(&mut self, touched: Touched<'_>) -> (bool, Vec<String>) {
            let changed = refresh(&self.project, &self.host, &self.index, touched)
                .await
                .unwrap();
            let mut read = Vec::new();
            while let Ok(file) = self.asked.try_recv() {
                read.push(file);
            }
            (changed, read)
        }

        /// 600 paths as a build writes them: half under the ignored folder, half under the tagged one.
        fn build_output(&self) -> Vec<PathBuf> {
            (0..300)
                .flat_map(|n| {
                    [
                        self.dir.join(format!("ignored/out{n}.fake")),
                        self.dir.join(format!("target/debug/out{n}")),
                    ]
                })
                .collect()
        }
    }

    fn two_sources() -> Vec<String> {
        vec!["a.fake".to_string(), "src/b.fake".to_string()]
    }

    /// docs/43 §4.7: what a build writes outside the scan is not counted, so it never means "read everything".
    #[tokio::test]
    async fn a_build_into_folders_outside_the_scan_reads_nothing() {
        let mut f = fixture("build-output", &two_sources()).await;
        let batch = f.build_output();
        assert!(batch.len() > TOO_MANY_TOUCHED);
        let (changed, read) = f.refresh(Touched::Files(&batch)).await;
        assert_eq!((changed, read), (false, Vec::new()));
    }

    #[tokio::test]
    async fn an_edited_source_among_build_output_is_the_one_file_read() {
        let mut f = fixture("build-edit", &two_sources()).await;
        let mut batch = f.build_output();
        write(&f.dir, "src/b.fake", "edited");
        batch.push(f.dir.join("src/b.fake"));
        let (_, read) = f.refresh(Touched::Files(&batch)).await;
        assert_eq!(read, ["src/b.fake"]);
    }

    #[tokio::test]
    async fn a_new_and_a_deleted_source_among_build_output_are_noticed() {
        let mut f = fixture("build-new-gone", &two_sources()).await;
        let mut batch = f.build_output();
        write(&f.dir, "src/new.fake", "x");
        std::fs::remove_file(f.dir.join("a.fake")).unwrap();
        batch.push(f.dir.join("src/new.fake"));
        batch.push(f.dir.join("a.fake"));
        let (changed, read) = f.refresh(Touched::Files(&batch)).await;
        assert!(changed);
        assert_eq!(read, ["src/new.fake"]);
        let index = f.index.read().unwrap();
        assert!(!index.knows(&RepoPath::new("a.fake").unwrap()));
        assert!(index.knows(&RepoPath::new("src/new.fake").unwrap()));
    }

    /// A branch switch: more touched sources than the limit read everything, the files not told of included.
    #[tokio::test]
    async fn more_touched_sources_than_the_limit_read_everything() {
        let sources: Vec<String> = (0..TOO_MANY_TOUCHED + 2)
            .map(|n| format!("s/{n}.fake"))
            .collect();
        let mut f = fixture("branch-switch", &sources).await;
        let touched: Vec<PathBuf> = sources.iter().map(|s| f.dir.join(s)).collect();
        let (_, read) = f
            .refresh(Touched::Files(&touched[..TOO_MANY_TOUCHED]))
            .await;
        assert_eq!(read.len(), TOO_MANY_TOUCHED);
        let (_, read) = f
            .refresh(Touched::Files(&touched[..TOO_MANY_TOUCHED + 1]))
            .await;
        assert_eq!(read.len(), sources.len());
    }
}
