//! The brief: what `vnoc task show <id>` prints, as data and as text (`docs/29-tasks/agents/02-commands.md` §3, `model/09` §6; `build/03` TK4).
//!
//! The parts come in the order they change how the rest is read. [`make`] fills them from a plan, what is computed of it, what a task is told and the
//! texts and logs of the store; [`print`] lays them out. Nothing here reads a disk: [`Ctx`] holds what was read.
//!
//! What this phase has: the head, *under*, HANDOFF, WRITE (with the rest-of-file line and the implied-file line), CONTEXT with where each node is, LEAVE, CHECK, what a waiting leaf waits for, RULES, SKILLS, DOCUMENTS, MORE. Left
//! for later steps: SENT BACK (TK6), CHANGED SINCE PLANNED (TK16), MEETS (TK14), EXPECTED (TK5), LEARNED (TK7).

use std::collections::BTreeMap;

use serde::Serialize;

use super::address::{Address, Kind};
use super::code::{Code, chain, infer_kind};
use super::compute::{self, Computed, DueMark, Shown};
use super::day::Day;
use super::ghost_tree::{Presence, Stands, dropped_words};
use super::id::TaskId;
use super::log::{AnswerState, HandoffWhy, Log, Record};
use super::plan::Plan;
use super::task::{CommitMark, Role, Stored, Touch};
use super::told::{self, Held, Level, Notes, Source, Told};
use super::turn;
use super::who::wrote;

/// Lines of rules a brief shows in full; past them each source is one line (`model/09` §6).
pub const RULE_LINES: usize = 40;

/// Lines of documents a brief prints in full, in all: the task's own files, then the ones marked `always` above it. Past them each file is named, with its length and the command
/// that prints it (`model/07` §4.4). The rules a note on the code brings have a limit of their own: [`RULE_LINES`].
pub const DOCUMENT_LINES: usize = 40;

/// What a brief says of a page for people (`.html`, `build/06` FR9): it is named, and its words are never printed.
pub const PAGE_WORDS: &str = "a page for people: open it on screen";

/// What [`make`] reads from.
pub struct Ctx<'a> {
    pub plan: &'a Plan,
    pub computed: &'a Computed<'a>,
    pub code: &'a dyn Code,
    pub notes: &'a dyn Notes,
    /// the logs that were read: a task whose log is not here has an empty one
    pub logs: &'a BTreeMap<TaskId, Log>,
    /// today: **given** (`build/05` TK33a): the machine's local day in the product, a fixed day in a test. A brief reads no clock
    pub today: Day,
}

// ------------------------------------------------------------------------------------------------------------------ the data

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Brief {
    pub head: Head,
    pub under: Option<Under>,
    /// what the task does, in one line: its own, or the one of the nearest task above it, which says where it is from (`model/00` §7)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<DescriptionLine>,
    /// when it must be done, from itself or from a task above, and whether that is late or soon; only when there is a date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<DueLine>,
    /// who does it: `assigned`, the task's own or the nearest above it (`model/00` §7)
    pub assigned: Option<Said<String>>,
    /// the task writes no code: `no-code`, the task's own or the nearest above it. Only when it is `true`
    pub no_code: Option<Said<bool>>,
    /// the task is reviewed when it closes: `review`, from the task, its kind or the nearest above it. Only when it is `true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review: Option<Said<bool>>,
    /// the branch this work is meant for: `branch`, from the task, its kind or the nearest above it. Shown, and nothing more
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<Said<String>>,
    /// the work is an experiment: `experiment`, from the task, its kind or the nearest above it. Only when it is `true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experiment: Option<Said<bool>>,
    /// how many children it has and the limit it is held to (`children`), when a line writes the limit or the task is outside the built-in one
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children_limit: Option<Said<String>>,
    /// who reviews it: the stages of `[[reviewer]]` as words (`you`, `command pytest -q`), from the task, its kind or the nearest above it; none says there is no stage
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewers: Option<Said<Vec<String>>>,
    /// what the kinds on the way up say to do, the top first, each with its source
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub instructions: Vec<InstructionLine>,
    /// what you said no with, while nothing has answered it (`model/05` §5): the brief of a task that was sent back starts with it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent_back: Option<SentBackLine>,
    pub handoff: Option<Handoff>,
    /// what an agent proposed for the task and you have not answered, the new words only: `title "Like a post"`, one line for each proposal
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub proposed: Vec<String>,
    /// what changed in what it was planned against: *`a.py::f` is now `a.py::g`* (`model/02` §1). The lines of its log that begin `since planned: `
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub since_planned: Vec<String>,
    pub write: Vec<Write>,
    pub context: Vec<Context>,
    /// a leaf says what it leaves alone; a task with subtasks has none
    pub leave: Option<String>,
    pub check: Option<String>,
    /// what a leaf that waits is waiting for
    pub waits: Vec<Wait>,
    /// where its work meets other tasks': what the leaves under it meet outside it, each with the node and the name of the meeting. Information, never a wait
    pub meets: Vec<MeetLine>,
    /// a task with subtasks: its children, one row each
    pub children: Vec<Child>,
    pub rules: Rules,
    pub skills: Vec<Skill>,
    pub documents: Documents,
    pub more: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Head {
    pub id: String,
    pub number: Option<String>,
    pub label: String,
    /// its words, or the name of its main node
    pub title: String,
    /// `+ ✎ ⊕ −` for a leaf, `▣` for the top, `◇` for another parent, `◌` for a draft
    pub glyph: String,
    /// your word for it (`feature`, `bug`)
    pub kind: Option<String>,
    pub shown: String,
    pub leaf: bool,
}

/// A task's description as it is said, and where it is from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DescriptionLine {
    pub text: String,
    /// the task above that says it: none when the description is the task's own
    pub from: Option<DescriptionFrom>,
}

impl DescriptionLine {
    /// The line as the brief prints it: its text, and when it is from a task above, where: `… (from 1.2 Store likes)`.
    pub fn said(&self) -> String {
        match &self.from {
            Some(from) => format!("{} {}", self.text, from.words()),
            None => self.text.clone(),
        }
    }
}

/// The task a description comes from: *(from 1.2 Store likes)*.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DescriptionFrom {
    pub id: String,
    /// its number (`1.2`); a top has none
    pub number: Option<String>,
    pub title: String,
}

impl DescriptionFrom {
    /// Where it is, in words: `1.2 Store likes`, or `Miniblog` for a top, which has no number.
    pub fn at(&self) -> String {
        match &self.number {
            Some(number) => format!("{number} {}", self.title),
            None => self.title.clone(),
        }
    }

    /// The words after a description that is from a task above: `(from 1.2 Store likes)`, or `(from Miniblog)` for a top, which has no number.
    pub fn words(&self) -> String {
        match &self.number {
            Some(number) => format!("(from {number} {})", self.title),
            None => format!("(from {})", self.title),
        }
    }
}

/// The description of a task, said: [`told::described`] with the task it is from named for the reader.
pub fn description_line(plan: &Plan, task: &TaskId) -> Option<DescriptionLine> {
    let d = told::described(plan, task)?;
    Some(DescriptionLine {
        text: d.text,
        from: d.from.map(|id| DescriptionFrom {
            number: plan.number(&id).map(str::to_string),
            title: title_of(plan, &id),
            id: id.to_string(),
        }),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnderStep {
    pub id: String,
    pub label: String,
    pub title: String,
}

/// The tasks above, from the top; and one line of what the top is (the project's task, when it is the only one).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Under {
    pub path: Vec<UnderStep>,
    /// the first line of the top task's `plan.md`
    pub line: Option<String>,
    /// the top is the project's task: the only task with no parent
    pub project: bool,
}

/// A task's date as it is said: the day, where it comes from, and what is computed of it (`storage/02` §2, `screens/02` §4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DueLine {
    /// `2026-12-20`
    pub day: String,
    /// `Dec 20`
    pub short: String,
    /// the date is written on a task above, whose title this is; none when it is the task's own
    pub from: Option<String>,
    /// `late` or `due soon`: only for a task that is not finished
    pub mark: Option<&'static str>,
    /// the task's own date is after the one above it: *due after Add likes (Dec 20)*
    pub after: Option<DueAfter>,
}

/// The date above a task's own that it is later than.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DueAfter {
    /// the title of the task that carries the earlier date
    pub task: String,
    pub day: String,
    pub short: String,
}

/// The words of the marks of a date.
pub const LATE: &str = "late";
pub const DUE_SOON: &str = "due soon";

/// The date that holds for `task`, said (`None` when it has none, and nothing above it has).
pub fn due_line(plan: &Plan, computed: &Computed, task: &TaskId, today: Day) -> Option<DueLine> {
    let d = compute::due(plan, computed, task, today)?;
    Some(DueLine {
        day: d.day.to_string(),
        short: d.day.short(),
        from: (d.from != *task).then(|| title_of(plan, &d.from)),
        mark: d.mark.map(|m| match m {
            DueMark::Late => LATE,
            DueMark::Soon => DUE_SOON,
        }),
        after: d.after.map(|(above, day)| DueAfter {
            task: title_of(plan, &above),
            day: day.to_string(),
            short: day.short(),
        }),
    })
}

