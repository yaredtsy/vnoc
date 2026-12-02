//! Which files are in scope. Skeleton rule: every file under the opened folder with an extension some driver owns (`files.extensions` of its
//! handshake: the caller gives the set), honouring `.gitignore`, skipping hidden folders (so `.git` and `.vnoc` are out). The real scope rule (`vnoc.toml` `include` / `exclude`) arrives with M1.
//!
//! The same walk finds the folders and their `.vnoc-id` markers (`05-identity/04-folders.md` §4). Hidden files are skipped by the
//! walker, so a marker is looked for explicitly in each folder it yields.

use std::collections::BTreeSet;

use vnoc_domain::{NodeId, RepoPath};

use crate::identity::folder_marker;
use crate::project::Project;

/// A folder in scope, and what its `.vnoc-id` says.
pub struct Folder {
    pub path: RepoPath,
    /// `None`: no marker file. `Some(Err)`: there is one and it cannot be read (the text says why).
    pub marker: Option<Result<NodeId, String>>,
}

pub struct Scan {
    /// sorted
    pub files: Vec<RepoPath>,
    /// every folder under the opened folder (not the opened folder itself), sorted
    pub folders: Vec<Folder>,
    /// there were more than `max` files and the rest were dropped
    pub truncated: bool,
}

/// Blocking: walks the disk. Call it through `spawn_blocking`. `extensions` are without the dot, compared exactly as written. `skip_dirs` are folder
/// names some driver asked to skip (`files.skipDirs`): a **folder** (never a file) whose own name is one of them, at any depth, is not entered and not
/// listed, whatever the language of the files in it. The name is one path component compared exactly (case-sensitive), never a path.
pub fn files(
    project: &Project,
    extensions: &BTreeSet<String>,
    skip_dirs: &BTreeSet<String>,
    max: usize,
) -> Scan {
    let root = project.open_dir();
    let mut files = Vec::new();
    let mut folders = Vec::new();
    // `require_git(false)`: honour .gitignore even when the opened folder is not (the top of) a git repository
    for entry in ignore::WalkBuilder::new(root)
        .hidden(true)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(false)
        .require_git(false)
        .filter_entry({
            let skip_dirs = skip_dirs.clone();
            move |entry| {
                // the opened folder itself is never skipped, whatever it is called
                entry.depth() == 0
                    || !entry.file_type().is_some_and(|t| t.is_dir())
                    || !entry
                        .file_name()
                        .to_str()
                        .is_some_and(|name| skip_dirs.contains(name))
            }
        })
        .build()
        .flatten()
    {
        let path = entry.path();
        if entry.file_type().is_some_and(|t| t.is_dir()) {
            if let Some(repo_path) = (entry.depth() > 0)
                .then(|| project.repo_path_of(path))
                .flatten()
            {
                // most folders: a quick "not found"
                let marker = std::fs::read_to_string(path.join(folder_marker::FILE_NAME))
                    .ok()
                    .map(|text| folder_marker::parse(&text));
                folders.push(Folder {
                    path: repo_path,
                    marker,
                });
            }
            continue;
        }
        if !entry.file_type().is_some_and(|t| t.is_file())
            || !path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| extensions.contains(e))
        {
            continue;
        }
        // a path that is not UTF-8 cannot be a repo path in V-NOC: skipped
        if let Some(repo_path) = project.repo_path_of(path) {
            files.push(repo_path);
        }
    }
    files.sort();
    folders.sort_by(|a, b| a.path.cmp(&b.path));
    let truncated = files.len() > max;
    files.truncate(max);
    Scan {
        files,
        folders,
        truncated,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn fresh(label: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("vnoc-scan-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        crate::testdir::remove_at_end(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn scan(root: &Path, max: usize) -> Scan {
        scan_for(root, &["py"], max)
    }
    fn scan_for(root: &Path, extensions: &[&str], max: usize) -> Scan {
        let extensions = extensions.iter().map(|e| e.to_string()).collect();
        files(
            &Project::open(root).unwrap(),
            &extensions,
            &BTreeSet::new(),
            max,
        )
    }
    fn scan_skipping(root: &Path, extensions: &[&str], skip_dirs: &[&str]) -> Scan {
        let extensions = extensions.iter().map(|e| e.to_string()).collect();
        let skip_dirs = skip_dirs.iter().map(|e| e.to_string()).collect();
        files(&Project::open(root).unwrap(), &extensions, &skip_dirs, 100)
    }
    fn names(s: &Scan) -> Vec<&str> {
        s.files.iter().map(|p| p.as_str()).collect()
    }
    fn put(root: &Path, rel: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "x = 1\n").unwrap();
    }

    #[test]
    fn finds_python_files_sorted_and_relative() {
        let d = fresh("basic");
        for f in [
            "b/z.py",
            "a.py",
            "b/a.py",
            "notes.txt",
            ".hidden/x.py",
            ".vnoc/y.py",
        ] {
            put(&d, f);
        }
        let s = scan(&d, 100);
        assert_eq!(names(&s), ["a.py", "b/a.py", "b/z.py"]);
        assert!(!s.truncated);
    }

    #[test]
    fn collects_every_extension_it_is_given_and_no_other() {
        let d = fresh("two-languages");
        for f in [
            "a.py",
            "b.bend",
            "sub/c.bend",
            "sub/d.pyi",
            "e.txt",
            "Nat.double.bend",
            "noext",
            "UPPER.PY",
        ] {
            put(&d, f);
        }
        assert_eq!(names(&scan_for(&d, &["py"], 100)), ["a.py"]);
        assert_eq!(
            names(&scan_for(&d, &["py", "bend"], 100)),
            ["Nat.double.bend", "a.py", "b.bend", "sub/c.bend"]
        );
        assert_eq!(
            names(&scan_for(&d, &["bend", "pyi"], 100)),
            ["Nat.double.bend", "b.bend", "sub/c.bend", "sub/d.pyi"]
        );
        assert!(
            scan_for(&d, &[], 100).files.is_empty(),
            "no driver, no files"
        );
    }

    #[test]
    fn finds_folders_and_reads_their_markers() {
        let d = fresh("folders");
        let id = "0Q8V5W4T2F7KX9M3B6D1RZ4H7K";
        for f in ["a/b/x.py", "c/y.py", ".hidden/z.py"] {
            put(&d, f);
        }
        std::fs::write(d.join("a/.vnoc-id"), format!("id = \"{id}\"\n")).unwrap();
        std::fs::write(d.join("c/.vnoc-id"), "id = [").unwrap();
        let s = scan(&d, 100);
        let folders: Vec<_> = s
            .folders
            .iter()
            .map(|f| {
                (
                    f.path.as_str(),
                    f.marker
                        .as_ref()
                        .map(|m| m.as_ref().map(|id| id.to_string()).map_err(|_| ())),
                )
            })
            .collect();
        assert_eq!(
            folders,
            [
                ("a", Some(Ok(id.to_string()))),
                ("a/b", None),
                ("c", Some(Err(())))
            ]
        );
    }

    #[test]
    fn a_folder_a_driver_names_is_skipped_for_every_language_without_a_gitignore() {
        let d = fresh("skip");
        for f in [
            "a.ts",
            "node_modules/pkg/index.ts",
            "node_modules/pkg/tool.py",
            "node_modules/x.py",
            "a/node_modules/b/c.ts",
            "src/deep/node_modules/d.py",
            "node_modules_x/keep.ts",
            "src/my_node_modules/keep.py",
        ] {
            put(&d, f);
        }
        let s = scan_skipping(&d, &["ts", "py"], &["node_modules"]);
        assert_eq!(
            names(&s),
            [
                "a.ts",
                "node_modules_x/keep.ts",
                "src/my_node_modules/keep.py"
            ],
            "the folder is skipped for .ts and .py alike, nested too; a longer name stays"
        );
        assert!(
            s.folders
                .iter()
                .all(|f| f.path.as_str().rsplit('/').next() != Some("node_modules")),
            "a skipped folder is not listed either: {:?}",
            s.folders
                .iter()
                .map(|f| f.path.as_str())
                .collect::<Vec<_>>()
        );
        // no driver names it: everything is there
        assert_eq!(scan_skipping(&d, &["ts", "py"], &[]).files.len(), 8);
    }

    #[test]
    fn the_name_is_compared_case_sensitively() {
        // alone in its folder: on a case-insensitive disk `Node_Modules` and `node_modules` would be the same folder
        let d = fresh("skip-case");
        put(&d, "Node_Modules/keep.ts");
        put(&d, "a.ts");
        let s = scan_skipping(&d, &["ts"], &["node_modules"]);
        assert_eq!(names(&s), ["Node_Modules/keep.ts", "a.ts"]);
    }

    #[test]
    fn a_file_with_the_name_of_a_skipped_folder_is_not_a_folder() {
        let d = fresh("skip-file");
        put(&d, "a.py");
        // `node_modules` as a file (an extension-less name is not collected anyway), and a file `node_modules.py`
        std::fs::write(d.join("node_modules"), "x").unwrap();
        put(&d, "sub/node_modules.py");
        put(&d, "sub/b.py");
        let s = scan_skipping(&d, &["py"], &["node_modules", "node_modules.py"]);
        assert_eq!(
            names(&s),
            ["a.py", "sub/b.py", "sub/node_modules.py"],
            "only a folder is skipped, never a file of that name"
        );
    }

    #[test]
    fn the_opened_folder_is_never_skipped_even_if_it_has_a_skipped_name() {
        let d = fresh("skip-root").join("node_modules");
        std::fs::create_dir_all(&d).unwrap();
        put(&d, "a.py");
        let s = scan_skipping(&d, &["py"], &["node_modules"]);
        assert_eq!(names(&s), ["a.py"]);
    }

    #[test]
    fn honours_gitignore_and_says_when_it_truncated() {
        let d = fresh("ignore");
        std::fs::write(d.join(".gitignore"), "build/\n").unwrap();
        for f in ["build/gen.py", "a.py", "b.py", "c.py"] {
            put(&d, f);
        }
        let s = scan(&d, 2);
        assert_eq!(names(&s), ["a.py", "b.py"]);
        assert!(s.truncated, "c.py was dropped, and build/ was ignored");
    }
}
