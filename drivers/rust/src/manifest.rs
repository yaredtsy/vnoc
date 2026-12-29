//! Reading a `Cargo.toml`, for the two questions that need one: a file's edition (`edition.rs`) and its workspace (`workspace.rs`).

use std::io;
use std::path::{Path, PathBuf};

use toml::Table;

use crate::source::read_text;

/// The manifest of `folder`. `None`: there is none. `Some(None)`: there is one, and it cannot be read.
pub fn manifest(folder: &Path) -> Option<Option<Table>> {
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

/// The folder `path` leads to, if it is the root or under it. `package.workspace` is a path the project wrote (`../..`): it is followed on disk.
pub fn inside(root: &Path, path: &Path) -> Option<PathBuf> {
    let (root, path) = (
        dunce::canonicalize(root).ok()?,
        dunce::canonicalize(path).ok()?,
    );
    path.starts_with(&root).then_some(path)
}
