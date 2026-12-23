//! **What a session is told of what others changed** (`docs/29-tasks/loop/5-build/2-l1.md` commit 8b): every change somebody else made inside the part
//! a name holds, once. The part is the tasks its claim is on, with everything under them.
//!
//! The difference is between `news/<hash of the name>`, what the name was last told (`storage/02` §5), and the store now. It reads the store and what
//! it is handed: no environment, no clock. [`look`] makes the lines for all five callers (`prompt`, `session-start`, `next`, `take`, `finish`), and
//! what is to be kept; [`News::keep`] writes it.
//!
//! **A name with no file is told nothing.** A file that cannot be read, or holds another name, is as if there were none. What the name wrote itself is
//! never told, nor what `vnoc` wrote alone, nor `seen` and `read`.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use toml_edit::{Array, DocumentMut, Item, Table, value};

use super::act::{self, VNOC, tree_of};
use super::beat;
use super::brief::title_of;
use super::edit;
use super::ghost_tree::is_dropped;
use super::id::TaskId;
use super::log::{Answer, AnswerState, HandoffWhy, Head, Log, Q, Record, ReleaseHow};
use super::plan::Plan;
use super::serve::log_words;
use super::store::Store;
use super::task::Stored;
use super::who::{Reader, YOU, wrote};
use super::work;
use crate::tours::hash;
use crate::userdata::atomic;

const FOLDER: &str = "news";

/// How many tasks of one line are named: the rest are behind the command.
const NAMED: usize = 5;

/// The characters of an entry's words, of a title of a why, in a line.
const WORDS: usize = 160;

/// What was told of one task.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Was {
    /// its parent then
    under: Option<TaskId>,
    number: Option<String>,
    title: String,
    /// the number of the last entry of its log
    last: u32,
    dropped: bool,
}

/// What a name was last told: the file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Told {
    name: String,
    held: Vec<TaskId>,
    started: Vec<TaskId>,
    tasks: BTreeMap<TaskId, Was>,
}

/// The lines of one look, and what is to be kept.
#[derive(Debug, Clone)]
pub struct News {
    /// empty: there is nothing to say
    pub lines: Vec<String>,
    kept: Told,
    /// what the file says now, when there is one that is this name's
    file: Option<Told>,
    /// the task held, for the command that shows what a cut left out
    held: Option<TaskId>,
}

/// The news of `name`, from the plan it is handed and the logs of the part. `as_name`: `--as`, when the caller had it, for the `next` it offers.
pub fn look(store: &Store, plan: &Plan, name: &str, as_name: Option<&str>) -> News {
    let file = read(store.dir(), name);
    compare(store, plan, name, file, as_name)
}

impl News {
    /// Writes what is to be kept: the lines count as told. Nothing for a name that holds nothing and has no file.
    pub fn keep(&self, dir: &Path) -> io::Result<()> {
        let nothing = self.kept.held.is_empty() && self.kept.started.is_empty();
        if self.file.as_ref() == Some(&self.kept) || (self.file.is_none() && nothing) {
            return Ok(());
        }
        write(dir, &self.kept)
    }

    /// After the caller's own write: what it wrote, and what `name` now holds, count as told. `plan` is the plan as it is now, and `name` the name the
    /// write was by. When somebody else changed something meanwhile, the file stays as [`News::keep`] left it, so that it is told the next time.
    pub fn keep_after(&self, store: &Store, plan: &Plan, name: &str) -> io::Result<()> {
        let before = Told {
            name: name.to_string(),
            ..self.kept.clone()
        };
        let now = compare(store, plan, name, Some(before), None);
        let nothing = now.kept.held.is_empty() && now.kept.started.is_empty();
        if !now.lines.is_empty() || (nothing && self.file.is_none() && self.kept.held.is_empty()) {
            return Ok(());
        }
        write(store.dir(), &now.kept)
    }

    /// The lines as one text of at most `most` characters: lines go from the end, and a last line says how many and the command that shows them.
    pub fn text(&self, most: usize) -> String {
        let length = |lines: &[String]| lines.iter().map(|l| l.chars().count() + 1).sum::<usize>();
        if length(&self.lines) <= most + 1 {
            return self.lines.join("\n");
        }
        let command = self
            .held
            .as_ref()
            .map_or("vnoc task list --all".to_string(), |h| {
                format!("vnoc task outline {h}")
            });
        let tail = |left: usize| format!("and {left} more lines of changes: `{command}`");
        let mut kept = self.lines.clone();
        while !kept.is_empty() && length(&kept) + tail(self.lines.len() - kept.len()).chars().count() > most {
            kept.pop();
        }
        kept.push(tail(self.lines.len() - kept.len()));
        kept.join("\n")
    }
}

