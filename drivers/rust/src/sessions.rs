//! The projects the driver keeps loaded (docs/43 §4.3).
//!
//! - **One session per Cargo workspace** (`workspace.rs`), not per file.
//! - **At most [`MAX_SESSIONS`]**: the one used longest ago is dropped before the next is loaded, so two databases is the most that are alive. A load is
//!   seconds and 0.5 to 1.75 GB.
//! - **A session nobody asked for [`IDLE`] is dropped**, also when no request comes (`worker.rs` wakes for it).
//! - **Only a person's request loads one.** A `background` request is answered from a session that is loaded, and it is no use: it moves neither the
//!   10 minutes nor which session goes first. The main loop answers it at once when there is none, from [`Loaded`], without asking the worker (which
//!   may be busy loading something else for a minute).
//! - **A request brings its session up to date with the disk** (`Session::refresh`): a saved file takes milliseconds, a changed manifest loads again.
//!
//! All of this lives on the worker thread; only [`Loaded`] is shared.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rust_analysis::{LoadOptions, Options, Session};

use crate::outline::style;
use crate::workspace::{self, Key};
use crate::{Failure, internal};

/// How many workspaces are kept loaded.
pub const MAX_SESSIONS: usize = 2;

/// How long a session nobody asked for is kept: an editor is open all day.
pub const IDLE: Duration = Duration::from_secs(10 * 60);

/// A solve that runs this long (counted from when the session is ready) ends by itself: the tree then carries `incomplete`.
pub const DEADLINE: Duration = Duration::from_secs(20);

/// The (root, key) of every session that has a project now. The main loop reads it for a background request.
pub type Loaded = Arc<Mutex<HashSet<(String, Key)>>>;

/// What a background request is told when nothing is loaded for it.
pub fn not_loaded(file: &str) -> Failure {
    internal(format!(
        "the Rust project of {file} is not loaded: open a call tree to load it"
    ))
}

/// Whether some loaded session may answer for `file`.
pub fn may_answer(loaded: &Loaded, root: &str, file: &str) -> bool {
    if !workspace::stays_inside(file) {
        return true; // the worker says why it cannot be answered
    }
    let keys = workspace::keys(Path::new(root), file);
    let loaded = loaded.lock().unwrap();
    std::iter::once(keys.workspace)
        .chain(keys.package)
        .any(|key| loaded.contains(&(root.to_string(), key)))
}

/// What the worker has done, for the test hooks (`vnoc/test/stats`) and the log.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// the solver was started
    pub solves: u64,
    /// `Session::open` calls that gave a session
    pub opens: u64,
    /// a request served by a session that was already open
    pub reuses: u64,
    /// a `refresh` loaded the workspace again
    pub reloads: u64,
    /// sessions given up: the least recently used, one nobody asked for, one that lost its project, or a crashed root's
    pub drops: u64,
}

struct Kept {
    root: String,
    key: Key,
    /// the file the session was opened from: without it there is no project
    entry: String,
    /// when a person last asked for it
    used: Instant,
    session: Session,
}

pub struct Sessions {
    kept: Vec<Kept>,
    loaded: Loaded,
    pub counts: Counts,
    idle: Duration,
    deadline: Duration,
    /// a test hook: how long every load takes on top, so a test can act while one runs
    load_delay: Duration,
}

impl Sessions {
    pub fn new(loaded: Loaded) -> Sessions {
        Sessions {
            kept: Vec::new(),
            loaded,
            counts: Counts::default(),
            idle: IDLE,
            deadline: DEADLINE,
            load_delay: Duration::ZERO,
        }
    }

    /// The session that answers for `file` of `root`, up to date with the disk: a kept one, else (for a `person`) a new one. Returns where it is.
    pub fn ensure(&mut self, root: &str, file: &str, person: bool) -> Result<usize, Failure> {
        let result = self.find_or_open(root, file, person);
        self.publish();
        result
    }

