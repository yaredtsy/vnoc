//! The store on disk: read it, write it under one lock, keep the trash (`docs/29-tasks/storage/02-the-files.md` §1, §5, §7, `build/03` TK2).
//!
//! ```text
//! <store>/            store.toml  rev  lock  tasks/<id>/{task.toml, log.jsonl, and the task's documents: any files, any names}  trash/<stamp>_<id>/…
//! ```
//!
//! **A write is all or none: the journal.** [`Store::write`] takes the lock (`<store>/lock`, [`TasksLock`]), reads `rev`, lets the caller say what to
//! change on a [`Change`], and then writes **the whole change into `<store>/journal.json` first, atomically**. The rename is the moment the change counts.
//! Then it is applied in the order below, `journal.json` is deleted, and the lock is let go. A change that only adds one line to one log writes no
//! journal: one line is all or none by itself.
//!
//! **Whoever opens the store and finds a journal finishes it first**: every read too ([`Store::read`], `read_log`…) takes the lock, looks again, finishes
//! what it finds, deletes it, and only then reads. So a crash leaves all of a change or none of it ([`model/00`] §8, S6). The journal is the store's own:
//! its form is private to this file. Applying is safe to do twice: a file is replaced whole; a log line whose id the log holds is skipped; a torn last
//! line (no `\n`: its writer was killed) is cut off before a line is added; a move whose source is gone is done; `rev` is set to the number the journal
//! holds and never increased; and what is written to a task that leaves is written only while its folder is still in `tasks/`, so that a journal
//! finished after the move does not make the folder again.
//!
//! **The order of the writes** (the same in the journal, and in the milliseconds of a write a reader that takes no part sees it):
//!
//! 1. the texts (a task's documents: files with any names in its folder), each replaced whole;
//! 2. the `task.toml` files, each replaced whole. A new task appears in a reader's list when its `task.toml` does (*the folder is the list*), so by
//!    then its texts are there. A task that leaves in this same change (a delete of a task that is held: its claim is let go first) has its
//!    `task.toml`, and then the lines of its log, written here, before its folder moves;
//! 3. the moves to the trash and back, a leaf before what it hangs under when going out, a task before its subtasks when coming back: every step
//!    between is a smaller or a larger plan that holds together;
//! 4. the lines added to the logs, one `write` for all the lines of one log. A log never gets ahead of its `task.toml`;
//! 5. `rev`. It is never ahead of the logs.
//!
//! **Reading with no journal about takes no lock.** A file is replaced whole (`write_atomic`), a log only grows, and a last line with no `\n` is not read
//! yet. A reader that sees `rev = n` finds at least what the first `n` writes made.
//!
//! Nothing here starts a process (`build/01` §2).

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use toml_edit::{Array, DocumentMut, value};

use super::id::TaskId;
use super::kinds::Kinds;
use super::when::Settings;
use super::log::{self, EntryId, Log, Record};
use super::place::Place;
use super::plan::{Plan, Problem, fold_with};
use super::task::{Stored, TaskFile};
use crate::tours::time;
use crate::userdata::{DEFAULT_WAIT, TasksLock, TasksLockError, UserData, UserDataError, atomic};

/// The `format` this version writes, and the highest it reads for writing (`storage/02` §5: the one version gate).
pub const FORMAT: i64 = 1;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Lock(#[from] TasksLockError),
    #[error("{what}: {source}")]
    Io { what: String, source: io::Error },
    #[error(transparent)]
    Init(#[from] UserDataError),
    #[error("there is no store of tasks here yet: `vnoc task plan` makes one")]
    NoStore,
    /// A store a newer V-NOC made: it is read, and not written (the rule of `vnoc.toml`).
    #[error(
        "this store is format {found} and this V-NOC writes format {FORMAT}: it reads it and does not write it. Update V-NOC to change it"
    )]
    Newer { found: i64 },
    #[error("there is no task {0}")]
    NoSuchTask(TaskId),
    #[error("there is nothing in the trash called `{0}`")]
    NotInTrash(String),
    /// A request that cannot be met, with its sentence.
    #[error("{0}")]
    Refused(String),
}

fn io_error(what: impl Into<String>) -> impl FnOnce(io::Error) -> StoreError {
    let what = what.into();
    move |source| StoreError::Io { what, source }
}

/// What the store held when it was read.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub plan: Plan,
    /// everything wrong in the files that the rest of the plan goes on without: first what the store found (a `task.toml` that does not parse, a
    /// name under `tasks/` that is not an id), then the plan's own ([`Plan::problems`])
    pub problems: Vec<Problem>,
    /// the `rev` read **before** the files; 0 for a store that has none
    pub rev: u64,
    /// `store.toml`'s `format`; `None` when there is no store, or no `format` in it
    pub format: Option<i64>,
}

/// What [`Store::init`] did, to be said.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Initialized {
    /// the store was already there: nothing was made
    pub already: bool,
    /// with no git: the files `vnoc init` made (`.vnoc/.gitignore`, `.vnoc/vnoc.toml`). Empty when they were there, and with git
    pub vnoc: Vec<PathBuf>,
}

/// One task in the trash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashEntry {
    /// the entry's folder: `<YYYYMMDDTHHMMSS>_<id>`
    pub entry: String,
    /// the task that was deleted, and what was under it came with it
    pub id: TaskId,
    /// UTC, `2026-12-01T10:15:02Z`
    pub at: String,
    /// every task in the entry, the task first, each before what is under it
    pub tasks: Vec<TaskId>,
}

/// The tasks' store of one clone.
#[derive(Debug, Clone)]
pub struct Store {
    place: Place,
    dir: PathBuf,
    wait: Duration,
    /// the project's kinds (`.vnoc/vnoc.toml`): every plan this store reads has them, so that the walk can read what a `kind` brings
    kinds: Arc<Kinds>,
    /// what `.vnoc/vnoc.toml` and this clone's `settings.toml` say of tasks (`[tasks] children`), given to every plan too
    settings: Arc<Settings>,
}

impl Store {
    /// The store of a place. Makes nothing: not the folder, not a file.
    pub fn open(place: Place) -> Store {
        let dir = place.store_dir();
        Store {
            place,
            dir,
            wait: DEFAULT_WAIT,
            kinds: Arc::new(Kinds::none()),
            settings: Arc::new(Settings::none()),
        }
    }

    /// The same store, in the project whose git root this is: its kinds (`.vnoc/vnoc.toml`) and its settings, with this clone's (`<store>/settings.toml`), which every plan it reads has.
    pub fn in_project(self, git_root: &Path) -> Store {
        let settings = Settings::read(git_root, &self.dir);
        self.with_kinds(Kinds::read(git_root)).with_settings(settings)
    }

    /// The same store, giving its plans these settings.
    pub fn with_settings(mut self, settings: Settings) -> Store {
        self.settings = Arc::new(settings);
        self
    }

    /// The settings this store gives every plan it reads.
    pub fn settings(&self) -> Arc<Settings> {
        self.settings.clone()
    }

    /// The same store, reading the plan with the kinds of the project it is opened in (`Kinds::read`).
    pub fn with_kinds(mut self, kinds: Kinds) -> Store {
        self.kinds = Arc::new(kinds);
        self
    }

    /// The kinds this store gives every plan it reads.
    pub fn kinds(&self) -> Arc<Kinds> {
        self.kinds.clone()
    }

    /// As `open`, waiting this long for the lock (a test that has many writers in a tight loop asks for more than the five seconds).
    pub fn with_wait(mut self, wait: Duration) -> Store {
        self.wait = wait;
        self
    }

    pub fn place(&self) -> &Place {
        &self.place
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Whether `store.toml` is there: the store has been made.
    pub fn exists(&self) -> bool {
        self.dir.join("store.toml").is_file()
    }

    /// Makes the store: its folders, `rev` = 0, and `store.toml` with `format = 1`, last (its existence is what says the store is made). With no git
    /// it also makes what `vnoc init` makes, and the answer says which files. A store that is there is left as it is.
    pub fn init(&self) -> Result<Initialized, StoreError> {
        let _lock = TasksLock::take_for(&self.dir, self.wait)?;
        if self.exists() {
            return Ok(Initialized {
                already: true,
                vnoc: Vec::new(),
            });
        }
        let mut vnoc = Vec::new();
        if let Place::NoGit { root } = &self.place {
            let data = UserData::new(root);
            if !data.settings()?.initialized {
                data.initialize(true)?;
                vnoc = data.init_files().to_vec();
            }
        }
        fs::create_dir_all(self.dir.join("tasks")).map_err(io_error("making the tasks' folder"))?;
        let rev = self.dir.join("rev");
        if !rev.exists() {
            atomic::write_atomic(&rev, b"0").map_err(io_error("writing rev"))?;
        }
        let mut doc = DocumentMut::new();
        doc["format"] = value(FORMAT);
        atomic::write_atomic(&self.dir.join("store.toml"), doc.to_string().as_bytes())
            .map_err(io_error("writing store.toml"))?;
        Ok(Initialized {
            already: false,
            vnoc,
        })
    }

    /// `store.toml`'s `format`: `Ok(None)` when there is no store.
    pub fn format(&self) -> Result<Option<i64>, StoreError> {
        read_format(&self.dir)
    }

    /// The number a watcher keeps: `rev`, 0 when there is none.
    pub fn rev(&self) -> u64 {
        let _ = self.settle();
        read_rev(&self.dir).0
    }

    /// A journal that a crash left is finished before anything is read: takes the lock (and so waits for a writer that is in the middle of its write),
    /// looks again, finishes what it finds, deletes it. Nothing to do, and no lock taken, when there is none. A store of a newer format is not
    /// written by this version, so its journal is left to the version that made it.
    fn settle(&self) -> Result<(), StoreError> {
        if !self.dir.join(JOURNAL).exists() {
            return Ok(());
        }
        if matches!(read_format(&self.dir), Ok(Some(found)) if found > FORMAT) {
            return Ok(());
        }
        let _lock = TasksLock::take_for(&self.dir, self.wait)?;
        finish_journal(&self.dir).map(|_| ())
    }

    /// Every `task.toml`, folded into a plan. Takes no lock, reads no log. Never fails: what is wrong is in [`Loaded::problems`].
    pub fn read(&self) -> Loaded {
        let settled = self.settle().err().map(|e| Problem {
            task: None,
            why: format!("a write that was cut short could not be finished, and the store is read as it is: {e}"),
        });
        let (rev, rev_problem) = read_rev(&self.dir);
        let format = self.format().ok().flatten();
        let (plan, mut problems) = read_plan(&self.dir, &self.kinds, &self.settings);
        problems.extend(settled);
        problems.extend(rev_problem);
        problems.extend(plan.problems.iter().cloned());
        Loaded {
            plan,
            problems,
            rev,
            format,
        }
    }

    /// `names.toml` as text: each agent session's name. Empty when there is none. Takes no lock.
    pub fn read_names(&self) -> String {
        let _ = self.settle();
        fs::read_to_string(self.dir.join("names.toml")).unwrap_or_default()
    }

    /// One task's log. A task with none has an empty one.
    pub fn read_log(&self, id: &TaskId) -> Log {
        let _ = self.settle();
        read_log_in(&self.dir, id)
    }

    /// A task's `plan.md`: its words. `None` when it has none (a leaf's can be missing: then the leaf is its description, `storage/02` §3).
    pub fn read_plan(&self, id: &TaskId) -> Option<String> {
        self.read_file(id, super::docs::PLAN_FILE)
    }

    /// One file of a task's folder, its text with `\n` line ends. `None` when the task has no such file, or when the name is not a name a document has.
    pub fn read_file(&self, id: &TaskId, name: &str) -> Option<String> {
        let _ = self.settle();
        super::docs::check_name(name).ok()?;
        self.read_text(id, name)
    }

    /// The files of a task's folder that are its documents: every `.md` file and every `.html` page, and the ones `declared` (the `file` of its `[[doc]]` lines) names whatever their
    /// extension; pages first, then `plan.md`, then by name (`docs::sort`). A declared file that is not there is not in the list. (`model/07` §4.4: no file name means anything.)
    pub fn read_files(&self, id: &TaskId, declared: &[String]) -> Vec<super::docs::Text> {
        let _ = self.settle();
        let dir = self.dir.join("tasks").join(id.as_str());
        let mut names: Vec<String> = fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| super::docs::is_document(n) && super::docs::check_name(n).is_ok())
            .collect();
        for name in declared {
            if !names.contains(name) && super::docs::check_name(name).is_ok() {
                names.push(name.clone());
            }
        }
        let mut texts: Vec<super::docs::Text> = names
            .into_iter()
            .filter_map(|name| {
                self.read_text(id, &name)
                    .map(|text| super::docs::Text { name, text })
            })
            .collect();
        super::docs::sort(&mut texts);
        texts
    }

    fn read_text(&self, id: &TaskId, file: &str) -> Option<String> {
        fs::read_to_string(self.dir.join("tasks").join(id.as_str()).join(file))
            .ok()
            .map(|text| text.replace("\r\n", "\n"))
    }

    /// The logs of the tasks that are not done or dropped (`storage/01` §4: *needs you* is an open question in a log, and a closed task has none).
    /// *Landed* arrives with the branches (TK13). Any other log is read with [`Store::read_log`], for the task that is shown.
    pub fn open_logs(&self, plan: &Plan) -> BTreeMap<TaskId, Log> {
        let _ = self.settle();
        let mut logs = BTreeMap::new();
        for id in plan.depth_first() {
            if matches!(plan.state(&id), Some(Stored::Done | Stored::Dropped)) {
                continue;
            }
            logs.insert(id.clone(), read_log_in(&self.dir, &id));
        }
        logs
    }

    /// A new id that no task has, in the folder or in the trash. Not reserved: a writer that needs one under the lock asks [`Change::new_id`].
    pub fn new_id(&self) -> TaskId {
        let _ = self.settle();
        TaskId::new(&taken_ids(&self.dir))
    }