fn file_of(dir: &Path, name: &str) -> PathBuf {
    // a name may be any text: the file's name is its hash, and `name` inside is compared
    dir.join(FOLDER).join(hash::of(&[name], &[]).to_string())
}

fn read(dir: &Path, name: &str) -> Option<Told> {
    let text = fs::read_to_string(file_of(dir, name)).ok()?;
    let told = parse(&text)?;
    (told.name == name).then_some(told)
}

fn parse(text: &str) -> Option<Told> {
    let doc: DocumentMut = text.parse().ok()?;
    let id = |text: &str| TaskId::parse(text).ok();
    let ids = |key: &str| -> Option<Vec<TaskId>> {
        doc.get(key)?
            .as_array()?
            .iter()
            .map(|v| id(v.as_str()?))
            .collect()
    };
    let mut tasks = BTreeMap::new();
    if let Some(table) = doc.get("task").and_then(Item::as_table) {
        for (key, item) in table {
            let t = item.as_table()?;
            let text = |k: &str| t.get(k).and_then(Item::as_str);
            tasks.insert(
                id(key)?,
                Was {
                    under: text("under").and_then(id),
                    number: text("number").map(str::to_string),
                    title: text("title")?.to_string(),
                    last: u32::try_from(t.get("last")?.as_integer()?).ok()?,
                    dropped: t.get("dropped").and_then(Item::as_bool).unwrap_or(false),
                },
            );
        }
    }
    Some(Told {
        name: doc.get("name")?.as_str()?.to_string(),
        held: ids("held")?,
        started: ids("started")?,
        tasks,
    })
}

fn write(dir: &Path, told: &Told) -> io::Result<()> {
    let ids = |all: &[TaskId]| value(all.iter().map(|t| t.as_str()).collect::<Array>());
    let mut doc = DocumentMut::new();
    doc["name"] = value(told.name.as_str());
    doc["held"] = ids(&told.held);
    doc["started"] = ids(&told.started);
    let mut tasks = Table::new();
    tasks.set_implicit(true);
    for (id, was) in &told.tasks {
        let mut t = Table::new();
        if let Some(under) = &was.under {
            t["under"] = value(under.as_str());
        }
        if let Some(number) = &was.number {
            t["number"] = value(number.as_str());
        }
        t["title"] = value(was.title.as_str());
        t["last"] = value(i64::from(was.last));
        if was.dropped {
            t["dropped"] = value(true);
        }
        tasks.insert(id.as_str(), Item::Table(t));
    }
    doc["task"] = Item::Table(tasks);
    atomic::write_atomic(&file_of(dir, &told.name), doc.to_string().as_bytes())
}

// ------------------------------------------------------------------------------------------------------------------ the difference

/// The kinds of line, in the order they are said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Dropped,
    Deleted,
    MovedOut,
    New,
    Approved,
    Changed,
}

/// One task that a line is about.
struct Change {
    id: TaskId,
    /// its number and title
    label: String,
    /// how many came or went with it
    with: usize,
    /// dropped: why. moved out: where to. changed: the words of its one entry
    words: String,
    /// changed, by an answer to a proposal: `words` is what became of it, a sentence with who in it
    answered: bool,
    /// changed: how many entries
    entries: usize,
}

/// One entry of a log, as a line says it.
struct Entry {
    words: String,
    answered: bool,
}

/// What became of a proposal.
struct Answered {
    words: String,
    yes: bool,
    proposal: Answer,
}

/// The logs, each read once, when it is asked for.
struct Logs<'s> {
    store: &'s Store,
    read: RefCell<BTreeMap<TaskId, Rc<Log>>>,
}

impl Logs<'_> {
    fn of(&self, id: &TaskId) -> Rc<Log> {
        self.read
            .borrow_mut()
            .entry(id.clone())
            .or_insert_with(|| Rc::new(self.store.read_log(id)))
            .clone()
    }
}

/// Who did it, when and what of it: of a state, a move, a release.
#[derive(Clone)]
struct By {
    who: String,
    at: String,
    why: String,
}

