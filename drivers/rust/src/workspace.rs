//! Which Cargo workspace a file belongs to, by its manifests (docs/43 §4.3 point 1). A guess: cargo decides what a load holds, so a session is known by
//! the packages it holds files of ([`answers_for`]), and the guess only says which of them are its own.
//!
//! A file's package is the folder of the nearest `Cargo.toml` from the file's folder up to the root. Its workspace is the first one above it (never
//! above the root) with a `[workspace]` that does not exclude it; `package.workspace` names it outright.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use toml::{Table, Value};

use crate::manifest::{inside, manifest};

/// A package or a workspace, relative to the root with `/`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    /// the folder of a workspace's (or a package's) manifest; `""` is the root
    Folder(String),
    /// a file with no manifest up to the root: it is its own package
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

/// Where a file is, by the manifests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub package: Key,
    /// the package's own folder when no workspace under the root has it
    pub workspace: Key,
}

/// The place of `file` (relative to `root`, with `/`). The caller has checked that `file` stays under the root ([`stays_inside`]).
pub fn place(root: &Path, file: &str) -> Place {
    let package = Path::new(file)
        .parent()
        .into_iter()
        .flat_map(Path::ancestors)
        .find(|folder| manifest(&root.join(folder)).is_some());
    match package {
        Some(package) => Place {
            workspace: folder(&workspace_of(root, package)),
            package: folder(package),
        },
        None => Place {
            workspace: Key::File(file.to_string()),
            package: Key::File(file.to_string()),
        },
    }
}

/// How the files of a load were found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Read {
    /// cargo said what there is (also of a file with no manifest, which the analyzer reads alone)
    ByCargo,
    /// cargo refused or is not there, and the analyzer read the manifests itself
    ByHand,
    /// no manifest could be read: one file and its `mod`s
    Alone,
}

/// The packages a load answers for: the one it was made from, and every one it holds a file of that is of the same workspace, or of none. A crate of
/// the root's workspace that a driver depends on stays the root's. `entry` is the file the load was made from, `held` the files it holds.
pub fn answers_for(root: &Path, entry: &str, held: &[String], read: Read) -> HashSet<Key> {
    let from = place(root, entry);
    let mut answers = HashSet::from([from.package.clone()]);
    // Cargo refuses a package that lies in a workspace's folder and is no member. What is then read by hand says nothing about the workspace.
    let stands = match read {
        Read::ByCargo => true,
        Read::ByHand => listed(root, &from),
        Read::Alone => false,
    };
    if !stands {
        return answers;
    }
    // a file of the workspace's own folder, which may have no target of its own
    answers.insert(from.workspace.clone());
    // one look per folder: a package has many files in one
    let mut seen: HashMap<&Path, Place> = HashMap::new();
    for file in held {
        let folder = Path::new(file).parent().unwrap_or(Path::new(""));
        let mut at = seen
            .entry(folder)
            .or_insert_with(|| place(root, file))
            .clone();
        if let Key::File(name) = &mut at.package {
            name.clone_from(file);
            at.workspace = at.package.clone();
        }
        if at.workspace == from.workspace
            || (at.workspace == at.package && !has_workspace(root, &at.package))
        {
            answers.insert(at.package);
        }
    }
    answers
}

/// The `Cargo.toml` of a workspace's folder, as it is now.
pub fn manifest_text(root: &Path, workspace: &Key) -> Option<Vec<u8>> {
    match workspace {
        Key::Folder(folder) => std::fs::read(root.join(folder).join("Cargo.toml")).ok(),
        Key::File(_) => None,
    }
}

fn has_workspace(root: &Path, package: &Key) -> bool {
    matches!(package, Key::Folder(folder)
        if manifest(&root.join(folder)).flatten().is_some_and(|m| m.contains_key("workspace")))
}

/// Whether the workspace's manifest names the package: it is the workspace's own folder, or `members` has it (`*` and `?` within one folder name).
fn listed(root: &Path, place: &Place) -> bool {
    if place.package == place.workspace {
        return true;
    }
    let (Key::Folder(package), Key::Folder(workspace)) = (&place.package, &place.workspace) else {
        return false;
    };
    let Some(found) = manifest(&root.join(workspace)).flatten() else {
        return false;
    };
    let names = |path: &str| -> Vec<String> {
        path.split('/')
            .filter(|s| !s.is_empty() && *s != ".")
            .map(str::to_string)
            .collect()
    };
    let package = names(package);
    entries(&found, "members").any(|member| {
        let mut pattern = names(workspace);
        for segment in names(member) {
            if segment == ".." {
                pattern.pop();
            } else {
                pattern.push(segment);
            }
        }
        pattern.len() == package.len() && pattern.iter().zip(&package).all(|(p, n)| matches(p, n))
    })
}

