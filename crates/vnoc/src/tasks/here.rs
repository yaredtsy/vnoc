//! `here.toml`: who works in this worktree, and on what (`docs/29-tasks/storage/02-the-files.md` §6, `storage/01` §2).
//!
//! It is about one worktree, so it is in that worktree's own git folder (`Place::here_file`), and git removes it with the worktree. It is **not**
//! the store: no lock, no `rev`. It is written whole and atomically, with `toml_edit`, so a key this version does not know and a comment are kept
//! (`storage/02` §7, rule 1).

use std::fs;
use std::io;
use std::path::Path;

use toml_edit::{DocumentMut, Item, value};

use super::id::TaskId;
use super::place::Place;
use crate::userdata::atomic;

/// The name of a person at a terminal with no `here.toml`.
pub const YOU: &str = "you";

#[derive(Debug, thiserror::Error)]
pub enum HereError {
    #[error("could not read {path}: {source}")]
    Io { path: String, source: io::Error },
    #[error("{path} is not TOML: {why}")]
    NotToml { path: String, why: String },
}

/// The file's keys, each absent until written. A key of the wrong type is read as absent and kept as it is until it is written over.
#[derive(Debug, Clone, Default)]
pub struct Here {
    /// the name this worktree's agent works under
    pub who: Option<String>,
    /// git's `user.name`, read once
    pub via: Option<String>,
    /// which program
    pub agent: Option<String>,
    /// the agent's own session id, when a hook or `run` gave it
    pub session: Option<String>,
    /// the unit it holds
    pub unit: Option<TaskId>,
    /// the leaf it is on
    pub leaf: Option<TaskId>,
    doc: DocumentMut,
}

fn text(doc: &DocumentMut, key: &str) -> Option<String> {
    doc.get(key)?.as_str().map(str::to_string)
}

fn task(doc: &DocumentMut, key: &str) -> Option<TaskId> {
    TaskId::parse(doc.get(key)?.as_str()?).ok()
}

fn put(doc: &mut DocumentMut, key: &str, new: Option<&str>) {
    match new {
        Some(new) => {
            if doc.get(key).and_then(Item::as_str) != Some(new) {
                doc[key] = value(new);
            }
        }
        None => {
            doc.remove(key);
        }
    }
}

impl Here {
    /// Reads this worktree's `here.toml`. A file that is not there is [`Here::default`]: nobody is here yet.
    pub fn read(place: &Place) -> Result<Here, HereError> {
        Here::read_file(&place.here_file())
    }