    /// Writes. Takes the lock, finishes a journal it finds, reads `rev`, runs `f` on a [`Change`] (which sees the store as it is now and cannot be
    /// raced), writes the change whole into `journal.json`, applies it in the order of this module's top, writes `rev + 1`, deletes the journal, and
    /// lets the lock go. Gives what `f` gave, and the new `rev`.
    ///
    /// `f`'s error is given back and nothing is written. A change with nothing in it writes nothing and moves no `rev`. A store of a newer format is
    /// refused ([`StoreError::Newer`]); so is one that was never made ([`StoreError::NoStore`]), before the lock is taken. When the disk fails while
    /// the change is being applied, the error is given back and **the change still counts**: the journal is there, and whoever opens the store next
    /// finishes it.
    pub fn write<T, E: From<StoreError>>(
        &mut self,
        f: impl FnOnce(&mut Change) -> Result<T, E>,
    ) -> Result<(T, u64), E> {
        match self.format()? {
            None => return Err(StoreError::NoStore.into()),
            Some(found) if found > FORMAT => return Err(StoreError::Newer { found }.into()),
            Some(_) => {}
        }
        let _lock = TasksLock::take_for(&self.dir, self.wait).map_err(StoreError::from)?;
        finish_journal(&self.dir)?;
        let rev = read_rev(&self.dir).0;
        let mut change = Change::new(&self.dir);
        change.kinds = self.kinds.clone();
        change.settings = self.settings.clone();
        let result = f(&mut change)?;
        if change.is_empty() {
            return Ok((result, rev));
        }
        let next = rev + 1;
        let steps = change.steps(next)?;
        commit(&self.dir, &steps, needs_journal(&steps))?;
        Ok((result, next))
    }

    /// Deletes a task and everything under it into `trash/`. It is [`Change::trash`] in a write of its own.
    pub fn trash(&mut self, whole: &TaskId) -> Result<TrashEntry, StoreError> {
        self.write(|c| c.trash(whole)).map(|(entry, _)| entry)
    }

    /// What is in the trash, the newest last. An entry whose name, `trashed.toml` and `id` do not agree is not listed.
    pub fn trashed(&self) -> Vec<TrashEntry> {
        let _ = self.settle();
        list_trash(&self.dir)
    }

    /// The title the task of a trash entry had: what a list of the trash says it is. `None` when the entry's own file cannot be read.
    pub fn trashed_title(&self, entry: &TrashEntry) -> Option<String> {
        let text = fs::read_to_string(
            self.dir
                .join("trash")
                .join(&entry.entry)
                .join(entry.id.as_str())
                .join("task.toml"),
        )
        .ok()?;
        TaskFile::parse(&text).ok().map(|f| f.title)
    }

    /// Puts an entry back, and gives its tasks. Refused, with every id that is in the way and nothing moved, when one of them exists again.
    pub fn restore(&mut self, entry: &str) -> Result<Vec<TaskId>, StoreError> {
        self.write(|c| c.restore(entry)).map(|(ids, _)| ids)
    }
}

// ------------------------------------------------------------------------------------------------------------------------- reading

fn read_format(dir: &Path) -> Result<Option<i64>, StoreError> {
    let text = match fs::read_to_string(dir.join("store.toml")) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io_error("reading store.toml")(e)),
    };
    let doc: DocumentMut = text.parse().map_err(|e: toml_edit::TomlError| {
        StoreError::Refused(format!("store.toml is not TOML: {e}"))
    })?;
    match doc.get("format").and_then(|f| f.as_integer()) {
        Some(n) => Ok(Some(n)),
        None => Err(StoreError::Refused(
            "store.toml has no `format = 1`".to_string(),
        )),
    }
}

/// `rev`, and a problem when there is one that is not a number. Absent is 0.
fn read_rev(dir: &Path) -> (u64, Option<Problem>) {
    match fs::read_to_string(dir.join("rev")) {
        Ok(text) => match text.trim().parse() {
            Ok(n) => (n, None),
            Err(_) => (
                0,
                Some(Problem {
                    task: None,
                    why: "`rev` is not a number: it is read as 0 and the next write sets it"
                        .to_string(),
                }),
            ),
        },
        Err(_) => (0, None),
    }
}

/// The names under `tasks/` that are ids and hold a `task.toml` are the tasks. A folder with none is a task being made (its `task.toml` is the last
/// thing a new task gets) and is skipped without a word. Anything else under `tasks/` is ignored and reported once, except a name that starts with
/// a `.` (a file manager's own).
fn read_plan(dir: &Path, kinds: &Arc<Kinds>, settings: &Arc<Settings>) -> (Plan, Vec<Problem>) {
    let mut problems = Vec::new();
    let mut files: Vec<(TaskId, TaskFile)> = Vec::new();
    let mut names: Vec<String> = match fs::read_dir(dir.join("tasks")) {
        Ok(entries) => entries
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect(),
        Err(_) => Vec::new(),
    };
    names.sort();
    for name in names {
        if name.starts_with('.') {
            continue;
        }
        let path = dir.join("tasks").join(&name);
        let Ok(id) = TaskId::parse(&name) else {
            problems.push(Problem {
                task: None,
                why: format!("tasks/{name}: a name that is not a task id is ignored"),
            });
            continue;
        };
        if !path.is_dir() {
            problems.push(Problem {
                task: None,
                why: format!("tasks/{name}: a name that is not a task id is ignored"),
            });
            continue;
        }
        let text = match fs::read(path.join("task.toml")) {
            Ok(bytes) => String::from_utf8(bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => {
                problems.push(Problem {
                    task: Some(id),
                    why: format!("tasks/{name}/task.toml cannot be read: {e}"),
                });
                continue;
            }
        };
        let parsed = match text {
            Ok(text) => TaskFile::parse(&text).map_err(|e| e.to_string()),
            Err(_) => Err("it is not UTF-8 text".to_string()),
        };
        match parsed {
            Ok(file) => files.push((id, file)),
            Err(why) => problems.push(Problem {
                task: Some(id),
                why: format!(
                    "tasks/{name}/task.toml does not parse, and the task is left out: {why}"
                ),
            }),
        }
    }
    // a line of the files of settings that does not fit is a problem of the plan, and its layer says nothing
    problems.extend(settings.problems.iter().map(|why| Problem { task: None, why: why.clone() }));
    (fold_with(files, kinds.clone()).with_settings(settings.clone()), problems)
}

fn log_file(dir: &Path, id: &TaskId) -> PathBuf {
    dir.join("tasks").join(id.as_str()).join("log.jsonl")
}

fn read_log_in(dir: &Path, id: &TaskId) -> Log {
    match fs::read(log_file(dir, id)) {
        Ok(bytes) => log::read(&String::from_utf8_lossy(&bytes)),
        Err(_) => Log::default(),
    }
}

/// Every id that is a folder under `tasks/` or was in the trash: never reused.
fn taken_ids(dir: &Path) -> HashSet<TaskId> {
    let mut taken = HashSet::new();
    if let Ok(entries) = fs::read_dir(dir.join("tasks")) {
        taken.extend(
            entries
                .filter_map(Result::ok)
                .filter_map(|e| TaskId::parse(&e.file_name().to_string_lossy()).ok()),
        );
    }
    for entry in list_trash(dir) {
        taken.extend(entry.tasks);
    }
    taken
}

// --------------------------------------------------------------------------------------------------------------------------- change

/// One thing to do to a disk, in the order [`Change::steps`] gives them. Every step is safe to do twice.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    /// a file replaced whole
    Put { path: PathBuf, bytes: Vec<u8> },
    /// a file of a task that leaves in this change, replaced whole; done when the task's folder is gone
    PutLeaving { path: PathBuf, bytes: Vec<u8> },
    /// lines added to the log of a task that leaves in this change; done when the task's folder is gone
    AppendLeaving {
        path: PathBuf,
        lines: Vec<(String, String)>,
    },
    /// a file taken away; done when it is not there
    Remove { path: PathBuf },
    /// a folder moved: done when its source is there and its target is not
    Move { from: PathBuf, to: PathBuf },
    /// lines added to a log, each with its id: a line whose id the log holds is skipped
    Append {
        path: PathBuf,
        lines: Vec<(String, String)>,
    },
    /// the entry's `trashed.toml` and its folder, taken away when everything is back
    EndEntry { dir: PathBuf },
    /// `rev`, set to this number
    Rev { path: PathBuf, rev: u64 },
}

/// What one write changes. It is made by [`Store::write`] **under the lock**, so what it reads (`task`, `log`, `plan`, `new_id`) cannot change
/// before it is written. Nothing is written until the closure of `write` returns.
#[derive(Debug)]
pub struct Change {
    dir: PathBuf,
    texts: Vec<(TaskId, String, String)>,
    /// a task's document taken away
    removed: Vec<(TaskId, String)>,
    tasks: Vec<(TaskId, String)>,
    appended: Vec<(TaskId, Record)>,
    /// the trash and back, in order: (`Trash`, the entry, its folders, each from the task and to the entry) …
    moves: Vec<Moves>,
    made: HashSet<TaskId>,
    /// `names.toml`, the whole file, when this change writes it
    names: Option<String>,
    /// the project's kinds, which the plan this change reads has (`Store::with_kinds`)
    kinds: Arc<Kinds>,
    settings: Arc<Settings>,
}

#[derive(Debug)]
enum Moves {
    Out {
        entry: String,
        id: TaskId,
        at: String,
        tasks: Vec<TaskId>,
    },
    Back {
        entry: String,
        tasks: Vec<TaskId>,
    },
}