/// The line you sent a task back with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SentBackLine {
    pub by: String,
    pub at: String,
    pub text: String,
    /// what was refused, when it is a proposal of new words or a new name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Handoff {
    pub by: String,
    pub at: String,
    pub why: String,
    pub next: Option<String>,
    pub tried: Option<String>,
    pub watch_out: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Write {
    pub role: String,
    pub node: String,
    /// the titles of the node's notes: read before the plan
    pub notes: Vec<String>,
    /// *rest of file* (`model/02` §3): a def includes what it needs of its file
    pub rest_of_file: Option<String>,
    /// the files and folders this write sits in that do not exist yet and that nothing creates, the outermost first: *`blog/store/likes.py` does not exist yet: create it if
    /// it is not there*. No task makes them: the first leaf that writes into one does (`model/02` §2)
    pub implied: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Context {
    pub node: String,
    pub why: Option<String>,
    /// `here` · `planned` · `dropped` · `nowhere`
    pub whereabouts: String,
    /// when planned: the leaf that creates it (its label), or the draft that will give it; when dropped: the one that was to
    pub by: Option<String>,
    /// the words for where it is, when they are said the same everywhere: of a node whose creator was dropped
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    pub notes: Vec<String>,
    /// the command that reads the node
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Wait {
    /// the label of the task it waits for
    pub on: String,
    pub on_id: String,
    pub nodes: Vec<String>,
    pub why: Option<String>,
    /// who has it, when someone does
    pub held_by: Option<String>,
    pub shown: String,
}

/// One meeting of two tasks on a node, from the side of the task the brief is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MeetLine {
    /// the label of the leaf outside
    pub with: String,
    pub with_id: String,
    /// the label of the leaf under this task that meets it; none when the task is that leaf
    pub mine: Option<String>,
    pub node: String,
    /// the situation's name: `both-change`
    pub name: String,
    /// its words: *both change it*
    pub words: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Child {
    pub id: String,
    pub label: String,
    pub title: String,
    pub shown: String,
    pub done: usize,
    pub leaves: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rules {
    /// the rule notes on the nodes it writes and the folders above them
    pub code: Vec<RuleLine>,
    /// the lines of rules in all
    pub lines: usize,
    /// the sources past the limit: each one line
    pub cut: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleLine {
    /// where it is from, as a place: `blog/models`
    pub from: String,
    /// `a note on blog/models`: and its title
    pub because: String,
    pub title: Option<String>,
    pub lines: Vec<String>,
    /// past the limit: the text is not here, and this is how many lines it has
    pub collapsed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skill {
    pub name: String,
    pub because: String,
}

/// A task's documents, as the brief tells them (`model/07` §4.4): the files it prints, and what it only names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Documents {
    /// the files told in full: the task's own, `plan.md` first, then the ones marked `always` on the tasks above it, the top first. Past [`DOCUMENT_LINES`] a file is named
    pub files: Vec<FileLine>,
    /// what is only named: the `path`s and `url`s, and a file of a task above that a pointer names
    pub links: Vec<LinkLine>,
    /// names in its `docs` that no task above has a document called
    pub unknown: Vec<String>,
    /// the lines of the files in all
    pub lines: usize,
    /// a file was named, and not printed, for the limit
    pub cut: bool,
}

/// A file of a task's folder, told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileLine {
    /// what it is called: its line's `name`, else its file's name
    pub name: String,
    /// the file in the folder of the task it is from
    pub file: String,
    /// marked `always`
    pub always: bool,
    pub why: Option<String>,
    /// the task above it is from: none when it is the task's own
    pub from: Option<DescriptionFrom>,
    /// every line of it, none blank; past the limit, one line saying how many it has
    pub lines: Vec<String>,
    /// how many lines it has
    pub count: usize,
    /// past the limit: the text is not here
    pub collapsed: bool,
    /// a `[[doc]]` line names it and it is not in the folder
    pub missing: bool,
}

/// What a brief names and does not print.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkLine {
    /// `file` (of a task above, named by a pointer, or a page that is a file) · `path` · `url`
    pub kind: String,
    /// the file's name, a path in the repository, or a page outside it
    pub at: String,
    /// a page for people (`.html`): named, with *a page for people: open it on screen*; its text is never printed
    pub page: bool,
    pub why: Option<String>,
    pub name: Option<String>,
    /// the task above it is from: none when it is the task's own
    pub from: Option<DescriptionFrom>,
}

/// A line that holds for a task, and where it is from: the task's own, or the nearest task above it that says it (`model/00` §7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Said<T> {
    pub value: T,
    /// the task above that says it: none when it is the task's own
    pub from: Option<DescriptionFrom>,
    /// the kind whose table says it: none when it is written on a task
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

impl<T> Said<T> {
    pub fn of(plan: &Plan, held: Held<T>) -> Said<T> {
        Said {
            value: held.value,
            from: held.from.map(|id| from_of(plan, &id)),
            kind: held.kind,
        }
    }

    /// Where the line is from, in the words after it: nothing when it is written on the task itself; ` (from 1.2 Store likes)` when a task above says it;
    /// ` (kind spike)` when the task's own kind does; ` (kind bug of 1.2 Fix likes)` when the kind of a task above does.
    pub fn because(&self) -> String {
        source_words(self.kind.as_deref(), self.from.as_ref())
    }
}

/// The task a line is from, said for a reader.
pub fn from_of(plan: &Plan, id: &TaskId) -> DescriptionFrom {
    DescriptionFrom {
        number: plan.number(id).map(str::to_string),
        title: title_of(plan, id),
        id: id.to_string(),
    }
}

/// The words after a line that is from a task above, or from a kind: see [`Said::because`].
pub fn source_words(kind: Option<&str>, from: Option<&DescriptionFrom>) -> String {
    match (kind, from) {
        (None, None) => String::new(),
        (None, Some(from)) => format!(" {}", from.words()),
        (Some(kind), None) => format!(" (kind {kind})"),
        (Some(kind), Some(from)) => {
            let at = match &from.number {
                Some(number) => format!("{number} {}", from.title),
                None => from.title.clone(),
            };
            format!(" (kind {kind} of {at})")
        }
    }
}

/// Where a `children` limit is from, in the words after it: nothing when the task says it itself; ` (from 1.2 Store likes)`; ` (kind backlog)`; or the file of settings it is from:
/// ` (.vnoc/vnoc.toml)`, ` (built in)`.
///
/// Each side of a limit is the nearest line's that says it, so a limit may be from two lines: then both are named, each with its side: ` (at most: this task · at least: built in)`.
pub fn limit_because(plan: &Plan, limit: &told::Limit) -> String {
    let Some((side, other)) = limit.besides else {
        return source_because(plan, limit.source());
    };
    let near = match side {
        told::Side::Least => told::Side::Most,
        told::Side::Most => told::Side::Least,
    };
    format!(" ({}: {} · {}: {})", near.words(), source_bare(plan, limit.source()), side.words(), source_bare(plan, other))
}

/// The words after a limit that one line says: nothing for the task's own line.
fn source_because(plan: &Plan, source: told::LimitSource) -> String {
    match source.layer {
        Some(layer) => format!(" ({})", layer.words()),
        None => source_words(source.kind, source.from.map(|id| from_of(plan, id)).as_ref()),
    }
}

/// Where one of two lines is from, bare: `this task`, `from 1 Add likes`, `kind backlog`, `built in`.
fn source_bare(plan: &Plan, source: told::LimitSource) -> String {
    let words = source_because(plan, source);
    let words = words.trim().trim_matches(['(', ')']);
    if words.is_empty() { "this task".to_string() } else { words.to_string() }
}

/// The `children` line of a brief and of the panel: how many children the task has and the limit it is held to, and where the limit is from. Said by a task that has tasks under it, when a
/// task, a kind or a file of settings writes the limit, and when the task is outside the one that is built in. A leaf has nothing to limit.
pub fn children_line(plan: &Plan, task: &TaskId) -> Option<Said<String>> {
    let fit = told::fit(plan, task)?;
    let limit = fit.limit;
    if limit.layer == Some(super::when::Layer::BuiltIn) && fit.outside.is_none() {
        return None;
    }
    let value = format!("{} · the limit is {}", told::children_words(fit.count), limit.value.words());
    if limit.besides.is_some() {
        return Some(Said { value: format!("{value}{}", limit_because(plan, &limit)), from: None, kind: None });
    }
    let (from, kind) = match limit.layer {
        Some(layer) => {
            // a file of settings, or built in: said in the value, since no task says it
            return Some(Said { value: format!("{value} ({})", layer.words()), from: None, kind: None });
        }
        None => (limit.from.map(|id| from_of(plan, id)), limit.kind.map(str::to_string)),
    };
    Some(Said { value, from, kind })
}

/// One instruction of a kind, with where it is from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstructionLine {
    pub text: String,
    /// the kind whose table says it
    pub kind: String,
    /// the task above whose kind it is: none when it is the task's own kind
    pub from: Option<DescriptionFrom>,
}

impl InstructionLine {
    /// The line as the brief prints it: the instruction, and its source.
    pub fn said(&self) -> String {
        format!("{}{}", self.text, source_words(Some(&self.kind), self.from.as_ref()))
    }
}

/// The stages of a review, as words: `you`, `command pytest -q`.
pub fn reviewer_words(reviewers: &[crate::tasks::task::Reviewer]) -> Vec<String> {
    reviewers
        .iter()
        .map(|r| match (r.by.as_str(), &r.run) {
            (by, Some(run)) => format!("{by} {run}"),
            (by, None) => by.to_string(),
        })
        .collect()
}

// ------------------------------------------------------------------------------------------------------------------ words

pub fn shown_word(shown: Shown) -> &'static str {
    match shown {
        Shown::Draft => "draft",
        Shown::Proposed => "proposed",
        Shown::Ready => "ready",
        Shown::Reserved => "reserved",
        Shown::Waiting => "waiting",
        Shown::Doing => "doing",
        Shown::NeedsYou => "needs you",
        Shown::Review => "review",
        Shown::Done => "done",
        Shown::Dropped => "dropped",
    }
}

/// The word a task is shown by; a task the computation does not know is read from its stored state.
pub fn shown_of(ctx_computed: &Computed, plan: &Plan, id: &TaskId) -> &'static str {
    match ctx_computed.shown(id) {
        Some(shown) => shown_word(shown),
        None => plan.state(id).map_or("proposed", |s| s.as_str()),
    }
}

pub fn glyph_of(role: Role) -> &'static str {
    match role {
        Role::Creates => "+",
        Role::Changes => "✎",
        Role::Adds => "⊕",
        Role::Removes => "−",
        Role::Reads => "·",
        Role::About => "○",
    }
}

/// The name of a node as a title: the last piece of its name, or its path's last piece.
pub fn short_name(node: &Address) -> String {
    match &node.name {
        Some(name) => name.clone(),
        None => node
            .path
            .as_str()
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string(),
    }
}

/// The role mark of a leaf's own write: `+` creates · `✎` changes · `⊕` adds to · `−` removes. `None` for a task that writes nothing of its own.
pub fn leaf_role(plan: &Plan, id: &TaskId) -> Option<&'static str> {
    plan.touches(id)
        .iter()
        .find(|t| t.role.is_write() && !t.found)
        .map(|t| glyph_of(t.role))
}

/// A task's title, or the name of its main node when it has none.
/// `10:44` of `2026-12-01T10:44:00Z`.
fn clock(at: &str) -> &str {
    at.split_once('T')
        .map_or(at, |(_, time)| time.get(..5).unwrap_or(time))
}