/// Whether the folder name fits the pattern: `*` is any run of characters, `?` any one.
fn matches(pattern: &str, name: &str) -> bool {
    let (pattern, name): (Vec<char>, Vec<char>) =
        (pattern.chars().collect(), name.chars().collect());
    // where the last `*` was, and how much of the name it has taken
    let (mut p, mut n, mut star) = (0, 0, None);
    while n < name.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some((p, n));
                p += 1;
            }
            Some(&c) if c == '?' || c == name[n] => {
                p += 1;
                n += 1;
            }
            _ => {
                let Some((at, taken)) = star else {
                    return false;
                };
                star = Some((at, taken + 1));
                p = at + 1;
                n = taken + 1;
            }
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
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

fn entries<'t>(found: &'t Table, key: &str) -> impl Iterator<Item = &'t str> {
    found
        .get("workspace")
        .and_then(|w| w.get(key))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// Cargo's rule: `exclude` names folders that are no members, unless `members` names one of them.
fn excludes(found: &Table, workspace: &Path, package: &Path) -> bool {
    let names =
        |key: &str| entries(found, key).any(|entry| package.starts_with(workspace.join(entry)));
    names("exclude") && !names("members")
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
            let place = place(&self.0, file);
            let package = (place.package != place.workspace).then(|| place.package.to_string());
            match place.workspace {
                Key::Folder(folder) => (folder, package),
                Key::File(file) => (format!("file:{file}"), package),
            }
        }

        fn answers(&self, entry: &str, held: &[&str], read: Read) -> Vec<String> {
            let held: Vec<String> = held.iter().map(|f| f.to_string()).collect();
            let mut keys: Vec<String> = answers_for(&self.0, entry, &held, read)
                .iter()
                .map(ToString::to_string)
                .collect();
            keys.sort();
            keys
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
        let of = |file: &str| place(&root, file);
        let shared = "crates/vnoc-driver-protocol/src/lib.rs";
        assert_eq!(of(shared).workspace, Key::Folder(String::new()));
        assert_eq!(
            of(shared).package,
            Key::Folder("crates/vnoc-driver-protocol".into())
        );
        for driver in ["bend", "python", "rust", "typescript"] {
            let main = format!("drivers/{driver}/src/main.rs");
            let own = Key::Folder(format!("drivers/{driver}"));
            assert_eq!(of(&main).workspace, own);
            assert_eq!(of(&main).package, own);
            // a driver's load holds the shared crate and does not answer for it
            let held = [main.clone(), shared.to_string()];
            assert_eq!(
                answers_for(&root, &main, &held, Read::ByCargo),
                HashSet::from([own])
            );
        }
    }

    #[test]
    fn a_load_answers_for_what_it_holds_of_its_own_workspace() {
        let p = Project::new(
            "answers",
            &[
                (
                    "Cargo.toml",
                    "[workspace]\nmembers = [\"crates/x-*\", \"./one/\"]\nexclude = [\"other\"]\n",
                ),
                ("crates/x-a/Cargo.toml", PACKAGE),
                ("crates/x-b/Cargo.toml", PACKAGE),
                ("one/Cargo.toml", PACKAGE),
                ("stray/Cargo.toml", PACKAGE),
                ("other/bare/Cargo.toml", PACKAGE),
                ("other/own/Cargo.toml", "[workspace]\n"),
            ],
        );
        let held = [
            "crates/x-a/src/lib.rs",
            "crates/x-a/src/more.rs",
            "crates/x-b/src/lib.rs",
            "other/bare/src/lib.rs",
            "other/own/src/lib.rs",
        ];
        // the root's folder, its members, and a package of no workspace; `other/own` is its own workspace's
        assert_eq!(
            p.answers("crates/x-a/src/lib.rs", &held, Read::ByCargo),
            ["crates/x-a", "crates/x-b", "other/bare", "the root"]
        );
        // read by hand, a member the manifest names still stands for the workspace
        for member in ["crates/x-a/src/lib.rs", "one/src/lib.rs"] {
            assert!(
                p.answers(member, &held, Read::ByHand)
                    .contains(&"crates/x-b".to_string()),
                "{member}"
            );
        }
        // one that cargo refuses does not, whatever it holds
        assert_eq!(
            p.answers("stray/src/lib.rs", &held, Read::ByHand),
            ["stray"]
        );
        assert_eq!(
            p.answers("crates/x-a/src/lib.rs", &held, Read::Alone),
            ["crates/x-a"]
        );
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
            place(&opened, "x.rs").workspace,
            Key::File("x.rs".to_string())
        );
        assert_eq!(
            place(&opened, "p/src/lib.rs"),
            Place {
                workspace: Key::Folder("p".into()),
                package: Key::Folder("p".into())
            }
        );
        assert!(!stays_inside("../x.rs"));
        assert!(!stays_inside(""));
        assert!(stays_inside("./a/b.rs"));
    }
}
