//! The edition of a file, which changes what parses (`async`, `dyn` and `gen` are names in some editions and keywords in others). It is in the
//! file's `Cargo.toml` (docs/43 §4.5), found by cargo's own rule:
//!
//! - the nearest `Cargo.toml` from the file's folder up to the root, never above it: its `package.edition`;
//! - `edition.workspace = true` reads `workspace.package.edition` of the workspace's manifest: the one `package.workspace` names, else the
//!   nearest one at or above the package with a `[workspace]`;
//! - a package with no edition is 2015;
//! - no manifest, no root, a manifest that cannot be read or does not say (no `[package]`, an edition this driver does not know): the latest.
//!
//! Never an error: a wrong edition shows as a syntax error on a card, a failed request shows nothing. The manifests are read on every request,
//! so a changed edition is seen at once.

use std::io;
use std::path::{Component, Path, PathBuf};

use rust_syntax::Edition;
use toml::{Table, Value};

use crate::source::read_text;

/// The edition of `file` (relative to `root`, with `/`), from a request.
pub fn of(root: Option<&str>, file: Option<&str>) -> Edition {
    root.zip(file)
        .and_then(|(root, file)| find(Path::new(root), Path::new(file)))
        .unwrap_or(Edition::LATEST)
}

/// `None`: nothing says.
fn find(root: &Path, file: &Path) -> Option<Edition> {
    // a `file` that would leave the root is no file of this project
    if !file
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
    {
        return None;
    }
    // the file's folder and the ones above it, relative to the root; the last is the root itself
    for folder in file.parent()?.ancestors() {
        let Some(found) = manifest(&root.join(folder)) else {
            continue;
        };
        let found = found?;
        let package = found.get("package")?;
        return match package.get("edition") {
            None => Some(Edition::E2015),
            Some(Value::String(edition)) => named(edition),
            Some(Value::Table(t)) if t.get("workspace") == Some(&Value::Boolean(true)) => {
                let workspace = match package.get("workspace") {
                    Some(written) => {
                        let named = root.join(folder).join(written.as_str()?);
                        manifest(&inside(root, &named)?)??
                    }
                    None => workspace_above(root, folder)?,
                };
                named(
                    workspace
                        .get("workspace")?
                        .get("package")?
                        .get("edition")?
                        .as_str()?,
                )
            }
            Some(_) => None,
        };
    }
    None
}

/// The manifest of `folder`. `None`: there is none. `Some(None)`: there is one, and it cannot be read.
fn manifest(folder: &Path) -> Option<Option<Table>> {
    let path = folder.join("Cargo.toml");
    match path.metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        // a plain file only: reading a pipe of that name would wait for a writer
        Ok(m) if m.is_file() => Some(
            read_text(&path)
                .ok()
                .and_then(|text| toml::from_str(&text).ok()),
        ),
        _ => Some(None),
    }
}

/// The nearest manifest with a `[workspace]`, from the package's own folder up to the root.
fn workspace_above(root: &Path, package: &Path) -> Option<Table> {
    for folder in package.ancestors() {
        if let Some(found) = manifest(&root.join(folder)) {
            let found = found?;
            if found.contains_key("workspace") {
                return Some(found);
            }
        }
    }
    None
}

/// The folder `path` leads to, if it is the root or under it. `package.workspace` is a path the project wrote (`../..`): it is followed on disk.
fn inside(root: &Path, path: &Path) -> Option<PathBuf> {
    let (root, path) = (
        dunce::canonicalize(root).ok()?,
        dunce::canonicalize(path).ok()?,
    );
    path.starts_with(&root).then_some(path)
}