pub fn title_of(plan: &Plan, id: &TaskId) -> String {
    let Some(node) = plan.task(id) else {
        return id.to_string();
    };
    if !node.file.title.is_empty() {
        return node.file.title.clone();
    }
    match plan.touches(id).iter().find(|t| t.role.is_write()) {
        Some(write) => short_name(&write.node),
        None => node.file.key.clone().unwrap_or_else(|| id.to_string()),
    }
}

/// The mark of a task: `+ ✎ ⊕ −` for a leaf that writes, `▣` for the top, `◇` for another parent, `◌` for a leaf with no write.
pub fn mark_of(plan: &Plan, task: &TaskId) -> &'static str {
    let write = plan
        .touches(task)
        .iter()
        .find(|t| t.role.is_write() && !t.found);
    match write {
        _ if !plan.children(task).is_empty() => {
            if plan.parent(task).is_none() {
                "▣"
            } else {
                "◇"
            }
        }
        Some(write) => glyph_of(write.role),
        None => "◌",
    }
}

/// The message of a commit point: its own words, or with `commit = true` the unit's title and the task's (`model/04` §6).
pub fn commit_message(plan: &Plan, task: &TaskId, mark: &CommitMark) -> String {
    match mark {
        CommitMark::Message(m) => m.clone(),
        CommitMark::Auto => match plan.work_of(task) {
            Some(unit) => format!("{}: {}", title_of(plan, &unit), title_of(plan, task)),
            None => title_of(plan, task),
        },
    }
}

/// The text of a task's `plan.md`, when it has one: what a brief reads *what the top is* from. Any other file is read as a document and is not special.
pub fn plan_words(notes: &dyn Notes, task: &TaskId) -> Option<String> {
    notes
        .task_files(task)
        .into_iter()
        .find(|f| f.name == super::docs::PLAN_FILE)
        .map(|f| f.text)
}

/// The first line of a text that has a word in it.
pub fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
}

fn source_label(source: &Source, plan: &Plan) -> (String, String) {
    match source {
        Source::Note(node) => (node.to_string(), format!("a note on {node}")),
        Source::Task { task, level } => {
            let title = title_of(plan, task);
            let because = match level {
                Level::Project => "the project task",
                Level::Above => "the task above",
                Level::Own => "this task",
            };
            (format!("this work: {title}"), because.to_string())
        }
    }
}

fn text_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect()
}

// ------------------------------------------------------------------------------------------------------------------ making it

/// The brief of one task. `None` for an id the plan does not have.
pub fn make(ctx: &Ctx, task: &TaskId) -> Option<Brief> {
    let plan = ctx.plan;
    let node = plan.task(task)?;
    let told = told::told(plan, task, ctx.notes);
    let leaf = plan.children(task).is_empty();
    let own_touches: Vec<&Touch> = plan
        .touches(task)
        .iter()
        .filter(|t| t.role.is_write() && !t.found)
        .collect();

    let head = Head {
        id: task.to_string(),
        number: plan.number(task).map(str::to_string),
        label: plan.label(task),
        title: title_of(plan, task),
        glyph: mark_of(plan, task).to_string(),
        kind: node.file.kind.clone(),
        shown: shown_of(ctx.computed, plan, task).to_string(),
        leaf,
    };

    let path = plan.path_to(task);
    let under = (path.len() > 1).then(|| {
        let top = &path[0];
        Under {
            path: path[..path.len() - 1]
                .iter()
                .map(|t| UnderStep {
                    id: t.to_string(),
                    label: plan.label(t),
                    title: title_of(plan, t),
                })
                .collect(),
            line: plan_words(ctx.notes, top).and_then(|p| first_line(&p)),
            project: plan.top() == Some(top),
        }
    });

    let write: Vec<Write> = if leaf {
        own_touches
            .iter()
            .map(|touch| write_part(ctx, task, touch, &told))
            .collect()
    } else {
        Vec::new()
    };

    let context: Vec<Context> = told
        .context
        .iter()
        .map(|c| {
            let (whereabouts, by) = whereabouts(ctx, task, &c.node);
            let says = by
                .as_deref()
                .filter(|_| whereabouts == "dropped")
                .map(dropped_words);
            Context {
                says,
                node: c.node.to_string(),
                why: c.why.clone(),
                whereabouts,
                by,
                notes: c.notes.clone(),
                command: format!("vnoc show {}", c.node),
            }
        })
        .collect();

    let check = told::check(plan, task).map(|held| held.value);
    let children = plan
        .children(task)
        .iter()
        .map(|c| {
            let (done, leaves) = ctx.computed.progress(c);
            Child {
                id: c.to_string(),
                label: plan.label(c),
                title: title_of(plan, c),
                shown: shown_of(ctx.computed, plan, c).to_string(),
                done,
                leaves,
            }
        })
        .collect();

    let due = due_line(plan, ctx.computed, task, ctx.today);
    Some(Brief {
        due,
        head,
        under,
        description: description_line(plan, task),
        assigned: told.assigned.clone().map(|held| Said::of(plan, held)),
        no_code: told
            .no_code
            .clone()
            .filter(|held| held.value)
            .map(|held| Said::of(plan, held)),
        review: told
            .review
            .clone()
            .filter(|held| held.value)
            .map(|held| Said::of(plan, held)),
        branch: told.branch.clone().map(|held| Said::of(plan, held)),
        experiment: told
            .experiment
            .clone()
            .filter(|held| held.value)
            .map(|held| Said::of(plan, held)),
        children_limit: children_line(plan, task),
        reviewers: told.reviewers.clone().map(|held| {
            Said::of(
                plan,
                Held {
                    value: reviewer_words(&held.value),
                    from: held.from,
                    kind: held.kind,
                },
            )
        }),
        instructions: told
            .instructions
            .iter()
            .map(|i| InstructionLine {
                text: i.text.clone(),
                kind: i.kind.clone(),
                from: i.from.as_ref().map(|id| from_of(plan, id)),
            })
            .collect(),
        sent_back: sent_back(ctx, task),
        handoff: handoff(ctx, task),
        proposed: proposed(ctx, task),
        since_planned: since_planned(ctx, task),
        write,
        context,
        leave: leaf.then(|| {
            let above = plan.parent(task).map_or(String::new(), |p| format!(" --under {p}"));
            format!("everything else. A node you find you must change is a leaf of its own: vnoc task add \"<title>\"{above} --changes <node>")
        }),
        check,
        waits: waits(ctx, task),
        meets: meets(ctx, task),
        children,
        rules: rules(plan, &told),
        skills: told
            .skills
            .iter()
            .map(|s| Skill {
                name: s.name.clone(),
                because: match &s.source {
                    Source::Note(node) => format!("from the rules of {node}"),
                    Source::Task { .. } => {
                        format!("from {}", source_label(&s.source, plan).1)
                    }
                },
            })
            .collect(),
        documents: documents(plan, &told, task),
        more: more(plan, task, leaf),
    })
}

/// What the brief and the panel say of a new file or folder that no task creates, after its path.
pub(super) const IMPLIED_SAYS: &str = "does not exist yet: create it if it is not there";

/// The paths of the files and folders that a write sits in, that do not exist, and that no leaf creates, the outermost first. No task makes them: the first leaf that writes
/// into one does (`model/02` §2).
pub(super) fn implied_paths(computed: &Computed, touch: &Touch) -> Vec<String> {
    let kind = touch
        .kind
        .clone()
        .unwrap_or_else(|| infer_kind(&touch.node));
    let tree = computed.tree();
    chain(&touch.node, &kind)
        .into_iter()
        .filter(|(at, k)| {
            matches!(k, Kind::File | Kind::Folder)
                && *at != touch.node
                && tree.ghost(at).is_some_and(|g| g.implied())
        })
        .map(|(at, _)| at.to_string())
        .collect()
}

/// The same, each said as the brief says it: the path in backticks, as text for a terminal and an agent. The panel draws the path as code and takes `implied_paths`.
pub(super) fn implied_of(computed: &Computed, touch: &Touch) -> Vec<String> {
    implied_paths(computed, touch)
        .into_iter()
        .map(|at| format!("`{at}` {IMPLIED_SAYS}"))
        .collect()
}

fn write_part(ctx: &Ctx, task: &TaskId, touch: &Touch, told: &Told) -> Write {
    let in_a_file = touch.node.name.is_some();
    let tree = ctx.computed.tree();
    let implied = implied_of(ctx.computed, touch);
    let file_is_implied = in_a_file && {
        let file = Address {
            path: touch.node.path.clone(),
            name: None,
        };
        tree.ghost(&file).is_some_and(|g| g.implied())
    };
    let _ = task;
    Write {
        role: touch.role.as_str().to_string(),
        node: touch.node.to_string(),
        notes: told
            .writes
            .iter()
            .find(|w| w.node == touch.node)
            .map(|w| w.notes.clone())
            .unwrap_or_default(),
        rest_of_file: (in_a_file && !file_is_implied).then(|| {
            format!(
                "rest of {}, as far as this needs (imports)",
                touch.node.path
            )
        }),
        implied,
    }
}

/// *here*, *planned* (with the leaf that makes it), or *nowhere*: [`GhostTree::stands`](super::ghost_tree::GhostTree::stands), in the brief's words.
pub fn whereabouts(ctx: &Ctx, task: &TaskId, node: &Address) -> (String, Option<String>) {
    match ctx.computed.tree().stands(ctx.plan, task, node) {
        Stands::Here => ("here".to_string(), None),
        Stands::Planned { creator, given } => (
            "planned".to_string(),
            creator.or(given).map(|t| ctx.plan.label(&t)),
        ),
        Stands::Dropped { creator } => ("dropped".to_string(), Some(ctx.plan.label(&creator))),
        Stands::Nowhere => ("nowhere".to_string(), None),
    }
}

