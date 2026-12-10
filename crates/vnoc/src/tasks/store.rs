//! The store on disk: read it, write it under one lock, keep the trash (`docs/29-tasks/storage/02-the-files.md` §1, §5, §7, `build/03` TK2).
//!
//! ```text
//! <store>/            store.toml  rev  lock  tasks/<id>/{task.toml, plan.md, rules.md, log.jsonl}  trash/<stamp>_<id>/…
//! ```
//!
//! **Reading takes no lock.** [`Store::read`] reads `rev` first, then every `task.toml`: a file is replaced whole (`write_atomic`), a log only grows,
//! and a last line with no `\n` is not read yet. A reader that sees `rev = n` finds at least what the first `n` writes made.
//!
//! **[`Change`] is the one way to write.** [`Store::write`] takes the lock (`<store>/lock`, [`TasksLock`]), reads `rev`, lets the caller say what
//! to change, writes it in the order below, writes `rev + 1` last of all, and lets the lock go:
//!
//! 1. the texts (`plan.md`, `rules.md`), each replaced whole;
//! 2. the `task.toml` files, each replaced whole. A new task appears in a reader's list when its `task.toml` does (*the folder is the list*), so by
//!    then its texts are there;
//! 3. the moves to the trash and back, a leaf before what it hangs under when going out, a task before its subtasks when coming back: every step
//!    between is a smaller or a larger plan that holds together;
//! 4. the lines added to the logs, one `write` for all the lines of one log. A log never gets ahead of its `task.toml`;
//! 5. `rev`. It is never ahead of the logs.
//!
//! Each file is whole or it is not there. **A crash between two steps leaves the steps done and not the rest**: the files are all valid, `rev` was
//! not moved, and the next write moves it. It is not all or none; it is a prefix of this list (the test `what_a_reader_sees_between_the_writes`).
//!
//! Nothing here starts a process (`build/01` §2).

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use toml_edit::{Array, DocumentMut, value};

use super::id::TaskId;
use super::log::{self, EntryId, Log, Record};
use super::place::Place;
use super::plan::{Plan, Problem, fold};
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

/// One unit in the trash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashEntry {
    /// the entry's folder: `<YYYYMMDDTHHMMSS>_<id>`
    pub entry: String,
    /// the task that was deleted, and what was under it came with it
    pub id: TaskId,
    /// UTC, `2026-12-01T10:15:02Z`
    pub removed_at: String,
    /// every task in the entry, the unit first, each before what is under it
    pub tasks: Vec<TaskId>,
}

/// The tasks' store of one clone.
#[derive(Debug, Clone)]
pub struct Store {
    place: Place,
    dir: PathBuf,
    wait: Duration,
}

impl Store {
    /// The store of a place. Makes nothing: not the folder, not a file.
    pub fn open(place: Place) -> Store {
        let dir = place.store_dir();
        Store {
            place,
            dir,
            wait: DEFAULT_WAIT,
        }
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
    fn format(&self) -> Result<Option<i64>, StoreError> {
        read_format(&self.dir)
    }

    /// The number a watcher keeps: `rev`, 0 when there is none.
    pub fn rev(&self) -> u64 {
        read_rev(&self.dir).0
    }

    /// Every `task.toml`, folded into a plan. Takes no lock, reads no log. Never fails: what is wrong is in [`Loaded::problems`].
    pub fn read(&self) -> Loaded {
        let (rev, rev_problem) = read_rev(&self.dir);
        let format = self.format().ok().flatten();
        let (plan, mut problems) = read_plan(&self.dir);
        problems.extend(rev_problem);
        problems.extend(plan.problems.iter().cloned());
        Loaded {
            plan,
            problems,
            rev,
            format,
        }
    }

    /// One task's log. A task with none has an empty one.
    pub fn read_log(&self, id: &TaskId) -> Log {
        read_log_in(&self.dir, id)
    }

    /// The logs of the tasks that are not done or dropped (`storage/01` §4: *needs you* is an open question in a log, and a closed task has none).
    /// *Landed* arrives with the branches (TK13). Any other log is read with [`Store::read_log`], for the task that is shown.
    pub fn open_logs(&self, plan: &Plan) -> BTreeMap<TaskId, Log> {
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
        TaskId::new(&taken_ids(&self.dir))
    }

    /// Writes. Takes the lock, reads `rev`, runs `f` on a [`Change`] (which sees the store as it is now and cannot be raced), writes what `f` asked in
    /// the order of this module's top, writes `rev + 1`, and lets the lock go. Gives what `f` gave, and the new `rev`.
    ///
    /// `f`'s error is given back and nothing is written. A change with nothing in it writes nothing and moves no `rev`. A store of a newer format is
    /// refused ([`StoreError::Newer`]); so is one that was never made ([`StoreError::NoStore`]), before the lock is taken.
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
        let rev = read_rev(&self.dir).0;
        let mut change = Change::new(&self.dir);
        let result = f(&mut change)?;
        if change.is_empty() {
            return Ok((result, rev));
        }
        let next = rev + 1;
        let steps = change.steps(next)?;
        let done = run(&steps);
        match done {
            Ok(()) => Ok((result, next)),
            Err((n, e)) => {
                // some of it is on the disk: a watcher must look again, and the next write moves `rev` anyway
                if n > 0 {
                    let _ =
                        atomic::write_atomic(&self.dir.join("rev"), next.to_string().as_bytes());
                }
                Err(e.into())
            }
        }
    }