fn compare(store: &Store, plan: &Plan, name: &str, file: Option<Told>, as_name: Option<&str>) -> News {
    let logs = Logs {
        store,
        read: RefCell::new(BTreeMap::new()),
    };
    let held: Vec<TaskId> = beat::claimed(plan)
        .into_iter()
        .filter(|(_, who)| who == name)
        .map(|(id, _)| id)
        .collect();
    let started = work::started(plan, name);

    let mut kept = Told {
        name: name.to_string(),
        held: held.clone(),
        started: started.clone(),
        tasks: BTreeMap::new(),
    };
    for root in &held {
        for id in tree_of(plan, root) {
            let was = Was {
                under: plan.parent(&id).cloned(),
                number: plan.number(&id).map(str::to_string),
                title: title_of(plan, &id),
                last: logs
                    .of(&id)
                    .records
                    .iter()
                    .filter_map(Record::head)
                    .map(|h| h.id.number())
                    .max()
                    .unwrap_or(0),
                dropped: is_dropped(plan, &id),
            };
            kept.tasks.insert(id, was);
        }
    }

    let lines = file.as_ref().map_or_else(Vec::new, |told| {
        Difference {
            plan,
            name,
            logs: &logs,
            told,
            held: &held,
            started: &started,
            next: format!(
                "`vnoc task next{}`",
                as_name.map_or_else(String::new, |n| format!(" --as {n}"))
            ),
        }
        .lines()
    });
    News {
        lines,
        kept,
        file,
        held: held.into_iter().next(),
    }
}

/// `the user` for what you did, through an agent too.
fn who_words(by: &str) -> String {
    Reader::Agent.name(by).to_string()
}

/// On one line, cut at [`WORDS`] characters.
fn one_line(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= WORDS {
        return line;
    }
    format!("{}…", line.chars().take(WORDS - 1).collect::<String>())
}

/// Whether a record is your yes to a proposed task.
fn is_approval(record: &Record) -> bool {
    matches!(record, Record::State(s) if s.from == Stored::Proposed && s.to != Stored::Dropped)
}

/// The words `show --log` has for a record; a note is its text. An approval and the answer to a proposal have words of their own here.
fn entry_words(record: &Record) -> String {
    let words = log_words(record);
    let words = match record {
        Record::Note(_) => words.strip_prefix("note · ").unwrap_or(&words),
        _ => &words,
    };
    one_line(words)
}

struct Difference<'a> {
    plan: &'a Plan,
    name: &'a str,
    logs: &'a Logs<'a>,
    told: &'a Told,
    /// what is held and started now
    held: &'a [TaskId],
    started: &'a [TaskId],
    /// the command for a name that holds nothing
    next: String,
}