fn waits(ctx: &Ctx, task: &TaskId) -> Vec<Wait> {
    let plan = ctx.plan;
    let mut out: Vec<Wait> = Vec::new();
    // one row for each task waited for, whatever the number of ways it is (a ghost, the order of the task, by hand): its nodes are added up
    for need in ctx.computed.unmet(task) {
        let nodes: Vec<String> = need.nodes.iter().map(ToString::to_string).collect();
        if let Some(have) = out.iter_mut().find(|w| w.on_id == need.on.as_str()) {
            for n in nodes {
                if !have.nodes.contains(&n) {
                    have.nodes.push(n);
                }
            }
            if have.why.is_none() {
                have.why = need.why.clone();
            }
            continue;
        }
        out.push(Wait {
            on: plan.label(&need.on),
            on_id: need.on.to_string(),
            nodes,
            why: need.why.clone(),
            held_by: ctx.computed.holder(plan, &need.on).map(str::to_string),
            shown: shown_of(ctx.computed, plan, &need.on).to_string(),
        });
    }
    out
}

/// What the leaves under the task meet outside it, one line for each meeting, in the order of the plan (`model/00` §5).
fn meets(ctx: &Ctx, task: &TaskId) -> Vec<MeetLine> {
    let plan = ctx.plan;
    let leaf = plan.children(task).is_empty();
    ctx.computed
        .meets_of(plan, task)
        .groups
        .into_iter()
        .flat_map(|g| g.with)
        .map(|m| MeetLine {
            with: plan.label(&m.other),
            with_id: m.other.to_string(),
            mine: (!leaf).then(|| plan.label(&m.mine)),
            node: m.node.to_string(),
            name: m.name.as_str().to_string(),
            words: m.name.words().to_string(),
        })
        .collect()
}

/// The proposals that wait on the task, so that a second session does not propose them again. A dropped task has none.
fn proposed(ctx: &Ctx, task: &TaskId) -> Vec<String> {
    let Some(log) = ctx.logs.get(task) else {
        return Vec::new();
    };
    if ctx.plan.state(task) == Some(Stored::Dropped) {
        return Vec::new();
    }
    turn::open_proposals(log)
        .into_iter()
        .map(|(_, answer)| new_words(answer))
        .collect()
}

/// The lines of the log that say what changed since the task was planned: a node it reads has another name.
fn since_planned(ctx: &Ctx, task: &TaskId) -> Vec<String> {
    let Some(log) = ctx.logs.get(task) else {
        return Vec::new();
    };
    log.records
        .iter()
        .filter_map(|r| match r {
            Record::Note(n) => n.text.strip_prefix("since planned: ").map(str::to_string),
            _ => None,
        })
        .collect()
}

/// The last `sent-back` of the log, while nothing has answered it: a later finish, a later change of state (an approval, a drop), or a pass ends it.
/// A refused proposal is also answered by the next proposal, or your yes to one.
fn sent_back(ctx: &Ctx, task: &TaskId) -> Option<SentBackLine> {
    let log = ctx.logs.get(task)?;
    let at = log
        .records
        .iter()
        .rposition(|r| matches!(r, Record::SentBack(_)))?;
    let Record::SentBack(s) = &log.records[at] else {
        return None;
    };
    let refused = log.records.iter().find_map(|r| match r {
        Record::Answer(a) if a.head.id == s.on && a.state == AnswerState::Proposed => Some(a),
        _ => None,
    });
    if log.records[at + 1..].iter().any(|r| {
        matches!(r, Record::State(_) | Record::Finish(_) | Record::Passed(_))
            || refused.is_some() && matches!(r, Record::Answer(_))
    }) {
        return None;
    }
    Some(SentBackLine {
        by: s.head.by.clone(),
        at: s.head.at.clone(),
        text: s.text.clone(),
        about: refused.map(new_words),
    })
}

/// What a proposal wants, the new words only: `title "Like a post"`.
fn new_words(answer: &super::log::Answer) -> String {
    let mut words = Vec::new();
    if let Some(address) = &answer.text {
        words.push(format!("name `{address}`"));
    }
    for (what, reword) in [
        ("title", &answer.title),
        ("description", &answer.description),
    ] {
        if let Some(r) = reword {
            words.push(format!("{what} \"{}\"", r.now));
        }
    }
    words.join(" · ")
}

/// The note a holder wrote when it let go. It is for whoever starts the task again, and stays until they write a note on it or it is finished.
fn handoff(ctx: &Ctx, task: &TaskId) -> Option<Handoff> {
    let log = ctx.logs.get(task)?;
    let at = log
        .records
        .iter()
        .rposition(|r| matches!(r, Record::Handoff(_)))?;
    let Record::Handoff(h) = &log.records[at] else {
        return None;
    };
    let after = &log.records[at + 1..];
    if after.iter().any(|r| matches!(r, Record::Finish(_))) {
        return None;
    }
    // where the next one began: a task taken over is in other hands at the note itself; else at the leaf's next start, or a parent's next claim
    let leaf = ctx.plan.children(task).is_empty();
    let began = match h.why {
        HandoffWhy::TakenOver => Some(0),
        _ => after.iter().position(|r| match r {
            Record::State(s) => s.to == Stored::Doing,
            Record::Claim(_) => !leaf,
            _ => false,
        }),
    };
    if let Some(since) = began.and_then(|at| after.get(at..)) {
        let starter = match since.first() {
            Some(Record::State(s)) => Some(s.head.by.as_str()),
            Some(Record::Claim(c)) => Some(c.who.as_str()),
            _ => None,
        };
        let holder = ctx.plan.holder_of(task).map(|(_, c)| c.who.as_str());
        let theirs =
            |by: &str| starter.is_some_and(|s| by == s) || holder.is_some_and(|who| wrote(by, who));
        if since
            .iter()
            .any(|r| matches!(r, Record::Note(n) if theirs(&n.head.by)))
        {
            return None;
        }
    }
    Some(Handoff {
        by: h.head.by.clone(),
        at: h.head.at.clone(),
        why: serde_json::to_value(h.why)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default(),
        next: h.next.clone(),
        tried: h.tried.clone(),
        watch_out: h.watch_out.clone(),
    })
}

fn rules(plan: &Plan, told: &Told) -> Rules {
    let mut left = RULE_LINES;
    let mut cut = false;
    let mut line_of = |rule: &told::Rule| -> RuleLine {
        let lines = text_lines(&rule.text);
        let (from, because) = source_label(&rule.source, plan);
        let because = match &rule.title {
            Some(title) => format!("{because}: {title}"),
            None => because,
        };
        let collapsed = cut || lines.len() > left;
        if collapsed {
            cut = true;
        } else {
            left -= lines.len();
        }
        RuleLine {
            from,
            because,
            title: rule.title.clone(),
            lines: if collapsed { Vec::new() } else { lines.clone() },
            collapsed,
        }
        .with_count(lines.len())
    };
    let code: Vec<RuleLine> = told.code_rules.iter().map(&mut line_of).collect();
    let lines = told
        .code_rules
        .iter()
        .map(|r| text_lines(&r.text).len())
        .sum();
    Rules { code, lines, cut }
}

impl RuleLine {
    /// A collapsed rule keeps its length as the one line it is.
    fn with_count(mut self, count: usize) -> RuleLine {
        if self.collapsed {
            self.lines = vec![format!("{count} lines")];
        }
        self
    }
}

/// The task's documents, as the brief tells them: the files it prints within [`DOCUMENT_LINES`] (its own first, then the ones marked `always` above it, the top first) and
/// what it only names.
fn documents(plan: &Plan, told: &Told, task: &TaskId) -> Documents {
    let mut left = DOCUMENT_LINES;
    let mut cut = false;
    let mut lines_in_all = 0;
    let (mut files, mut links) = (Vec::new(), Vec::new());
    for doc in &told.docs {
        let from = match &doc.source {
            Source::Task { task: t, .. } if t != task => Some(from_of(plan, t)),
            _ => None,
        };
        // a page for people is named and never printed, and it is not counted in the lines (`model/07` §4.4)
        if doc.page && !doc.missing {
            links.push(LinkLine {
                kind: if doc.file.is_some() { "file" } else { "path" }.to_string(),
                at: doc.file.clone().or_else(|| doc.path.clone()).unwrap_or_default(),
                page: true,
                why: doc.why.clone(),
                name: doc.name.clone(),
                from,
            });
            continue;
        }
        match (&doc.file, &doc.text) {
            (Some(file), Some(text)) => {
                let lines = text_lines(text);
                lines_in_all += lines.len();
                let collapsed = cut || lines.len() > left;
                if collapsed {
                    cut = true;
                } else {
                    left -= lines.len();
                }
                files.push(FileLine {
                    name: doc.called(),
                    file: file.clone(),
                    always: doc.always,
                    why: doc.why.clone(),
                    from,
                    count: lines.len(),
                    lines: if collapsed { Vec::new() } else { lines },
                    collapsed,
                    missing: false,
                });
            }
            (Some(file), None) if doc.missing && matches!(&doc.source, Source::Task { task: t, .. } if t == task) => files.push(FileLine {
                name: doc.called(),
                file: file.clone(),
                always: doc.always,
                why: doc.why.clone(),
                from,
                lines: Vec::new(),
                count: 0,
                collapsed: false,
                missing: true,
            }),
            (Some(file), _) => links.push(LinkLine {
                kind: "file".to_string(),
                at: file.clone(),
                page: false,
                why: doc.why.clone(),
                name: doc.name.clone(),
                from,
            }),
            (None, _) => links.push(LinkLine {
                kind: if doc.path.is_some() { "path" } else { "url" }.to_string(),
                at: doc.path.clone().or_else(|| doc.url.clone()).unwrap_or_default(),
                page: false,
                why: doc.why.clone(),
                name: doc.name.clone(),
                from,
            }),
        }
    }
    Documents {
        files,
        links,
        unknown: told.unknown_docs.clone(),
        lines: lines_in_all,
        cut,
    }
}

fn more(plan: &Plan, task: &TaskId, leaf: bool) -> Vec<String> {
    let id = task.to_string();
    let mut more = vec![format!(
        "vnoc task show {id} --log · --docs · --rules{}",
        if !plan.children(task).is_empty() {
            " · --prompt"
        } else {
            ""
        }
    )];
    if let Some(parent) = plan.parent(task) {
        more.push(format!("vnoc task show {parent}"));
    }
    if !leaf {
        more.push(format!("vnoc task outline {id}"));
    }
    more
}

// ------------------------------------------------------------------------------------------------------------------ the text

/// What a piece of text is painted as; the command line gives it a colour, a test gives none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    /// a part's name
    Dim,
    /// a task's title, a node
    Strong,
    /// something wrong
    Bad,
    /// something that waits for a person
    Warn,
}