impl Change {
    fn new(dir: &Path) -> Change {
        Change {
            dir: dir.to_path_buf(),
            texts: Vec::new(),
            removed: Vec::new(),
            tasks: Vec::new(),
            appended: Vec::new(),
            moves: Vec::new(),
            made: HashSet::new(),
            names: None,
            kinds: Arc::new(Kinds::none()),
            settings: Arc::new(Settings::none()),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
            && self.removed.is_empty()
            && self.names.is_none()
            && self.tasks.is_empty()
            && self.appended.is_empty()
            && self.moves.is_empty()
    }

    /// A new id, that is in no folder, no trash and no other id this change made.
    pub fn new_id(&mut self) -> TaskId {
        let mut taken = taken_ids(&self.dir);
        taken.extend(self.made.iter().cloned());
        let id = TaskId::new(&taken);
        self.made.insert(id.clone());
        id
    }

    /// The whole `task.toml` of a task, new or rewritten (the file is printed from the [`TaskFile`]: what it did not change is as it was).
    pub fn put_task(&mut self, id: &TaskId, file: &TaskFile) {
        let text = file.print();
        match self.tasks.iter_mut().find(|(t, _)| t == id) {
            Some(slot) => slot.1 = text,
            None => self.tasks.push((id.clone(), text)),
        }
    }

    /// `names.toml` as it is now, or as this change will leave it: each agent session's name (`storage/02` §1, §6). Empty text when there is none.
    pub fn names_text(&self) -> String {
        match &self.names {
            Some(text) => text.clone(),
            None => fs::read_to_string(self.dir.join("names.toml")).unwrap_or_default(),
        }
    }

    /// Writes `names.toml`, the whole file, with the rest of this change: a session's first write takes its name under the lock.
    pub fn put_names(&mut self, text: &str) {
        self.names = Some(text.to_string());
    }

    /// A task's `plan.md`, its words.
    pub fn put_plan(&mut self, id: &TaskId, text: &str) {
        self.put_text(id, super::docs::PLAN_FILE, text);
    }

    /// One document of a task, whole: a file of its folder. The name is one [`super::docs::check_name`] accepts; the callers have checked it.
    pub fn put_text(&mut self, id: &TaskId, name: &str, text: &str) {
        debug_assert!(super::docs::check_name(name).is_ok(), "{name}");
        self.removed.retain(|(t, n)| !(t == id && n == name));
        match self.texts.iter_mut().find(|(t, n, _)| t == id && n == name) {
            Some(slot) => slot.2 = text.to_string(),
            None => self
                .texts
                .push((id.clone(), name.to_string(), text.to_string())),
        }
    }

    /// One document of a task taken away: a file that is not there is no error.
    pub fn remove_text(&mut self, id: &TaskId, name: &str) {
        debug_assert!(super::docs::check_name(name).is_ok(), "{name}");
        self.texts.retain(|(t, n, _)| !(t == id && n == name));
        if !self.removed.iter().any(|(t, n)| t == id && n == name) {
            self.removed.push((id.clone(), name.to_string()));
        }
    }

    /// A line to add to a task's log. Its id must be above every id the log has ([`Change::next_entry`] gives it): ids are never reused.
    pub fn append(&mut self, id: &TaskId, record: Record) {
        self.appended.push((id.clone(), record));
    }

    /// The id the next line of a task's log must have: one above the highest the file holds (a line this version cannot read counts) and the lines
    /// this change has already added.
    pub fn next_entry(&self, id: &TaskId) -> EntryId {
        let on_disk = highest_entry(&self.dir, id);
        let pending = self
            .appended
            .iter()
            .filter(|(t, _)| t == id)
            .filter_map(|(_, r)| r.head().map(|h| h.id))
            .filter(|e| !e.is_question())
            .map(EntryId::number)
            .max()
            .unwrap_or(0);
        EntryId::entry(on_disk.max(pending) + 1).expect("one above a number is not 0")
    }

    /// A task's `task.toml` as it is now, or as this change will leave it. `None` when there is none, or when it does not parse.
    pub fn task(&self, id: &TaskId) -> Option<TaskFile> {
        let text = match self.tasks.iter().find(|(t, _)| t == id) {
            Some((_, text)) => text.clone(),
            None => fs::read_to_string(self.dir.join("tasks").join(id.as_str()).join("task.toml"))
                .ok()?,
        };
        TaskFile::parse(&text).ok()
    }

    /// A task's log as it is now.
    pub fn log(&self, id: &TaskId) -> Log {
        read_log_in(&self.dir, id)
    }

    /// The plan as it is now, from the disk (what this change has put is not in it).
    pub fn plan(&self) -> Plan {
        read_plan(&self.dir, &self.kinds, &self.settings).0
    }

    /// Moves a task and everything under it to `trash/`, with a `trashed.toml`.
    pub fn trash(&mut self, whole: &TaskId) -> Result<TrashEntry, StoreError> {
        let plan = self.plan();
        if plan.task(whole).is_none() {
            return Err(StoreError::NoSuchTask(whole.clone()));
        }
        let mut tasks = Vec::new();
        collect_unit(&plan, whole, &mut tasks);
        let now = time::now();
        let entry = format!("{}_{whole}", stamp(&now));
        if self.dir.join("trash").join(&entry).exists() {
            return Err(StoreError::Refused(format!(
                "there is already an entry `{entry}` in the trash: wait a second"
            )));
        }
        self.moves.push(Moves::Out {
            entry: entry.clone(),
            id: whole.clone(),
            at: now.clone(),
            tasks: tasks.clone(),
        });
        Ok(TrashEntry {
            entry,
            id: whole.clone(),
            at: now,
            tasks,
        })
    }

    /// Moves only these tasks to `trash/`, under one entry named for `task`: for a plan swapped under a task that stays, where some of what hangs
    /// under it is kept (`plan --under <id> --replace`). Each must exist.
    pub fn trash_tasks(
        &mut self,
        whole: &TaskId,
        tasks: &[TaskId],
    ) -> Result<TrashEntry, StoreError> {
        let plan = self.plan();
        if let Some(missing) = tasks.iter().find(|t| plan.task(t).is_none()) {
            return Err(StoreError::NoSuchTask(missing.clone()));
        }
        let now = time::now();
        let entry = format!("{}_{whole}", stamp(&now));
        if self.dir.join("trash").join(&entry).exists() {
            return Err(StoreError::Refused(format!(
                "there is already an entry `{entry}` in the trash: wait a second"
            )));
        }
        self.moves.push(Moves::Out {
            entry: entry.clone(),
            id: whole.clone(),
            at: now.clone(),
            tasks: tasks.to_vec(),
        });
        Ok(TrashEntry {
            entry,
            id: whole.clone(),
            at: now,
            tasks: tasks.to_vec(),
        })
    }

    /// Puts an entry of the trash back. Refused when a task of it exists again: nothing is overwritten, and every id in the way is named.
    pub fn restore(&mut self, entry: &str) -> Result<Vec<TaskId>, StoreError> {
        let listed = list_trash(&self.dir)
            .into_iter()
            .find(|e| e.entry == entry)
            .ok_or_else(|| StoreError::NotInTrash(entry.to_string()))?;
        let folder = self.dir.join("trash").join(entry);
        // a task of the entry that is still in `tasks/` (a delete that was cut short) is not in the entry, and not in the way
        let in_the_way: Vec<String> = listed
            .tasks
            .iter()
            .filter(|t| folder.join(t.as_str()).is_dir())
            .filter(|t| self.dir.join("tasks").join(t.as_str()).exists())
            .map(ToString::to_string)
            .collect();
        if !in_the_way.is_empty() {
            return Err(StoreError::Refused(format!(
                "`{entry}` cannot be put back: {} exist{} again. Nothing was moved and nothing was overwritten",
                in_the_way.join(", "),
                if in_the_way.len() == 1 { "s" } else { "" }
            )));
        }
        self.moves.push(Moves::Back {
            entry: entry.to_string(),
            tasks: listed.tasks.clone(),
        });
        Ok(listed.tasks)
    }

    /// Checks the change against the disk, then lists what to write, in order. Called with the lock held, before the first write.
    fn steps(&self, rev: u64) -> Result<Vec<Step>, StoreError> {
        let tasks_dir = self.dir.join("tasks");
        let task_dir = |id: &TaskId| tasks_dir.join(id.as_str());
        let leaving: HashSet<&TaskId> = self
            .moves
            .iter()
            .filter_map(|m| match m {
                Moves::Out { tasks, .. } => Some(tasks.iter()),
                Moves::Back { .. } => None,
            })
            .flatten()
            .collect();
        let exists_after = |id: &TaskId| {
            self.tasks.iter().any(|(t, _)| t == id)
                || (task_dir(id).join("task.toml").is_file() && !leaving.contains(id))
        };
        let mut steps = Vec::new();
        if let Some(text) = &self.names {
            steps.push(Step::Put {
                path: self.dir.join("names.toml"),
                bytes: text.clone().into_bytes(),
            });
        }
        for (id, name, text) in &self.texts {
            if !exists_after(id) {
                return Err(StoreError::NoSuchTask(id.clone()));
            }
            steps.push(Step::Put {
                path: task_dir(id).join(name),
                bytes: text.clone().into_bytes(),
            });
        }
        for (id, name) in &self.removed {
            if !exists_after(id) {
                return Err(StoreError::NoSuchTask(id.clone()));
            }
            steps.push(Step::Remove {
                path: task_dir(id).join(name),
            });
        }
        // a task that leaves may be written too, while it is still there: its `task.toml`, then its log, then the move
        let there = |id: &TaskId| leaving.contains(id) && task_dir(id).join("task.toml").is_file();
        for (id, text) in &self.tasks {
            let path = task_dir(id).join("task.toml");
            let bytes = text.clone().into_bytes();
            steps.push(if there(id) {
                Step::PutLeaving { path, bytes }
            } else {
                Step::Put { path, bytes }
            });
        }
        let mut next: BTreeMap<&TaskId, u32> = BTreeMap::new();
        let mut lines: Vec<(&TaskId, Vec<(String, String)>)> = Vec::new();
        for (id, record) in &self.appended {
            if !exists_after(id) && !there(id) {
                return Err(StoreError::NoSuchTask(id.clone()));
            }
            let Some(head) = record.head() else {
                return Err(StoreError::Refused(
                    "a record of a type this version does not know cannot be written".to_string(),
                ));
            };
            let floor = *next
                .entry(id)
                .or_insert_with(|| highest_entry(&self.dir, id));
            if head.id.is_question() || head.id.number() <= floor {
                return Err(StoreError::Refused(format!(
                    "the line {} for {id} is not above the highest id its log holds (e{floor}): an id is never reused",
                    head.id
                )));
            }
            next.insert(id, head.id.number());
            let line = (head.id.to_string(), log::print_line(record));
            match lines.iter_mut().find(|(t, _)| *t == id) {
                Some((_, list)) => list.push(line),
                None => lines.push((id, vec![line])),
            }
        }
        let (of_leaving, lines): (Vec<_>, Vec<_>) =
            lines.into_iter().partition(|(id, _)| there(id));
        for (id, list) in of_leaving {
            steps.push(Step::AppendLeaving {
                path: log_file(&self.dir, id),
                lines: list,
            });
        }
        for m in &self.moves {
            match m {
                Moves::Out {
                    entry,
                    id,
                    at,
                    tasks,
                } => {
                    let folder = self.dir.join("trash").join(entry);
                    let mut doc = DocumentMut::new();
                    doc["id"] = value(id.as_str());
                    doc["at"] = value(at.as_str());
                    let mut list = Array::new();
                    for t in tasks {
                        list.push(t.as_str());
                    }
                    doc["tasks"] = value(list);
                    steps.push(Step::Put {
                        path: folder.join("trashed.toml"),
                        bytes: doc.to_string().into_bytes(),
                    });
                    // a leaf before what it hangs under: every step between is a plan that holds together
                    for t in tasks.iter().rev() {
                        steps.push(Step::Move {
                            from: task_dir(t),
                            to: folder.join(t.as_str()),
                        });
                    }
                }
                Moves::Back { entry, tasks } => {
                    let folder = self.dir.join("trash").join(entry);
                    for t in tasks {
                        if folder.join(t.as_str()).is_dir() {
                            steps.push(Step::Move {
                                from: folder.join(t.as_str()),
                                to: task_dir(t),
                            });
                        }
                    }
                    steps.push(Step::EndEntry { dir: folder });
                }
            }
        }
        for (id, list) in lines {
            steps.push(Step::Append {
                path: log_file(&self.dir, id),
                lines: list,
            });
        }
        steps.push(Step::Rev {
            path: self.dir.join("rev"),
            rev,
        });
        Ok(steps)
    }
}

/// The task's tasks: the task, then each subtask with what is under it.
fn collect_unit(plan: &Plan, id: &TaskId, out: &mut Vec<TaskId>) {
    out.push(id.clone());
    for child in plan.children(id) {
        collect_unit(plan, child, out);
    }
}

/// The highest `e<n>` that a log file holds in an `id`, in any line that is JSON, whatever its `type` (a line this version does not know still has
/// used its id). 0 for a log with none.
fn highest_entry(dir: &Path, id: &TaskId) -> u32 {
    let Ok(bytes) = fs::read(log_file(dir, id)) else {
        return 0;
    };
    String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| EntryId::parse(v.get("id")?.as_str()?).ok())
        .filter(|e| !e.is_question())
        .map(EntryId::number)
        .max()
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------------------------------------------------------- writing

const JOURNAL: &str = "journal.json";

/// What `journal.json` says it is, so that a newer version's journal is not guessed at.
const JOURNAL_VERSION: u32 = 1;

/// The change as `journal.json` holds it. Paths are relative to the store and `/`-separated, so a journal reads the same on every system.
#[derive(Serialize, Deserialize)]
struct Journal {
    version: u32,
    steps: Vec<JournalStep>,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
enum JournalStep {
    Put {
        path: String,
        text: String,
    },
    Remove {
        path: String,
    },
    Move {
        from: String,
        to: String,
    },
    Append {
        path: String,
        lines: Vec<JournalLine>,
    },
    PutLeaving {
        path: String,
        text: String,
    },
    AppendLeaving {
        path: String,
        lines: Vec<JournalLine>,
    },
    EndEntry {
        dir: String,
    },
    Rev {
        rev: u64,
    },
}

#[derive(Serialize, Deserialize)]
struct JournalLine {
    id: String,
    text: String,
}

fn relative(dir: &Path, path: &Path) -> String {
    path.strip_prefix(dir)
        .expect("a step is inside the store")
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// A path of the journal, back inside the store. A journal is read as untrusted (`storage/02` §7, rule 2): nothing outside the store, nothing with `..`.
fn inside(dir: &Path, path: &str) -> Result<PathBuf, StoreError> {
    let mut out = dir.to_path_buf();
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains(['\\', ':']) {
            return Err(StoreError::Refused(format!(
                "journal.json names `{path}`, which is not a path inside the store"
            )));
        }
        out.push(part);
    }
    Ok(out)
}

fn journal_of(dir: &Path, steps: &[Step]) -> Journal {
    let steps = steps
        .iter()
        .map(|step| match step {
            Step::Put { path, bytes } => JournalStep::Put {
                path: relative(dir, path),
                text: String::from_utf8_lossy(bytes).into_owned(),
            },
            Step::Remove { path } => JournalStep::Remove {
                path: relative(dir, path),
            },
            Step::Move { from, to } => JournalStep::Move {
                from: relative(dir, from),
                to: relative(dir, to),
            },
            Step::Append { path, lines } => JournalStep::Append {
                path: relative(dir, path),
                lines: journal_lines(lines),
            },
            Step::PutLeaving { path, bytes } => JournalStep::PutLeaving {
                path: relative(dir, path),
                text: String::from_utf8_lossy(bytes).into_owned(),
            },
            Step::AppendLeaving { path, lines } => JournalStep::AppendLeaving {
                path: relative(dir, path),
                lines: journal_lines(lines),
            },
            Step::EndEntry { dir: entry } => JournalStep::EndEntry {
                dir: relative(dir, entry),
            },
            Step::Rev { rev, .. } => JournalStep::Rev { rev: *rev },
        })
        .collect();
    Journal {
        version: JOURNAL_VERSION,
        steps,
    }
}

fn journal_lines(lines: &[(String, String)]) -> Vec<JournalLine> {
    lines
        .iter()
        .map(|(id, text)| JournalLine {
            id: id.clone(),
            text: text.clone(),
        })
        .collect()
}

fn steps_of(dir: &Path, journal: Journal) -> Result<Vec<Step>, StoreError> {
    journal
        .steps
        .into_iter()
        .map(|step| {
            Ok(match step {
                JournalStep::Put { path, text } => Step::Put {
                    path: inside(dir, &path)?,
                    bytes: text.into_bytes(),
                },
                JournalStep::Remove { path } => Step::Remove {
                    path: inside(dir, &path)?,
                },
                JournalStep::Move { from, to } => Step::Move {
                    from: inside(dir, &from)?,
                    to: inside(dir, &to)?,
                },
                JournalStep::Append { path, lines } => Step::Append {
                    path: inside(dir, &path)?,
                    lines: lines.into_iter().map(|l| (l.id, l.text)).collect(),
                },
                JournalStep::PutLeaving { path, text } => Step::PutLeaving {
                    path: inside(dir, &path)?,
                    bytes: text.into_bytes(),
                },
                JournalStep::AppendLeaving { path, lines } => Step::AppendLeaving {
                    path: inside(dir, &path)?,
                    lines: lines.into_iter().map(|l| (l.id, l.text)).collect(),
                },
                JournalStep::EndEntry { dir: entry } => Step::EndEntry {
                    dir: inside(dir, &entry)?,
                },
                JournalStep::Rev { rev } => Step::Rev {
                    path: dir.join("rev"),
                    rev,
                },
            })
        })
        .collect()
}

/// A change of one line in one log (and `rev`) needs no journal: one line is all or none by itself.
fn needs_journal(steps: &[Step]) -> bool {
    !matches!(steps, [Step::Append { lines, .. }, Step::Rev { .. }] if lines.len() == 1)
}

/// Writes the journal: the whole change, atomically. Its rename is the moment the change counts.
fn begin_journal(dir: &Path, steps: &[Step]) -> Result<(), StoreError> {
    let text = serde_json::to_string(&journal_of(dir, steps)).expect("a journal is always JSON");
    atomic::write_atomic(&dir.join(JOURNAL), text.as_bytes())
        .map_err(io_error("writing journal.json"))
}

/// The change, journal first when it needs one. Called with the lock held. A failure while applying leaves the journal, which counts.
fn commit(dir: &Path, steps: &[Step], journal: bool) -> Result<(), StoreError> {
    if journal {
        begin_journal(dir, steps)?;
    }
    run(steps)?;
    if journal {
        end_journal(dir)?;
    }
    Ok(())
}

fn end_journal(dir: &Path) -> Result<(), StoreError> {
    match fs::remove_file(dir.join(JOURNAL)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(io_error("deleting journal.json")(e)),
        _ => Ok(()),
    }
}

/// Finishes the journal there is, if there is one: applies it whole, deletes it. `Ok(false)` when there is none. Called with the lock held, which is
/// what makes "there is none" true. A journal that cannot be read is an error and is left as it is: nothing is written over what it may hold.
fn finish_journal(dir: &Path) -> Result<bool, StoreError> {
    let text = match fs::read(dir.join(JOURNAL)) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(io_error("reading journal.json")(e)),
    };
    let unreadable = |why: String| {
        StoreError::Refused(format!(
            "journal.json cannot be finished ({why}). It holds a write that was cut short: it is left as it is. Look at it, or delete it to give the write up"
        ))
    };
    let journal: Journal = serde_json::from_slice(&text).map_err(|e| unreadable(e.to_string()))?;
    if journal.version > JOURNAL_VERSION {
        return Err(unreadable(format!(
            "it is version {}, and this V-NOC reads version {JOURNAL_VERSION}",
            journal.version
        )));
    }
    let steps = steps_of(dir, journal).map_err(|e| unreadable(e.to_string()))?;
    run(&steps)?;
    end_journal(dir)?;
    Ok(true)
}

/// Runs the steps in order.
fn run(steps: &[Step]) -> Result<(), StoreError> {
    run_upto(steps, steps.len())
}

/// The first `upto` steps: what a crash after them leaves (the tests stop here to look).
fn run_upto(steps: &[Step], upto: usize) -> Result<(), StoreError> {
    for step in steps.iter().take(upto) {
        do_step(step)?;
    }
    Ok(())
}

fn do_step(step: &Step) -> Result<(), StoreError> {
    match step {
        Step::Put { path, bytes } => atomic::write_atomic(path, bytes)
            .map_err(io_error(format!("writing {}", path.display()))),
        Step::Remove { path } => match fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                Err(io_error(format!("removing {}", path.display()))(e))
            }
            _ => Ok(()),
        },
        Step::Rev { path, rev } => atomic::write_atomic(path, rev.to_string().as_bytes())
            .map_err(io_error(format!("writing {}", path.display()))),
        Step::Move { from, to } => {
            // done when the source is gone and the target is there; and left alone, with nothing lost, when both are or neither is
            if !from.exists() || to.exists() {
                return Ok(());
            }
            fs::create_dir_all(to.parent().expect("a folder has a parent"))
                .map_err(io_error(format!("making {}", to.display())))?;
            rename_folder(from, to).map_err(io_error(format!("moving {}", from.display())))
        }
        Step::Append { path, lines } => {
            append(path, lines).map_err(io_error(format!("adding to {}", path.display())))
        }
        Step::PutLeaving { path, bytes } => {
            if !path.parent().is_some_and(Path::is_dir) {
                return Ok(());
            }
            atomic::write_atomic(path, bytes)
                .map_err(io_error(format!("writing {}", path.display())))
        }
        Step::AppendLeaving { path, lines } => {
            if !path.parent().is_some_and(Path::is_dir) {
                return Ok(());
            }
            append(path, lines).map_err(io_error(format!("adding to {}", path.display())))
        }
        Step::EndEntry { dir } => {
            let _ = fs::remove_file(dir.join("trashed.toml"));
            // never `remove_dir_all`: what is left in it is not ours to delete
            let _ = fs::remove_dir(dir);
            Ok(())
        }
    }
}

