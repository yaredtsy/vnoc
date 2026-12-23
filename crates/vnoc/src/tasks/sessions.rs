//! `sessions/<session id>`: one small file for a session of an agent's program (`docs/29-tasks/storage/02-the-files.md` §5; `loop/5-build/2-l1.md`
//! commit 8): the program's process, and the leaves the reminder was said for. It is how a cleared session finds its name. Written with no lock and no
//! `rev`: one session writes its own file.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use toml_edit::{Array, DocumentMut, value};

use super::id::TaskId;
use crate::userdata::atomic;

const FOLDER: &str = "sessions";

/// A file not written for this long goes at a `session-start`: nothing else removes one.
const KEPT: i64 = 30 * 24 * 60 * 60;

/// What a session's file says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Session {
    /// the program's process (`CLAUDE_PID`), when the program tells one
    pub process: Option<u32>,
    /// when it last started, in seconds since 1970: of the sessions of one process, the latest one is the one that ran last
    pub started: i64,
    /// the leaves the reminder of `stop` was said for
    pub reminded: Vec<TaskId>,
}

/// Whether a session id may be a file's name: letters, digits and `-`. It is text from outside.
pub fn is_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 128 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn file(dir: &Path, id: &str) -> PathBuf {
    dir.join(FOLDER).join(id)
}

fn parse(text: &str) -> Session {
    let doc: DocumentMut = text.parse().unwrap_or_default();
    Session {
        process: doc
            .get("process")
            .and_then(|v| v.as_integer())
            .and_then(|v| u32::try_from(v).ok()),
        started: doc.get("started").and_then(|v| v.as_integer()).unwrap_or(0),
        reminded: doc
            .get("reminded")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| TaskId::parse(v.as_str()?).ok())
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// The file of one session; an empty one when there is none. `id` passed [`is_id`].
pub fn read(dir: &Path, id: &str) -> Session {
    fs::read_to_string(file(dir, id)).map_or_else(|_| Session::default(), |text| parse(&text))
}

/// Writes the file of one session, whole. `dir` is a store that is there, and `id` passed [`is_id`].
pub fn write(dir: &Path, id: &str, session: &Session) -> io::Result<()> {
    let mut doc = DocumentMut::new();
    if let Some(process) = session.process {
        doc["process"] = value(i64::from(process));
    }
    doc["started"] = value(session.started);
    if !session.reminded.is_empty() {
        let ids: Array = session.reminded.iter().map(|t| t.as_str()).collect();
        doc["reminded"] = value(ids);
    }
    atomic::write_atomic(&file(dir, id), doc.to_string().as_bytes())
}

/// Every session file of the store, but the one a write has not finished: its id, its path and when it was written.
fn all(dir: &Path) -> Vec<(String, PathBuf, std::time::SystemTime)> {
    let Ok(entries) = fs::read_dir(dir.join(FOLDER)) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().to_str()?.to_string();
            let written = e.metadata().ok()?.modified().ok()?;
            is_id(&id).then(|| (id, e.path(), written))
        })
        .collect()
}

/// The session of this process that started last and is not `not`: whose name a session that was cleared goes on with.
pub fn last_of(dir: &Path, process: u32, not: &str) -> Option<String> {
    all(dir)
        .into_iter()
        .filter(|(id, ..)| id != not)
        .filter_map(|(id, _, written)| {
            let session = read(dir, &id);
            // two of one second: the file written later
            (session.process == Some(process)).then_some(((session.started, written), id))
        })
        .max()
        .map(|(_, id)| id)
}

/// Removes the files that were not written for 30 days, at `now` (seconds since 1970).
pub fn prune(dir: &Path, now: i64) {
    for (_, path, written) in all(dir) {
        let written = written
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        if now - written > KEPT {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn an_id_is_letters_digits_and_hyphens_and_nothing_else_is_a_files_name() {
        assert!(is_id("0b5f3c1e-7a1d-4a58-9d2f-6c2a1b9e4f10"));
        for bad in ["", "..", "a/b", "a b", "a.toml", "é", &"a".repeat(129)] {
            assert!(!is_id(bad), "{bad}");
        }
    }

    #[test]
    fn the_last_of_a_process_is_the_one_that_started_last_and_an_old_file_goes() {
        let dir = std::env::temp_dir().join(format!("vnoc-sessions-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        crate::testdir::remove_at_end(&dir);
        fs::create_dir_all(&dir).unwrap();
        let of = |process, started| Session {
            process,
            started,
            reminded: Vec::new(),
        };
        write(&dir, "one", &of(Some(7), 100)).unwrap();
        write(&dir, "two", &of(Some(7), 200)).unwrap();
        write(&dir, "other", &of(Some(8), 300)).unwrap();
        write(&dir, "none", &of(None, 400)).unwrap();
        assert_eq!(last_of(&dir, 7, "new").as_deref(), Some("two"));
        assert_eq!(last_of(&dir, 7, "two").as_deref(), Some("one"));
        assert_eq!(last_of(&dir, 9, "new"), None);
        // the reminder writes the file again, and it keeps when it started
        let mut one = read(&dir, "one");
        one.reminded.push(TaskId::parse("k8c2").unwrap());
        write(&dir, "one", &one).unwrap();
        assert_eq!(read(&dir, "one"), one);
        assert_eq!(last_of(&dir, 7, "new").as_deref(), Some("two"));

        let now = UNIX_EPOCH.elapsed().unwrap().as_secs() as i64;
        let old = fs::File::options().write(true).open(file(&dir, "two")).unwrap();
        old.set_modified(UNIX_EPOCH + Duration::from_secs((now - KEPT - 60) as u64))
            .unwrap();
        prune(&dir, now);
        assert!(!file(&dir, "two").exists());
        assert!(file(&dir, "one").exists());
    }
}
