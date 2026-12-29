//! Which Cargo workspace a file belongs to, by its manifests (docs/43 §4.3 point 1): what a session is kept for. A guess: cargo decides what a load
//! holds, and a wrong guess costs an extra load, never a wrong tree.
//!
//! The nearest `Cargo.toml` from the file's folder up to the root, then the first one above it (never above the root) with a `[workspace]` that does
//! not exclude it; `package.workspace` names it outright.

use std::path::{Component, Path, PathBuf};

use toml::{Table, Value};

use crate::manifest::{inside, manifest};

/// What a session is kept for, relative to the root with `/`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    /// the folder of a workspace's (or a lone package's) manifest; `""` is the root
    Folder(String),
    /// a file with no manifest up to the root: it is loaded alone
    File(String),
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Key::Folder(folder) if folder.is_empty() => write!(f, "the root"),
            Key::Folder(folder) => write!(f, "{folder}"),
            Key::File(file) => write!(f, "{file} alone"),
        }
    }
}

/// The keys of the sessions that may answer for a file: the workspace the manifests say, and, when it is not the package's own folder, the package's.
/// The second is for a guess that was wrong: a package the workspace turns out not to hold is loaded by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keys {
    pub workspace: Key,
    pub package: Option<Key>,
}

/// The keys of `file` (relative to `root`, with `/`). The caller has checked that `file` stays under the root ([`stays_inside`]).
pub fn keys(root: &Path, file: &str) -> Keys {
    let relative = Path::new(file);
    let package = relative
        .parent()
        .into_iter()
        .flat_map(Path::ancestors)
        .find(|folder| manifest(&root.join(folder)).is_some());
    let Some(package) = package else {
        return Keys {
            workspace: Key::File(file.to_string()),
            package: None,
        };
    };
    let workspace = workspace_of(root, package);
    Keys {
        package: (workspace != package).then(|| folder(package)),
        workspace: folder(&workspace),
    }
}