/// Adds lines to the end of a log, each with its id, once: a line whose id the log holds is skipped. A last line with no `\n` (its writer was killed)
/// was never a line: it is cut off first (`storage/02` §7, rule 4).
fn append(path: &Path, lines: &[(String, String)]) -> io::Result<()> {
    fs::create_dir_all(path.parent().expect("a file has a parent folder"))?;
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let whole = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    let cut = whole < bytes.len();
    if cut {
        file.set_len(whole as u64)?;
    }
    let held: HashSet<String> = String::from_utf8_lossy(&bytes[..whole])
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v.get("id")?.as_str().map(str::to_string))
        .collect();
    let new: String = lines
        .iter()
        .filter(|(id, _)| !held.contains(id))
        .map(|(_, text)| text.as_str())
        .collect();
    if new.is_empty() {
        return if cut { file.sync_all() } else { Ok(()) };
    }
    file.seek(SeekFrom::Start(whole as u64))?;
    file.write_all(new.as_bytes())?;
    file.sync_all()
}

/// A folder renamed. On Windows a scanner or a reader that holds a file inside it refuses the rename: it is waited out for about a second.
fn rename_folder(from: &Path, to: &Path) -> io::Result<()> {
    let mut tries = 0;
    loop {
        match fs::rename(from, to) {
            Err(e)
                if cfg!(windows) && e.kind() == io::ErrorKind::PermissionDenied && tries < 10 =>
            {
                tries += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            other => return other,
        }
    }
}

// ----------------------------------------------------------------------------------------------------------------------------- trash

/// `2026-12-01T10:15:02Z` as `20261201T101502`.
fn stamp(utc: &str) -> String {
    utc.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .trim_end_matches('Z')
        .to_string()
}

fn list_trash(dir: &Path) -> Vec<TrashEntry> {
    let Ok(entries) = fs::read_dir(dir.join("trash")) else {
        return Vec::new();
    };
    let mut found: Vec<TrashEntry> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let (when, id) = name.split_once('_')?;
            let id = TaskId::parse(id).ok()?;
            if when.len() != 15 {
                return None;
            }
            let text = fs::read_to_string(e.path().join("trashed.toml")).ok()?;
            let doc: DocumentMut = text.parse().ok()?;
            if doc.get("id")?.as_str()? != id.as_str() {
                return None;
            }
            let tasks: Vec<TaskId> = doc
                .get("tasks")?
                .as_array()?
                .iter()
                .filter_map(|v| TaskId::parse(v.as_str()?).ok())
                .collect();
            Some(TrashEntry {
                at: doc
                    .get("at")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                entry: name,
                id,
                tasks,
            })
        })
        .collect();
    found.sort_by(|a, b| a.entry.cmp(&b.entry));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::log::{Head, How, Made, Note};
    use crate::tasks::testgit::fresh;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    fn id(text: &str) -> TaskId {
        TaskId::parse(text).unwrap()
    }

    /// A store in a temp folder, in a place that is a made-up git folder (no git needed to test the store), and the place.
    fn made(label: &str) -> (PathBuf, Store) {
        let root = fresh(label);
        let common = root.join("git");
        fs::create_dir_all(&common).unwrap();
        let place = Place::Git {
            common: common.clone(),
            main: None,
            bare: false,
        };
        let store = Store::open(place).with_wait(Duration::from_secs(120));
        store.init().unwrap();
        (root, store)
    }

    fn file(text: &str) -> TaskFile {
        TaskFile::parse(text).unwrap()
    }

    fn unit_text(parent: Option<&str>, place: u32) -> String {
        let mut text = String::from("title = \"a unit\"\n");
        if let Some(p) = parent {
            text.push_str(&format!("parent = \"{p}\"\n"));
        }
        text.push_str(&format!("place = {place}.0\nstate = \"proposed\"\n"));
        text
    }

    fn leaf_text(parent: &str, place: u32, state: &str) -> String {
        format!(
            "parent = \"{parent}\"\nplace = {place}.0\nstate = \"{state}\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"app/a.py::f\"\n"
        )
    }

    fn made_record(n: u32) -> Record {
        Record::Made(Made {
            head: Head::new(EntryId::entry(n).unwrap(), "you", "2026-12-01T09:02:00Z"),
            how: How::Plan,
        })
    }

    fn note(n: u32, text: &str) -> Record {
        Record::Note(Note {
            head: Head::new(
                EntryId::entry(n).unwrap(),
                "claude-A",
                "2026-12-01T09:03:00Z",
            ),
            text: text.to_string(),
            command: None,
            result: None,
        })
    }

    /// Writes a task (and a first line of its log) through a `Change`.
    fn put(store: &mut Store, id: &TaskId, text: &str) {
        store
            .write(|c| {
                c.put_task(id, &file(text));
                c.put_plan(id, &format!("the words of {id}\n"));
                let n = c.next_entry(id);
                c.append(id, made_record(n.number()));
                Ok::<_, StoreError>(())
            })
            .unwrap();
    }

    // ----------------------------------------------------------------------------------------------------------- opening and the format

    #[test]
    fn open_makes_nothing_and_a_store_that_was_never_made_cannot_be_written() {
        let root = fresh("never");
        let common = root.join("git");
        fs::create_dir_all(&common).unwrap();
        let place = Place::Git {
            common: common.clone(),
            main: None,
            bare: false,
        };
        let mut store = Store::open(place);
        assert!(!store.exists());
        let loaded = store.read();
        assert_eq!((loaded.plan.len(), loaded.rev, loaded.format), (0, 0, None));
        assert!(loaded.problems.is_empty());
        let err = store.write(|_| Ok::<_, StoreError>(())).unwrap_err();
        assert!(matches!(err, StoreError::NoStore), "{err}");
        assert!(
            !common.join("vnoc").exists(),
            "nothing was made: not even the lock"
        );
    }

    #[test]
    fn init_makes_the_store_once() {
        let root = fresh("init");
        let common = root.join("git");
        fs::create_dir_all(&common).unwrap();
        let store = Store::open(Place::Git {
            common: common.clone(),
            main: None,
            bare: false,
        });
        let first = store.init().unwrap();
        assert_eq!(
            first,
            Initialized {
                already: false,
                vnoc: vec![]
            }
        );
        let dir = common.join("vnoc/tasks");
        assert_eq!(
            fs::read_to_string(dir.join("store.toml")).unwrap(),
            "format = 1\n"
        );
        assert_eq!(fs::read_to_string(dir.join("rev")).unwrap(), "0");
        assert!(dir.join("tasks").is_dir());
        assert!(!root.join(".vnoc").exists(), "with git, no .vnoc/ is made");
        assert!(store.init().unwrap().already);
        assert_eq!(store.read().format, Some(1));
    }

    #[test]
    fn with_no_git_init_also_makes_what_vnoc_init_makes_and_says_so() {
        let root = fresh("init-nogit");
        let project = crate::project::Project::open(&root).unwrap();
        let store = Store::open(Place::find(&project).unwrap());
        assert_eq!(store.dir(), root.join(".vnoc/local/tasks"));
        let done = store.init().unwrap();
        assert!(!done.already);
        let names: Vec<_> = done
            .vnoc
            .iter()
            .map(|p| p.strip_prefix(&root).unwrap().to_path_buf())
            .collect();
        assert_eq!(
            names,
            [
                PathBuf::from(".vnoc/.gitignore"),
                PathBuf::from(".vnoc/vnoc.toml")
            ]
        );
        assert_eq!(
            fs::read_to_string(root.join(".vnoc/.gitignore")).unwrap(),
            "local/\n"
        );
        assert!(root.join(".vnoc/vnoc.toml").is_file());
        assert!(store.exists());
        // a second time says nothing was made
        let again = store.init().unwrap();
        assert!(again.already && again.vnoc.is_empty());
        // and the store works from there
        let mut store = store;
        put(&mut store, &id("k2b0"), &unit_text(None, 1));
        assert_eq!(store.read().plan.len(), 1);
        assert!(
            !root.join(".git").exists(),
            "no git was made, and none asked"
        );
    }

    #[test]
    fn a_store_of_format_2_is_read_and_not_written() {
        let (_root, mut store) = made("newer");
        put(&mut store, &id("k2b0"), &unit_text(None, 1));
        fs::write(store.dir().join("store.toml"), "format = 2\n").unwrap();
        let loaded = store.read();
        assert_eq!(
            (loaded.plan.len(), loaded.format, loaded.rev),
            (1, Some(2), 1)
        );
        let err = store
            .write(|c| {
                c.put_plan(&id("k2b0"), "changed");
                Ok::<_, StoreError>(())
            })
            .unwrap_err();
        assert!(matches!(err, StoreError::Newer { found: 2 }), "{err}");
        assert!(err.to_string().contains("format 2"), "{err}");
        assert_eq!(store.rev(), 1, "nothing was written");
        assert_eq!(
            fs::read_to_string(store.dir().join("tasks/k2b0/plan.md")).unwrap(),
            "the words of k2b0\n"
        );
        assert!(
            store.trash(&id("k2b0")).is_err(),
            "the trash is a write too"
        );
    }

    // ------------------------------------------------------------------------------------------------------------------------ writing

    #[test]
    fn a_document_made_empty_or_removed_is_taken_away_and_one_that_is_not_there_is_no_error() {
        let (_root, mut store) = made("remove-doc");
        let whole = id("k2b0");
        store
            .write(|c| {
                c.put_task(&whole, &file(&unit_text(None, 1)));
                c.put_text(&whole, "conventions.md", "no globals\n");
                c.append(&whole, made_record(1));
                Ok::<_, StoreError>(())
            })
            .unwrap();
        let doc = store.dir().join("tasks/k2b0/conventions.md");
        assert!(doc.is_file());
        assert_eq!(
            store.read_file(&whole, "conventions.md").as_deref(),
            Some("no globals\n")
        );
        // the same change puts and removes: the last one holds
        store
            .write(|c| {
                c.put_text(&whole, "conventions.md", "ignored\n");
                c.remove_text(&whole, "conventions.md");
                c.append(&whole, note(2, "removed conventions.md"));
                Ok::<_, StoreError>(())
            })
            .unwrap();
        assert!(!doc.exists(), "the file is gone");
        assert_eq!(store.read_file(&whole, "conventions.md"), None);
        // taking away what is not there is no error and still a change
        store
            .write(|c| {
                c.remove_text(&whole, "conventions.md");
                c.append(&whole, note(3, "removed conventions.md"));
                Ok::<_, StoreError>(())
            })
            .unwrap();
        // and a document put again after a removal in one change is written
        store
            .write(|c| {
                c.remove_text(&whole, "conventions.md");
                c.put_text(&whole, "conventions.md", "back\n");
                Ok::<_, StoreError>(())
            })
            .unwrap();
        assert_eq!(
            store.read_file(&whole, "conventions.md").as_deref(),
            Some("back\n")
        );
        // a task that is not there has no file to take away
        let nobody = id("k9z9");
        let refused = store.write(|c| {
            c.remove_text(&nobody, "conventions.md");
            Ok::<_, StoreError>(())
        });
        assert!(refused.is_err(), "no such task");
    }

    #[test]
    fn a_task_has_the_md_and_html_files_of_its_folder_as_documents_and_the_ones_it_names_pages_first_then_plan_then_by_name()
     {
        let (_root, mut store) = made("read-files");
        let whole = id("k2b0");
        store
            .write(|c| {
                c.put_task(&whole, &file(&unit_text(None, 1)));
                c.put_text(&whole, "spec.md", "the spec\r\nsecond\r\n");
                c.put_text(&whole, "notes.md", "notes\n");
                c.put_text(&whole, "plan.md", "the words\n");
                c.put_text(&whole, "design.html", "<p>design</p>\n");
                c.put_text(&whole, "scratch.txt", "never a document\n");
                c.append(&whole, made_record(1));
                Ok::<_, StoreError>(())
            })
            .unwrap();
        let names = |files: Vec<crate::tasks::docs::Text>| {
            files.into_iter().map(|t| t.name).collect::<Vec<_>>()
        };
        // no line names a file: the `.md` files and the `.html` pages, and nothing of task.toml, log.jsonl or a text file
        assert_eq!(
            names(store.read_files(&whole, &[])),
            ["design.html", "plan.md", "notes.md", "spec.md"]
        );
        // a line names the text file: it is one too, and a name that is no file is not in the list
        assert_eq!(
            names(store.read_files(
                &whole,
                &[
                    "scratch.txt".to_string(),
                    "gone.md".to_string(),
                    "../x.md".to_string()
                ]
            )),
            ["design.html", "plan.md", "notes.md", "scratch.txt", "spec.md"]
        );
        let spec = store
            .read_files(&whole, &[])
            .into_iter()
            .find(|t| t.name == "spec.md")
            .unwrap();
        assert_eq!(spec.text, "the spec\nsecond\n", "line ends are \\n");
        // a task with none has none, and a name with a folder in it is no file of the folder
        assert_eq!(store.read_files(&id("k9z9"), &[]), vec![]);
        assert_eq!(store.read_file(&whole, "../k7f3/plan.md"), None);
        assert_eq!(store.read_file(&whole, "task.toml"), None);
    }

    #[test]
    fn a_change_writes_the_files_and_moves_rev_once() {
        let (_root, mut store) = made("change");
        let whole = id("k2b0");
        let leaf = id("k7f3");
        let (_, rev) = store
            .write(|c| {
                c.put_task(&whole, &file(&unit_text(None, 1)));
                c.put_task(&leaf, &file(&leaf_text("k2b0", 1, "todo")));
                c.put_plan(&leaf, "two lines\nof words\n");
                c.put_text(&leaf, "conventions.md", "no globals\n");
                c.append(&whole, made_record(1));
                c.append(&leaf, made_record(1));
                c.append(&leaf, note(2, "hello"));
                Ok::<_, StoreError>(())
            })
            .unwrap();
        assert_eq!(rev, 1);
        let loaded = store.read();
        assert_eq!((loaded.rev, loaded.plan.len()), (1, 2));
        assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
        assert_eq!(loaded.plan.children(&whole), std::slice::from_ref(&leaf));
        assert_eq!(store.read_log(&leaf).records.len(), 2);
        assert_eq!(store.read_log(&whole).records.len(), 1);
        let dir = store.dir().join("tasks/k7f3");
        assert_eq!(
            fs::read_to_string(dir.join("plan.md")).unwrap(),
            "two lines\nof words\n"
        );
        assert_eq!(
            fs::read_to_string(dir.join("conventions.md")).unwrap(),
            "no globals\n"
        );
        assert_eq!(
            fs::read_to_string(dir.join("log.jsonl")).unwrap(),
            format!(
                "{}{}",
                log::print_line(&made_record(1)),
                log::print_line(&note(2, "hello"))
            )
        );
        // a second write is rev 2; a change with nothing in it moves nothing
        let (_, rev) = store.write(|_| Ok::<_, StoreError>(())).unwrap();
        assert_eq!((rev, store.rev()), (1, 1));
        let (_, rev) = store
            .write(|c| {
                c.put_plan(&whole, "x");
                Ok::<_, StoreError>(())
            })
            .unwrap();
        assert_eq!((rev, store.rev()), (2, 2));
    }

    #[test]
    fn what_the_closure_refuses_is_given_back_and_nothing_is_written() {
        let (_root, mut store) = made("refuse");
        let err = store
            .write(|c| {
                c.put_task(&id("k2b0"), &file(&unit_text(None, 1)));
                Err::<(), _>(StoreError::Refused("no".into()))
            })
            .unwrap_err();
        assert_eq!(err.to_string(), "no");
        assert_eq!((store.rev(), store.read().plan.len()), (0, 0));
    }

    #[test]
    fn a_change_sees_the_store_as_it_is_under_the_lock() {
        let (_root, mut store) = made("sees");
        let a = id("k2b0");
        put(&mut store, &a, &unit_text(None, 1));
        store
            .write(|c| {
                assert_eq!(c.next_entry(&a).number(), 2);
                assert_eq!(c.task(&a).unwrap().title, "a unit");
                assert_eq!(c.log(&a).records.len(), 1);
                let mut f = c.task(&a).unwrap();
                f.title = "renamed".to_string();
                c.put_task(&a, &f);
                c.append(&a, note(2, "one"));
                assert_eq!(
                    c.next_entry(&a).number(),
                    3,
                    "the line this change has added counts"
                );
                assert_eq!(c.task(&a).unwrap().title, "renamed");
                let fresh_id = c.new_id();
                assert_ne!(fresh_id, a);
                assert_ne!(c.new_id(), fresh_id, "two ids of one change differ");
                Ok::<_, StoreError>(())
            })
            .unwrap();
        assert_eq!(store.read().plan.task(&a).unwrap().file.title, "renamed");
    }

    #[test]
    fn a_key_this_version_does_not_know_and_a_comment_are_kept() {
        let (_root, mut store) = made("keep");
        let a = id("k2b0");
        put(
            &mut store,
            &a,
            "# keep me\ntitle = \"a unit\"\nstate = \"proposed\"\nfuture = 7\n",
        );
        store
            .write(|c| {
                let mut f = c.task(&a).unwrap();
                f.title = "new title".to_string();
                c.put_task(&a, &f);
                Ok::<_, StoreError>(())
            })
            .unwrap();
        let text = fs::read_to_string(store.dir().join("tasks/k2b0/task.toml")).unwrap();
        assert!(
            text.contains("# keep me") && text.contains("future = 7"),
            "{text}"
        );
        assert!(text.contains("title = \"new title\""), "{text}");
    }

    #[test]
    fn a_log_line_must_be_above_every_id_the_log_holds() {
        let (_root, mut store) = made("ids");
        let a = id("k2b0");
        put(&mut store, &a, &unit_text(None, 1));
        for wrong in [1, 0] {
            let result = store.write(|c| {
                if let Some(e) = EntryId::entry(wrong) {
                    c.append(&a, note(e.number(), "again"));
                } else {
                    c.append(&a, Record::Other);
                }
                Ok::<_, StoreError>(())
            });
            assert!(
                matches!(result, Err(StoreError::Refused(_))),
                "{wrong}: {result:?}"
            );
        }
        let no_task = store.write(|c| {
            c.append(&id("m4d1"), made_record(1));
            Ok::<_, StoreError>(())
        });
        assert!(matches!(no_task, Err(StoreError::NoSuchTask(_))));
        assert_eq!(store.rev(), 1);
        assert!(
            !store.dir().join("tasks/m4d1").exists(),
            "no folder for a task that is not there"
        );
        assert_eq!(store.read_log(&a).records.len(), 1);
    }

    /// `storage/02` §7, rule 4 (TK2 ended the half line, which made it one problem in the middle; TK2a cuts it off: it was never a line).
    #[test]
    fn a_torn_last_line_is_cut_off_before_a_line_is_added() {
        let (_root, mut store) = made("torn");
        let a = id("k2b0");
        put(&mut store, &a, &unit_text(None, 1));
        let path = store.dir().join("tasks/k2b0/log.jsonl");
        let whole = fs::read_to_string(&path).unwrap();
        fs::write(
            &path,
            format!("{whole}{{\"type\":\"note\",\"id\":\"e2\",\"by\":\"cl"),
        )
        .unwrap();
        assert_eq!(
            store.read_log(&a).records.len(),
            1,
            "a last line with no newline is not read"
        );
        store
            .write(|c| {
                let n = c.next_entry(&a);
                assert_eq!(n.number(), 2, "the torn line's id was never used");
                c.append(&a, note(n.number(), "after the crash"));
                Ok::<_, StoreError>(())
            })
            .unwrap();
        let log = store.read_log(&a);
        assert_eq!(log.records.len(), 2);
        assert!(log.problems.is_empty(), "{:?}", log.problems);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!("{whole}{}", log::print_line(&note(2, "after the crash"))),
            "the torn bytes are gone"
        );
    }

    // ----------------------------------------------------------------------------------------------------------------------- reading

    #[test]
    fn a_task_toml_that_does_not_parse_is_one_problem_and_the_others_load() {
        let (_root, mut store) = made("broken");
        put(&mut store, &id("k2b0"), &unit_text(None, 1));
        put(&mut store, &id("k7f3"), &leaf_text("k2b0", 1, "todo"));
        let tasks = store.dir().join("tasks");
        fs::create_dir_all(tasks.join("m4d1")).unwrap();
        fs::write(tasks.join("m4d1/task.toml"), "this is = = not toml [").unwrap();
        // a child of the broken one cannot be placed
        put(&mut store, &id("n5e2"), &leaf_text("m4d1", 1, "todo"));
        fs::create_dir_all(tasks.join("notanid")).unwrap();
        fs::write(tasks.join("stray.txt"), "x").unwrap();
        fs::write(tasks.join(".DS_Store"), "x").unwrap();
        fs::create_dir_all(tasks.join("p6g3")).unwrap(); // a task being made: no task.toml yet
        let loaded = store.read();
        assert_eq!(loaded.plan.len(), 3, "k2b0, k7f3 and the orphan");
        assert_eq!(loaded.plan.unplaced(), [id("n5e2")]);
        let why: Vec<String> = loaded.problems.iter().map(ToString::to_string).collect();
        let count = |needle: &str| why.iter().filter(|w| w.contains(needle)).count();
        assert_eq!(count("m4d1/task.toml does not parse"), 1, "{why:?}");
        assert_eq!(count("tasks/notanid"), 1, "{why:?}");
        assert_eq!(count("tasks/stray.txt"), 1, "{why:?}");
        assert_eq!(count(".DS_Store"), 0, "{why:?}");
        assert_eq!(count("p6g3"), 0, "{why:?}");
        // the child of the broken task is placed under *could not be placed*, with its own problem from the fold
        assert!(count("n5e2") >= 1, "{why:?}");
    }

    #[test]
    fn open_logs_leave_out_the_tasks_that_are_done_or_dropped() {
        let (_root, mut store) = made("open");
        put(&mut store, &id("k2b0"), &unit_text(None, 1));
        put(&mut store, &id("k7f3"), &leaf_text("k2b0", 1, "todo"));
        put(&mut store, &id("m4d1"), &leaf_text("k2b0", 2, "done"));
        put(&mut store, &id("n5e2"), &leaf_text("k2b0", 3, "dropped"));
        put(&mut store, &id("p6g3"), &leaf_text("k2b0", 4, "review"));
        let loaded = store.read();
        let logs = store.open_logs(&loaded.plan);
        let open: Vec<&str> = logs.keys().map(TaskId::as_str).collect();
        assert_eq!(open, ["k2b0", "k7f3", "p6g3"]);
        assert!(logs.values().all(|l| l.records.len() == 1));
        // any other log is read for the task that is shown
        assert_eq!(store.read_log(&id("m4d1")).records.len(), 1);
        assert_eq!(store.read_log(&id("zzzz")).records.len(), 0);
    }

    // -------------------------------------------------------------------------------------------------------------------------- trash

    fn bytes_under(dir: &Path) -> BTreeMap<String, Vec<u8>> {
        fn walk(dir: &Path, base: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
            for e in fs::read_dir(dir).unwrap().filter_map(Result::ok) {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, base, out);
                } else {
                    let name = p
                        .strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.insert(name, fs::read(&p).unwrap());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(dir, dir, &mut out);
        out
    }

    /// A task k2b0 with leaves k7f3, m4d1 and k9r2; a second task n5e2 beside it.
    fn a_plan(store: &mut Store) {
        put(store, &id("k2b0"), &unit_text(None, 1));
        put(store, &id("k7f3"), &leaf_text("k2b0", 1, "todo"));
        put(store, &id("m4d1"), &leaf_text("k2b0", 2, "todo"));
        put(store, &id("k9r2"), &leaf_text("k2b0", 3, "todo"));
        put(store, &id("n5e2"), &unit_text(None, 2));
    }

    #[test]
    fn trash_moves_a_unit_and_everything_under_it_and_restore_puts_it_back() {
        let (_root, mut store) = made("trash");
        a_plan(&mut store);
        assert!(
            store.read().problems.is_empty(),
            "{:?}",
            store.read().problems
        );
        let before = bytes_under(&store.dir().join("tasks"));
        let rev = store.rev();

        let entry = store.trash(&id("k2b0")).unwrap();
        assert_eq!(entry.id, id("k2b0"));
        assert_eq!(
            entry.tasks.iter().map(TaskId::as_str).collect::<Vec<_>>(),
            ["k2b0", "k7f3", "m4d1", "k9r2"],
            "the unit, each task before what is under it"
        );
        assert_eq!(store.rev(), rev + 1);
        let left = store.read();
        assert_eq!(left.plan.len(), 1, "only n5e2 is left");
        assert!(left.problems.is_empty(), "{:?}", left.problems);
        let listed = store.trashed();
        assert_eq!(listed, std::slice::from_ref(&entry));
        let folder = store.dir().join("trash").join(&entry.entry);
        assert!(entry.entry.ends_with("_k2b0") && entry.entry.len() == 15 + 1 + 4);
        let toml = fs::read_to_string(folder.join("trashed.toml")).unwrap();
        assert!(
            toml.contains("id = \"k2b0\"")
                && toml.contains("at = \"20")
                && toml.contains("\"k9r2\""),
            "{toml}"
        );
        let keys: Vec<String> = toml
            .parse::<DocumentMut>()
            .unwrap()
            .iter()
            .map(|(k, _)| k.to_string())
            .collect();
        assert_eq!(keys, ["id", "at", "tasks"], "{toml}");
        assert_eq!(entry.at.len(), 20, "UTC, to the second: {}", entry.at);
        for t in ["k2b0", "k7f3", "k9r2", "m4d1"] {
            assert!(folder.join(t).join("task.toml").is_file(), "{t}");
            assert!(!store.dir().join("tasks").join(t).exists(), "{t}");
        }
        assert!(
            store.dir().join("tasks/n5e2/task.toml").is_file(),
            "the other unit stays"
        );

        let back = store.restore(&entry.entry).unwrap();
        assert_eq!(back, entry.tasks);
        assert_eq!(store.rev(), rev + 2);
        assert_eq!(
            bytes_under(&store.dir().join("tasks")),
            before,
            "every file, byte for byte"
        );
        assert!(store.trashed().is_empty());
        assert!(!folder.exists(), "the entry is gone");
        assert_eq!(store.read().plan.len(), 5);
    }

    #[test]
    fn a_restore_onto_an_id_that_exists_again_is_refused_and_nothing_is_overwritten() {
        let (_root, mut store) = made("trash-clash");
        a_plan(&mut store);
        let entry = store.trash(&id("k2b0")).unwrap();
        // someone makes k7f3 again
        put(
            &mut store,
            &id("k7f3"),
            "title = \"the new one\"\nstate = \"proposed\"\n",
        );
        let rev = store.rev();
        let err = store.restore(&entry.entry).unwrap_err();
        assert!(matches!(err, StoreError::Refused(_)), "{err}");
        assert!(
            err.to_string().contains("k7f3") && err.to_string().contains("nothing was overwritten"),
            "{err}"
        );
        assert!(
            !err.to_string().contains("k2b0 "),
            "only the ids in the way are named: {err}"
        );
        assert_eq!(store.rev(), rev, "nothing was written");
        assert_eq!(
            store.read().plan.task(&id("k7f3")).unwrap().file.title,
            "the new one"
        );
        assert!(
            !store.dir().join("tasks/k2b0").exists(),
            "nothing of the entry was put back"
        );
        assert_eq!(store.trashed().len(), 1, "the entry is still there");
        assert!(matches!(
            store.restore("nothing"),
            Err(StoreError::NotInTrash(_))
        ));
        assert!(matches!(
            store.trash(&id("zzzz")),
            Err(StoreError::NoSuchTask(_))
        ));
    }

    #[test]
    fn an_id_that_was_trashed_is_never_made_again() {
        let (_root, mut store) = made("trash-ids");
        a_plan(&mut store);
        store.trash(&id("k2b0")).unwrap();
        let taken = taken_ids(store.dir());
        for t in ["k2b0", "k7f3", "k9r2", "m4d1", "n5e2"] {
            assert!(taken.contains(&id(t)), "{t}");
        }
        for _ in 0..200 {
            assert!(!taken.contains(&store.new_id()));
        }
    }

    /// While a delete is being written (no journal here: the writer is still in it), every step is a plan that holds together.
    #[test]
    fn a_delete_cut_short_leaves_a_plan_that_holds_together_and_can_be_put_back() {
        let (_root, mut store) = made("trash-cut");
        a_plan(&mut store);
        let before = bytes_under(&store.dir().join("tasks"));
        let mut change = Change::new(store.dir());
        let entry = change.trash(&id("k2b0")).unwrap();
        let steps = change.steps(store.rev() + 1).unwrap();
        // trashed.toml, then the four moves, then rev: stop after trashed.toml and two moves
        run_upto(&steps, 3).unwrap();
        let loaded = store.read();
        assert!(
            loaded.problems.is_empty(),
            "a leaf goes before what it hangs under: {:?}",
            loaded.problems
        );
        assert_eq!(
            loaded.plan.len(),
            3,
            "the unit, k7f3, and n5e2 are still there"
        );
        assert_eq!(store.trashed().len(), 1);
        // what is in the entry is put back; what was not moved is not in the way
        store.restore(&entry.entry).unwrap();
        assert_eq!(bytes_under(&store.dir().join("tasks")), before);
    }

    // ---------------------------------------------------------------------------------------------------------- what a reader sees

    /// The `[check]` of TK2: the order of a Change's writes, and what a reader sees between them **while it is written** (the steps are run one by one with
    /// no journal, as a writer that is still in the middle of them: TK2a does not change this table, it only makes sure no crash leaves it; see
    /// `a_crash_after_any_step_leaves_all_of_the_change_to_whoever_opens_the_store`). A change that makes a task `n` (with its words and
    /// its first log line), changes a task `c` (its `task.toml` and a line in its log): the reader reads after each step.
    #[test]
    fn what_a_reader_sees_between_the_writes() {
        let (_root, mut store) = made("between");
        let c = id("k2b0");
        let n = id("k7f3");
        put(
            &mut store,
            &c,
            "title = \"c\"\nstate = \"todo\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"app/a.py::f\"\n",
        );
        let mut change = Change::new(store.dir());
        let mut changed = change.task(&c).unwrap();
        changed.state = Some(Stored::Doing);
        change.put_plan(&n, "the words of n\n");
        change.put_task(&c, &changed);
        change.put_task(&n, &file("title = \"n\"\nstate = \"todo\"\n\n[[touch]]\nrole = \"creates\"\nnode = \"app/n.py::g\"\n"));
        change.append(&n, made_record(1));
        let next = change.next_entry(&c);
        change.append(&c, note(next.number(), "started"));
        let steps = change.steps(2).unwrap();

        let look = |store: &Store| {
            let loaded = store.read();
            assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
            let state = |t: &TaskId| {
                loaded
                    .plan
                    .state(t)
                    .map_or("-".to_string(), |s| s.as_str().to_string())
            };
            format!(
                "rev {} · tasks {} · c {} · log of c {} · n {} · log of n {}",
                loaded.rev,
                loaded.plan.len(),
                state(&c),
                store.read_log(&c).records.len(),
                state(&n),
                store.read_log(&n).records.len(),
            )
        };
        let mut seen = vec![format!("before     {}", look(&store))];
        let names = [
            "n/plan.md",
            "c/task.toml",
            "n/task.toml",
            "n/log.jsonl",
            "c/log.jsonl",
            "rev",
        ];
        assert_eq!(steps.len(), names.len());
        for (step, name) in steps.iter().zip(names) {
            do_step(step).unwrap();
            seen.push(format!("{name:<10} {}", look(&store)));
        }
        let table = seen.join("\n");
        assert_eq!(
            table,
            "\
before     rev 1 · tasks 1 · c todo · log of c 1 · n - · log of n 0
n/plan.md  rev 1 · tasks 1 · c todo · log of c 1 · n - · log of n 0
c/task.toml rev 1 · tasks 1 · c doing · log of c 1 · n - · log of n 0
n/task.toml rev 1 · tasks 2 · c doing · log of c 1 · n todo · log of n 0
n/log.jsonl rev 1 · tasks 2 · c doing · log of c 1 · n todo · log of n 1
c/log.jsonl rev 1 · tasks 2 · c doing · log of c 2 · n todo · log of n 1
rev        rev 2 · tasks 2 · c doing · log of c 2 · n todo · log of n 1",
            "{table}"
        );
    }

    // ------------------------------------------------------------------------------------------------------------------------- the journal

    /// The store where a change that makes `n` and changes `c` waits to be written: its steps are `n/plan.md, c/task.toml, n/task.toml, n/log, c/log, rev`.
    fn change_a(store: &Store) -> Vec<Step> {
        let c = id("k2b0");
        let n = id("k7f3");
        let mut change = Change::new(store.dir());
        let mut changed = change.task(&c).unwrap();
        changed.state = Some(Stored::Doing);
        change.put_plan(&n, "words\n");
        change.put_task(&c, &changed);
        change.put_task(&n, &file(&unit_text(None, 2)));
        change.append(&n, made_record(1));
        change.append(&c, note(2, "started"));
        change.steps(2).unwrap()
    }

    fn store_with_c(label: &str) -> (PathBuf, Store) {
        let (root, mut store) = made(label);
        put(
            &mut store,
            &id("k2b0"),
            "title = \"c\"\nstate = \"todo\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"app/a.py::f\"\n",
        );
        (root, store)
    }

    /// What the whole of `change_a` is, seen through the store, and **S6**: the stored state that moved has its record in the log.
    fn assert_change_a_is_whole(store: &Store, rev: u64, when: &str) {
        let loaded = store.read();
        assert!(loaded.problems.is_empty(), "{when}: {:?}", loaded.problems);
        assert_eq!(loaded.rev, rev, "{when}");
        let (c, n) = (id("k2b0"), id("k7f3"));
        assert_eq!(loaded.plan.state(&c), Some(Stored::Doing), "{when}");
        assert!(loaded.plan.task(&n).is_some(), "{when}: n is in the plan");
        assert_eq!(
            store.read_log(&n).records.len(),
            1,
            "{when}: n has its line"
        );
        let log = store.read_log(&c);
        assert_eq!(log.records.len(), 2, "{when}: c has its line");
        assert!(log.problems.is_empty(), "{when}");
        assert_eq!(
            fs::read_to_string(store.dir().join("tasks/k7f3/plan.md")).unwrap(),
            "words\n",
            "{when}"
        );
        assert!(
            !store.dir().join(JOURNAL).exists(),
            "{when}: the journal is finished and deleted"
        );
    }

    /// TK2a: a crash after the journal is written and after any step of it, then **(a)** a reader opens the store, or **(b)** a writer does: both find the
    /// whole change. (TK2 left a prefix of the steps and said so.)
    #[test]
    fn a_crash_after_any_step_leaves_all_of_the_change_to_whoever_opens_the_store() {
        let steps_in_change = 6;
        for stop in 0..=steps_in_change {
            for reader in [true, false] {
                let who = if reader { "a reader" } else { "a writer" };
                let (_root, mut store) = store_with_c(&format!("crash{stop}{}", u8::from(reader)));
                let steps = change_a(&store);
                assert_eq!(steps.len(), steps_in_change);
                assert!(needs_journal(&steps));
                begin_journal(store.dir(), &steps).unwrap();
                run_upto(&steps, stop).unwrap(); // the crash: `stop` steps are on the disk, and the journal
                let when = format!("after {stop} steps, then {who}");
                if reader {
                    assert_change_a_is_whole(&store, 2, &when);
                } else {
                    let (_, rev) = store
                        .write(|c2| {
                            c2.put_plan(&id("k7f3"), "words\n");
                            Ok::<_, StoreError>(())
                        })
                        .unwrap();
                    assert_eq!(rev, 3, "{when}: the journal's change is rev 2, ours 3");
                    assert_change_a_is_whole(&store, 3, &when);
                }
            }
        }
    }

    /// A delete of a task that is held writes it and moves it in one change: the claim taken off and the `release` line first, then the folders. Cut after
    /// any step, the next to open the store finishes it: nothing is left in `tasks/`, and the entry holds the task as it was written.
    #[test]
    fn a_delete_that_also_writes_the_task_is_finished_whole_after_any_step() {
        for stop in 0..=9 {
            let (_root, mut store) = made(&format!("crash-write-trash{stop}"));
            a_plan(&mut store);
            // it is held: the claim is let go in the same change that takes it away
            store
                .write::<_, StoreError>(|c| {
                    let mut file = c.task(&id("k2b0")).unwrap();
                    file.claim = Some(crate::tasks::task::Claim {
                        who: "claude-A".to_string(),
                        via: None,
                        since: None,
                    });
                    c.put_task(&id("k2b0"), &file);
                    Ok(())
                })
                .unwrap();
            let rev = store.rev();
            let mut change = Change::new(store.dir());
            let mut file = change.task(&id("k2b0")).unwrap();
            file.title = "written as it leaves".to_string();
            file.claim = None;
            change.put_task(&id("k2b0"), &file);
            let head = Head::new(change.next_entry(&id("k2b0")), "you", "2026-12-01T10:00:00Z");
            let note = Record::Note(Note {
                head,
                text: "let go".to_string(),
                command: None,
                result: None,
            });
            change.append(&id("k2b0"), note);
            let entry = change.trash(&id("k2b0")).unwrap();
            let steps = change.steps(rev + 1).unwrap();
            assert_eq!(
                steps.len(),
                8,
                "task.toml, the line, trashed.toml, four moves, rev: {steps:?}"
            );
            begin_journal(store.dir(), &steps).unwrap();
            run_upto(&steps, stop.min(steps.len())).unwrap();
            let loaded = store.read();
            assert!(
                loaded.problems.is_empty(),
                "after {stop}: {:?}",
                loaded.problems
            );
            assert_eq!(
                (loaded.plan.len(), loaded.rev),
                (1, rev + 1),
                "after {stop}"
            );
            assert!(
                !store.dir().join("tasks").join("k2b0").exists(),
                "after {stop}"
            );
            let gone = store.dir().join("trash").join(&entry.entry).join("k2b0");
            let file = fs::read_to_string(gone.join("task.toml")).unwrap();
            assert!(file.contains("written as it leaves"), "after {stop}: {file}");
            assert!(!file.contains("[claim]"), "after {stop}: {file}");
            let log = fs::read_to_string(gone.join("log.jsonl")).unwrap();
            assert_eq!(log.matches("let go").count(), 1, "after {stop}: {log}");
            assert!(!store.dir().join(JOURNAL).exists());
        }
    }

    /// A plan's change is checked before the lock is taken: a claim written since, by `next` or `take`, is not written over, and a task that is held by then
    /// does not go to the trash.
    #[test]
    fn a_change_checked_before_a_claim_was_written_is_refused_under_the_lock() {
        use crate::tasks::plan_file::{Checked, Rewritten};
        let (_root, mut store) = made("claim-race");
        a_plan(&mut store);
        let seen = store.read().plan.task(&id("k2b0")).unwrap().file.clone();
        let rewrite = Checked {
            rewritten: vec![Rewritten {
                id: id("k2b0"),
                file: seen,
                texts: Vec::new(),
                records: Vec::new(),
            }],
            ..Checked::default()
        };
        let swap = Checked {
            trash: Some((id("k2b0"), vec![id("k2b0")])),
            ..Checked::default()
        };
        store
            .write::<_, StoreError>(|c| {
                let mut file = c.task(&id("k2b0")).unwrap();
                file.claim = Some(crate::tasks::task::Claim {
                    who: "claude-A".to_string(),
                    via: None,
                    since: None,
                });
                c.put_task(&id("k2b0"), &file);
                Ok(())
            })
            .unwrap();
        for checked in [rewrite, swap] {
            let got = store.write::<_, StoreError>(|c| checked.write(c, "you", "2026-12-01T10:00:00Z"));
            assert!(
                matches!(&got, Err(StoreError::Refused(why)) if why.contains("changed while the command was checked")),
                "{got:?}"
            );
        }
        let claim = store.read().plan.task(&id("k2b0")).unwrap().file.claim.clone();
        assert_eq!(claim.map(|c| c.who).as_deref(), Some("claude-A"));
    }

    /// The same for a delete, which is moves: a crash after any step, and the entry is whole in the trash or the store is as it was.
    #[test]
    fn a_crash_in_the_middle_of_a_delete_leaves_the_whole_delete_to_whoever_opens_the_store() {
        for stop in 0..=7 {
            let (_root, mut store) = made(&format!("crash-trash{stop}"));
            a_plan(&mut store);
            let rev = store.rev();
            let mut change = Change::new(store.dir());
            let entry = change.trash(&id("k2b0")).unwrap();
            let steps = change.steps(rev + 1).unwrap();
            assert_eq!(steps.len(), 6, "trashed.toml, four moves, rev");
            begin_journal(store.dir(), &steps).unwrap();
            run_upto(&steps, stop).unwrap();
            let loaded = store.read();
            assert!(
                loaded.problems.is_empty(),
                "after {stop}: {:?}",
                loaded.problems
            );
            assert_eq!(
                (loaded.plan.len(), loaded.rev),
                (1, rev + 1),
                "after {stop}"
            );
            assert_eq!(
                store.trashed(),
                std::slice::from_ref(&entry),
                "after {stop}"
            );
            assert!(!store.dir().join(JOURNAL).exists());
            for t in ["k2b0", "k7f3", "k9r2", "m4d1"] {
                assert!(
                    !store.dir().join("tasks").join(t).exists(),
                    "after {stop}: {t}"
                );
                assert!(
                    store
                        .dir()
                        .join("trash")
                        .join(&entry.entry)
                        .join(t)
                        .join("task.toml")
                        .is_file(),
                    "after {stop}: {t}"
                );
            }
        }
    }

    /// A crash before the journal's rename: its temporary file is there and `journal.json` is not. The store is as it was, and nothing is finished.
    #[test]
    fn a_crash_before_the_journals_rename_leaves_the_store_as_it_was() {
        let (_root, mut store) = store_with_c("before-rename");
        let steps = change_a(&store);
        let text = serde_json::to_string(&journal_of(store.dir(), &steps)).unwrap();
        fs::write(store.dir().join(".journal.json.tmp-1-0"), text).unwrap();
        let loaded = store.read();
        assert!(loaded.problems.is_empty());
        assert_eq!((loaded.rev, loaded.plan.len()), (1, 1));
        assert_eq!(loaded.plan.state(&id("k2b0")), Some(Stored::Todo));
        assert!(!store.dir().join(JOURNAL).exists());
        assert!(!store.dir().join("tasks/k7f3").exists());
        // and the store goes on
        let (_, rev) = store
            .write(|c| {
                c.put_plan(&id("k2b0"), "x");
                Ok::<_, StoreError>(())
            })
            .unwrap();
        assert_eq!(rev, 2);
    }

    /// Everything in the store, byte for byte (the lock file is empty and the same).
    fn snapshot(store: &Store) -> BTreeMap<String, Vec<u8>> {
        bytes_under(store.dir())
    }

    /// Applying twice is safe: the second time changes no byte. For a change that makes and changes tasks and adds lines, and for a delete.
    #[test]
    fn the_journal_applied_twice_gives_the_same_bytes_as_applied_once() {
        let (_root, store) = store_with_c("twice");
        let steps = change_a(&store);
        begin_journal(store.dir(), &steps).unwrap();
        run(&steps).unwrap();
        let once = snapshot(&store);
        run(&steps).unwrap();
        assert_eq!(snapshot(&store), once, "a change");
        // `finish_journal` on the journal that is still there: the same again, and the journal is gone
        assert!(finish_journal(store.dir()).unwrap());
        let mut once = once;
        assert!(once.remove(JOURNAL).is_some());
        assert_eq!(snapshot(&store), once, "and the journal is gone");
        assert!(!finish_journal(store.dir()).unwrap(), "nothing to finish");

        let (_root, mut store) = made("twice-trash");
        a_plan(&mut store);
        let mut change = Change::new(store.dir());
        let entry = change.trash(&id("k2b0")).unwrap();
        let steps = change.steps(store.rev() + 1).unwrap();
        run(&steps).unwrap();
        let once = snapshot(&store);
        run(&steps).unwrap();
        assert_eq!(snapshot(&store), once, "a delete");
        // and a restore
        let mut change = Change::new(store.dir());
        change.restore(&entry.entry).unwrap();
        let steps = change.steps(store.rev() + 1).unwrap();
        run(&steps).unwrap();
        let once = snapshot(&store);
        run(&steps).unwrap();
        assert_eq!(snapshot(&store), once, "a restore");
    }

    /// The lines of a log, applied when the first of three is on the disk and the second is half there: each line is in the log once, in order.
    #[test]
    fn a_log_append_that_was_cut_in_the_middle_is_finished_once_per_line() {
        let (_root, mut store) = made("append-cut");
        let a = id("k2b0");
        put(&mut store, &a, &unit_text(None, 1));
        let mut change = Change::new(store.dir());
        for n in 2..=4 {
            change.append(&a, note(n, &format!("line {n}")));
        }
        let steps = change.steps(2).unwrap();
        assert!(matches!(&steps[0], Step::Append { lines, .. } if lines.len() == 3));
        begin_journal(store.dir(), &steps).unwrap();
        let path = store.dir().join("tasks/k2b0/log.jsonl");
        let mut text = fs::read_to_string(&path).unwrap();
        text.push_str(&log::print_line(&note(2, "line 2")));
        let third = log::print_line(&note(3, "line 3"));
        text.push_str(&third[..third.len() / 2]);
        fs::write(&path, text).unwrap();
        // opening the store finishes the journal: the torn third line is cut off, and each line is there once
        let log = store.read_log(&a);
        assert_eq!(log.records.len(), 4);
        assert_eq!(log.problems.len(), 0);
        let ids: Vec<u32> = log
            .records
            .iter()
            .map(|r| r.head().unwrap().id.number())
            .collect();
        assert_eq!(ids, [1, 2, 3, 4], "{:?}", fs::read_to_string(&path));
        assert_eq!(store.rev(), 2);
    }

    /// A reader that opens the store while a writer holds the lock with a journal waits for it, and then reads the whole change.
    #[test]
    fn a_reader_waits_for_a_writer_that_holds_the_lock_with_a_journal() {
        let (_root, store) = store_with_c("waits");
        let steps = change_a(&store);
        let lock = TasksLock::take(store.dir()).unwrap();
        begin_journal(store.dir(), &steps).unwrap();
        run_upto(&steps, 3).unwrap(); // the writer is in the middle of its change
        let reader = {
            let store = store.clone();
            std::thread::spawn(move || {
                let started = Instant::now();
                let loaded = store.read();
                (loaded.rev, loaded.problems.len(), started.elapsed())
            })
        };
        std::thread::sleep(Duration::from_millis(300));
        run(&steps).unwrap();
        end_journal(store.dir()).unwrap();
        drop(lock);
        let (rev, problems, waited) = reader.join().unwrap();
        assert_eq!((rev, problems), (2, 0), "it read the whole change");
        assert!(
            waited >= Duration::from_millis(250),
            "it waited: {waited:?}"
        );
        assert_change_a_is_whole(&store, 2, "after the wait");
    }

    /// A change of one line in one log writes no journal, and a change of two files does. Watched from a second thread, so that a journal that is there
    /// even for a moment is seen (the watcher is shown to see one in the second half).
    #[test]
    fn a_change_of_one_log_line_writes_no_journal() {
        let (_root, mut store) = store_with_c("no-journal");
        let c = id("k2b0");
        let steps = {
            let mut change = Change::new(store.dir());
            change.append(&c, note(2, "one"));
            change.steps(2).unwrap()
        };
        assert!(!needs_journal(&steps), "an append and rev");
        let mut change = Change::new(store.dir());
        change.append(&c, note(2, "one"));
        change.append(&c, note(3, "two"));
        assert!(needs_journal(&change.steps(2).unwrap()), "two lines");
        let mut change = Change::new(store.dir());
        change.put_plan(&c, "x");
        change.append(&c, note(2, "one"));
        assert!(
            needs_journal(&change.steps(2).unwrap()),
            "a file and a line"
        );

        let journal = store.dir().join(JOURNAL);
        let stop = Arc::new(AtomicBool::new(false));
        let watcher = {
            let (stop, journal) = (stop.clone(), journal.clone());
            std::thread::spawn(move || {
                let mut seen = 0u32;
                while !stop.load(Ordering::Relaxed) {
                    if journal.exists() {
                        seen += 1;
                    }
                    std::thread::sleep(Duration::from_micros(50));
                }
                seen
            })
        };
        let mut next = 2;
        for _ in 0..60 {
            store
                .write(|c2| {
                    c2.append(&c, note(next, "a line"));
                    Ok::<_, StoreError>(())
                })
                .unwrap();
            next += 1;
        }
        stop.store(true, Ordering::Relaxed);
        assert_eq!(watcher.join().unwrap(), 0, "one line: no journal, ever");
        assert_eq!(store.read_log(&c).records.len(), 60 + 1);

        let stop = Arc::new(AtomicBool::new(false));
        let watcher = {
            let (stop, journal) = (stop.clone(), journal.clone());
            std::thread::spawn(move || {
                let mut seen = 0u32;
                while !stop.load(Ordering::Relaxed) {
                    if journal.exists() {
                        seen += 1;
                    }
                    std::thread::sleep(Duration::from_micros(50));
                }
                seen
            })
        };
        for i in 0..60 {
            store
                .write(|c2| {
                    c2.put_plan(&c, &format!("{i}"));
                    c2.append(&c, note(next, "a line"));
                    Ok::<_, StoreError>(())
                })
                .unwrap();
            next += 1;
        }
        stop.store(true, Ordering::Relaxed);
        assert!(
            watcher.join().unwrap() > 0,
            "a change of a file and a line has a journal"
        );
        assert!(!journal.exists());
    }

    /// A journal that cannot be read is left as it is: a read says so and reads what is there, and a write is refused with what to do.
    #[test]
    fn a_journal_that_cannot_be_read_is_left_alone_and_said() {
        let (_root, mut store) = store_with_c("bad-journal");
        let journal = store.dir().join(JOURNAL);
        for (text, why) in [
            ("{ not json", "not json"),
            ("{\"version\":99,\"steps\":[]}", "version 99"),
            (
                "{\"version\":1,\"steps\":[{\"op\":\"put\",\"path\":\"../outside\",\"text\":\"x\"}]}",
                "not a path inside the store",
            ),
        ] {
            fs::write(&journal, text).unwrap();
            let loaded = store.read();
            assert_eq!(loaded.plan.len(), 1, "{why}: it reads what is there");
            let said = loaded
                .problems
                .iter()
                .map(ToString::to_string)
                .collect::<String>();
            assert!(said.contains("journal.json"), "{why}: {said}");
            let err = store
                .write(|c| {
                    c.put_plan(&id("k2b0"), "x");
                    Ok::<_, StoreError>(())
                })
                .unwrap_err();
            assert!(
                err.to_string().contains("delete it to give the write up"),
                "{why}: {err}"
            );
            assert_eq!(
                fs::read_to_string(&journal).unwrap(),
                text,
                "{why}: left as it was"
            );
            assert!(!store.dir().parent().unwrap().join("outside").exists());
        }
        // the person deletes it, and the store goes on
        fs::remove_file(&journal).unwrap();
        assert!(store.read().problems.is_empty());
    }

    /// A store of a newer format is not written by this version, so its journal is left to the version that made it.
    #[test]
    fn a_journal_in_a_store_of_a_newer_format_is_not_finished_by_a_read() {
        let (_root, store) = store_with_c("newer-journal");
        let steps = change_a(&store);
        begin_journal(store.dir(), &steps).unwrap();
        fs::write(store.dir().join("store.toml"), "format = 2\n").unwrap();
        let loaded = store.read();
        assert_eq!(
            (loaded.rev, loaded.plan.state(&id("k2b0"))),
            (1, Some(Stored::Todo))
        );
        assert!(store.dir().join(JOURNAL).exists());
    }

    /// The journal is paths relative to the store with `/`, so it reads the same wherever it was written.
    #[test]
    fn the_journal_has_no_absolute_path_and_no_backslash() {
        let (_root, store) = store_with_c("relative");
        let steps = change_a(&store);
        begin_journal(store.dir(), &steps).unwrap();
        let text = fs::read_to_string(store.dir().join(JOURNAL)).unwrap();
        assert!(!text.contains(store.dir().to_str().unwrap()), "{text}");
        assert!(text.contains("\"path\":\"tasks/k7f3/task.toml\""), "{text}");
        assert!(!text.contains("\\\\"), "{text}");
        let back = steps_of(store.dir(), serde_json::from_str(&text).unwrap()).unwrap();
        assert_eq!(back, steps);
    }

    // --------------------------------------------------------------------------------------------------------------------------- race

    /// TK0 check 3, as a test, with threads: two writers in a tight loop, each rewriting its own `task.toml` and adding one line to one shared log,
    /// and a reader with no lock. No line is lost, `rev` is exact, the reader never sees a broken file, a broken line, or a `rev` ahead of the log.
    /// Runs on every platform, Windows in CI included (not run on Windows by the one who wrote it: macOS only).
    #[test]
    fn two_writers_and_a_reader_lose_nothing() {
        const WRITERS: usize = 2;
        const EACH: usize = 40;
        let (_root, mut first) = made("race");
        let shared = id("k2b0");
        put(&mut first, &shared, &unit_text(None, 1));
        for w in 0..WRITERS {
            put(
                &mut first,
                &id(&format!("m{w}d1")),
                &leaf_text("k2b0", w as u32 + 1, "todo"),
            );
        }
        let start_rev = first.rev();
        let lines_at_start = first.read_log(&shared).records.len();
        let place = first.place().clone();

        let stop = Arc::new(AtomicBool::new(false));
        let failures: Arc<Mutex<Vec<String>>> = Arc::default();
        let reader = {
            let (stop, failures) = (stop.clone(), failures.clone());
            let store = Store::open(place.clone()).with_wait(Duration::from_secs(120));
            let shared = shared.clone();
            std::thread::spawn(move || {
                let mut reads = 0u32;
                let mut last_rev = 0;
                while !stop.load(Ordering::Relaxed) {
                    let loaded = store.read();
                    let lines = store.read_log(&shared);
                    reads += 1;
                    let bad = |what: String| failures.lock().unwrap().push(what);
                    if !loaded.problems.is_empty() {
                        bad(format!("problems: {:?}", loaded.problems));
                    }
                    if !lines.problems.is_empty() {
                        bad(format!("a broken line: {:?}", lines.problems));
                    }
                    // each write adds one line to the shared log: what `rev` says was written is in the log (`rev` is read first)
                    if (lines.records.len() as u64) < loaded.rev - start_rev + lines_at_start as u64
                    {
                        bad(format!(
                            "rev {} is ahead of {} lines",
                            loaded.rev,
                            lines.records.len()
                        ));
                    }
                    if loaded.rev < last_rev {
                        bad(format!("rev went back from {last_rev} to {}", loaded.rev));
                    }
                    last_rev = loaded.rev;
                    std::thread::sleep(Duration::from_millis(1));
                }
                reads
            })
        };
        let writers: Vec<_> = (0..WRITERS)
            .map(|w| {
                let place = place.clone();
                let shared = shared.clone();
                std::thread::spawn(move || {
                    let mut store = Store::open(place).with_wait(Duration::from_secs(120));
                    let mine = id(&format!("m{w}d1"));
                    for i in 0..EACH {
                        store
                            .write(|c| {
                                let mut f = c.task(&mine).expect("my task parses");
                                f.title = format!("write {i} of {w}");
                                c.put_task(&mine, &f);
                                let n = c.next_entry(&shared);
                                c.append(
                                    &shared,
                                    note(n.number(), &format!("writer {w}, write {i}")),
                                );
                                Ok::<_, StoreError>(())
                            })
                            .unwrap();
                    }
                })
            })
            .collect();
        for w in writers {
            w.join().unwrap();
        }
        stop.store(true, Ordering::Relaxed);
        let reads = reader.join().unwrap();

        let failures = failures.lock().unwrap();
        assert!(
            failures.is_empty(),
            "{} of {reads} reads: {:?}",
            failures.len(),
            &failures[..failures.len().min(3)]
        );
        assert!(reads > 0);
        let total = WRITERS * EACH;
        assert_eq!(first.rev(), start_rev + total as u64, "rev is exact");
        let log = first.read_log(&shared);
        assert!(log.problems.is_empty());
        assert_eq!(log.records.len(), lines_at_start + total, "no line is lost");
        let ids: Vec<u32> = log
            .records
            .iter()
            .map(|r| r.head().unwrap().id.number())
            .collect();
        assert_eq!(
            ids,
            (1..=(lines_at_start + total) as u32).collect::<Vec<_>>(),
            "each id once, in order"
        );
        let loaded = first.read();
        assert!(loaded.problems.is_empty());
        for w in 0..WRITERS {
            let f = &loaded.plan.task(&id(&format!("m{w}d1"))).unwrap().file;
            assert_eq!(f.title, format!("write {} of {w}", EACH - 1));
        }
        let leftovers: Vec<_> = bytes_under(&first.dir().join("tasks"))
            .into_keys()
            .filter(|n| n.contains(".tmp-"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
    }

    // ------------------------------------------------------------------------------------------------------------------------ measure

    const DIGITS: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

    fn nth_id(i: usize) -> String {
        let c = |n: usize| DIGITS[n % 32] as char;
        format!("k{}{}{}", c(i / 1024), c(i / 32), c(i))
    }

    /// TK0 check 8's store: `n` tasks, each a `task.toml` of 8 touches (about 1.3 KB) and a `log.jsonl` of 50 lines. Ten tasks and the rest leaves under
    /// them, so that nearly every task is a leaf with its touches (a task with subtasks may have none).
    fn make_big_store(store: &Store, n: usize) {
        let units = 10;
        for i in 0..n {
            let dir = store.dir().join("tasks").join(nth_id(i));
            fs::create_dir_all(&dir).unwrap();
            let mut toml = String::new();
            if i >= units {
                toml.push_str(&format!("parent = \"{}\"\n", nth_id(i % units)));
            }
            toml.push_str(&format!(
                "title = \"Task number {i}\"\nplace = {}.0\nstate = \"{}\"\nkind = \"feature\"\n",
                i % 6,
                ["todo", "doing", "review", "done", "todo"][i % 5]
            ));
            if i >= units {
                for t in 0..8 {
                    // a write has no why: the task's description says it; a read says why
                    let why = if t == 0 {
                        String::new()
                    } else {
                        format!("why = \"read what function {t} does for task {i}\"\n")
                    };
                    toml.push_str(&format!(
                        "\n[[touch]]\nrole = \"{}\"\nnode = \"app/module{}.py::function_{t}\"\n{why}seen = \"0123456789abcdef\"\n",
                        if t == 0 { "changes" } else { "reads" },
                        (i + t) % 60,
                    ));
                }
            }
            fs::write(dir.join("task.toml"), toml).unwrap();
            fs::write(dir.join("plan.md"), format!("The words of task {i}.\n")).unwrap();
            let mut text = String::new();
            for l in 0..50u32 {
                text.push_str(&log::print_line(&note(
                    l + 1,
                    &format!("a note of some length, line {l} of task {i}"),
                )));
            }
            fs::write(dir.join("log.jsonl"), text).unwrap();
        }
    }

    #[test]
    fn a_store_of_300_tasks_reads_whole() {
        let (_root, store) = made("big");
        make_big_store(&store, 300);
        let loaded = store.read();
        assert_eq!(loaded.plan.len(), 300);
        assert!(
            loaded.problems.is_empty(),
            "{:?}",
            &loaded.problems[..loaded.problems.len().min(3)]
        );
        let logs = store.open_logs(&loaded.plan);
        assert!(logs.len() < 300, "the done ones are left out");
        assert!(logs.values().all(|l| l.records.len() == 50));
    }

    /// **[measure]** what the journal costs one write: the steps of a typical change (a `task.toml` of 8 touches, a `plan.md`, a line in its log, `rev`),
    /// committed with the journal and without it. `cargo test -p vnoc --release --lib -- --ignored --nocapture measure_the_journal`
    #[test]
    #[ignore = "a measure: run it in a release build, with --nocapture"]
    #[allow(clippy::print_stderr)]
    fn measure_the_journal() {
        let (_root, mut store) = made("measure-journal");
        let c = id("k2b0");
        let mut text = String::from("title = \"c\"\nstate = \"todo\"\n");
        for t in 0..8 {
            text.push_str(&format!(
                "\n[[touch]]\nrole = \"{}\"\nnode = \"app/module{t}.py::function_{t}\"\n{}seen = \"0123456789abcdef\"\n",
                if t == 0 { "changes" } else { "reads" },
                if t == 0 {
                    String::new()
                } else {
                    format!("why = \"read what function {t} does\"\n")
                }
            ));
        }
        put(&mut store, &c, &text);
        let mut rev = store.rev();
        let mut next = 2;
        let mut time = |journal: bool, rounds: usize| -> Vec<f64> {
            (0..rounds)
                .map(|i| {
                    let mut change = Change::new(store.dir());
                    let mut f = change.task(&c).unwrap();
                    f.title = format!("write {i}");
                    change.put_task(&c, &f);
                    change.put_plan(&c, &format!("words {i}\n"));
                    change.append(&c, note(next, "a note of some length"));
                    rev += 1;
                    next += 1;
                    let steps = change.steps(rev).unwrap();
                    let started = Instant::now();
                    commit(store.dir(), &steps, journal).unwrap();
                    started.elapsed().as_secs_f64() * 1000.0
                })
                .collect()
        };
        let stats = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            (v[0], v[v.len() / 2], v[v.len() - 1])
        };
        let mut with = Vec::new();
        let mut without = Vec::new();
        for _ in 0..5 {
            // alternating blocks, so that a busy moment is in both
            without.extend(time(false, 40));
            with.extend(time(true, 40));
        }
        let (a, b, c2) = stats(without);
        let (d, e, f) = stats(with);
        eprintln!(
            "one write (task.toml of 8 touches, plan.md, one log line, rev), 200 each: without the journal median {b:.2} ms (min {a:.2}, max {c2:.2}) · with it median {e:.2} ms (min {d:.2}, max {f:.2}) · the journal costs {:.2} ms",
            e - b
        );
    }

    /// **[measure]** `read()` on 300 tasks. `cargo test -p vnoc --release -- --ignored --nocapture measure_read_of_300_tasks`
    #[test]
    #[ignore = "a measure: run it in a release build, with --nocapture"]
    #[allow(clippy::print_stderr)]
    fn measure_read_of_300_tasks() {
        let (_root, store) = made("measure");
        make_big_store(&store, 300);
        let median = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            (v[0], v[v.len() / 2], v[v.len() - 1])
        };
        let mut read = Vec::new();
        let mut with_logs = Vec::new();
        let mut every_log = Vec::new();
        for _ in 0..9 {
            let t = Instant::now();
            let loaded = store.read();
            read.push(t.elapsed().as_secs_f64() * 1000.0);
            let t = Instant::now();
            let loaded2 = store.read();
            let logs = store.open_logs(&loaded2.plan);
            with_logs.push(t.elapsed().as_secs_f64() * 1000.0);
            let t = Instant::now();
            let loaded3 = store.read();
            let all: usize = loaded3
                .plan
                .depth_first()
                .iter()
                .map(|i| store.read_log(i).records.len())
                .sum();
            every_log.push(t.elapsed().as_secs_f64() * 1000.0);
            assert_eq!((loaded.plan.len(), all), (300, 300 * 50));
            assert!(logs.len() < 300);
        }
        let (a, b, c) = median(read);
        let (d, e, f) = median(with_logs);
        let (g, h, i) = median(every_log);
        eprintln!(
            "read(): median {b:.1} ms (min {a:.1}, max {c:.1}) · read() + open_logs(): median {e:.1} ms (min {d:.1}, max {f:.1}) · read() + every log: median {h:.1} ms (min {g:.1}, max {i:.1})"
        );
    }

    #[test]
    fn names_toml_is_written_with_the_change_under_the_lock_and_trash_tasks_moves_only_the_ones_named()
     {
        let (_root, mut store) = made("names-and-trash-tasks");
        let (parent, kept, gone) = (id("k100"), id("k101"), id("k102"));
        store
            .write::<_, StoreError>(|c| {
                for (task, under) in [
                    (&parent, None),
                    (&kept, Some("k100")),
                    (&gone, Some("k100")),
                ] {
                    c.put_task(task, &file(&unit_text(under, 1)));
                }
                c.put_names("s1 = \"claude-A\"\n");
                Ok(())
            })
            .unwrap();
        assert_eq!(store.read_names(), "s1 = \"claude-A\"\n");
        assert_eq!(store.rev(), 1, "one write, one rev");
        // a change that only has names is a change
        store
            .write::<_, StoreError>(|c| {
                c.put_names("s1 = \"claude-A\"\ns2 = \"claude-B\"\n");
                Ok(())
            })
            .unwrap();
        assert_eq!(store.rev(), 2);
        let entry = store
            .write::<_, StoreError>(|c| c.trash_tasks(&parent, std::slice::from_ref(&gone)))
            .unwrap()
            .0;
        assert_eq!(entry.tasks, vec![gone.clone()]);
        let ids: Vec<TaskId> = store.read().plan.depth_first();
        assert!(
            ids.contains(&parent) && ids.contains(&kept) && !ids.contains(&gone),
            "{ids:?}"
        );
        // a task that is not there cannot be trashed
        let err = store
            .write::<_, StoreError>(|c| c.trash_tasks(&parent, &[id("k199")]))
            .unwrap_err();
        assert!(matches!(err, StoreError::NoSuchTask(_)), "{err}");
    }
}