impl Difference<'_> {
    fn mine(&self, by: &str) -> bool {
        by == VNOC || wrote(by, self.name)
    }

    /// `2.1 save_like`: as it is now, or as it was told when it is nowhere.
    fn label(&self, id: &TaskId) -> String {
        let (number, title) = match (self.plan.task(id), self.told.tasks.get(id)) {
            (Some(_), _) => (self.plan.number(id).map(str::to_string), title_of(self.plan, id)),
            (None, Some(was)) => (was.number.clone(), was.title.clone()),
            (None, None) => (None, id.to_string()),
        };
        number.map_or_else(|| title.clone(), |n| format!("{n} {title}"))
    }

    /// `2.5 list_comments` as it was told: of a task that has moved, the number it had under what is held.
    fn then_label(&self, id: &TaskId) -> String {
        match self.told.tasks.get(id) {
            Some(Was {
                number: Some(number),
                title,
                ..
            }) => format!("{number} {title}"),
            Some(was) => was.title.clone(),
            None => self.label(id),
        }
    }

    /// `under 2`: the number alone, or the title of a task that has none.
    fn short(&self, id: &TaskId) -> String {
        self.plan
            .number(id)
            .map_or_else(|| self.label(id), str::to_string)
    }

    /// A task that was told, and the ones above it that were: up to the one that was held. Bounded, since it is read from a file.
    fn then_up(&self, id: &TaskId) -> Vec<TaskId> {
        let above = |t: &TaskId| {
            self.told
                .tasks
                .get(t)
                .and_then(|w| w.under.clone())
                .filter(|u| self.told.tasks.contains_key(u))
        };
        std::iter::successors(Some(id.clone()), above)
            .take(self.told.tasks.len().max(1))
            .collect()
    }

    /// The record of a task's coming to where it is: its last move, else its making.
    fn arrival(&self, id: &TaskId) -> Option<Head> {
        let log = self.logs.of(id);
        log.records
            .iter()
            .rev()
            .find(|r| matches!(r, Record::Note(n) if edit::is_moved_note(&n.text)))
            .or_else(|| log.records.iter().find(|r| matches!(r, Record::Made(_))))
            .and_then(Record::head)
            .cloned()
    }

    /// A task this name made or moved in itself since it was told: it knows it, so what others did to it after that is news.
    fn brought(&self, id: &TaskId) -> bool {
        !self.told.tasks.contains_key(id) && self.arrival(id).is_some_and(|h| self.mine(&h.by))
    }

    /// The records of a task that were written since it was told; of one it [brought](Self::brought) itself, since then.
    fn since(&self, id: &TaskId) -> Vec<Record> {
        let last = match self.told.tasks.get(id) {
            Some(was) => was.last,
            None if self.brought(id) => self.arrival(id).map_or(0, |h| h.id.number()),
            None => 0,
        };
        self.logs
            .of(id)
            .records
            .iter()
            .filter(|r| r.head().is_some_and(|h| h.id.number() > last))
            .cloned()
            .collect()
    }

    /// Who dropped a task that is dropped, and why: what was said at the top of what went in that one drop. The tasks under it have the core's own
    /// words.
    fn dropper(&self, id: &TaskId) -> By {
        let record = |t: &TaskId| {
            self.logs.of(t).records.iter().rev().find_map(|r| match r {
                Record::State(s) if s.to == Stored::Dropped => Some(By {
                    who: s.head.by.clone(),
                    at: s.head.at.clone(),
                    why: s.why.clone().unwrap_or_default(),
                }),
                _ => None,
            })
        };
        let mut said: Option<By> = None;
        // from the task up: the nearest that is dropped, then the ones above that went with it
        for task in self.plan.path_to(id).into_iter().rev() {
            if self.plan.state(&task) != Some(Stored::Dropped) {
                if said.is_some() {
                    break;
                }
                continue;
            }
            let Some(above) = record(&task) else { continue };
            if said
                .as_ref()
                .is_some_and(|b| (&b.who, &b.at) != (&above.who, &above.at))
            {
                break;
            }
            said = Some(above);
        }
        said.unwrap_or(By {
            who: YOU.to_string(),
            at: String::new(),
            why: String::new(),
        })
    }

    /// The first time the claim on a task was let go since it was told, and how.
    fn released(&self, id: &TaskId) -> Option<(String, ReleaseHow)> {
        self.since(id).into_iter().find_map(|r| match r {
            Record::Release(r) => Some((r.head.by, r.how)),
            _ => None,
        })
    }

    /// What an answer to a proposal says of it: *your new description was refused by the user: "keep it"*. A yes is an `answer` that names the
    /// proposal's situation, a no a `sent-back` on the proposal's own entry; what was proposed is read from that entry. `None`: the record is neither.
    fn answered(&self, log: &Log, record: &Record) -> Option<Answered> {
        let proposed = |r: &Record| match r {
            Record::Answer(a) if a.state == AnswerState::Proposed => match &a.q {
                Q::Situation { name, .. } if act::ANSWERED.contains(&name.as_str()) => Some((name.clone(), a.clone())),
                _ => None,
            },
            _ => None,
        };
        let (proposal, yes, why, by) = match record {
            Record::SentBack(s) => {
                let on = log.records.iter().filter_map(proposed).find(|(_, a)| a.head.id == s.on)?.1;
                (on, false, Some(s.text.clone()), &s.head.by)
            }
            Record::Answer(a) if a.state == AnswerState::Answered => {
                let Q::Situation { name: of, .. } = &a.q else {
                    return None;
                };
                // a task has one of each name open at a time, the last one
                let on = log
                    .records
                    .iter()
                    .filter_map(proposed)
                    .rfind(|(name, p)| name == of && p.head.id.number() < a.head.id.number())?
                    .1;
                (on, true, a.why.clone(), &a.head.by)
            }
            _ => return None,
        };
        let what: Vec<&str> = [
            ("name", proposal.text.is_some()),
            ("title", proposal.title.is_some()),
            ("description", proposal.description.is_some()),
        ]
        .into_iter()
        .filter_map(|(word, there)| there.then_some(word))
        .collect();
        let whose = if wrote(&proposal.head.by, self.name) {
            "your".to_string()
        } else {
            format!("{}'s", who_words(&proposal.head.by))
        };
        let why = why.map(|w| one_line(&w)).filter(|w| !w.is_empty());
        Some(Answered {
            words: format!(
                "{whose} new {} {} {} by {}{}",
                what.join(" and "),
                if what.len() == 1 { "was" } else { "were" },
                if yes { "accepted" } else { "refused" },
                who_words(by),
                why.map_or_else(String::new, |w| format!(": \"{w}\""))
            ),
            yes,
            proposal,
        })
    }

    /// The entries of one who on one task, as they are counted: a yes writes the change it makes and a note of who had proposed it too, and is one.
    fn entries(&self, task: &TaskId, records: Vec<Record>) -> Vec<Entry> {
        let log = self.logs.of(task);
        let answers: Vec<Option<Answered>> = records.iter().map(|r| self.answered(&log, r)).collect();
        let of_a_yes = |record: &Record| {
            answers
                .iter()
                .flatten()
                .filter(|a| a.yes)
                .any(|a| act::written_by_a_yes(&a.proposal, record))
        };
        records
            .iter()
            .zip(&answers)
            .filter(|(record, answer)| answer.is_some() || !of_a_yes(record))
            .map(|(record, answer)| match answer {
                Some(a) => Entry { words: a.words.clone(), answered: true },
                None => Entry { words: entry_words(record), answered: false },
            })
            .collect()
    }

    fn dropped_words(&self, by: &By) -> String {
        let why = one_line(&by.why);
        let why = if why.is_empty() {
            String::new()
        } else {
            format!(": \"{why}\"")
        };
        format!("by {}{why}", who_words(&by.who))
    }

    /// Why the leaf this name had started is not to be worked on: it is gone, dropped, or taken over.
    fn stopped(&self, leaf: &TaskId) -> Option<String> {
        if self.plan.task(leaf).is_none() {
            return (self.name != YOU).then(|| "was deleted by the user".to_string());
        }
        // it finished it or handed it back itself: `finish` says the news and keeps the file, `hand-back` does not
        let ended = self.since(leaf).into_iter().find_map(|r| match r {
            Record::State(s) if s.from == Stored::Doing => Some(s.head.by),
            _ => None,
        });
        if ended.is_some_and(|by| self.mine(&by)) {
            return None;
        }
        // the claim that was taken over is on the leaf or above it
        for task in self.then_up(leaf) {
            if let Some((by, ReleaseHow::TakenOver)) = self.released(&task)
                && !self.mine(&by)
            {
                return Some(format!("was taken over by {}", who_words(&by)));
            }
        }
        if is_dropped(self.plan, leaf) && !self.told.tasks.get(leaf).is_some_and(|w| w.dropped) {
            let by = self.dropper(leaf);
            return (!self.mine(&by.who)).then(|| format!("was dropped {}", self.dropped_words(&by)));
        }
        None
    }

    /// Why a task this name held is not held any more. `None`: it let go of it itself.
    fn hold_ended(&self, task: &TaskId) -> Option<String> {
        if self.plan.task(task).is_none() {
            return (self.name != YOU).then(|| "was deleted by the user".to_string());
        }
        let released = self.released(task);
        if let Some((by, how)) = &released {
            if self.mine(by) {
                return None;
            }
            if *how == ReleaseHow::TakenOver {
                return Some(format!("was taken over by {}", who_words(by)));
            }
        }
        if is_dropped(self.plan, task) {
            let by = self.dropper(task);
            return (!self.mine(&by.who)).then(|| format!("was dropped {}", self.dropped_words(&by)));
        }
        match released {
            Some((by, how)) => {
                let how = match how {
                    ReleaseHow::Finish => "was finished",
                    ReleaseHow::HandBack => "was handed back",
                    ReleaseHow::TakenOver | ReleaseHow::Stopped => "was let go",
                };
                Some(format!("{how} by {}", who_words(&by)))
            }
            None if self.plan.state(task) == Some(Stored::Done) => None,
            None => Some("is not yours any more".to_string()),
        }
    }

    fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        let hold_nothing = if self.held.is_empty() {
            format!("You hold nothing: {}", self.next)
        } else {
            String::new()
        };
        let with_nothing = |line: String| {
            if hold_nothing.is_empty() {
                line
            } else {
                format!("{line}. {hold_nothing}")
            }
        };

        // the leaf it was working on comes first
        let mut said: BTreeSet<TaskId> = BTreeSet::new();
        for leaf in &self.told.started {
            if self.started.contains(leaf) {
                continue;
            }
            let Some(what) = self.stopped(leaf) else {
                continue;
            };
            let line = format!("{}, which you started, {what}. Stop work on it", self.label(leaf));
            // a leaf that was held itself has this one line
            lines.push(if self.told.held.contains(leaf) && !self.held.contains(leaf) {
                with_nothing(line)
            } else {
                line
            });
            said.insert(leaf.clone());
        }
        for task in &self.told.held {
            if self.held.contains(task) || said.contains(task) {
                continue;
            }
            if let Some(what) = self.hold_ended(task) {
                lines.push(with_nothing(format!("{}, which you held, {what}", self.label(task))));
            }
        }
        for root in &self.told.held {
            if self.held.contains(root) {
                self.under(root, &said, &mut lines);
            }
        }
        lines
    }

    /// What others changed at and under a task that is still held.
    fn under(&self, root: &TaskId, said: &BTreeSet<TaskId>, lines: &mut Vec<String>) {
        let now: Vec<TaskId> = tree_of(self.plan, root);
        let now_set: BTreeSet<&TaskId> = now.iter().collect();
        let then: Vec<&TaskId> = self
            .told
            .tasks
            .keys()
            .filter(|t| self.then_up(t).contains(root))
            .collect();
        let elsewhere: BTreeSet<TaskId> = self
            .held
            .iter()
            .flat_map(|h| tree_of(self.plan, h))
            .collect();

        let mut found: BTreeMap<(Kind, String), Vec<Change>> = BTreeMap::new();

        // what is gone: deleted, or moved out
        let mut gone: Vec<&TaskId> = then
            .iter()
            .copied()
            .filter(|t| !now_set.contains(t) && !elsewhere.contains(*t) && !said.contains(*t))
            .collect();
        gone.sort_by_key(|t| numbers(self.told.tasks[*t].number.as_deref()));
        let deleted: BTreeSet<TaskId> = gone
            .iter()
            .filter(|t| self.plan.task(t).is_none())
            .map(|t| (*t).clone())
            .collect();
        let moved: BTreeSet<TaskId> = gone
            .iter()
            .filter(|t| self.plan.task(t).is_some())
            .map(|t| (*t).clone())
            .collect();
        let told_under = |t: &TaskId| self.told.tasks.get(t).and_then(|w| w.under.clone());
        if self.name != YOU {
            let who = |_: &TaskId| Some(By { who: YOU.to_string(), at: String::new(), why: String::new() });
            for (top, by, with) in tops(&gone, &deleted, &told_under, &who, |_, _| true) {
                found.entry((Kind::Deleted, by.who)).or_default().push(Change {
                    label: self.label(&top),
                    id: top,
                    with,
                    words: String::new(),
                    answered: false,
                    entries: 0,
                });
            }
        }
        let mover = |t: &TaskId| {
            self.since(t).iter().rev().find_map(|r| match r {
                Record::Note(n) if edit::is_moved_note(&n.text) => Some(By {
                    who: n.head.by.clone(),
                    at: n.head.at.clone(),
                    why: String::new(),
                }),
                _ => None,
            })
        };
        // what has no move of its own went with its parent
        let went_with = |child: Option<&By>, parent: &By| child.is_none_or(|c| c.who == parent.who);
        for (top, by, with) in tops(&gone, &moved, &told_under, &mover, went_with) {
            if self.mine(&by.who) {
                continue;
            }
            let to = self
                .plan
                .parent(&top)
                .map_or_else(|| "to the top".to_string(), |p| format!("under {}", self.short(p)));
            found.entry((Kind::MovedOut, by.who)).or_default().push(Change {
                label: self.then_label(&top),
                id: top,
                with,
                words: to,
                answered: false,
                entries: 0,
            });
        }

        // what is new: added, or moved in
        let parent = |t: &TaskId| self.plan.parent(t).cloned();
        let new: BTreeSet<TaskId> = now
            .iter()
            .filter(|t| !self.told.tasks.contains_key(*t) && !is_dropped(self.plan, t))
            .cloned()
            .collect();
        let came = |t: &TaskId| {
            self.arrival(t).map(|h| By {
                who: h.by,
                at: h.at,
                why: String::new(),
            })
        };
        // what it knows: it was told, or brought it itself
        let knows = |t: &TaskId| self.told.tasks.contains_key(t) || self.brought(t);
        // it came with its parent when it was under it already, or one did both
        let came_with = |child: Option<&By>, parent: &By| {
            child.is_none_or(|c| c.who == parent.who || c.at <= parent.at)
        };
        let in_order: Vec<&TaskId> = now.iter().collect();
        for (top, by, with) in tops(&in_order, &new, &parent, &came, came_with) {
            if self.mine(&by.who) {
                continue;
            }
            found.entry((Kind::New, by.who)).or_default().push(Change {
                label: self.label(&top),
                id: top,
                with,
                words: String::new(),
                answered: false,
                entries: 0,
            });
        }

        // what was dropped since it was told
        let dropped: BTreeSet<TaskId> = now
            .iter()
            .filter(|t| {
                !said.contains(*t)
                    && is_dropped(self.plan, t)
                    && match self.told.tasks.get(*t) {
                        Some(was) => !was.dropped,
                        None => self.brought(t),
                    }
            })
            .cloned()
            .collect();
        let dropper = |t: &TaskId| Some(self.dropper(t));
        let dropped_with = |child: Option<&By>, parent: &By| child.is_none_or(|c| c.who == parent.who);
        for (top, by, with) in tops(&in_order, &dropped, &parent, &dropper, dropped_with) {
            if self.mine(&by.who) {
                continue;
            }
            found.entry((Kind::Dropped, by.who.clone())).or_default().push(Change {
                label: self.label(&top),
                id: top,
                with,
                words: one_line(&by.why),
                answered: false,
                entries: 0,
            });
        }

        // what was approved since it was told
        let approval = |t: &TaskId| {
            self.since(t).iter().rev().find(|r| is_approval(r)).and_then(Record::head).map(|h| By {
                who: h.by.clone(),
                at: h.at.clone(),
                why: String::new(),
            })
        };
        let approved: BTreeSet<TaskId> = now
            .iter()
            .filter(|t| {
                knows(t) && !dropped.contains(*t) && !said.contains(*t) && approval(t).is_some()
            })
            .cloned()
            .collect();
        for (top, by, with) in tops(&in_order, &approved, &parent, &approval, dropped_with) {
            if self.mine(&by.who) {
                continue;
            }
            found.entry((Kind::Approved, by.who)).or_default().push(Change {
                label: self.label(&top),
                id: top,
                with,
                words: String::new(),
                answered: false,
                entries: 0,
            });
        }

        // everything else in a log
        for task in &now {
            if !knows(task) || dropped.contains(task) || said.contains(task) {
                continue;
            }
            let mut by: BTreeMap<String, Vec<Record>> = BTreeMap::new();
            for record in self.since(task) {
                let told = matches!(
                    &record,
                    Record::Seen(_) | Record::Read(_) | Record::Made(_) | Record::Other
                ) || matches!(&record, Record::Handoff(h) if h.why == HandoffWhy::TakenOver)
                    || is_approval(&record);
                let Some(head) = record.head() else { continue };
                if !told && !self.mine(&head.by) {
                    by.entry(head.by.clone()).or_default().push(record);
                }
            }
            for (who, records) in by {
                let entries = self.entries(task, records);
                let Some(first) = entries.first() else { continue };
                found.entry((Kind::Changed, who)).or_default().push(Change {
                    id: task.clone(),
                    label: self.label(task),
                    with: 0,
                    words: first.words.clone(),
                    answered: first.answered,
                    entries: entries.len(),
                });
            }
        }

        // one line for each kind and each who, `you` and `you, through claude` as one
        let mut merged: BTreeMap<(Kind, String), Vec<Change>> = BTreeMap::new();
        for ((kind, who), changes) in found {
            let all = merged.entry((kind, who_words(&who))).or_default();
            for change in changes {
                match all.iter_mut().find(|c| c.id == change.id) {
                    Some(same) => same.entries += change.entries,
                    None => all.push(change),
                }
            }
        }
        for ((kind, who), changes) in merged {
            lines.push(self.line(root, kind, &who, &changes));
        }
    }

    fn line(&self, root: &TaskId, kind: Kind, who: &str, changes: &[Change]) -> String {
        let under = self.short(root);
        let show = |id: &TaskId| format!("`vnoc task show {id}`");
        if let [one] = changes {
            let with = match one.with {
                0 => String::new(),
                n => format!(" and {n} under it"),
            };
            let what = format!("{}{with}", one.label);
            let was = if one.with == 0 { "was" } else { "were" };
            return match kind {
                Kind::New => {
                    let parent = self.plan.parent(&one.id).unwrap_or(root);
                    format!("new under {}, by {who}: {what}: {}", self.short(parent), show(&one.id))
                }
                Kind::MovedOut => {
                    let is = if one.with == 0 { "is" } else { "are" };
                    format!("{what} {is} not under {under} any more: {who} moved it {}", one.words)
                }
                Kind::Dropped if one.words.is_empty() => format!("{what} {was} dropped by {who}"),
                Kind::Dropped => format!("{what} {was} dropped by {who}: \"{}\"", one.words),
                Kind::Deleted => format!("{what} {was} deleted by {who}"),
                Kind::Approved => format!("{what} {was} approved by {who}: {}", show(&one.id)),
                Kind::Changed if one.entries == 1 && one.answered => format!("{what}: {}", one.words),
                Kind::Changed if one.entries == 1 => {
                    format!("{what}, by {who}: {}: {}", one.words, show(&one.id))
                }
                Kind::Changed => format!(
                    "{} changes on {what}, by {who}: `vnoc task show {} --log`",
                    one.entries, one.id
                ),
            };
        }
        let count: usize = changes.iter().map(|c| 1 + c.with).sum();
        let mut named: Vec<String> = changes
            .iter()
            .take(NAMED)
            .map(|c| format!("{} ({})", c.label, c.id))
            .collect();
        if changes.len() > NAMED {
            named.push("…".to_string());
        }
        let head = match kind {
            Kind::New => format!("{count} tasks are new under {under}, by {who}"),
            Kind::MovedOut => format!("{count} tasks are not under {under} any more, moved by {who}"),
            Kind::Dropped => format!("{count} tasks under {under} were dropped by {who}"),
            Kind::Deleted => format!("{count} tasks under {under} were deleted by {who}"),
            Kind::Approved => format!("{count} tasks under {under} were approved by {who}"),
            Kind::Changed => format!("{count} tasks changed under {under}, by {who}"),
        };
        format!("{head}: {}: `vnoc task outline {root}`", named.join(", "))
    }
}