    /// Deletes a task and everything under it into `trash/` (the ripples of its leaves too). It is [`Change::trash`] in a write of its own.
    pub fn trash(&mut self, unit: &TaskId) -> Result<TrashEntry, StoreError> {
        self.write(|c| c.trash(unit)).map(|(entry, _)| entry)
    }

    /// What is in the trash, the newest last. An entry whose name, `trashed.toml` and `id` do not agree is not listed.
    pub fn trashed(&self) -> Vec<TrashEntry> {
        list_trash(&self.dir)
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
fn read_plan(dir: &Path) -> (Plan, Vec<Problem>) {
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
    (fold(files), problems)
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

/// One thing to do to a disk, in the order [`Change::steps`] gives them.
#[derive(Debug, Clone)]
enum Step {
    /// a file replaced whole
    Put { path: PathBuf, bytes: Vec<u8> },
    /// a folder moved
    Move { from: PathBuf, to: PathBuf },
    /// lines added to a log
    Append { path: PathBuf, bytes: Vec<u8> },
    /// the entry's `trashed.toml` and its folder, taken away when everything is back
    EndEntry { dir: PathBuf },
}

/// What one write changes. It is made by [`Store::write`] **under the lock**, so what it reads (`task`, `log`, `plan`, `new_id`) cannot change
/// before it is written. Nothing is written until the closure of `write` returns.
#[derive(Debug)]
pub struct Change {
    dir: PathBuf,
    texts: Vec<(TaskId, &'static str, String)>,
    tasks: Vec<(TaskId, String)>,
    appended: Vec<(TaskId, Record)>,
    /// the trash and back, in order: (`Trash`, the entry, its folders, each from the task and to the entry) …
    moves: Vec<Moves>,
    made: HashSet<TaskId>,
}

#[derive(Debug)]
enum Moves {
    Out {
        entry: String,
        id: TaskId,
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
            tasks: Vec::new(),
            appended: Vec::new(),
            moves: Vec::new(),
            made: HashSet::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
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

    /// A task's `plan.md`, its words.
    pub fn put_plan(&mut self, id: &TaskId, text: &str) {
        self.put_text(id, "plan.md", text);
    }

    /// A task's `rules.md`.
    pub fn put_rules(&mut self, id: &TaskId, text: &str) {
        self.put_text(id, "rules.md", text);
    }

    fn put_text(&mut self, id: &TaskId, name: &'static str, text: &str) {
        match self
            .texts
            .iter_mut()
            .find(|(t, n, _)| t == id && *n == name)
        {
            Some(slot) => slot.2 = text.to_string(),
            None => self.texts.push((id.clone(), name, text.to_string())),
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
        read_plan(&self.dir).0
    }

    /// Moves a task and everything under it to `trash/`, with a `trashed.toml`. Its ripples go with their leaves.
    pub fn trash(&mut self, unit: &TaskId) -> Result<TrashEntry, StoreError> {
        let plan = self.plan();
        if plan.task(unit).is_none() {
            return Err(StoreError::NoSuchTask(unit.clone()));
        }
        let mut tasks = Vec::new();
        collect_unit(&plan, unit, &mut tasks);
        let now = time::now();
        let entry = format!("{}_{unit}", stamp(&now));
        if self.dir.join("trash").join(&entry).exists() {
            return Err(StoreError::Refused(format!(
                "there is already an entry `{entry}` in the trash: wait a second"
            )));
        }
        self.moves.push(Moves::Out {
            entry: entry.clone(),
            id: unit.clone(),
            tasks: tasks.clone(),
        });
        Ok(TrashEntry {
            entry,
            id: unit.clone(),
            removed_at: now,
            tasks,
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
        for (id, name, text) in &self.texts {
            if !exists_after(id) {
                return Err(StoreError::NoSuchTask(id.clone()));
            }
            steps.push(Step::Put {
                path: task_dir(id).join(name),
                bytes: text.clone().into_bytes(),
            });
        }
        for (id, text) in &self.tasks {
            if leaving.contains(id) {
                return Err(StoreError::Refused(format!(
                    "{id} is deleted and written in one change"
                )));
            }
            steps.push(Step::Put {
                path: task_dir(id).join("task.toml"),
                bytes: text.clone().into_bytes(),
            });
        }
        for m in &self.moves {
            match m {
                Moves::Out { entry, id, tasks } => {
                    let folder = self.dir.join("trash").join(entry);
                    let mut doc = DocumentMut::new();
                    doc["id"] = value(id.as_str());
                    doc["removed_at"] = value(time_of(entry));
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
        let mut next: BTreeMap<&TaskId, u32> = BTreeMap::new();
        let mut lines: Vec<(&TaskId, String)> = Vec::new();
        for (id, record) in &self.appended {
            if !exists_after(id) {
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
            match lines.iter_mut().find(|(t, _)| *t == id) {
                Some((_, text)) => text.push_str(&log::print_line(record)),
                None => lines.push((id, log::print_line(record))),
            }
        }
        for (id, text) in lines {
            steps.push(Step::Append {
                path: log_file(&self.dir, id),
                bytes: text.into_bytes(),
            });
        }
        steps.push(Step::Put {
            path: self.dir.join("rev"),
            bytes: rev.to_string().into_bytes(),
        });
        Ok(steps)
    }
}

/// The unit's tasks: the task, then each subtask with what is under it, then its ripples.
fn collect_unit(plan: &Plan, id: &TaskId, out: &mut Vec<TaskId>) {
    out.push(id.clone());
    for child in plan.children(id) {
        collect_unit(plan, child, out);
    }
    out.extend(plan.ripples(id).iter().cloned());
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

/// Runs the steps in order. A failure says how many were done before it.
fn run(steps: &[Step]) -> Result<(), (usize, StoreError)> {
    run_upto(steps, steps.len())
}

/// The first `upto` steps: what a crash after them leaves (the tests stop here to look).
fn run_upto(steps: &[Step], upto: usize) -> Result<(), (usize, StoreError)> {
    for (n, step) in steps.iter().take(upto).enumerate() {
        do_step(step).map_err(|e| (n, e))?;
    }
    Ok(())
}

fn do_step(step: &Step) -> Result<(), StoreError> {
    match step {
        Step::Put { path, bytes } => atomic::write_atomic(path, bytes)
            .map_err(io_error(format!("writing {}", path.display()))),
        Step::Move { from, to } => {
            fs::create_dir_all(to.parent().expect("a folder has a parent"))
                .map_err(io_error(format!("making {}", to.display())))?;
            rename_folder(from, to).map_err(io_error(format!("moving {}", from.display())))
        }
        Step::Append { path, bytes } => {
            append(path, bytes).map_err(io_error(format!("adding to {}", path.display())))
        }
        Step::EndEntry { dir } => {
            let _ = fs::remove_file(dir.join("trashed.toml"));
            // never `remove_dir_all`: what is left in it is not ours to delete
            let _ = fs::remove_dir(dir);
            Ok(())
        }
    }
}

/// Adds `bytes` to the end of a log. A last line with no `\n` (a writer that was killed) is ended first, so that it is one broken line in the
/// middle and not the start of ours.
fn append(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(path.parent().expect("a file has a parent folder"))?;
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(path)?;
    let len = file.metadata()?.len();
    let mut buffer = Vec::with_capacity(bytes.len() + 1);
    if len > 0 {
        file.seek(SeekFrom::Start(len - 1))?;
        let mut last = [0u8; 1];
        file.read_exact(&mut last)?;
        if last[0] != b'\n' {
            buffer.push(b'\n');
        }
    }
    buffer.extend_from_slice(bytes);
    file.write_all(&buffer)?;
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

/// The time an entry's name says, as `2026-12-01T10:15:02Z`.
fn time_of(entry: &str) -> String {
    let s = entry.get(..15).unwrap_or("");
    if s.len() == 15 && s.as_bytes()[8] == b'T' {
        format!(
            "{}-{}-{}T{}:{}:{}Z",
            &s[..4],
            &s[4..6],
            &s[6..8],
            &s[9..11],
            &s[11..13],
            &s[13..15]
        )
    } else {
        String::new()
    }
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
                removed_at: doc
                    .get("removed_at")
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
            own: common,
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
            "parent = \"{parent}\"\nplace = {place}.0\nstate = \"{state}\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"app/a.py::f\"\nwhy = \"because\"\n"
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
            own: common.clone(),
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
            own: common.clone(),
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
        let store = Store::open(Place::find(&project));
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
    fn a_change_writes_the_files_and_moves_rev_once() {
        let (_root, mut store) = made("change");
        let unit = id("k2b0");
        let leaf = id("k7f3");
        let (_, rev) = store
            .write(|c| {
                c.put_task(&unit, &file(&unit_text(None, 1)));
                c.put_task(&leaf, &file(&leaf_text("k2b0", 1, "todo")));
                c.put_plan(&leaf, "two lines\nof words\n");
                c.put_rules(&leaf, "no globals\n");
                c.append(&unit, made_record(1));
                c.append(&leaf, made_record(1));
                c.append(&leaf, note(2, "hello"));
                Ok::<_, StoreError>(())
            })
            .unwrap();
        assert_eq!(rev, 1);
        let loaded = store.read();
        assert_eq!((loaded.rev, loaded.plan.len()), (1, 2));
        assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
        assert_eq!(loaded.plan.children(&unit), std::slice::from_ref(&leaf));
        assert_eq!(store.read_log(&leaf).records.len(), 2);
        assert_eq!(store.read_log(&unit).records.len(), 1);
        let dir = store.dir().join("tasks/k7f3");
        assert_eq!(
            fs::read_to_string(dir.join("plan.md")).unwrap(),
            "two lines\nof words\n"
        );
        assert_eq!(
            fs::read_to_string(dir.join("rules.md")).unwrap(),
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
                c.put_plan(&unit, "x");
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

    #[test]
    fn a_log_that_ends_in_half_a_line_gets_it_ended_before_ours() {
        let (_root, mut store) = made("torn");
        let a = id("k2b0");
        put(&mut store, &a, &unit_text(None, 1));
        let path = store.dir().join("tasks/k2b0/log.jsonl");
        let mut text = fs::read_to_string(&path).unwrap();
        text.push_str("{\"type\":\"note\",\"id\":\"e2\",\"by\":\"cl");
        fs::write(&path, &text).unwrap();
        assert_eq!(
            store.read_log(&a).records.len(),
            1,
            "a last line with no newline is not read"
        );
        store
            .write(|c| {
                let n = c.next_entry(&a);
                c.append(&a, note(n.number(), "after the crash"));
                Ok::<_, StoreError>(())
            })
            .unwrap();
        let log = store.read_log(&a);
        assert_eq!(
            log.records.len(),
            2,
            "our line is not glued to the broken one"
        );
        assert_eq!(
            log.problems.len(),
            1,
            "the broken line is one problem in the middle"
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

    /// A unit k2b0 with leaves k7f3 and m4d1, and a ripple k9r2 on k7f3; a second unit n5e2 beside it.
    fn a_plan(store: &mut Store) {
        put(store, &id("k2b0"), &unit_text(None, 1));
        put(store, &id("k7f3"), &leaf_text("k2b0", 1, "todo"));
        put(store, &id("m4d1"), &leaf_text("k2b0", 2, "todo"));
        put(
            store,
            &id("k9r2"),
            "type = \"ripple\"\nof = \"k7f3\"\nmode = \"with\"\nwhy = \"every caller\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"app/b.py::g\"\ntie = \"caller\"\n",
        );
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
            ["k2b0", "k7f3", "k9r2", "m4d1"],
            "the unit, each task before what is under it, a leaf's ripple after it"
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
                && toml.contains("removed_at = \"20")
                && toml.contains("\"k9r2\""),
            "{toml}"
        );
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

    /// The `[check]` of TK2: the order of a Change's writes, and what a reader sees between them. A change that makes a task `n` (with its words and
    /// its first log line), changes a task `c` (its `task.toml` and a line in its log): the reader reads after each step.
    #[test]
    fn what_a_reader_sees_between_the_writes() {
        let (_root, mut store) = made("between");
        let c = id("k2b0");
        let n = id("k7f3");
        put(
            &mut store,
            &c,
            "title = \"c\"\nstate = \"todo\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"app/a.py::f\"\nwhy = \"w\"\n",
        );
        let mut change = Change::new(store.dir());
        let mut changed = change.task(&c).unwrap();
        changed.state = Some(Stored::Doing);
        change.put_plan(&n, "the words of n\n");
        change.put_task(&c, &changed);
        change.put_task(&n, &file("title = \"n\"\nstate = \"todo\"\n\n[[touch]]\nrole = \"creates\"\nnode = \"app/n.py::g\"\nwhy = \"w\"\n"));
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

    /// A crash after any step leaves files that are all whole: a prefix of the steps, and a next write that moves `rev` by one.
    #[test]
    fn a_crash_after_any_step_leaves_whole_files_and_the_next_write_goes_on() {
        let steps_in_change = 6; // n/plan.md, c/task.toml, n/task.toml, n/log, c/log, rev
        for stop in 0..steps_in_change {
            let (_root, mut store) = made(&format!("crash{stop}"));
            let c = id("k2b0");
            let n = id("k7f3");
            put(&mut store, &c, &unit_text(None, 1));
            let mut change = Change::new(store.dir());
            change.put_plan(&n, "words\n");
            change.put_task(&c, &change.task(&c).unwrap());
            change.put_task(&n, &file(&unit_text(None, 2)));
            change.append(&n, made_record(1));
            change.append(&c, note(2, "x"));
            let steps = change.steps(2).unwrap();
            assert_eq!(steps.len(), steps_in_change);
            run_upto(&steps, stop).unwrap();
            let loaded = store.read();
            assert!(
                loaded.problems.is_empty(),
                "after {stop} steps: {:?}",
                loaded.problems
            );
            assert_eq!(loaded.rev, 1, "after {stop} steps rev is as it was");
            assert!(
                store.read_log(&c).problems.is_empty() && store.read_log(&n).problems.is_empty()
            );
            // the next write goes on, and rev moves by one
            let (_, rev) = store
                .write(|c2| {
                    c2.put_plan(&c, "later");
                    Ok::<_, StoreError>(())
                })
                .unwrap();
            assert_eq!(rev, 2);
        }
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
            let store = Store::open(place.clone());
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

    /// TK0 check 8's store: `n` tasks, each a `task.toml` of 8 touches (about 1.3 KB) and a `log.jsonl` of 50 lines. Ten units and the rest leaves under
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
                    toml.push_str(&format!(
                        "\n[[touch]]\nrole = \"{}\"\nnode = \"app/module{}.py::function_{t}\"\nwhy = \"change what function {t} does for task {i}\"\nseen = \"0123456789abcdef\"\n",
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
}