fn named(edition: &str) -> Option<Edition> {
    match edition {
        "2015" => Some(Edition::E2015),
        "2018" => Some(Edition::E2018),
        "2021" => Some(Edition::E2021),
        "2024" => Some(Edition::E2024),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of the temp directory holding these files (names written with `/`, built piece by piece), gone with the value.
    struct Project(PathBuf);

    impl Project {
        fn new(label: &str, files: &[(&str, &str)]) -> Project {
            let root = std::env::temp_dir().join(format!(
                "vnoc-driver-rust-edition-{label}-{}",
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

        fn of(&self, file: &str) -> Edition {
            of(self.0.to_str(), Some(file))
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn package(edition: &str) -> String {
        format!("[package]\nname = \"p\"\n{edition}\n")
    }

    #[test]
    fn a_package_says_its_edition_and_one_that_says_none_is_2015() {
        for (written, edition) in [
            ("edition = \"2015\"", Edition::E2015),
            ("edition = \"2018\"", Edition::E2018),
            ("edition = \"2021\"", Edition::E2021),
            ("edition = \"2024\"", Edition::E2024),
            ("", Edition::E2015),
        ] {
            let p = Project::new("own", &[("Cargo.toml", &package(written))]);
            assert_eq!(p.of("src/lib.rs"), edition, "{written:?}");
            assert_eq!(p.of("build.rs"), edition, "{written:?}");
        }
    }

    #[test]
    fn the_nearest_manifest_is_the_one() {
        let p = Project::new(
            "nearest",
            &[
                ("Cargo.toml", &package("edition = \"2018\"")),
                ("crates/a/Cargo.toml", &package("edition = \"2021\"")),
                ("crates/b/Cargo.toml", &package("")),
            ],
        );
        assert_eq!(p.of("crates/a/src/deep/x.rs"), Edition::E2021);
        assert_eq!(p.of("crates/b/src/lib.rs"), Edition::E2015);
        assert_eq!(p.of("crates/c/src/lib.rs"), Edition::E2018);
        // the file need not be on disk, nor its folder
        assert_eq!(p.of("src/not/there/yet.rs"), Edition::E2018);
        assert_eq!(p.of("./src/lib.rs"), Edition::E2018);
    }

    #[test]
    fn an_edition_of_the_workspace_is_read_from_the_workspaces_manifest() {
        let inherit = package("edition.workspace = true");
        let p = Project::new(
            "workspace",
            &[
                (
                    "Cargo.toml",
                    "[workspace]\nmembers = [\"crates/*\"]\n[workspace.package]\nedition = \"2021\"\n",
                ),
                ("crates/a/Cargo.toml", &inherit),
                (
                    "crates/b/Cargo.toml",
                    &package("edition = { workspace = true }"),
                ),
                // a workspace inside the folder is nearer than the root's
                (
                    "other/Cargo.toml",
                    "[workspace]\nmembers = [\"m\"]\n[workspace.package]\nedition = \"2018\"\n",
                ),
                ("other/m/Cargo.toml", &inherit),
                // a root package that is its own workspace
                (
                    "self/Cargo.toml",
                    "[package]\nname = \"s\"\nedition.workspace = true\n[workspace.package]\nedition = \"2015\"\n[workspace]\n",
                ),
            ],
        );
        assert_eq!(p.of("crates/a/src/lib.rs"), Edition::E2021);
        assert_eq!(p.of("crates/b/src/lib.rs"), Edition::E2021);
        assert_eq!(p.of("other/m/src/lib.rs"), Edition::E2018);
        assert_eq!(p.of("self/src/lib.rs"), Edition::E2015);
    }

    #[test]
    fn package_workspace_names_the_workspace() {
        let p = Project::new(
            "named",
            &[
                // nearer by folders, and not the one named
                (
                    "Cargo.toml",
                    "[workspace]\n[workspace.package]\nedition = \"2018\"\n",
                ),
                (
                    "ws/Cargo.toml",
                    "[workspace]\n[workspace.package]\nedition = \"2021\"\n",
                ),
                (
                    "member/Cargo.toml",
                    &package("edition.workspace = true\nworkspace = \"../ws\""),
                ),
                (
                    "lost/Cargo.toml",
                    &package("edition.workspace = true\nworkspace = \"../gone\""),
                ),
                (
                    "out/Cargo.toml",
                    &package("edition.workspace = true\nworkspace = \"../..\""),
                ),
            ],
        );
        assert_eq!(p.of("member/src/lib.rs"), Edition::E2021);
        assert_eq!(p.of("lost/src/lib.rs"), Edition::LATEST);
        assert_eq!(p.of("out/src/lib.rs"), Edition::LATEST, "above the root");
    }

    #[test]
    fn what_cannot_say_is_the_latest() {
        let p = Project::new(
            "latest",
            &[
                ("bad/Cargo.toml", "[package\n"),
                ("virtual/Cargo.toml", "[workspace]\n"),
                ("future/Cargo.toml", &package("edition = \"2099\"")),
                ("odd/Cargo.toml", &package("edition = 2015")),
                ("orphan/Cargo.toml", &package("edition.workspace = true")),
                ("folder/Cargo.toml/x", ""),
            ],
        );
        for file in [
            "bad/src/lib.rs",
            "virtual/x.rs",
            "future/src/lib.rs",
            "odd/src/lib.rs",
            "orphan/src/lib.rs",
            "folder/src/lib.rs",
            // no manifest anywhere up to the root
            "none/src/lib.rs",
        ] {
            assert_eq!(p.of(file), Edition::LATEST, "{file}");
        }
        assert_eq!(of(None, Some("src/lib.rs")), Edition::LATEST);
        assert_eq!(of(p.0.to_str(), None), Edition::LATEST);
    }

    #[test]
    fn a_manifest_above_the_root_is_not_looked_at_and_a_file_cannot_leave_the_root() {
        let p = Project::new(
            "bounds",
            &[
                ("Cargo.toml", &package("edition = \"2015\"")),
                ("opened/src/lib.rs", ""),
            ],
        );
        let opened = p.0.join("opened");
        assert_eq!(of(opened.to_str(), Some("src/lib.rs")), Edition::LATEST);
        assert_eq!(of(opened.to_str(), Some("../x.rs")), Edition::LATEST);
        assert_eq!(p.of("opened/../x.rs"), Edition::LATEST);
        let absolute = p.0.join("x.rs");
        assert_eq!(of(opened.to_str(), absolute.to_str()), Edition::LATEST);
    }
}