/// `2.10` after `2.9`.
fn numbers(number: Option<&str>) -> Vec<u32> {
    number
        .unwrap_or_default()
        .split('.')
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// **A tree is one thing.** Of the tasks of `set`, in the order of `order`: the ones that are not there because their parent is, each with who did it and
/// how many came or went with it. `with(child's, parent's)` says whether a child of a task in the set is one with it.
fn tops(
    order: &[&TaskId],
    set: &BTreeSet<TaskId>,
    parent: &dyn Fn(&TaskId) -> Option<TaskId>,
    who: &dyn Fn(&TaskId) -> Option<By>,
    with: impl Fn(Option<&By>, &By) -> bool,
) -> Vec<(TaskId, By, usize)> {
    let by_of = |t: &TaskId| {
        who(t).unwrap_or(By {
            who: YOU.to_string(),
            at: String::new(),
            why: String::new(),
        })
    };
    // the task each one goes with: itself, or the top of the tree it is one with
    let top_of = |t: &TaskId| {
        let mut at = t.clone();
        for _ in 0..set.len() {
            let Some(above) = parent(&at).filter(|p| set.contains(p)) else {
                break;
            };
            if !with(who(&at).as_ref(), &by_of(&above)) {
                break;
            }
            at = above;
        }
        at
    };
    let mut out: Vec<(TaskId, By, usize)> = Vec::new();
    for id in order.iter().filter(|t| set.contains(**t)) {
        let top = top_of(id);
        let at = match out.iter().position(|(t, ..)| *t == top) {
            Some(at) => at,
            None => {
                out.push((top.clone(), by_of(&top), 0));
                out.len() - 1
            }
        };
        if **id != top {
            out[at].2 += 1;
        }
    }
    out
}