    fn read_file(file: &Path) -> Result<Here, HereError> {
        let path = file.display().to_string();
        let source = match fs::read_to_string(file) {
            Ok(source) => source,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Here::default()),
            Err(source) => return Err(HereError::Io { path, source }),
        };
        let doc: DocumentMut =
            source
                .parse()
                .map_err(|e: toml_edit::TomlError| HereError::NotToml {
                    path,
                    why: e.to_string(),
                })?;
        Ok(Here {
            who: text(&doc, "who"),
            via: text(&doc, "via"),
            agent: text(&doc, "agent"),
            session: text(&doc, "session"),
            unit: task(&doc, "unit"),
            leaf: task(&doc, "leaf"),
            doc,
        })
    }

    /// Writes the file (its folder is made if it is missing), keeping what the file held that this version does not know.
    pub fn write(&self, place: &Place) -> Result<(), HereError> {
        let file = place.here_file();
        let mut doc = self.doc.clone();
        put(&mut doc, "who", self.who.as_deref());
        put(&mut doc, "via", self.via.as_deref());
        put(&mut doc, "agent", self.agent.as_deref());
        put(&mut doc, "session", self.session.as_deref());
        put(&mut doc, "unit", self.unit.as_ref().map(TaskId::as_str));
        put(&mut doc, "leaf", self.leaf.as_ref().map(TaskId::as_str));
        atomic::write_atomic(&file, doc.to_string().as_bytes()).map_err(|source| HereError::Io {
            path: file.display().to_string(),
            source,
        })
    }

    /// Removes the file: nobody works here any more. Nothing to remove is not an error.
    pub fn clear(place: &Place) -> Result<(), HereError> {
        let file = place.here_file();
        match fs::remove_file(&file) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(source) => Err(HereError::Io {
                path: file.display().to_string(),
                source,
            }),
        }
    }

    /// The name this worktree works under, or `you`: a person at a terminal with no `here.toml`.
    pub fn who(&self) -> &str {
        self.who.as_deref().filter(|w| !w.is_empty()).unwrap_or(YOU)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::testgit::{fresh, git, real, repo};

    fn nogit(label: &str) -> (PathBuf, Place) {
        let root = fresh(label);
        let place = Place::NoGit { root: root.clone() };
        (root, place)
    }

    use std::path::PathBuf;

    #[test]
    fn with_no_file_nobody_is_here_and_the_name_is_you() {
        let (_root, place) = nogit("here-withnofile");
        let here = Here::read(&place).unwrap();
        assert_eq!(here.who(), "you");
        assert!(here.unit.is_none() && here.leaf.is_none());
        Here::clear(&place).unwrap(); // nothing to remove is not an error
    }

    #[test]
    fn it_is_written_read_and_cleared() {
        let (root, place) = nogit("here-itiswritte");
        let here = Here {
            who: Some("claude-D".to_string()),
            via: Some("yared".to_string()),
            agent: Some("claude".to_string()),
            unit: Some(TaskId::parse("k2b0").unwrap()),
            leaf: Some(TaskId::parse("k7f3").unwrap()),
            ..Here::default()
        };
        here.write(&place).unwrap();
        let file = root.join(".vnoc/local/tasks-here.toml");
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "who = \"claude-D\"\nvia = \"yared\"\nagent = \"claude\"\nunit = \"k2b0\"\nleaf = \"k7f3\"\n"
        );
        let back = Here::read(&place).unwrap();
        assert_eq!(back.who(), "claude-D");
        assert_eq!(
            (back.unit, back.leaf),
            (here.unit.clone(), here.leaf.clone())
        );
        assert_eq!(back.session, None);
        Here::clear(&place).unwrap();
        assert!(!file.exists());
        assert_eq!(Here::read(&place).unwrap().who(), "you");
    }

    #[test]
    fn a_key_this_version_does_not_know_and_a_comment_are_kept_and_a_cleared_key_goes() {
        let (root, place) = nogit("here-akeythisv");
        let file = root.join(".vnoc/local/tasks-here.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            &file,
            "# mine\nwho = \"claude-A\"\nleaf = \"k7f3\"\nfuture = 3\n",
        )
        .unwrap();
        let mut here = Here::read(&place).unwrap();
        here.leaf = None;
        here.session = Some("0b6e".to_string());
        here.write(&place).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "# mine\nwho = \"claude-A\"\nfuture = 3\nsession = \"0b6e\"\n"
        );
    }

    #[test]
    fn a_file_that_is_not_toml_is_an_error_naming_it() {
        let (root, place) = nogit("here-afilethat");
        let file = root.join(".vnoc/local/tasks-here.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "who = = =").unwrap();
        let err = Here::read(&place).unwrap_err();
        assert!(err.to_string().contains("tasks-here.toml"), "{err}");
    }

    #[test]
    fn a_worktrees_here_toml_is_its_own() {
        let root = fresh("here-wt");
        let main = root.join("main");
        repo(&root, &main);
        let linked = root.join("linked");
        git(
            &root,
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "wt",
                linked.to_str().unwrap(),
            ],
        );
        let place = |dir: &Path| Place::find(&crate::project::Project::open(dir).unwrap()).unwrap();
        let (a, b) = (place(&main), place(&linked));
        let here = Here {
            who: Some("claude-B".to_string()),
            ..Here::default()
        };
        here.write(&b).unwrap();
        assert_eq!(Here::read(&b).unwrap().who(), "claude-B");
        assert_eq!(
            Here::read(&a).unwrap().who(),
            "you",
            "the main checkout's is another file"
        );
        assert!(real(&b.here_file()).starts_with(real(&main.join(".git/worktrees"))));
        git(
            &root,
            &main,
            &["worktree", "remove", "--force", linked.to_str().unwrap()],
        );
        assert!(!b.here_file().exists(), "gone with the worktree");
    }
}
