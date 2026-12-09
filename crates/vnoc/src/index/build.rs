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

/// A batch this big (a branch switch) is not worth sorting through file by file: it is treated as `Touched::All`.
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
        let everything = match &touched {
            Touched::All => true,
            Touched::Files(paths) => paths.len() > TOO_MANY_TOUCHED,
        };
        let touched_paths: BTreeSet<RepoPath> = match &touched {
            Touched::Files(paths) if !everything => paths
                .iter()
                .filter_map(|p| project.repo_path_of(p))
                .collect(),
            _ => BTreeSet::new(),
        };
        scan.files
            .iter()
            .filter(|p| everything || touched_paths.contains(*p) || !known.knows(p))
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