/// How text is painted.
pub trait Style {
    fn paint(&self, tone: Tone, text: &str) -> String;
}

/// No colour.
pub struct Plain;

impl Style for Plain {
    fn paint(&self, _: Tone, text: &str) -> String {
        text.to_string()
    }
}

/// The part's name, then its lines under it, the first on the same row. A part's name is as wide as the widest, `CONTEXT`.
fn part(style: &dyn Style, out: &mut String, name: &str, lines: &[String]) {
    for (i, line) in lines.iter().enumerate() {
        let head = if i == 0 {
            style.paint(Tone::Dim, &format!("{name:<11}"))
        } else {
            " ".repeat(11)
        };
        let row = format!(" {head} {line}");
        out.push_str(row.trim_end());
        out.push('\n');
    }
}

/// Text in columns: each row's first cell is padded to the widest.
fn columns(rows: &[(String, String)]) -> Vec<String> {
    let width = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0);
    rows.iter()
        .map(|(a, b)| {
            let pad = " ".repeat(width - a.chars().count());
            format!("{a}{pad}  {b}").trim_end().to_string()
        })
        .collect()
}

/// The tasks above, from the top, as one line: `Add likes › 1.1 Store likes`.
pub fn under_line(under: &Under) -> String {
    under
        .path
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if i == 0 || s.label == s.id {
                s.title.clone()
            } else {
                format!("{} {}", s.label, s.title)
            }
        })
        .collect::<Vec<_>>()
        .join(" › ")
}

/// `2026-12-20, from Add likes · late`: the date as the brief's `due` line says it (the line's own word, `due`, comes before it).
pub fn due_text(due: &DueLine) -> String {
    let mut text = due.day.clone();
    if let Some(from) = &due.from {
        text += &format!(", from {from}");
    }
    if let Some(mark) = due.mark {
        text += &format!(" · {mark}");
    }
    text
}

/// The brief as text, laid out as `agents/02` §3 draws it.
pub fn print(brief: &Brief, style: &dyn Style) -> String {
    let mut out = String::new();
    let h = &brief.head;
    let name = match &h.number {
        Some(n) => n.clone(),
        None if h.leaf => h.label.clone(),
        None => h.label.clone(),
    };
    let mut right = vec![format!("id {}", h.id)];
    if let Some(kind) = &h.kind {
        right.push(kind.clone());
    }
    right.push(h.shown.clone());
    let left = format!(" {name}  {} {}", h.glyph, h.title);
    let pad = 52usize.saturating_sub(left.chars().count()).max(2);
    out.push_str(&format!(
        "{}{}{}\n",
        style.paint(Tone::Strong, &left),
        " ".repeat(pad),
        style.paint(Tone::Dim, &right.join(" · "))
    ));

    if let Some(under) = &brief.under {
        out.push_str(&format!(
            " {}  {}\n",
            style.paint(Tone::Dim, "under"),
            under_line(under)
        ));
        if let Some(line) = &under.line {
            out.push_str(&format!("        {line}\n"));
        }
    }
    if let Some(due) = &brief.due {
        out.push_str(&format!(
            " {} {}\n",
            style.paint(Tone::Dim, "due"),
            due_text(due)
        ));
    }
    if let Some(who) = &brief.assigned {
        out.push_str(&format!(
            " {} {}{}\n",
            style.paint(Tone::Dim, "assigned"),
            who.value,
            who.because()
        ));
    }
    if let Some(no_code) = &brief.no_code {
        out.push_str(&format!(
            " {}{}\n",
            style.paint(Tone::Dim, "no-code"),
            no_code.because()
        ));
    }
    if let Some(review) = &brief.review {
        out.push_str(&format!(
            " {}{}\n",
            style.paint(Tone::Dim, "review"),
            review.because()
        ));
    }
    if let Some(branch) = &brief.branch {
        out.push_str(&format!(
            " {} {}{}\n",
            style.paint(Tone::Dim, "branch"),
            branch.value,
            branch.because()
        ));
    }
    if let Some(experiment) = &brief.experiment {
        out.push_str(&format!(
            " {}{}\n",
            style.paint(Tone::Dim, "experiment"),
            experiment.because()
        ));
    }
    if let Some(children) = &brief.children_limit {
        out.push_str(&format!(
            " {} {}{}\n",
            style.paint(Tone::Dim, "children"),
            children.value,
            children.because()
        ));
    }
    if let Some(reviewers) = &brief.reviewers {
        out.push_str(&format!(
            " {} {}{}\n",
            style.paint(Tone::Dim, "reviewers"),
            if reviewers.value.is_empty() { "none".to_string() } else { reviewers.value.join(", ") },
            reviewers.because()
        ));
    }
    for words in &brief.proposed {
        out.push_str(&format!(
            " {} {words}\n",
            style.paint(Tone::Dim, "proposed:")
        ));
    }
    out.push('\n');
    for p in parts(brief) {
        part(style, &mut out, &p.name, &p.lines);
    }
    out
}

/// One part of a brief as the text lays it out: its name (`SENT BACK`, `WRITE`, `CHECK`, …) and its lines. A part with no line is not there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Part {
    pub name: String,
    pub lines: Vec<String>,
}

/// `INSTRUCTIONS`: what the kinds on the way up say to do, each with its source.
pub const INSTRUCTIONS_PART: &str = "INSTRUCTIONS";
/// `DOCUMENTS`: the task's files, and what it is told of the ones above it.
pub const DOCUMENTS_PART: &str = "DOCUMENTS";
/// `UNDER IT`: a parent's children, one line each; the panel draws them as rows.
pub const UNDER_PART: &str = "UNDER IT";

fn put<L: AsRef<[String]>>(parts: &mut Vec<Part>, name: &str, lines: L) {
    let lines = lines.as_ref();
    if !lines.is_empty() {
        parts.push(Part {
            name: name.to_string(),
            lines: lines.to_vec(),
        });
    }
}

/// The parts of the brief in the order the text lays them out, each with its lines as the text has them. [`print`] is the head and these.
pub fn parts(brief: &Brief) -> Vec<Part> {
    let mut all: Vec<Part> = Vec::new();

    if let Some(sent) = &brief.sent_back {
        put(
            &mut all,
            "SENT BACK",
            &[format!(
                "by {} {} · \"{}\"{}",
                sent.by,
                clock(&sent.at),
                sent.text,
                sent.about
                    .as_ref()
                    .map_or(String::new(), |a| format!(" · refused: {a}"))
            )],
        );
    }

    if let Some(handoff) = &brief.handoff {
        let mut parts = Vec::new();
        if let Some(next) = &handoff.next {
            parts.push(format!("next: {next}"));
        }
        if let Some(tried) = &handoff.tried {
            parts.push(format!("tried: {tried}"));
        }
        if let Some(watch) = &handoff.watch_out {
            parts.push(format!("watch out: {watch}"));
        }
        if parts.is_empty() {
            parts.push(format!("no words from {}", handoff.by));
        }
        parts.push(format!("{} {} · {}", handoff.why, handoff.by, handoff.at));
        put(&mut all, "HANDOFF", &[parts.join(" · ")]);
    }

    if !brief.since_planned.is_empty() {
        put(
            &mut all,
            "RENAMED",
            brief
                .since_planned
                .iter()
                .map(|l| format!("since planned: {l}"))
                .collect::<Vec<_>>(),
        );
    }

    // a task that writes says its description on its WRITE line; any other says it here
    if brief.write.is_empty()
        && let Some(d) = &brief.description
    {
        put(&mut all, "DESCRIPTION", &[d.said()]);
    }

    if !brief.instructions.is_empty() {
        put(
            &mut all,
            INSTRUCTIONS_PART,
            brief.instructions.iter().map(InstructionLine::said).collect::<Vec<_>>(),
        );
    }

    if !brief.write.is_empty() {
        let mut lines = Vec::new();
        for w in &brief.write {
            let glyph = match w.role.as_str() {
                "creates" => "+",
                "changes" => "✎",
                "adds" => "⊕",
                "removes" => "−",
                _ => "·",
            };
            let said = brief
                .description
                .as_ref()
                .map(DescriptionLine::said)
                .unwrap_or_default();
            lines.push(format!("{glyph} {}     {said}", w.node));
            if !w.notes.is_empty() {
                lines.push(format!(
                    "    notes: {}     vnoc show {}",
                    w.notes
                        .iter()
                        .map(|n| format!("\"{n}\""))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    w.node
                ));
            }
            if let Some(rest) = &w.rest_of_file {
                lines.push(format!("+ {rest}"));
            }
            for implied in &w.implied {
                lines.push(format!("+ {implied}"));
            }
        }
        put(&mut all, "WRITE", &lines);
    }

    if !brief.context.is_empty() {
        let mut lines = Vec::new();
        for c in &brief.context {
            let place = match (c.whereabouts.as_str(), &c.by) {
                ("dropped", _) => c.says.clone().unwrap_or_default(),
                ("planned", Some(by)) => format!("planned · created by {by}"),
                ("planned", None) => "planned".to_string(),
                (other, _) => other.to_string(),
            };
            lines.push(format!(
                "· {}     {} · {place}",
                c.node,
                c.why.clone().unwrap_or_default()
            ));
            if !c.notes.is_empty() {
                lines.push(format!(
                    "      notes: {}     {}",
                    c.notes
                        .iter()
                        .map(|n| format!("\"{n}\""))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    c.command
                ));
            }
        }
        put(&mut all, "CONTEXT", &lines);
    }

    if !brief.waits.is_empty() {
        let mut rows = Vec::new();
        for w in &brief.waits {
            let who = match &w.held_by {
                Some(who) => format!("{} has it, {}", who, w.shown),
                None => format!("{}, nobody has it", w.shown),
            };
            let what = if w.nodes.is_empty() {
                w.why.clone().unwrap_or_default()
            } else {
                w.nodes.join(" · ")
            };
            rows.push((w.on.to_string(), format!("{what}  ({who})")));
        }
        put(&mut all, "WAITS FOR", columns(&rows));
    }

    if !brief.meets.is_empty() {
        let rows: Vec<(String, String)> = brief
            .meets
            .iter()
            .map(|m| {
                let who = match &m.mine {
                    Some(mine) => format!("{mine} ~ {}", m.with),
                    None => m.with.clone(),
                };
                (who, format!("{} · {}", m.node, m.name))
            })
            .collect();
        put(&mut all, "MEETS", columns(&rows));
    }

    if !brief.children.is_empty() {
        let rows: Vec<(String, String)> = brief
            .children
            .iter()
            .map(|c| {
                (
                    format!("{} {}", c.label, c.title),
                    format!("{} · {} of {}", c.shown, c.done, c.leaves),
                )
            })
            .collect();
        put(&mut all, "UNDER IT", columns(&rows));
    }

    if let Some(leave) = &brief.leave {
        put(&mut all, "LEAVE", std::slice::from_ref(leave));
    }
    if let Some(check) = &brief.check {
        put(&mut all, "CHECK", std::slice::from_ref(check));
    }

    // what it is told
    if !brief.rules.code.is_empty() {
        let mut lines = Vec::new();
        for rule in &brief.rules.code {
            if rule.collapsed {
                lines.push(format!(
                    "{}   {} · vnoc task show {} --rules   ← {}",
                    rule.from,
                    rule.lines.first().map_or("", String::as_str),
                    brief.head.id,
                    rule.because
                ));
                continue;
            }
            let last = rule.lines.len().saturating_sub(1);
            for (i, line) in rule.lines.iter().enumerate() {
                let from = if i == 0 { rule.from.as_str() } else { "" };
                let because = if i == last {
                    format!("   ← {}", rule.because)
                } else {
                    String::new()
                };
                lines.push(format!("{from:<24}  {line}{because}"));
            }
        }
        put(&mut all, "RULES", &lines);
    }
    if !brief.skills.is_empty() {
        let rows: Vec<(String, String)> = brief
            .skills
            .iter()
            .map(|s| (s.name.clone(), s.because.clone()))
            .collect();
        put(&mut all, "SKILLS", columns(&rows));
    }
    let docs = &brief.documents;
    if !docs.files.is_empty() || !docs.links.is_empty() || !docs.unknown.is_empty() {
        let mut lines = Vec::new();
        let because = |from: &Option<DescriptionFrom>, extra: &[String]| -> String {
            let mut words = vec![match from {
                None => "this task".to_string(),
                Some(from) => format!("from {}", from.at()),
            }];
            words.extend(extra.iter().cloned());
            words.join(" · ")
        };
        for file in &docs.files {
            let extra: Vec<String> = [file.always.then(|| "always".to_string()), file.why.clone()]
                .into_iter()
                .flatten()
                .collect();
            let because = because(&file.from, &extra);
            if file.missing {
                lines.push(format!("{:<24}  (not in the task's folder)   ← {because}", file.name));
            } else if file.collapsed {
                lines.push(format!(
                    "{:<24}  {} lines · vnoc task show {} --docs   ← {because}",
                    file.name, file.count, brief.head.id
                ));
            } else if file.lines.is_empty() {
                lines.push(format!("{:<24}  (empty)   ← {because}", file.name));
            } else {
                let last = file.lines.len() - 1;
                for (i, line) in file.lines.iter().enumerate() {
                    let name = if i == 0 { file.name.as_str() } else { "" };
                    let arrow = if i == last { format!("   ← {because}") } else { String::new() };
                    lines.push(format!("{name:<24}  {line}{arrow}"));
                }
            }
        }
        let rows: Vec<(String, String)> = docs
            .links
            .iter()
            .map(|d| {
                // a page says what it is first: it is the one thing a brief names that a person reads on screen
                let extra: Vec<String> = d.page.then(|| PAGE_WORDS.to_string()).into_iter().chain(d.why.iter().cloned()).collect();
                (d.at.clone(), format!("{}   ← {}", extra.join(" · "), because(&d.from, &[])).trim_start().to_string())
            })
            .chain(docs.unknown.iter().map(|name| {
                (
                    format!("docs = \"{name}\""),
                    "no task above has a document of that name".to_string(),
                )
            }))
            .collect();
        lines.extend(columns(&rows));
        put(&mut all, DOCUMENTS_PART, &lines);
    }

    put(&mut all, "MORE", &brief.more);
    all
}