/// Whether `file` names something under the root: no `..`, no absolute path.
pub fn stays_inside(file: &str) -> bool {
    !file.is_empty()
        && Path::new(file)
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn folder(path: &Path) -> Key {
    let pieces: Vec<_> = path
        .components()
        .filter_map(|c| match c {
            Component::Normal(name) => Some(name.to_string_lossy()),
            _ => None,
        })
        .collect();
    Key::Folder(pieces.join("/"))
}

/// The folder of the workspace of the package in `package`, both relative to the root.
fn workspace_of(root: &Path, package: &Path) -> PathBuf {
    let own = manifest(&root.join(package)).flatten();
    if let Some(own) = &own {
        if own.contains_key("workspace") {
            return package.to_path_buf();
        }
        if let Some(named) = own
            .get("package")
            .and_then(|p| p.get("workspace"))
            .and_then(Value::as_str)
            && let Some(found) = inside(root, &root.join(package).join(named))
            && let Ok(canonical) = dunce::canonicalize(root)
            && let Ok(found) = found.strip_prefix(&canonical)
        {
            return found.to_path_buf();
        }
    }
    for above in package.ancestors().skip(1) {
        match manifest(&root.join(above)) {
            None => {}
            // one that cannot be read is taken for the workspace it very likely was, so a manifest broken for a moment keeps its session
            Some(None) => return above.to_path_buf(),
            Some(Some(found))
                if found.contains_key("workspace") && !excludes(&found, above, package) =>
            {
                return above.to_path_buf();
            }
            Some(Some(_)) => {}
        }
    }
    package.to_path_buf()
}

/// Cargo's rule: `exclude` names folders that are no members, unless `members` names one of them.
fn excludes(found: &Table, workspace: &Path, package: &Path) -> bool {
    let listed = |key: &str| {
        found
            .get("workspace")
            .and_then(|w| w.get(key))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|entry| package.starts_with(workspace.join(entry)))
    };
    listed("exclude") && !listed("members")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Project(PathBuf);

    impl Project {
        fn new(label: &str, files: &[(&str, &str)]) -> Project {
            let root = std::env::temp_dir().join(format!(
                "vnoc-driver-rust-workspace-{label}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            for (name, text) in files {
                let path = name.split('/').fold(root.clone(), |p, piece| p.join(piece));
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
            }
            Project(root)
        }

        /// `(workspace, package when it differs)`
        fn of(&self, file: &str) -> (String, Option<String>) {
            let keys = keys(&self.0, file);
            let show = |key: Key| match key {
                Key::Folder(folder) => folder,
                Key::File(file) => format!("file:{file}"),
            };
            (show(keys.workspace), keys.package.map(show))
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const PACKAGE: &str = "[package]\nname = \"p\"\n";

    #[test]
    fn a_member_belongs_to_the_workspace_above_it() {
        let p = Project::new(
            "member",
            &[
                (
                    "Cargo.toml",
                    "[workspace]\nmembers = [\"crates/*\"]\nexclude = [\"drivers\"]\n",
                ),
                ("crates/a/Cargo.toml", PACKAGE),
                // excluded, and its own workspace
                (
                    "drivers/rust/Cargo.toml",
                    "[package]\nname = \"d\"\n[workspace]\n",
                ),
                // excluded, and no workspace of its own
                ("drivers/bare/Cargo.toml", PACKAGE),
            ],
        );
        assert_eq!(
            p.of("crates/a/src/lib.rs"),
            (String::new(), Some("crates/a".into()))
        );
        assert_eq!(p.of("src/lib.rs"), (String::new(), None));
        assert_eq!(
            p.of("drivers/rust/src/main.rs"),
            ("drivers/rust".into(), None)
        );
        assert_eq!(
            p.of("drivers/bare/src/lib.rs"),
            ("drivers/bare".into(), None)
        );
    }

    #[test]
    fn package_workspace_names_it_and_a_member_named_beats_an_exclude() {
        let p = Project::new(
            "named",
            &[
                (
                    "Cargo.toml",
                    "[workspace]\nmembers = [\"x/in\"]\nexclude = [\"x\"]\n",
                ),
                ("x/in/Cargo.toml", PACKAGE),
                ("ws/Cargo.toml", "[workspace]\nmembers = [\"../far\"]\n"),
                (
                    "far/Cargo.toml",
                    "[package]\nname = \"f\"\nworkspace = \"../ws\"\n",
                ),
            ],
        );
        assert_eq!(
            p.of("x/in/src/lib.rs"),
            (String::new(), Some("x/in".into()))
        );
        assert_eq!(p.of("far/src/lib.rs"), ("ws".into(), Some("far".into())));
    }

    #[test]
    fn a_manifest_that_cannot_be_read_keeps_the_workspace() {
        let p = Project::new(
            "broken",
            &[
                ("Cargo.toml", "[workspace\n"),
                ("a/Cargo.toml", PACKAGE),
                ("b/Cargo.toml", "[package\n"),
            ],
        );
        assert_eq!(p.of("a/src/lib.rs"), (String::new(), Some("a".into())));
        assert_eq!(p.of("b/src/lib.rs"), (String::new(), Some("b".into())));
        assert_eq!(p.of("src/lib.rs"), (String::new(), None));
    }

    /// This repository is the test case (docs/43 §4.3): a crate the drivers depend on is the root's, and each driver's file is its own workspace's.
    #[test]
    fn this_repository_has_the_roots_workspace_and_one_for_each_driver() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let of = |file: &str| keys(&root, file);
        let shared = of("crates/vnoc-driver-protocol/src/lib.rs");
        assert_eq!(shared.workspace, Key::Folder(String::new()));
        assert_eq!(
            shared.package,
            Some(Key::Folder("crates/vnoc-driver-protocol".into()))
        );
        for driver in ["bend", "python", "rust", "typescript"] {
            let own = of(&format!("drivers/{driver}/src/main.rs"));
            assert_eq!(own.workspace, Key::Folder(format!("drivers/{driver}")));
            assert_eq!(own.package, None);
        }
    }

    #[test]
    fn no_manifest_is_the_file_alone_and_nothing_above_the_root_is_read() {
        let p = Project::new(
            "lone",
            &[
                ("Cargo.toml", "[workspace]\n"),
                ("opened/x.rs", ""),
                ("opened/p/Cargo.toml", PACKAGE),
            ],
        );
        let opened = p.0.join("opened");
        assert_eq!(
            keys(&opened, "x.rs").workspace,
            Key::File("x.rs".to_string())
        );
        assert_eq!(
            keys(&opened, "p/src/lib.rs"),
            Keys {
                workspace: Key::Folder("p".into()),
                package: None
            }
        );
        assert!(!stays_inside("../x.rs"));
        assert!(!stays_inside(""));
        assert!(stays_inside("./a/b.rs"));
    }
}
