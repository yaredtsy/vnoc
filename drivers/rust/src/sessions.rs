//! The projects the driver keeps loaded (docs/43 §4.3).
//!
//! - **One session per Cargo workspace**, not per file, and it is known by what it holds: it answers for every package it has a file of
//!   (`workspace::answers_for`), whichever file it was opened from. A package no session holds is loaded by itself.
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

use rust_analysis::{LoadOptions, OpenError, Options, Session, Warning};

use crate::outline::style;
use crate::workspace::{self, Key, Read};
use crate::{Failure, internal};

/// How many workspaces are kept loaded.
pub const MAX_SESSIONS: usize = 2;

/// How long a session nobody asked for is kept: an editor is open all day.
pub const IDLE: Duration = Duration::from_secs(10 * 60);

/// A solve that runs this long (counted from when the session is ready) ends by itself: the tree then carries `incomplete`.
pub const DEADLINE: Duration = Duration::from_secs(20);

/// The (root, package) of every package a session with a project answers for now. The main loop reads it for a background request.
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
    let package = workspace::place(Path::new(root), file).package;
    loaded
        .lock()
        .unwrap()
        .contains(&(root.to_string(), package))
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
    /// the file the session was opened from: without it there is no project
    entry: String,
    /// the packages it answers for, as of its last load
    answers_for: HashSet<Key>,
    /// when cargo did not make that load: the workspace's manifest as it was then (`Sessions::drop_outdated`)
    by_hand: Option<(Key, Option<Vec<u8>>)>,
    /// when a person last asked for it
    used: Instant,
    session: Session,
}

impl Kept {
    /// Reads off a load what the session answers for.
    fn loaded_anew(&mut self) {
        let Some(project) = self.session.project() else {
            return;
        };
        let root = Path::new(&self.root);
        let warned = |is: fn(&Warning) -> bool| project.warnings().iter().any(is);
        let read = if warned(|w| matches!(w, Warning::ManifestUnreadable { .. })) {
            Read::Alone
        } else if warned(|w| matches!(w, Warning::CargoFailed { .. } | Warning::NoToolchain)) {
            Read::ByHand
        } else {
            Read::ByCargo
        };
        self.answers_for = workspace::answers_for(root, &self.entry, &project.files(), read);
        self.by_hand = (read != Read::ByCargo).then(|| {
            let workspace = workspace::place(root, &self.entry).workspace;
            let text = workspace::manifest_text(root, &workspace);
            (workspace, text)
        });
    }

    /// Its workspace by the manifests as they are now: what the log calls it.
    fn workspace(&self) -> Key {
        workspace::place(Path::new(&self.root), &self.entry).workspace
    }

    fn answers(&self, root: &str, package: &Key) -> bool {
        self.root == root && self.answers_for.contains(package)
    }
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
        let place = workspace::place(Path::new(root), file);
        if person {
            self.drop_outdated(root, &place.workspace);
        }
        if let Some(at) = self
            .kept
            .iter()
            .position(|k| k.answers(root, &place.package))
        {
            if let Some(why) = self.refresh(at) {
                // without the file it was opened from there is no project; another file of the workspace can open it again
                if self.kept[at].entry == file || !Path::new(root).join(file).is_file() {
                    return Err(internal(format!(
                        "the Rust project of {file} cannot be read: {why}"
                    )));
                }
                self.drop_at(at);
            } else if self.kept[at].answers(root, &place.package) {
                self.counts.reuses += 1;
                return Ok(self.drop_covered(at));
            }
        }
        if !person {
            return Err(not_loaded(file));
        }
        // before anything is loaded: a session of this workspace may hold the package by now (a new crate, a member that is back)
        for at in 0..self.kept.len() {
            if self.kept[at].root == root
                && self.kept[at].workspace() == place.workspace
                && self.refresh(at).is_none()
                && self.kept[at].answers(root, &place.package)
            {
                self.counts.reuses += 1;
                return Ok(self.drop_covered(at));
            }
        }
        self.open(root, file)
    }

    /// Brings a session up to date with the disk; a load it made again changes what it answers for. `Some` is why it has no project.
    fn refresh(&mut self, at: usize) -> Option<OpenError> {
        let kept = &mut self.kept[at];
        let refreshed = kept.session.refresh();
        if refreshed.reopened {
            self.counts.reloads += 1;
            tracing::info!(
                "loaded {} again: what it was loaded from changed",
                kept.workspace()
            );
            log_skipped(&kept.session);
            kept.loaded_anew();
        }
        refreshed.lost
    }

    /// Drops the sessions that cargo did not make and whose workspace's manifest has changed since: the next load is a new one, not a refresh. After
    /// a refresh in which cargo first writes `Cargo.lock` (cargo below 1.97), the analyzer loads a second time; a new session stamps the lock as the
    /// load left it.
    fn drop_outdated(&mut self, root: &str, workspace: &Key) {
        let mut at = 0;
        while at < self.kept.len() {
            let outdated = self.kept[at].root == root
                && self.kept[at].by_hand.as_ref().is_some_and(|(of, text)| {
                    of == workspace && *text != workspace::manifest_text(Path::new(root), workspace)
                });
            if outdated {
                tracing::info!(
                    "dropped {}: its manifest changed",
                    self.kept[at].workspace()
                );
                self.drop_at(at);
            } else {
                at += 1;
            }
        }
    }

    /// A workspace is loaded once: drops the other sessions that answer for nothing the one at `at` does not. Returns where that one is then.
    fn drop_covered(&mut self, mut at: usize) -> usize {
        let mut other = 0;
        while other < self.kept.len() {
            if other != at
                && self.kept[other].root == self.kept[at].root
                && self.kept[other]
                    .answers_for
                    .is_subset(&self.kept[at].answers_for)
            {
                tracing::info!("dropped {}: loaded twice", self.kept[other].workspace());
                self.drop_at(other);
                at -= usize::from(other < at);
            } else {
                other += 1;
            }
        }
        at
    }

    fn open(&mut self, root: &str, file: &str) -> Result<usize, Failure> {
        // the database that goes is freed first, so never more than `MAX_SESSIONS` are alive
        while self.kept.len() >= MAX_SESSIONS {
            let oldest = self
                .kept
                .iter()
                .enumerate()
                .min_by_key(|(_, k)| k.used)
                .map(|(at, _)| at)
                .expect("a session is kept");
            tracing::info!(
                "dropped {}: used longest ago",
                self.kept[oldest].workspace()
            );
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
        log_skipped(&session);
        let mut kept = Kept {
            root: root.to_string(),
            entry: file.to_string(),
            answers_for: HashSet::new(),
            by_hand: None,
            used: Instant::now(),
            session,
        };
        kept.loaded_anew();
        tracing::info!(
            "loaded {} from {file} in {:.1?}",
            kept.workspace(),
            started.elapsed()
        );
        self.kept.push(kept);
        Ok(self.drop_covered(self.kept.len() - 1))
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
                tracing::info!("dropped {}: not asked for", self.kept[at].workspace());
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
            .flat_map(|k| k.answers_for.iter().map(|p| (k.root.clone(), p.clone())))
            .collect();
        *self.loaded.lock().unwrap() = now;
    }
}

/// Whether `file` is part of what was loaded: a module of some crate, not turned off by a `#[cfg]`.
pub fn holds(session: &Session, file: &str) -> bool {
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