// ------------------------------------------------------------------------------------------------------------------ a parent, as a prompt

/// A task with tasks under it as a prompt to paste (`show <id> --prompt`): the files to read, what to build, the check, the commit message, the rules. Plain text.
pub fn prompt(ctx: &Ctx, step: &TaskId) -> Option<String> {
    let plan = ctx.plan;
    plan.task(step)?;
    let told_of: Vec<(TaskId, Told)> = leaves_under(plan, step)
        .into_iter()
        .map(|l| (l.clone(), told::told(plan, &l, ctx.notes)))
        .collect();
    let mut out = String::new();
    let work = plan.work_of(step);
    out.push_str(&format!(
        "You are implementing {} of the plan \"{}\".\n",
        title_of(plan, step),
        work.as_ref().map_or(String::new(), |u| title_of(plan, u))
    ));
    if let Some(text) = plan_words(ctx.notes, step).and_then(|p| first_line(&p)) {
        out.push_str(&format!("{text}\n"));
    }

    // the files to read: each leaf's reads, once
    // a node that a leaf of the step makes is not one to read first: it is built here
    let made_here: Vec<&Address> = told_of
        .iter()
        .flat_map(|(leaf, _)| plan.touches(leaf))
        .filter(|t| t.role == Role::Creates)
        .map(|t| &t.node)
        .collect();
    let mut reads: Vec<(String, Option<String>)> = Vec::new();
    for (leaf, _) in &told_of {
        for t in plan
            .touches(leaf)
            .iter()
            .filter(|t| t.role == Role::Reads && !made_here.contains(&&t.node))
        {
            let node = t.node.to_string();
            if !reads.iter().any(|(n, _)| *n == node) {
                reads.push((node, t.why.clone()));
            }
        }
    }
    if !reads.is_empty() {
        out.push_str("\nRead first:\n");
        for (node, why) in &reads {
            match why {
                Some(why) => out.push_str(&format!("- {node}: {why}\n")),
                None => out.push_str(&format!("- {node}\n")),
            }
        }
    }

    out.push_str("\nBuild, in this order:\n");
    let mut n = 0;
    for (leaf, _) in &told_of {
        for t in plan
            .touches(leaf)
            .iter()
            .filter(|t| t.role.is_write() && !t.found)
        {
            n += 1;
            out.push_str(&format!(
                "{n}. {} {}: {}\n",
                t.role.as_str(),
                t.node,
                description_line(plan, leaf)
                    .map(|d| d.said())
                    .unwrap_or_default()
            ));
        }
    }

    let checks: Vec<String> = std::iter::once(step)
        .chain(told_of.iter().map(|(l, _)| l))
        .filter_map(|t| told::check(plan, t).map(|held| held.value))
        .collect();
    if !checks.is_empty() {
        out.push_str("\nCheck:\n");
        for c in checks {
            out.push_str(&format!("- {c}\n"));
        }
    }

    if let Some(held) = told::commit(plan, step) {
        out.push_str(&format!(
            "\nCommit with: {}\n",
            commit_message(plan, step, &held.value)
        ));
    }

    // the rules, once each: the code's
    let mut rules: Vec<(String, Vec<String>)> = Vec::new();
    for rule in told_of.iter().flat_map(|(_, t)| t.code_rules.iter()) {
        let (from, _) = source_label(&rule.source, plan);
        if !rules
            .iter()
            .any(|(f, l)| *f == from && *l == text_lines(&rule.text))
        {
            rules.push((from, text_lines(&rule.text)));
        }
    }
    if !rules.is_empty() {
        out.push_str("\nRules:\n");
        for (from, lines) in rules {
            out.push_str(&format!("- {from}\n"));
            for line in lines {
                out.push_str(&format!("  {line}\n"));
            }
        }
    }

    // the documents of the step: its own files and the ones marked `always` above it, whole; what is only named after them
    let step_told = told::told(plan, step, ctx.notes);
    let (mut files, mut named) = (Vec::new(), Vec::new());
    for doc in &step_told.docs {
        let from = match &doc.source {
            Source::Task { task, .. } if task != step => format!(" (from {})", from_of(plan, task).at()),
            _ => String::new(),
        };
        match &doc.text {
            Some(text) => files.push((format!("{}{from}", doc.called()), text_lines(text))),
            None if doc.file.is_none() || !doc.missing => named.push(match (doc.page, doc.why.as_deref()) {
                (true, Some(why)) => format!("- {}{from}: {PAGE_WORDS} · {why}\n", doc.called()),
                (true, None) => format!("- {}{from}: {PAGE_WORDS}\n", doc.called()),
                (false, Some(why)) => format!("- {}{from}: {why}\n", doc.called()),
                (false, None) => format!("- {}{from}\n", doc.called()),
            }),
            None => {}
        }
    }
    if !files.is_empty() || !named.is_empty() {
        out.push_str("\nDocuments:\n");
        for (name, lines) in files {
            out.push_str(&format!("- {name}\n"));
            for line in lines {
                out.push_str(&format!("  {line}\n"));
            }
        }
        for line in named {
            out.push_str(&line);
        }
    }
    Some(out)
}

/// The leaves under a task, in the order of the plan.
fn leaves_under(plan: &Plan, task: &TaskId) -> Vec<TaskId> {
    let path = plan.path_to(task);
    plan.leaf_ids()
        .into_iter()
        .filter(|l| plan.path_to(l).starts_with(&path))
        .collect()
}

// ------------------------------------------------------------------------------------------------------------------ the outline

/// One row of `vnoc task outline`: a task, where it is in the tree, and its state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutlineRow {
    /// 0 for the first row
    pub depth: usize,
    /// for each level down to this row, whether it is the last of its siblings (what draws `├──` and `└──`)
    pub last: Vec<bool>,
    pub id: String,
    pub number: Option<String>,
    pub key: Option<String>,
    pub title: String,
    pub glyph: String,
    pub shown: String,
    pub done: usize,
    pub leaves: usize,
    /// with `--nodes`: a leaf's write
    pub node: Option<OutlineNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutlineNode {
    pub role: String,
    pub node: String,
    /// planned and not in the code
    pub ghost: bool,
}