    fn find_or_open(&mut self, root: &str, file: &str, person: bool) -> Result<usize, Failure> {
        let keys = workspace::keys(Path::new(root), file);
        let candidates: Vec<Key> = std::iter::once(keys.workspace)
            .chain(keys.package)
            .collect();
        let mut open_as = None;
        for (n, key) in candidates.iter().enumerate() {
            let Some(at) = self.position(root, key) else {
                open_as.get_or_insert(key);
                continue;
            };
            let refreshed = self.kept[at].session.refresh();
            if refreshed.reopened {
                self.counts.reloads += 1;
                tracing::info!("loaded {key} again: what it was loaded from changed");
                log_skipped(&self.kept[at].session);
            }
            if let Some(why) = refreshed.lost {
                // without the file it was opened from there is no project; another file of the workspace can open it again
                if self.kept[at].entry == file || !Path::new(root).join(file).is_file() {
                    return Err(internal(format!(
                        "the Rust project of {file} cannot be read: {why}"
                    )));
                }
                self.drop_at(at);
                open_as.get_or_insert(key);
                continue;
            }
            // the guess was wrong when the workspace does not hold the file: the package is then loaded by itself
            if n + 1 == candidates.len() || holds(&self.kept[at].session, file) {
                self.counts.reuses += 1;
                return Ok(at);
            }
        }
        let key = open_as
            .or(candidates.last())
            .expect("there is at least the workspace")
            .clone();
        if !person {
            return Err(not_loaded(file));
        }
        self.open(root, file, key)
    }

    fn open(&mut self, root: &str, file: &str, key: Key) -> Result<usize, Failure> {
        // the database that goes is freed first, so never more than `MAX_SESSIONS` are alive
        while self.kept.len() >= MAX_SESSIONS {
            let oldest = self
                .kept
                .iter()
                .enumerate()
                .min_by_key(|(_, k)| k.used)
                .map(|(at, _)| at)
                .expect("a session is kept");
            tracing::info!("dropped {}: used longest ago", self.kept[oldest].key);
            self.drop_at(oldest);
        }
        self.publish();
        let started = Instant::now();
        std::thread::sleep(self.load_delay);
        let session = Session::open(
            Path::new(root),
            Path::new(file),
            &LoadOptions::default(),
            Options::new(style()),
        )
        .map_err(|e| internal(format!("cannot load the Rust project of {file}: {e}")))?;
        self.counts.opens += 1;
        tracing::info!("loaded {key} in {:.1?}", started.elapsed());
        log_skipped(&session);
        self.kept.push(Kept {
            root: root.to_string(),
            key,
            entry: file.to_string(),
            used: Instant::now(),
            session,
        });
        Ok(self.kept.len() - 1)
    }

    pub fn session(&self, at: usize) -> &Session {
        &self.kept[at].session
    }

    /// A person's request was served: the 10 minutes start now.
    pub fn used(&mut self, at: usize) {
        self.kept[at].used = Instant::now();
    }

    /// Drops the sessions nobody asked for in time.
    pub fn expire(&mut self) {
        let mut at = 0;
        while at < self.kept.len() {
            if self.kept[at].used.elapsed() >= self.idle {
                tracing::info!("dropped {}: not asked for", self.kept[at].key);
                self.drop_at(at);
            } else {
                at += 1;
            }
        }
        self.publish();
    }

    /// When the next session is to be dropped, if there is one.
    pub fn next_expiry(&self) -> Option<Instant> {
        self.kept.iter().map(|k| k.used + self.idle).min()
    }

    /// Drops the sessions of a root that may be in a bad state (a request panicked inside one): the next request loads anew.
    pub fn forget(&mut self, root: &str) {
        let before = self.kept.len();
        self.kept.retain(|k| k.root != root);
        self.counts.drops += (before - self.kept.len()) as u64;
        self.publish();
    }

    pub fn len(&self) -> usize {
        self.kept.len()
    }

    pub fn deadline(&self) -> Duration {
        self.deadline
    }

    pub fn set_idle(&mut self, idle: Duration) {
        self.idle = idle;
    }

    pub fn set_deadline(&mut self, deadline: Duration) {
        self.deadline = deadline;
    }

    pub fn set_load_delay(&mut self, delay: Duration) {
        self.load_delay = delay;
    }

    fn position(&self, root: &str, key: &Key) -> Option<usize> {
        self.kept
            .iter()
            .position(|k| k.root == root && &k.key == key)
    }

    fn drop_at(&mut self, at: usize) {
        self.kept.remove(at);
        self.counts.drops += 1;
    }

    /// Says which sessions have a project now.
    fn publish(&self) {
        let now = self
            .kept
            .iter()
            .filter(|k| k.session.project().is_some())
            .map(|k| (k.root.clone(), k.key.clone()))
            .collect();
        *self.loaded.lock().unwrap() = now;
    }
}

fn holds(session: &Session, file: &str) -> bool {
    session
        .project()
        .is_some_and(|p| p.files().iter().any(|f| f == file))
}

/// What the load left out on purpose: the log's, not a warning on every tree (docs/43 §4.4).
fn log_skipped(session: &Session) {
    if let Some(project) = session.project() {
        for (what, count) in project.skipped() {
            tracing::info!("{what}: {count}");
        }
    }
}