/// The tree from `from` (or from every top) down, `depth` levels below the first row at most.
pub fn outline(
    ctx: &Ctx,
    from: Option<&TaskId>,
    depth: Option<usize>,
    nodes: bool,
) -> Vec<OutlineRow> {
    let plan = ctx.plan;
    let tops: Vec<TaskId> = match from {
        Some(id) => vec![id.clone()],
        None => plan
            .roots()
            .iter()
            .chain(plan.unplaced())
            .cloned()
            .collect(),
    };
    let mut rows = Vec::new();
    let count = tops.len();
    for (i, top) in tops.iter().enumerate() {
        walk_outline(ctx, top, 0, vec![i + 1 == count], depth, nodes, &mut rows);
    }
    rows
}

fn walk_outline(
    ctx: &Ctx,
    id: &TaskId,
    level: usize,
    last: Vec<bool>,
    depth: Option<usize>,
    nodes: bool,
    rows: &mut Vec<OutlineRow>,
) {
    let plan = ctx.plan;
    let Some(node) = plan.task(id) else { return };
    let leaf = plan.children(id).is_empty();
    let write = plan
        .touches(id)
        .iter()
        .find(|t| t.role.is_write() && !t.found);
    let (done, leaves) = ctx.computed.progress(id);
    rows.push(OutlineRow {
        depth: level,
        last: last.clone(),
        id: id.to_string(),
        number: plan.number(id).map(str::to_string),
        key: node.file.key.clone(),
        title: title_of(plan, id),
        glyph: match write {
            Some(w) if leaf => glyph_of(w.role).to_string(),
            _ if leaf => "◌".to_string(),
            _ if plan.parent(id).is_none() => "▣".to_string(),
            _ => "◇".to_string(),
        },
        shown: shown_of(ctx.computed, plan, id).to_string(),
        done,
        leaves,
        node: write.filter(|_| nodes && leaf).map(|w| OutlineNode {
            role: w.role.as_str().to_string(),
            node: w.node.to_string(),
            ghost: !matches!(
                ctx.computed.tree().find(&w.node, w.id.as_ref()),
                Presence::Here(_)
            ),
        }),
    });
    if depth.is_some_and(|d| level >= d) {
        return;
    }
    let children = plan.children(id);
    for (i, child) in children.iter().enumerate() {
        let mut below = last.clone();
        below.push(i + 1 == children.len());
        walk_outline(ctx, child, level + 1, below, depth, nodes, rows);
    }
}

/// The outline as text: the tree drawn with `├──`, each row with its number, its words, its key and its state.
pub fn print_outline(rows: &[OutlineRow], style: &dyn Style) -> String {
    let mut lines: Vec<(String, String, String)> = Vec::new();
    for row in rows {
        let mut tree = String::new();
        if row.depth > 0 {
            for last in &row.last[1..row.last.len() - 1] {
                tree.push_str(if *last { "    " } else { "│   " });
            }
            tree.push_str(if row.last[row.last.len() - 1] {
                "└── "
            } else {
                "├── "
            });
        }
        let number = row.number.clone().unwrap_or_default();
        let left = if number.is_empty() {
            format!("{tree}{} {}", row.glyph, row.title)
        } else {
            format!("{tree}{number} {} {}", row.glyph, row.title)
        };
        let mut right = Vec::new();
        if let Some(key) = &row.key {
            right.push(format!("[{key}]"));
        }
        right.push(if row.leaves > 1 || row.depth == 0 && row.leaves > 0 {
            format!("{} · {} of {}", row.shown, row.done, row.leaves)
        } else {
            row.shown.clone()
        });
        let node = row.node.as_ref().map_or(String::new(), |n| {
            let glyph = match n.role.as_str() {
                "creates" => "+",
                "changes" => "✎",
                "adds" => "⊕",
                "removes" => "−",
                _ => "·",
            };
            format!("{}{glyph} {}", if n.ghost { "┄ " } else { "" }, n.node)
        });
        lines.push((left, right.join(" "), node));
    }
    let width = lines.iter().map(|l| l.0.chars().count()).max().unwrap_or(0);
    let state_width = lines.iter().map(|l| l.1.chars().count()).max().unwrap_or(0);
    let mut out = String::new();
    for (left, right, node) in lines {
        let pad = " ".repeat(width - left.chars().count());
        let right_pad = " ".repeat(state_width - right.chars().count());
        let tail = if node.is_empty() {
            String::new()
        } else {
            format!("  {node}")
        };
        let line = format!(
            "{}{pad}  {}{right_pad}{tail}",
            style.paint(Tone::Strong, &left),
            style.paint(Tone::Dim, &right)
        );
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::compute::compute;
    use super::super::testplan::{Rows, T};
    use super::super::told::{ListNotes, Note};
    use super::*;

    fn lines(n: usize, word: &str) -> String {
        (1..=n).map(|i| format!("{word} {i}\n")).collect()
    }

    fn brief_with(notes: &ListNotes, rules: &[(&TaskId, String)]) -> Brief {
        let _ = rules;
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let whole = r.group(&top, "Likes");
        let leaf = r.leaf(
            &whole,
            "todo",
            &[T::changes("blog/models/post.py::Post", "a field likes")],
        );
        let plan = r.plan();
        let code = ListCode::parse("blog/models/post.py::Post");
        let computed = compute(&plan, &code);
        let logs = BTreeMap::new();
        let ctx = Ctx {
            plan: &plan,
            computed: &computed,
            code: &code,
            notes,
            logs: &logs,
            today: Day::parse("2026-12-01").unwrap(),
        };
        make(&ctx, &leaf).unwrap()
    }

    /// A top, a task with a description of its own and numbered `1`, a part under it numbered `1.1` with none, and under that two leaves: one with a
    /// description of its own, one with none. Gives each brief as text.
    fn described_briefs() -> (String, String, String) {
        let mut r = Rows::new();
        let top = r.raw(
            None,
            None,
            "title = \"Minicart\"\ndescription = \"a small shop\"\n",
            &[],
        );
        let whole = r.raw(
            Some(&top),
            None,
            "title = \"Add likes\"\ndescription = \"people can like a post\"\n",
            &[],
        );
        let part = r.group(&whole, "Store likes");
        let own = r.leaf(
            &part,
            "todo",
            &[T::changes(
                "blog/models/post.py::Post",
                "a field that counts the likes",
            )],
        );
        let from_above = r.raw(
            Some(&part),
            None,
            "state = \"todo\"\n",
            &[T::adds("blog/models/post.py::Post", "")],
        );
        let plan = r.plan();
        let code = ListCode::parse("blog/models/post.py::Post");
        let computed = compute(&plan, &code);
        let logs = BTreeMap::new();
        let notes = ListNotes::new();
        let ctx = Ctx {
            plan: &plan,
            computed: &computed,
            code: &code,
            notes: &notes,
            logs: &logs,
            today: Day::parse("2026-12-01").unwrap(),
        };
        let text = |id: &TaskId| print(&make(&ctx, id).unwrap(), &Plain);
        (text(&own), text(&from_above), text(&part))
    }

    #[test]
    fn the_write_line_says_the_description_and_a_description_from_above_ends_with_where_it_is_from()
    {
        let (own, from_above, part) = described_briefs();
        // its own: the line, and nothing after it
        assert!(
            own.contains("✎ blog/models/post.py::Post     a field that counts the likes\n"),
            "{own}"
        );
        assert!(!own.contains("(from"), "{own}");
        // none of its own: the nearest above, and its number and title
        assert!(
            from_above.contains(
                "⊕ blog/models/post.py::Post     people can like a post (from 1 Add likes)"
            ),
            "{from_above}"
        );
        // a task that writes nothing says it on a line of its own, after the head; here from the task
        assert!(
            part.contains("DESCRIPTION")
                && part.contains("people can like a post (from 1 Add likes)"),
            "{part}"
        );
        assert!(!part.contains("WRITE"), "{part}");
    }

    #[test]
    fn the_brief_as_data_has_the_description_and_where_it_is_from() {
        let mut r = Rows::new();
        let top = r.raw(
            None,
            None,
            "title = \"Minicart\"\ndescription = \"a small shop\"\n",
            &[],
        );
        let leaf = r.raw(
            Some(&top),
            None,
            "state = \"todo\"\n",
            &[T::changes("blog/models/post.py::Post", "")],
        );
        let plan = r.plan();
        let code = ListCode::parse("blog/models/post.py::Post");
        let computed = compute(&plan, &code);
        let (logs, notes) = (BTreeMap::new(), ListNotes::new());
        let ctx = Ctx {
            plan: &plan,
            computed: &computed,
            code: &code,
            notes: &notes,
            logs: &logs,
            today: Day::parse("2026-12-01").unwrap(),
        };
        let brief = make(&ctx, &leaf).unwrap();
        let d = brief.description.expect("the top's, from above");
        assert_eq!(d.text, "a small shop");
        let from = d.from.expect("it says where it is from");
        assert_eq!(
            (from.id.as_str(), from.title.as_str()),
            (top.as_str(), "Minicart")
        );
        assert_eq!(from.number, None, "a top has no number");
        assert_eq!(from.words(), "(from Minicart)");
        let json = serde_json::to_value(make(&ctx, &top).unwrap()).unwrap();
        assert_eq!(json["description"]["text"], "a small shop");
        assert!(json["description"]["from"].is_null(), "its own");
    }

    /// The brief, as data, of the leaf three levels under the top of a plan whose tasks have the documents the test gives: `top` and `part` and `leaf` are the lines of their `task.toml`
    /// after the title, and `files` are the files of each task's folder (by position: top, part, leaf).
    fn documents_brief(lines: [&str; 3], files: [&[(&str, String)]; 3]) -> Brief {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let part = r.group(&top, "Add likes");
        let mid = r.group(&part, "Store likes");
        let leaf = r.leaf_with(&mid, "todo", lines[2], &[T::changes("blog/models/post.py::Post", "a field likes")]);
        for (task, text) in [&top, &part].into_iter().zip(lines) {
            if !text.is_empty() {
                r.also(task, text);
            }
        }
        let plan = r.plan();
        let mut notes = ListNotes::new();
        for (task, set) in [&top, &part, &leaf].into_iter().zip(files) {
            for (name, text) in set {
                notes = notes.file(task, name, text);
            }
        }
        let code = ListCode::parse("blog/models/post.py::Post");
        let computed = compute(&plan, &code);
        let logs = BTreeMap::new();
        let ctx = Ctx {
            plan: &plan,
            computed: &computed,
            code: &code,
            notes: &notes,
            logs: &logs,
            today: Day::parse("2026-12-01").unwrap(),
        };
        make(&ctx, &leaf).unwrap()
    }

    #[test]
    fn a_task_with_a_spec_and_notes_shows_both_by_name_and_a_file_marked_always_on_the_top_reaches_a_leaf_three_levels_down_with_its_source() {
        let always = "[[doc]]\nfile = \"conventions.md\"\nalways = true\n";
        let brief = documents_brief(
            [always, "", ""],
            [
                &[("conventions.md", "stage files by path".to_string()), ("ideas.md", "not told: not always".to_string())],
                &[],
                &[("spec.md", "the spec\nof two lines".to_string()), ("notes.md", "a note".to_string()), ("plan.md", "the words".to_string())],
            ],
        );
        let names: Vec<&str> = brief.documents.files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["plan.md", "notes.md", "spec.md", "conventions.md"], "its own first, plan.md before the others; then the top's always");
        let rules = &brief.documents.files[3];
        assert_eq!(rules.lines, ["stage files by path"]);
        let from = rules.from.as_ref().expect("the source is named");
        assert_eq!((from.title.as_str(), from.number.as_deref()), ("Miniblog", None));
        assert!(brief.documents.files[0].from.is_none(), "its own: from nobody");
        let text = print(&brief, &Plain);
        assert!(text.contains(" DOCUMENTS   plan.md"), "{text}");
        assert!(text.contains("the spec\n"), "{text}");
        assert!(text.contains("of two lines   ← this task"), "{text}");
        assert!(text.contains("stage files by path   ← from Miniblog"), "{text}");
        assert!(!text.contains("PLAN") && !text.contains("not told"), "{text}");
        // as data
        let json = serde_json::to_value(&brief).unwrap();
        assert_eq!(json["documents"]["files"][3]["from"]["title"], "Miniblog");
    }

    #[test]
    fn a_task_with_one_file_and_nothing_else_works_and_a_task_with_none_has_no_part() {
        let one = documents_brief(["", "", ""], [&[], &[], &[("whatever.md", "one file, any name".to_string())]]);
        assert_eq!(one.documents.files.len(), 1);
        assert!(print(&one, &Plain).contains("whatever.md"));
        let none = documents_brief(["", "", ""], [&[], &[], &[]]);
        assert_eq!(none.documents, Documents { files: vec![], links: vec![], unknown: vec![], lines: 0, cut: false });
        assert!(!print(&none, &Plain).contains("DOCUMENTS"));
    }

    #[test]
    fn documents_up_to_forty_lines_are_in_full_and_past_them_each_file_is_named_with_its_length_and_the_command() {
        let always = "[[doc]]\nfile = \"rules.md\"\nalways = true\n";
        let own = lines(30, "a");
        let big = lines(11, "b");
        let brief = documents_brief(
            [always, "", ""],
            [&[("rules.md", big.clone())], &[], &[("spec.md", own.clone()), ("notes.md", "a line".to_string())]],
        );
        // its own first: `notes.md` (1) and `spec.md` (30) fit, 31 lines; the top's 11 do not (42 in all)
        assert_eq!(brief.documents.lines, 42);
        assert!(brief.documents.cut);
        let seen: Vec<(&str, bool)> = brief.documents.files.iter().map(|f| (f.name.as_str(), f.collapsed)).collect();
        assert_eq!(seen, [("notes.md", false), ("spec.md", false), ("rules.md", true)]);
        assert_eq!(brief.documents.files[2].count, 11);
        let text = print(&brief, &Plain);
        assert!(text.contains(&format!("{:<24}  11 lines · vnoc task show ", "rules.md")), "{text}");
        assert!(text.contains("--docs   ← from Miniblog · always"), "{text}");
        // forty lines exactly is in full
        let exact = documents_brief(["", "", ""], [&[], &[], &[("spec.md", lines(40, "a"))]]);
        assert!(!exact.documents.cut && !exact.documents.files[0].collapsed);
        // the rule notes have a limit of their own: forty lines of documents do not use it up
        assert_eq!(exact.rules.lines, 0);
    }

    #[test]
    fn a_page_is_named_with_its_source_and_never_printed_and_it_is_not_counted_in_the_forty_lines_and_always_reaches_below() {
        let secret = "<script>alert('NEVER PRINTED')</script><p>the path of a like</p>";
        // not always: its own page is named, the leaf's, and the one above that is not always is not in the brief at all
        let brief = documents_brief(
            ["", "", ""],
            [&[("map.html", secret.to_string())], &[], &[("likes-flow.html", secret.to_string()), ("spec.md", lines(40, "a"))]],
        );
        assert_eq!(brief.documents.files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["spec.md"]);
        assert!(!brief.documents.cut && brief.documents.lines == 40, "the page is no line of the forty: {:?}", brief.documents);
        let links: Vec<(&str, &str, bool)> = brief.documents.links.iter().map(|l| (l.kind.as_str(), l.at.as_str(), l.page)).collect();
        assert_eq!(links, [("file", "likes-flow.html", true)]);
        let text = print(&brief, &Plain);
        assert!(text.contains(&format!("likes-flow.html  {PAGE_WORDS}   ← this task")), "{text}");
        assert!(!text.contains("NEVER PRINTED") && !text.contains("the path of a like"), "{text}");
        // marked `always` on the top, it reaches the leaf three levels down, with its source, and still none of it is printed
        let always = "[[doc]]\nfile = \"map.html\"\nalways = true\nwhy = \"the whole flow\"\n";
        let brief = documents_brief([always, "", ""], [&[("map.html", secret.to_string())], &[], &[]]);
        assert!(brief.documents.files.is_empty());
        assert_eq!(brief.documents.links.len(), 1);
        let text = print(&brief, &Plain);
        assert!(text.contains(&format!("map.html  {PAGE_WORDS} · the whole flow   ← from Miniblog")), "{text}");
        assert!(!text.contains("NEVER PRINTED"), "{text}");
        // as data
        let json = serde_json::to_value(&brief).unwrap();
        assert_eq!(json["documents"]["links"][0]["page"], true);
        assert!(!json.to_string().contains("NEVER PRINTED"), "{json}");
        // a path that ends in `.html` is a page too: named, with the same words
        let top = "home = \"docs/\"\n\n[[doc]]\npath = \"flow.html\"\nalways = true\n";
        let brief = documents_brief([top, "", ""], [&[], &[], &[]]);
        let text = print(&brief, &Plain);
        assert!(text.contains(&format!("docs/flow.html  {PAGE_WORDS}   ← from Miniblog")), "{text}");
        assert_eq!(brief.documents.links[0].kind, "path");
    }

    #[test]
    fn a_path_and_a_url_are_named_with_their_why_and_never_printed_and_a_pointer_to_nothing_is_said() {
        let top = "home = \"docs/\"\n\n[[doc]]\npath = \"api.md\"\nname = \"api\"\nwhy = \"the routes\"\nalways = true\n\n[[doc]]\nfile = \"storage.md\"\n\n[[doc]]\nurl = \"https://example.com/x\"\n";
        let leaf = "docs = [\"storage\", \"nowhere\"]\n\n[[doc]]\npath = \"docs/own.md\"\n";
        let brief = documents_brief([top, "", leaf], [&[("storage.md", "where the store is".to_string())], &[], &[]]);
        assert!(brief.documents.files.is_empty(), "a file only named is not printed");
        let links: Vec<(&str, &str)> = brief.documents.links.iter().map(|l| (l.kind.as_str(), l.at.as_str())).collect();
        // the task's own first; then the top's, in the order of its lines
        assert_eq!(links, [("path", "docs/own.md"), ("path", "docs/api.md"), ("file", "storage.md")]);
        assert_eq!(brief.documents.links[1].why.as_deref(), Some("the routes"));
        assert_eq!(brief.documents.unknown, ["nowhere"]);
        let text = print(&brief, &Plain);
        assert!(text.contains("docs/api.md") && text.contains("the routes   ← from Miniblog"), "{text}");
        assert!(text.contains("no task above has a document of that name"), "{text}");
        assert!(!text.contains("where the store is"), "{text}");
    }

    #[test]
    fn rules_up_to_forty_lines_are_in_full_and_past_them_each_source_is_one_line() {
        let few = ListNotes::new()
            .note("blog", Note::new("Layout", &lines(30, "a")).tagged("rule"))
            .note(
                "blog/models",
                Note::new("Models", &lines(10, "b")).tagged("rule"),
            );
        let brief = brief_with(&few, &[]);
        assert_eq!(brief.rules.lines, 40);
        assert!(!brief.rules.cut);
        assert!(brief.rules.code.iter().all(|r| !r.collapsed));
        // one line too many: the source that does not fit, and every one after it, is one line with its length
        let many = ListNotes::new()
            .note("blog", Note::new("Layout", &lines(30, "a")).tagged("rule"))
            .note(
                "blog/models",
                Note::new("Models", &lines(11, "b")).tagged("rule"),
            )
            .note(
                "blog/models/post.py::Post",
                Note::new("Post", "one line").tagged("rule"),
            );
        let brief = brief_with(&many, &[]);
        assert_eq!(brief.rules.lines, 42);
        assert!(brief.rules.cut);
        let flags: Vec<bool> = brief.rules.code.iter().map(|r| r.collapsed).collect();
        assert_eq!(flags, vec![false, true, true]);
        assert_eq!(brief.rules.code[1].lines, vec!["11 lines"]);
        let text = print(&brief, &Plain);
        assert!(text.contains("11 lines · vnoc task show"), "{text}");
        assert!(
            !text.contains("b 1"),
            "a collapsed rule has no text: {text}"
        );
        assert!(text.contains("a 30"), "{text}");
    }

    #[test]
    fn a_task_with_no_rules_has_no_rules_part_and_a_leaf_says_what_it_leaves_alone() {
        let brief = brief_with(&ListNotes::new(), &[]);
        let text = print(&brief, &Plain);
        assert!(!text.contains("RULES"), "{text}");
        assert!(text.contains("LEAVE"), "{text}");
        assert!(
            text.contains("WRITE       ✎ blog/models/post.py::Post"),
            "{text}"
        );
        assert!(
            text.contains("rest of blog/models/post.py, as far as this needs"),
            "{text}"
        );
    }
}
