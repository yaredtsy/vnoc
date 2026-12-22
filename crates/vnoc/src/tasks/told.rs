//! What a task is told: the one walk (`docs/29-tasks/model/00-one-rule.md` §7, `model/09`; `build/03` TK3). No disk: the notes are asked of a [`Notes`].
//!
//! Each piece has its source, so that *why am I told this* has an answer and you know where to change it:
//!
//! | Piece | Is | Source |
//! |---|---|---|
//! | the description | the task's own line, else the nearest above it (one walk up the tree, `model/00` §7) | a task |
//! | `no-code`, `assigned` | the nearest wins: the task's own, else the nearest above it | a task |
//! | `children` | each side (the least, the most) is the nearest line's that says it: the task's own, its kind's, else the nearest above it, else this clone's settings, the project's, built in | a task, a kind, or a file of settings |
//! | the code's rules | for each node the task writes, the notes tagged `rule` on it and on every folder, file and class above it, the top first | a note on a node |
//! | skills | the task's own, those of the tasks above it, and those the rule notes name | a task, or a note |
//! | context | for each node a task reads, its why and its notes' titles; no rules of its folders: they are for writing there | the touch |
//! | documents | its own files (every `.md` file of its folder, and the `file` of its `[[doc]]` lines), and the `path` and `url` of those; of the tasks above it, the files marked `always` (the top first), and the ones its `docs` names; the text of its own files and of the `always` ones, never of a `path`, a `url` or a name | a task |
//!
//! The brief (TK4) lays this out and cuts it to its lines; this file is what is put in front of it.

use std::collections::BTreeMap;

use super::address::{Address, Kind};
use super::code::{chain, infer_kind};
use super::docs::{self, Text};
use super::id::TaskId;
use super::plan::Plan;
use super::task::{Children, CommitMark, Reviewer, Role, Stored, TaskFile};
use super::when::{self, Setting};

/// A note on a node, as the walk needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub title: String,
    /// the words of the note, after its header
    pub body: String,
    pub tags: Vec<String>,
    /// `skills:` in its header: whoever writes under the node is told to use them
    pub skills: Vec<String>,
    /// `check:` in its header
    pub check: Option<String>,
}

impl Note {
    pub fn new(title: &str, body: &str) -> Note {
        Note {
            title: title.to_string(),
            body: body.to_string(),
            tags: Vec::new(),
            skills: Vec::new(),
            check: None,
        }
    }

    pub fn tagged(mut self, tag: &str) -> Note {
        self.tags.push(tag.to_string());
        self
    }

    pub fn skills(mut self, skills: &[&str]) -> Note {
        self.skills = skills.iter().map(|s| s.to_string()).collect();
        self
    }

    /// The first line of the body.
    pub fn first_line(&self) -> &str {
        self.body.lines().next().unwrap_or("")
    }

    /// A note as its file holds it: the header (`tags:`, `skills:`, `check:`), the first `# heading` as the title, and the words after it
    /// (`model/09` §3). A file with no heading is titled by `fallback`.
    pub fn from_markdown(text: &str, fallback: &str) -> Note {
        let text = text.replace("\r\n", "\n");
        let (header, rest) = match text
            .strip_prefix("---\n")
            .and_then(|r| r.find("\n---").map(|at| (&r[..at], &r[at + 4..])))
        {
            Some((header, rest)) => (header, rest.strip_prefix('\n').unwrap_or(rest)),
            None => ("", text.as_str()),
        };
        let mut title = None;
        let mut body = String::new();
        for line in rest.lines() {
            match line.strip_prefix("# ") {
                Some(heading) if title.is_none() && !heading.trim().is_empty() => {
                    title = Some(heading.trim().to_string());
                }
                _ => {
                    body.push_str(line);
                    body.push('\n');
                }
            }
        }
        Note {
            title: title.unwrap_or_else(|| fallback.to_string()),
            body: body.trim().to_string(),
            tags: header_list(header, "tags")
                .into_iter()
                .map(|t| t.to_lowercase())
                .collect(),
            skills: header_list(header, "skills"),
            check: header_word(header, "check"),
        }
    }
}

fn unquoted(value: &str) -> &str {
    let value = value.trim();
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner.trim();
        }
    }
    value
}

/// `key: value` of a header, the first line that has it.
fn header_word(header: &str, key: &str) -> Option<String> {
    header.lines().find_map(|line| {
        let (k, v) = line.split_once(':')?;
        (k == key)
            .then(|| unquoted(v).to_string())
            .filter(|v| !v.is_empty())
    })
}

/// `key: [a, b]`, `key: a`, or the block form (`key:` and `- a` lines under it).
fn header_list(header: &str, key: &str) -> Vec<String> {
    let lines: Vec<&str> = header.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        if k != key {
            continue;
        }
        let v = v.trim();
        let items: Vec<&str> = if v.is_empty() {
            lines[at + 1..]
                .iter()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty())
                .map_while(|l| l.strip_prefix('-'))
                .collect()
        } else {
            let v = v
                .strip_prefix('[')
                .map_or(v, |inner| inner.strip_suffix(']').unwrap_or(inner));
            v.split(',').collect()
        };
        return items
            .into_iter()
            .map(|i| unquoted(i).to_string())
            .filter(|i| !i.is_empty())
            .collect();
    }
    Vec::new()
}

/// The notes on the nodes, and the files in the tasks' folders: what the walk reads that is not in the plan.
pub trait Notes {
    /// The notes attached to this node itself, not to the ones above it.
    fn on(&self, node: &Address) -> Vec<Note>;
    /// The files of a task's folder: the `.md` ones, and the ones its `[[doc]]` lines name. The walk keeps the ones that are documents, so a file that is neither is never told.
    fn task_files(&self, task: &TaskId) -> Vec<Text>;
    /// The characters of a file of the repository that a `[[doc]]` names by its `path`: none when it is not there.
    fn repo_file(&self, path: &str) -> Option<usize>;
}

/// Notes as a list, for tests.
#[derive(Debug, Clone, Default)]
pub struct ListNotes {
    notes: Vec<(Address, Note)>,
    files: Vec<(TaskId, Text)>,
    /// the files of the repository a `path` names, with their characters
    repo: BTreeMap<String, usize>,
}

impl ListNotes {
    pub fn new() -> ListNotes {
        ListNotes::default()
    }

    pub fn note(mut self, node: &str, note: Note) -> ListNotes {
        self.notes
            .push((Address::parse(node).expect("an address"), note));
        self
    }

    /// A file in a task's folder, with its text.
    pub fn file(mut self, task: &TaskId, name: &str, text: &str) -> ListNotes {
        self.files.push((
            task.clone(),
            Text {
                name: name.to_string(),
                text: text.to_string(),
            },
        ));
        self
    }

    /// A file of the repository a `path` names.
    #[cfg(test)]
    pub fn repo(mut self, path: &str, text: &str) -> ListNotes {
        self.repo.insert(path.to_string(), text.chars().count());
        self
    }

    /// The characters of a file of the repository, as it was read.
    pub fn push_repo_file(&mut self, path: &str, chars: usize) {
        self.repo.insert(path.to_string(), chars);
    }

    /// A note read from the project, on the node it is attached to.
    pub fn push(&mut self, node: Address, note: Note) {
        self.notes.push((node, note));
    }

    /// The files of a task's folder, read from the store.
    pub fn push_files(&mut self, task: &TaskId, files: Vec<Text>) {
        self.files
            .extend(files.into_iter().map(|f| (task.clone(), f)));
    }

    /// Every note, with the node it is on, in the order they were put in.
    pub fn all(&self) -> &[(Address, Note)] {
        &self.notes
    }
}

impl Notes for ListNotes {
    fn on(&self, node: &Address) -> Vec<Note> {
        self.notes
            .iter()
            .filter(|(a, _)| a == node)
            .map(|(_, n)| n.clone())
            .collect()
    }

    fn task_files(&self, task: &TaskId) -> Vec<Text> {
        self.files
            .iter()
            .filter(|(t, _)| t == task)
            .map(|(_, f)| f.clone())
            .collect()
    }

    fn repo_file(&self, path: &str) -> Option<usize> {
        self.repo.get(path).copied()
    }
}

/// How far from the work a task that holds a rule is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// the task at the top of the plan: the project
    Project,
    /// a task between the top and the one asked about
    Above,
    /// the task asked about
    Own,
}

/// Where a piece comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// a note on this node
    Note(Address),
    /// the task, and how far it is from the one asked about
    Task { task: TaskId, level: Level },
}

/// A rule: its words, and where it is from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// a note's title
    pub title: Option<String>,
    pub text: String,
    pub source: Source,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    pub source: Source,
}

/// A node a task reads: why, and what is known of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    pub node: Address,
    pub why: Option<String>,
    /// the titles of its notes
    pub notes: Vec<String>,
}

/// A node a task writes: its notes come before the plan. What the task does to it is its description ([`Told::description`]): a write has no why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub node: Address,
    pub role: Role,
    pub notes: Vec<String>,
}

/// A task's description, and where it is from: the task's own, or the nearest above it (`model/00` §7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Described {
    pub text: String,
    /// `None`: the task's own. `Some`: the task above it that says it
    pub from: Option<TaskId>,
}

/// The description of a task: its own, else the nearest one above it, with where it is from. `None` when no task on the way up has one (a top with none:
/// the rule S9 refuses that when it is written, so it is only a store written by hand).
pub fn described(plan: &Plan, task: &TaskId) -> Option<Described> {
    nearest(plan, task, |f| {
        f.description
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
            .map(str::to_string)
    })
    .map(|held| Described {
        text: held.value,
        from: held.from,
    })
}

/// A line that is set on a task, or on the nearest one above it, and where it is from (`model/00` §7: *the nearest wins*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held<T> {
    pub value: T,
    /// `None`: the task's own. `Some`: the task above it that says it
    pub from: Option<TaskId>,
    /// the kind that brings it: the line is one of that kind's table, and not written on the task. `None`: it is written on the task
    pub kind: Option<String>,
}

/// The nearest task, the asked one first and then each one above it, that has a value for `get`. The one walk of every line that holds for what is
/// under it. **A task's kind is lines on that task, under the task's own** (`model/00` §7, *A kind*): a task says the line itself, else its kind's table does, else the
/// task above it is asked.
fn nearest<T>(plan: &Plan, task: &TaskId, get: impl Fn(&TaskFile) -> Option<T>) -> Option<Held<T>> {
    plan.path_to(task).iter().rev().find_map(|t| {
        let node = plan.task(t)?;
        let from = (t != task).then(|| t.clone());
        if let Some(value) = get(&node.file) {
            return Some(Held { value, from, kind: None });
        }
        let def = plan.kinds.get(node.file.kind.as_deref()?)?;
        let value = get(&def.lines)?;
        Some(Held { value, from, kind: Some(def.name.clone()) })
    })
}

/// A line that holds for the task alone and is not inherited: the task's own, else its kind's table (`model/00` §7: *a kind reads as if its lines were written on the task*).
/// `check` and `commit` are such lines: the check runs, and the commit is made, when **this** task closes.
fn here<T>(plan: &Plan, task: &TaskId, get: impl Fn(&TaskFile) -> Option<T>) -> Option<Held<T>> {
    let node = plan.task(task)?;
    if let Some(value) = get(&node.file) {
        return Some(Held { value, from: None, kind: None });
    }
    let def = plan.kinds.get(node.file.kind.as_deref()?)?;
    let value = get(&def.lines)?;
    Some(Held { value, from: None, kind: Some(def.name.clone()) })
}

/// `check`: what runs when the task closes: the task's own line, else its kind's. Not the one of a task above: a check on a parent runs once, when the parent closes.
pub fn check(plan: &Plan, task: &TaskId) -> Option<Held<String>> {
    here(plan, task, |f| {
        f.check
            .as_deref()
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(str::to_string)
    })
}

/// `commit`: *commit here* when the task closes: the task's own line, else its kind's. A commit point is a task with `commit`, and nothing else makes one (`model/00` §4).
pub fn commit(plan: &Plan, task: &TaskId) -> Option<Held<CommitMark>> {
    here(plan, task, |f| f.commit.clone())
}

/// A row of `[when]` (`model/00` §7): who decides one situation. The nearest wins, row by row: the task's own, else its kind's, else the task above it is asked.
/// The settings table that asks it is TK12's: until then nothing in the product reads a row, and this is the one place that will.
pub fn when(plan: &Plan, task: &TaskId, row: &str) -> Option<Held<String>> {
    nearest(plan, task, |f| f.when.get(row).map(str::to_string))
}

/// `review`: when a task closes it is reviewed by its reviewers (`model/00` §4), from the task, its kind or the nearest one above it. `false` under a task that says `true`
/// says this one is not. Read and shown (the brief, the panel, the answer of `plan`); `finish` and `pass` (TK7) are what use it.
pub fn review(plan: &Plan, task: &TaskId) -> Option<Held<bool>> {
    nearest(plan, task, |f| f.review)
}

/// Whether the task is reviewed when it closes: the nearest `review` says so. No `review` on a task or above it: nobody is asked to pass it.
pub fn is_reviewed(plan: &Plan, task: &TaskId) -> bool {
    review(plan, task).is_some_and(|held| held.value)
}

/// Whether the task's **own** `review`, or its kind's, says it is looked at here: what `finish` says when the task closes (`model/00` §4, *review here*).
pub fn reviewed_here(plan: &Plan, task: &TaskId) -> bool {
    here(plan, task, |f| f.review).is_some_and(|held| held.value)
}

/// `branch`: the branch this work is meant for, from the task, its kind or the nearest one above it (`model/00` §4). Shown in the brief, and nothing reads it.
pub fn branch(plan: &Plan, task: &TaskId) -> Option<Held<String>> {
    nearest(plan, task, |f| {
        f.branch
            .as_deref()
            .map(str::trim)
            .filter(|b| !b.is_empty())
            .map(str::to_string)
    })
}

/// `experiment`: everything under the task is an experiment, from the task or its kind, or the nearest one above it (`model/03` §5).
pub fn experiment(plan: &Plan, task: &TaskId) -> Option<Held<bool>> {
    nearest(plan, task, |f| f.experiment)
}

/// Whether the task is an experiment: the nearest `experiment` says so.
pub fn is_experiment(plan: &Plan, task: &TaskId) -> bool {
    experiment(plan, task).is_some_and(|held| held.value)
}

/// The stages of the task's review (`[[reviewer]]`, `model/00` §3): the nearest list wins, whole. `Some([])` is *no review stage*; `None`: no task on the way up says, and
/// the default is one stage, you.
pub fn reviewers(plan: &Plan, task: &TaskId) -> Option<Held<Vec<Reviewer>>> {
    nearest(plan, task, |f| f.reviewers.clone())
}

/// One instruction of a kind, and where it is from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub text: String,
    /// the kind whose table says it
    pub kind: String,
    /// the task whose kind it is: the task itself when `None`, else the one above it
    pub from: Option<TaskId>,
}

/// The instructions that reach a task, **the top first** (`model/00` §7: they add up): for each task from the top down to this one, the `instruction` of its kind.
pub fn instructions(plan: &Plan, task: &TaskId) -> Vec<Instruction> {
    plan.path_to(task)
        .iter()
        .filter_map(|t| {
            let kind = plan.task(t)?.file.kind.as_deref()?;
            let def = plan.kinds.get(kind)?;
            Some(Instruction {
                text: def.instruction.clone()?,
                kind: def.name.clone(),
                from: (t != task).then(|| t.clone()),
            })
        })
        .collect()
}

/// `no-code`, from the task or the nearest one above it: `true` says nothing under it writes code, and `false` on a task under one that says `true` says this one
/// does. `None`: no task on the way up says.
pub fn no_code(plan: &Plan, task: &TaskId) -> Option<Held<bool>> {
    nearest(plan, task, |f| f.no_code)
}

/// Whether the task writes no code: the nearest `no-code` says so. A task none says anything about writes code, or is a draft.
pub fn is_no_code(plan: &Plan, task: &TaskId) -> bool {
    no_code(plan, task).is_some_and(|held| held.value)
}

/// `assigned`: who does the task, from the task or the nearest one above it (`model/00` §2). A line that is written and empty says nothing.
pub fn assigned(plan: &Plan, task: &TaskId) -> Option<Held<String>> {
    nearest(plan, task, |f| {
        f.assigned
            .as_deref()
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .map(str::to_string)
    })
}

/// Whether the task is assigned to you: the nearest `assigned` is the word `you`.
pub fn is_yours(plan: &Plan, task: &TaskId) -> bool {
    assigned(plan, task).is_some_and(|held| held.value == YOU)
}

/// The word `assigned` has for a person, and not an agent's name.
pub const YOU: &str = "you";

/// Where a `children` line is from: a line of a task (its own: both `None`, or `from` a task above) or of its kind (`kind`), else a file of settings or what is built in (`layer`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitSource<'p> {
    /// the task above that says it: none when it is the task's own, or when no task says it
    pub from: Option<&'p TaskId>,
    /// the kind whose table says it
    pub kind: Option<&'p str>,
    /// when no task and no kind says it: which file of settings does, or built in
    pub layer: Option<when::Layer>,
}

/// A side of a limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// the least
    Least,
    /// the most
    Most,
}

impl Side {
    /// `at least` · `at most`
    pub fn words(self) -> &'static str {
        match self {
            Side::Least => "at least",
            Side::Most => "at most",
        }
    }
}

/// `children` for a task, and where it is from. The two sides each come from the nearest line that says them, so they may come from two lines: `from`, `kind` and `layer` are the
/// source of the nearer of the two, and `besides` is the other side's when it is another line's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit<'p> {
    pub value: Children,
    /// the task above that says it: none when it is the task's own, or when no task says it
    pub from: Option<&'p TaskId>,
    /// the kind whose table says it
    pub kind: Option<&'p str>,
    /// when no task and no kind says it: which file of settings does, or built in
    pub layer: Option<when::Layer>,
    /// the side the nearer line leaves out, and the line it falls back on: none when one line says both
    pub besides: Option<(Side, LimitSource<'p>)>,
}

impl<'p> Limit<'p> {
    /// The source of the nearer line.
    pub fn source(&self) -> LimitSource<'p> {
        LimitSource { from: self.from, kind: self.kind, layer: self.layer }
    }
}

/// `children`: how many children the task may have before `plan` says so (`model/00` §2). Each side, the least and the most, is the nearest line's that says it: the task's own, else its
/// kind's, else the one of the nearest task above (each of those: its own, else its kind's), else this clone's settings, the project's, built in. **A line that leaves a side out leaves it to the
/// next**: `{ max = 9 }` has the least of the line under it, and `"any"` says no limit on both sides, so nothing under it is asked.
pub fn children<'p>(plan: &'p Plan, task: &TaskId) -> Limit<'p> {
    // every line on the way, the nearest first, with where it is from
    let mut lines: Vec<(Children, LimitSource<'p>)> = Vec::new();
    for t in plan.path_to(task).into_iter().rev() {
        let Some(node) = plan.task(&t) else { continue };
        let from = if t == *task { None } else { Some(&node.id) };
        if let Some(value) = node.file.children {
            lines.push((value, LimitSource { from, kind: None, layer: None }));
        }
        if let Some(def) = node.file.kind.as_deref().and_then(|k| plan.kinds.get(k))
            && let Some(value) = def.lines.children
        {
            lines.push((value, LimitSource { from, kind: Some(def.name.as_str()), layer: None }));
        }
    }
    for (value, layer) in plan.settings.children_lines() {
        lines.push((value, LimitSource { from: None, kind: None, layer: Some(layer) }));
    }
    // each side: the nearest line that says it. `"any"` says it for both, as no limit
    // the value a side has (none: no limit) and the index of the line that says it
    type Said = Option<(Option<usize>, usize)>;
    let (mut least, mut most): (Said, Said) = (None, None);
    for (i, (line, _)) in lines.iter().enumerate() {
        match line {
            Children::Any => {
                least.get_or_insert((None, i));
                most.get_or_insert((None, i));
            }
            Children::Between { min, max } => {
                if let (None, Some(m)) = (least, min) {
                    least = Some((Some(*m), i));
                }
                if let (None, Some(m)) = (most, max) {
                    most = Some((Some(*m), i));
                }
            }
        }
        if least.is_some() && most.is_some() {
            break;
        }
    }
    // built in says both sides, so both are found; a plan with no line is the limit that is built in
    let (least, at_least) = least.unwrap_or((when::CHILDREN.least(), lines.len().saturating_sub(1)));
    let (most, at_most) = most.unwrap_or((when::CHILDREN.most(), lines.len().saturating_sub(1)));
    let value = match (least, most) {
        (None, None) => Children::Any,
        (min, max) => Children::Between { min, max },
    };
    let nearer = at_least.min(at_most);
    let near = lines.get(nearer).map_or(LimitSource { from: None, kind: None, layer: Some(when::Layer::BuiltIn) }, |l| l.1);
    let besides = (at_least != at_most).then(|| {
        let (side, at) = if at_least > at_most { (Side::Least, at_least) } else { (Side::Most, at_most) };
        (side, lines.get(at).map_or(near, |l| l.1))
    });
    Limit { value, from: near.from, kind: near.kind, layer: near.layer, besides }
}

/// What is wrong with a parent's number of children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outside {
    /// more than the most (`wide`)
    Wide,
    /// fewer than the least the limit asks for (`single`): one child is not a split, and nor are two where three are asked
    Single,
}

impl Outside {
    /// The situation's name, as `ok = { <name> = "<why>" }` answers it.
    pub fn name(self) -> &'static str {
        match self {
            Outside::Wide => "wide",
            Outside::Single => "single",
        }
    }
}

/// A parent's children against its limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fit<'p> {
    /// the tasks under it that are not dropped: a draft (an idea) counts
    pub count: usize,
    pub limit: Limit<'p>,
    pub outside: Option<Outside>,
}

impl Fit<'_> {
    /// `7 children: the limit is 2–5`: what a quiet mark on a row says.
    pub fn tip(&self) -> String {
        format!("{}: the limit is {}", children_words(self.count), self.limit.value.words())
    }

    /// What `plan` says of a parent outside its limit: *7 children under Miniblog: group them*, *1 child under X: is it a split?*, *2 children under X: the limit is 3–5* (fewer than the
    /// least, and more than one). `None` for one inside.
    pub fn says(&self, title: &str) -> Option<String> {
        let count = children_words(self.count);
        Some(match self.outside? {
            Outside::Wide => format!("{count} under {title}: group them"),
            Outside::Single if self.count == 1 => format!("{count} under {title}: is it a split?"),
            Outside::Single => format!("{count} under {title}: the limit is {}", self.limit.value.words()),
        })
    }
}

/// `1 child` · `7 children`.
pub fn children_words(count: usize) -> String {
    format!("{count} {}", if count == 1 { "child" } else { "children" })
}

/// A task's children against its limit. `None` for a task with nothing under it (a leaf has no limit to keep), and for a dropped one.
pub fn fit<'p>(plan: &'p Plan, task: &TaskId) -> Option<Fit<'p>> {
    if plan.children(task).is_empty() || plan.state(task) == Some(Stored::Dropped) {
        return None;
    }
    let count = plan
        .children(task)
        .iter()
        .filter(|c| plan.state(c) != Some(Stored::Dropped))
        .count();
    let limit = children(plan, task);
    let outside = if limit.value.is_wide(count) {
        Some(Outside::Wide)
    } else if limit.value.is_single(count) {
        Some(Outside::Single)
    } else {
        None
    };
    Some(Fit { count, limit, outside })
}

/// A document a task is told of: where it is, why, and whose it is. The text of a **file** that is the task's own, or marked `always` on a task above, is here and is printed
/// by the brief; a `path`, a `url` and a file that is only named (a pointer of `docs`) are named and never printed. **A page for people (`.html`, `docs::is_page`) is named and never printed,
/// wherever it is from**: its `text` is none, so nothing that prints a document can print it by mistake, and its words are in `page_text`, for the screen to open (`build/06` FR9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocRef {
    /// a file of the folder of the task `source`
    pub file: Option<String>,
    /// a path in the repository, read from the `home` of the task that holds it
    pub path: Option<String>,
    /// or a page outside it
    pub url: Option<String>,
    pub why: Option<String>,
    /// what its `[[doc]]` line calls it
    pub name: Option<String>,
    /// the line says `always = true`
    pub always: bool,
    /// the text of a file that is printed: the task's own, or one marked `always` above. Never a page's
    pub text: Option<String>,
    /// a page for people: an `.html` file, or a `path` that ends in `.html`
    pub page: bool,
    /// the words of a page that is a file of the task's own or marked `always`: for the screen, never for a brief
    pub page_text: Option<String>,
    /// a `[[doc]]` line names a file that is not in the folder
    pub missing: bool,
    /// the characters of the document, whether it is printed or only named: a file of a task's folder, or a `path` of the repository. None for a `url`, and for
    /// what is not there
    pub chars: Option<usize>,
    pub source: Source,
}

impl DocRef {
    /// The name of its file, or none for a `path` and a `url`.
    #[cfg(test)]
    fn called_file(&self) -> &str {
        self.file.as_deref().unwrap_or_default()
    }

    /// What it is called: its line's `name`, else its file's name, else where it is.
    pub fn called(&self) -> String {
        self.name
            .clone()
            .or_else(|| self.file.clone())
            .or_else(|| self.path.clone())
            .or_else(|| self.url.clone())
            .unwrap_or_default()
    }
}

/// Everything a task is told.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Told {
    /// what the task does, in one line: its own, or the nearest above it
    pub description: Option<Described>,
    /// `no-code`: the nearest line, and where it is from
    pub no_code: Option<Held<bool>>,
    /// `assigned`: the nearest line, and where it is from
    pub assigned: Option<Held<String>>,
    /// `review`: the nearest line, and where it is from
    pub review: Option<Held<bool>>,
    /// `branch`: the nearest line, and where it is from
    pub branch: Option<Held<String>>,
    /// `experiment`: the nearest line, and where it is from
    pub experiment: Option<Held<bool>>,
    /// `[[reviewer]]`: the nearest list, whole, and where it is from
    pub reviewers: Option<Held<Vec<Reviewer>>>,
    /// the instructions of the kinds on the way up, the top first
    pub instructions: Vec<Instruction>,
    /// the documents: its own, in their order (its `[[doc]]` lines as they are written, then its files with no line: pages first, `plan.md`, then by name), then, the top first, the ones above it marked `always` or named in its `docs`, each task's in its own order
    pub docs: Vec<DocRef>,
    /// the names in its `docs` that no task above it has a document called
    pub unknown_docs: Vec<String>,
    pub code_rules: Vec<Rule>,
    pub skills: Vec<Skill>,
    pub context: Vec<Context>,
    pub writes: Vec<Written>,
}

fn is_rule(note: &Note, tag: &str) -> bool {
    note.tags.iter().any(|t| t == tag)
}

/// The nodes from the top of the project down to this one, each a place a note may be on: the folders, the file, the classes, the node.
fn nodes_down_to(node: &Address, kind: &Option<Kind>) -> Vec<Address> {
    let kind = kind.clone().unwrap_or_else(|| infer_kind(node));
    chain(node, &kind).into_iter().map(|(a, _)| a).collect()
}

/// The rules that reach a node, the top first, and the skills they name: the notes tagged as rules on the node and on every folder, file and class above
/// it (`model/09` §3). The walk is by path, so a folder that has no note of its own, or no ID, is only a step on the way. No task is asked.
pub fn reaching(node: &Address, kind: &Option<Kind>, notes: &dyn Notes) -> (Vec<Rule>, Vec<Skill>) {
    let tag = when::answer(Setting::RuleTag).word();
    let (mut rules, mut skills) = (Vec::new(), Vec::new());
    for at in nodes_down_to(node, kind) {
        for note in notes.on(&at).into_iter().filter(|n| is_rule(n, tag)) {
            rules.push(Rule {
                title: Some(note.title.clone()),
                text: note.body.clone(),
                source: Source::Note(at.clone()),
            });
            for skill in &note.skills {
                if !skills.iter().any(|s: &Skill| s.name == *skill) {
                    skills.push(Skill {
                        name: skill.clone(),
                        source: Source::Note(at.clone()),
                    });
                }
            }
        }
    }
    (rules, skills)
}

/// What `task` is told. A task that writes no code, and a task with subtasks, are told the skills and the documents and nothing of the code.
pub fn told(plan: &Plan, task: &TaskId, notes: &dyn Notes) -> Told {
    let mut out = Told {
        description: described(plan, task),
        no_code: no_code(plan, task),
        assigned: assigned(plan, task),
        review: review(plan, task),
        branch: branch(plan, task),
        experiment: experiment(plan, task),
        reviewers: reviewers(plan, task),
        instructions: instructions(plan, task),
        ..Told::default()
    };

    let path = plan.path_to(task);

    // the code's rules: for each node it writes, the rule notes on it and on everything above it, the top first
    let touches = plan.touches(task);
    for touch in touches.iter().filter(|t| t.role.is_write() && !t.found) {
        let (rules, skills) = reaching(&touch.node, &touch.kind, notes);
        for rule in rules {
            if !out.code_rules.contains(&rule) {
                out.code_rules.push(rule);
            }
        }
        for skill in skills {
            if !out.skills.iter().any(|s| s.name == skill.name) {
                out.skills.push(skill);
            }
        }
        out.writes.push(Written {
            node: touch.node.clone(),
            role: touch.role,
            notes: notes.on(&touch.node).into_iter().map(|n| n.title).collect(),
        });
    }

    // the skills of the tasks: the top first, after those the rules name
    for t in &path {
        let Some(node) = plan.task(t) else { continue };
        let level = if t == task {
            Level::Own
        } else if path.first() == Some(t) {
            Level::Project
        } else {
            Level::Above
        };
        for skill in &node.file.skills {
            if !out.skills.iter().any(|s| s.name == *skill) {
                out.skills.push(Skill {
                    name: skill.clone(),
                    source: Source::Task {
                        task: t.clone(),
                        level,
                    },
                });
            }
        }
    }

    // the documents (`model/07` §4.4): its own, then the ones above it marked `always` or that it names, the top first
    if let Some(me) = plan.task(task) {
        let pointers = &me.file.doc_names;
        let mut found: Vec<&str> = Vec::new();
        let (mut own, mut above) = (Vec::new(), Vec::new());
        for (i, t) in path.iter().enumerate() {
            let Some(node) = plan.task(t) else { continue };
            let level = if t == task {
                Level::Own
            } else if i == 0 {
                Level::Project
            } else {
                Level::Above
            };
            let source = Source::Task {
                task: t.clone(),
                level,
            };
            let lines = &node.file.docs;
            // its files: every `.md` file and `.html` page of the folder, and the ones a line names
            let named: Vec<String> = lines.iter().filter_map(|d| d.file.clone()).collect();
            let files: Vec<Text> = notes
                .task_files(t)
                .into_iter()
                .filter(|f| docs::is_document(&f.name) || named.contains(&f.name))
                .collect();
            let names: Vec<String> = files.iter().map(|f| f.name.clone()).collect();
            let sink = if t == task { &mut own } else { &mut above };
            let mut seen: Vec<String> = Vec::new();
            // in their order (`build/06` DOC1): the lines, then the files with none
            for slot in docs::arrange(lines, &names) {
                let line = match &slot {
                    docs::Slot::Line(i) => Some(&lines[*i]),
                    docs::Slot::Bare(_) => None,
                };
                let file = match (&slot, line) {
                    (docs::Slot::Bare(f), _) => Some(f.clone()),
                    (_, Some(d)) => d.file.clone(),
                    _ => None,
                };
                let pointed = pointers.iter().find(|w| {
                    docs::is_pointed_at(
                        w,
                        line.and_then(|d| d.name.as_deref()),
                        file.as_deref(),
                    )
                });
                if let Some(f) = &file {
                    if seen.contains(f) {
                        continue;
                    }
                    seen.push(f.clone());
                }
                let always = line.is_some_and(|d| d.always);
                if t != task
                    && let Some(w) = pointed
                {
                    found.push(w);
                }
                if !(t == task || always || pointed.is_some()) {
                    continue;
                }
                match (file, line) {
                    (Some(file), _) => {
                        let text = files.iter().find(|f| f.name == file).map(|f| f.text.clone());
                        let page = docs::is_page(&file);
                        let missing = text.is_none();
                        let chars = text.as_ref().map(|t| t.chars().count());
                        let told_of = text.filter(|_| t == task || always);
                        sink.push(DocRef {
                            chars,
                            missing,
                            text: told_of.clone().filter(|_| !page),
                            page,
                            page_text: told_of.filter(|_| page),
                            file: Some(file),
                            path: None,
                            url: None,
                            why: line.and_then(|d| d.why.clone()),
                            name: line.and_then(|d| d.name.clone()),
                            always,
                            source: source.clone(),
                        });
                    }
                    // a path or a url
                    (None, Some(doc)) => {
                        let path = doc.path.as_ref().map(|p| match &node.file.home {
                            Some(home) => format!("{}/{}", home.trim_end_matches('/'), p),
                            None => p.clone(),
                        });
                        sink.push(DocRef {
                        chars: path.as_deref().and_then(|p| notes.repo_file(p)),
                        file: None,
                        path,
                        url: doc.url.clone(),
                        why: doc.why.clone(),
                        name: doc.name.clone(),
                        always: doc.always,
                        text: None,
                        page: doc.path.as_deref().is_some_and(docs::is_page),
                        page_text: None,
                        missing: false,
                        source: source.clone(),
                    })
                    }
                    (None, None) => {}
                }
            }
        }
        own.extend(above);
        out.docs = own;
        out.unknown_docs = pointers
            .iter()
            .filter(|n| !found.contains(&n.as_str()))
            .cloned()
            .collect();
    }

    // what it reads: why, and the titles of the node's notes
    for touch in touches.iter().filter(|t| t.role == Role::Reads && !t.found) {
        out.context.push(Context {
            node: touch.node.clone(),
            why: touch.why.clone(),
            notes: notes.on(&touch.node).into_iter().map(|n| n.title).collect(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::testplan::{Rows, T, n};
    use super::super::why;
    use super::*;

    fn a(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    fn note_source(node: &str) -> Source {
        Source::Note(a(node))
    }

    /// Minicart's plan, as the doc draws it: a project task above one leaf in `app/models/` and one in `api/`.
    fn minicart() -> (Rows, TaskId, TaskId, TaskId, TaskId) {
        let mut r = Rows::new();
        let project = r.top("Minicart");
        let cart = r.group(&project, "the cart");
        // the work's rules are a document marked `always` on a task, whatever the file is called
        r.also(&project, "[[doc]]\nfile = \"rules.md\"\nalways = true");
        r.also(&cart, "[[doc]]\nfile = \"conventions.md\"\nalways = true");
        let model = r.leaf(
            &cart,
            "todo",
            &[
                T::creates_class(
                    "app/models/cart.py::Cart",
                    "the lines of a cart, and their total",
                ),
                T::reads(
                    "app/models/base.py::Model",
                    "every model extends it; see how id and created are declared",
                ),
                T::reads(
                    "app/models/order.py::Order",
                    "a model of the same shape, to follow",
                ),
            ],
        );
        let api = r.leaf(
            &cart,
            "todo",
            &[T::creates(
                "api/cart.py::show_cart",
                "the page of one cart, by its id",
            )],
        );
        (r, project, cart, model, api)
    }

    fn notes(project: &TaskId, cart: &TaskId) -> ListNotes {
        ListNotes::new()
            .note(
                "app",
                Note::new("Layout", "tests beside the code\none folder per part").tagged("rule"),
            )
            .note(
                "app/models",
                Note::new(
                    "Models",
                    "every model has an id and created\none model, one file",
                )
                .tagged("rule")
                .skills(&["pydantic-models"]),
            )
            .note(
                "api",
                Note::new("Api", "every route returns a model").tagged("rule"),
            )
            // a note that is no rule
            .note(
                "app/models/base.py::Model",
                Note::new("Why id is a string", "ids come from outside"),
            )
            .note(
                "app/models/base.py::Model",
                Note::new("created is set by the store", "not by the model"),
            )
            .note(
                "app/models/order.py::Order",
                Note::new("Orders are immutable", "").tagged("rule"),
            )
            .file(project, "rules.md", "stage files by path")
            .file(cart, "conventions.md", "the cart never talks to payments directly")
    }

    #[test]
    fn a_leaf_in_app_models_gets_app_then_app_models_then_the_always_documents_above_it_each_with_its_source() {
        let (r, project, cart, model, _) = minicart();
        let plan = r.plan();
        let got = told(&plan, &model, &notes(&project, &cart));
        let code: Vec<(Option<&str>, &Source)> = got
            .code_rules
            .iter()
            .map(|r| (r.title.as_deref(), &r.source))
            .collect();
        assert_eq!(
            code,
            vec![
                (Some("Layout"), &note_source("app")),
                (Some("Models"), &note_source("app/models")),
            ],
            "the top folder first, and nothing of api/"
        );
        assert_eq!(
            got.code_rules[1].text,
            "every model has an id and created\none model, one file"
        );
        let work: Vec<(&str, &str, &Source)> = got
            .docs
            .iter()
            .map(|d| (d.file.as_deref().unwrap(), d.text.as_deref().unwrap(), &d.source))
            .collect();
        assert_eq!(
            work,
            vec![
                (
                    "rules.md",
                    "stage files by path",
                    &Source::Task {
                        task: project.clone(),
                        level: Level::Project
                    }
                ),
                (
                    "conventions.md",
                    "the cart never talks to payments directly",
                    &Source::Task {
                        task: cart.clone(),
                        level: Level::Above
                    }
                ),
            ],
            "the project's first, then each task above: a file of any name, marked always"
        );
    }

    #[test]
    fn a_leaf_in_api_does_not_get_the_rules_of_app_models() {
        let (r, project, cart, _, api) = minicart();
        let plan = r.plan();
        let got = told(&plan, &api, &notes(&project, &cart));
        assert_eq!(
            got.code_rules
                .iter()
                .map(|r| r.title.clone().unwrap())
                .collect::<Vec<_>>(),
            vec!["Api"]
        );
        assert!(
            got.skills.is_empty(),
            "the skill is named by a rule it is not under"
        );
        // the always documents are the same: they are about the job
        assert_eq!(got.docs.len(), 2);
    }

    #[test]
    fn a_skill_named_in_a_rule_note_is_in_skills_with_that_note_as_its_source() {
        let (r, project, cart, model, _) = minicart();
        let plan = r.plan();
        let got = told(&plan, &model, &notes(&project, &cart));
        assert_eq!(
            got.skills,
            vec![Skill {
                name: "pydantic-models".to_string(),
                source: note_source("app/models")
            }]
        );
    }

    #[test]
    fn the_skills_of_the_tasks_add_up_after_the_ones_the_rules_name_and_none_is_told_twice() {
        let mut r = Rows::new();
        let project = r.top("Minicart");
        r.also(&project, "skills = [\"commits\", \"pydantic-models\"]");
        let leaf = r.leaf_with(
            &project,
            "todo",
            "skills = [\"db-migrations\"]",
            &[T::creates_class(
                "app/models/cart.py::Cart",
                "the lines of a cart, and their total",
            )],
        );
        let plan = r.plan();
        let notes = ListNotes::new().note(
            "app/models",
            Note::new("Models", "one model, one file")
                .tagged("rule")
                .skills(&["pydantic-models"]),
        );
        let got = told(&plan, &leaf, &notes);
        let names: Vec<(&str, &Source)> = got
            .skills
            .iter()
            .map(|s| (s.name.as_str(), &s.source))
            .collect();
        assert_eq!(
            names,
            vec![
                ("pydantic-models", &note_source("app/models")),
                (
                    "commits",
                    &Source::Task {
                        task: project.clone(),
                        level: Level::Project
                    }
                ),
                (
                    "db-migrations",
                    &Source::Task {
                        task: leaf.clone(),
                        level: Level::Own
                    }
                ),
            ]
        );
    }

    #[test]
    fn what_a_read_brings_is_its_why_and_the_titles_of_its_notes_and_not_the_rules_of_its_folders()
    {
        let (r, project, cart, model, _) = minicart();
        let plan = r.plan();
        let got = told(&plan, &model, &notes(&project, &cart));
        assert_eq!(
            got.context,
            vec![
                Context {
                    node: a("app/models/base.py::Model"),
                    why: Some(
                        "every model extends it; see how id and created are declared".to_string()
                    ),
                    notes: vec![
                        "Why id is a string".to_string(),
                        "created is set by the store".to_string()
                    ],
                },
                Context {
                    node: a("app/models/order.py::Order"),
                    why: Some("a model of the same shape, to follow".to_string()),
                    notes: vec!["Orders are immutable".to_string()],
                },
            ]
        );
        // a rule note on a node that is only read is a note there, not a rule for the reader
        assert!(
            got.code_rules
                .iter()
                .all(|r| r.title.as_deref() != Some("Orders are immutable"))
        );
        // what it writes: its notes come first
        assert_eq!(got.writes.len(), 1);
        assert_eq!(got.writes[0].node, a("app/models/cart.py::Cart"));
    }

    #[test]
    fn a_rule_on_the_node_a_task_writes_is_told_after_the_ones_above_it() {
        let mut r = Rows::new();
        let top = r.top("Cart");
        let leaf = r.leaf(
            &top,
            "todo",
            &[T::changes(
                "app/models/cart.py::Cart.total",
                "round half to even, as the bank does",
            )],
        );
        let plan = r.plan();
        let notes = ListNotes::new()
            .note(
                "app/models/cart.py::Cart.total",
                Note::new("Why parse twice", "the total is parsed twice").tagged("rule"),
            )
            .note(
                "app/models/cart.py::Cart",
                Note::new("Cart", "a cart is never empty").tagged("rule"),
            )
            .note(
                "app/models/cart.py",
                Note::new("File", "one model, one file").tagged("rule"),
            )
            .note(
                "app",
                Note::new("App", "tests beside the code").tagged("rule"),
            );
        let got = told(&plan, &leaf, &notes);
        let titles: Vec<&str> = got
            .code_rules
            .iter()
            .map(|r| r.title.as_deref().unwrap())
            .collect();
        assert_eq!(titles, vec!["App", "File", "Cart", "Why parse twice"]);
    }

    #[test]
    fn a_task_above_the_leaves_is_told_its_documents_and_nothing_of_the_code_its_own_first() {
        let (r, project, cart, _, _) = minicart();
        let plan = r.plan();
        let got = told(&plan, &cart, &notes(&project, &cart));
        assert!(got.code_rules.is_empty() && got.context.is_empty() && got.writes.is_empty());
        assert_eq!(got.docs.len(), 2);
        assert_eq!(
            got.docs[0].source,
            Source::Task {
                task: cart.clone(),
                level: Level::Own
            },
            "its own file first, then the ones above it"
        );
        // the top of the plan is its own project
        let top = told(&plan, &project, &notes(&project, &cart));
        assert_eq!(
            top.docs[0].source,
            Source::Task {
                task: project.clone(),
                level: Level::Own
            }
        );
    }

    #[test]
    fn a_read_with_no_why_is_refused_by_the_check_of_a_why_with_the_reason() {
        let mut r = Rows::new();
        let top = r.top("Cart");
        let leaf = r.leaf(
            &top,
            "todo",
            &[T::creates("a.py::f", "the first of the two")],
        );
        let plan = r.plan();
        // a write has no why: its words are the leaf's description
        let touch = &plan.touches(&leaf)[0];
        assert_eq!(touch.why, None);
        assert_eq!(
            described(&plan, &leaf).map(|d| d.text).as_deref(),
            Some("the first of the two")
        );
        let problem = why::check(None).unwrap_err();
        assert_eq!(problem.reasons, vec![why::Reason::Missing]);
        assert!(problem.to_string().contains("missing"), "{problem}");
        let _ = n(&plan, "1");
    }

    // ---- the description: one walk up the tree (`model/00` §7)

    #[test]
    fn a_description_is_the_tasks_own_or_the_nearest_one_above_it_and_says_where_it_is_from() {
        let mut r = Rows::new();
        let top = r.raw(
            None,
            None,
            "title = \"Miniblog\"\ndescription = \"a small blog\"\n",
            &[],
        );
        let likes = r.raw(
            Some(&top),
            None,
            "title = \"Store likes\"\ndescription = \"where a like lives\"\n",
            &[],
        );
        let part = r.group(&likes, "A part with none");
        let own = r.leaf(
            &part,
            "todo",
            &[T::creates("a.py::f", "one user's one mark")],
        );
        let above = r.raw(
            Some(&part),
            None,
            "state = \"todo\"\n",
            &[T::creates("a.py::g", "")],
        );
        // a description that is only white space is none
        let blank = r.raw(
            Some(&part),
            None,
            "state = \"todo\"\ndescription = \"   \"\n",
            &[],
        );
        let plan = r.plan();
        let said = |id: &TaskId| described(&plan, id).map(|d| (d.text, d.from));
        // its own: from nobody
        assert_eq!(said(&own), Some(("one user's one mark".to_string(), None)));
        // none of its own, and none on the part above it: the nearest above, the part's parent
        assert_eq!(
            said(&above),
            Some(("where a like lives".to_string(), Some(likes.clone())))
        );
        assert_eq!(said(&blank), said(&above), "a blank one is none");
        // a parent without one has its parent's; the top has its own
        assert_eq!(
            said(&part),
            Some(("where a like lives".to_string(), Some(likes.clone())))
        );
        assert_eq!(said(&top), Some(("a small blog".to_string(), None)));
        // a task that is not in the plan has none
        assert_eq!(described(&plan, &TaskId::parse("zzzz").unwrap()), None);
    }

    #[test]
    fn a_task_with_no_description_anywhere_above_has_none() {
        let mut r = Rows::new();
        let top = r.top("Cart");
        let leaf = r.raw(
            Some(&top),
            None,
            "state = \"todo\"\n",
            &[T::reads("a.py::f", "to see it")],
        );
        let plan = r.plan();
        assert_eq!(described(&plan, &leaf), None);
        assert_eq!(told(&plan, &leaf, &ListNotes::new()).description, None);
    }

    // ---- documents (`model/07` §4.4)

    /// A project task with two documents (one `always`), a task with one of its own, and two leaves, one that names a document of the project.
    fn with_docs() -> (Rows, TaskId, TaskId, TaskId, TaskId) {
        let mut r = Rows::new();
        let project = r.raw(
            None,
            None,
            "title = \"Minicart\"\nhome = \"docs/\"\n\n[[doc]]\npath = \"style.md\"\nname = \"style\"\nalways = true\nwhy = \"how the blog is written\"\n\n[[doc]]\npath = \"likes.md\"\nname = \"likes\"\nwhy = \"what a like is\"\n\n[[doc]]\nurl = \"https://example.com/api\"\nname = \"api\"\nwhy = \"their routes\"\n",
            &[],
        );
        let whole = r.raw(
            Some(&project),
            None,
            "title = \"Add likes\"\n\n[[doc]]\npath = \"docs/own.md\"\nwhy = \"the unit's own\"\n",
            &[],
        );
        let plain = r.leaf(
            &whole,
            "todo",
            &[T::creates(
                "blog/models/like.py::Like",
                "one user's one mark",
            )],
        );
        let naming = r.raw(
            Some(&whole),
            None,
            "state = \"todo\"\ndocs = [\"likes\", \"nowhere\"]\n",
            &[T::creates(
                "blog/store/likes.py::save_like",
                "keep one like",
            )],
        );
        (r, project, whole, plain, naming)
    }

    #[test]
    fn a_task_that_names_no_document_sees_its_own_and_those_above_it_marked_always() {
        let (rows, project, whole, plain, _) = with_docs();
        let plan = rows.plan();
        let notes = ListNotes::new();
        let leaf = told(&plan, &plain, &notes);
        let seen: Vec<_> = leaf.docs.iter().map(|d| d.name.clone()).collect();
        assert_eq!(seen, vec![Some("style".to_string())]);
        // the path is read from the `home` of the task that holds it
        assert_eq!(leaf.docs[0].path.as_deref(), Some("docs/style.md"));
        assert_eq!(
            leaf.docs[0].source,
            Source::Task {
                task: project.clone(),
                level: Level::Project
            }
        );
        // the task sees its own, and the one marked always above it
        let own = told(&plan, &whole, &notes);
        let paths: Vec<_> = own.docs.iter().map(|d| d.path.clone().unwrap()).collect();
        assert_eq!(paths, vec!["docs/own.md", "docs/style.md"], "its own first, then the ones above it");
    }

    #[test]
    fn a_task_names_the_documents_above_it_it_needs_and_a_name_nobody_has_is_said() {
        let (rows, _, _, _, naming) = with_docs();
        let plan = rows.plan();
        let seen = told(&plan, &naming, &ListNotes::new());
        let names: Vec<_> = seen.docs.iter().filter_map(|d| d.name.clone()).collect();
        // `style` is always, `likes` is named; `api` is not named: it is not shown
        assert_eq!(names, vec!["style", "likes"]);
        assert_eq!(seen.unknown_docs, vec!["nowhere"]);
    }

    #[test]
    fn a_page_outside_the_repository_is_a_document_with_a_url_and_no_path() {
        let (rows, project, ..) = with_docs();
        let plan = rows.plan();
        // the top shows its own, all of them
        let top = told(&plan, &project, &ListNotes::new());
        assert_eq!(top.docs.len(), 3);
        assert_eq!(top.docs[2].url.as_deref(), Some("https://example.com/api"));
        assert_eq!(top.docs[2].path, None);
    }

    /// A top with two files (`rules.md` marked `always`, `glossary.md` named by a pointer), a part with a page and a file that is missing, and a leaf with `spec.md`, `notes.md` and `plan.md`.
    fn with_files() -> (Plan, TaskId, TaskId, TaskId, ListNotes) {
        let mut r = Rows::new();
        let top = r.raw(
            None,
            None,
            "title = \"Miniblog\"\n\n[[doc]]\nfile = \"rules.md\"\nalways = true\n\n[[doc]]\nfile = \"glossary.md\"\nname = \"words\"\nwhy = \"what we call things\"\n\n[[doc]]\nfile = \"scratch.md\"\n",
            &[],
        );
        let part = r.raw(
            Some(&top),
            None,
            "title = \"Add likes\"\n\n[[doc]]\nfile = \"design.html\"\nalways = true\n\n[[doc]]\nfile = \"gone.md\"\n",
            &[],
        );
        let leaf = r.leaf_with(
            &part,
            "todo",
            "docs = [\"words\", \"nowhere\"]\n",
            &[T::changes("blog/store/likes.py::count_likes", "count each user once")],
        );
        let notes = ListNotes::new()
            .file(&top, "rules.md", "stage files by path\nnever touch snapshots")
            .file(&top, "glossary.md", "a like is one user's one mark")
            .file(&top, "scratch.md", "the top's own scratch")
            .file(&top, "readme.txt", "not a document: no line, not .md")
            .file(&part, "design.html", "<p>one page</p>")
            .file(&part, "ideas.md", "an .md file above that is not always: not told")
            .file(&leaf, "likes-flow.html", "<p>the path of a like</p>")
            .file(&leaf, "spec.md", "the spec")
            .file(&leaf, "plan.md", "the words of the leaf")
            .file(&leaf, "notes.md", "a note\nof two lines");
        (r.plan(), top, part, leaf, notes)
    }

    #[test]
    fn a_task_has_its_own_files_pages_first_then_plan_then_by_name_and_then_the_always_files_above_it_with_their_text() {
        let (plan, top, part, leaf, notes) = with_files();
        let got = told(&plan, &leaf, &notes);
        let seen: Vec<(String, bool, Option<&str>)> = got
            .docs
            .iter()
            .map(|d| (d.called(), d.text.is_some(), d.text.as_deref()))
            .collect();
        assert_eq!(
            seen.iter().map(|(n, p, _)| (n.as_str(), *p)).collect::<Vec<_>>(),
            vec![
                // a page is a document with no line, and it comes first (`build/06` DOC1); its text is never the brief's
                ("likes-flow.html", false),
                ("plan.md", true),
                ("notes.md", true),
                ("spec.md", true),
                // the top first, in the order of its lines (the one marked `always`, then the one a pointer names, never printed), then the part, marked `always`: a page, named and never printed
                ("rules.md", true),
                ("words", false),
                ("design.html", false),
            ],
            "{seen:?}"
        );
        assert_eq!(seen[2].2, Some("a note\nof two lines"));
        // the pages: marked, and their words are there for the screen and nowhere a brief reads
        let pages: Vec<(&str, bool, Option<&str>)> = got.docs.iter().filter(|d| d.page).map(|d| (d.called_file(), d.always, d.page_text.as_deref())).collect();
        assert_eq!(pages, vec![("likes-flow.html", false, Some("<p>the path of a like</p>")), ("design.html", true, Some("<p>one page</p>"))]);
        assert!(got.docs.iter().filter(|d| !d.page).all(|d| d.page_text.is_none()));
        // where each is from
        let from: Vec<&Source> = got.docs.iter().map(|d| &d.source).collect();
        let task = |t: &TaskId, level| Source::Task { task: t.clone(), level };
        assert_eq!(from[0], &task(&leaf, Level::Own));
        assert_eq!(from[4], &task(&top, Level::Project));
        assert_eq!(from[6], &task(&part, Level::Above));
        // the pointer that matches nothing is said; `words` is named by its line's `name`, and has its why
        assert_eq!(got.unknown_docs, vec!["nowhere"]);
        assert_eq!(got.docs[5].why.as_deref(), Some("what we call things"));
        assert_eq!(got.docs[5].file.as_deref(), Some("glossary.md"));
    }

    #[test]
    fn a_page_is_found_by_a_pointer_without_its_ending_and_a_path_that_ends_in_html_is_a_page_and_a_url_never_is() {
        let mut r = Rows::new();
        let top = r.raw(
            None,
            None,
            "title = \"Miniblog\"\nhome = \"docs/\"\n\n[[doc]]\nfile = \"flow.html\"\n\n[[doc]]\npath = \"pages/map.HTML\"\nname = \"map\"\n\n[[doc]]\npath = \"api.md\"\n\n[[doc]]\nurl = \"https://example.com/p.html\"\n",
            &[],
        );
        let leaf = r.leaf_with(&top, "todo", "docs = [\"flow\", \"map\"]\n", &[T::changes("blog/store/likes.py::count_likes", "count each user once")]);
        let notes = ListNotes::new().file(&top, "flow.html", "<p>flow</p>");
        let plan = r.plan();
        let own = told(&plan, &top, &notes);
        let seen: Vec<(String, bool, Option<&str>)> = own.docs.iter().map(|d| (d.called(), d.page, d.page_text.as_deref())).collect();
        assert_eq!(
            seen,
            vec![
                ("flow.html".to_string(), true, Some("<p>flow</p>")),
                ("map".to_string(), true, None),
                ("docs/api.md".to_string(), false, None),
                ("https://example.com/p.html".to_string(), false, None),
            ],
            "a file, a path and a url: the path's ending is read in any case, a url is never a page"
        );
        // under it, `docs` names a page by its file without the ending, and a path page by its name: named, with no text
        let under = told(&plan, &leaf, &notes);
        let seen: Vec<(String, bool, bool)> = under.docs.iter().map(|d| (d.called(), d.page, d.text.is_some() || d.page_text.is_some())).collect();
        assert_eq!(seen, vec![("flow.html".to_string(), true, false), ("map".to_string(), true, false)], "{seen:?}");
        assert!(under.unknown_docs.is_empty(), "{:?}", under.unknown_docs);
    }

    #[test]
    fn a_file_is_a_document_when_it_is_md_or_a_line_names_it_and_a_named_file_that_is_not_there_is_missing() {
        let (plan, _, part, _, notes) = with_files();
        let got = told(&plan, &part, &notes);
        let seen: Vec<(String, bool, bool)> = got.docs.iter().map(|d| (d.called(), d.text.is_some(), d.missing)).collect();
        // its own: its lines in their order, `design.html` (a page: it has no text a brief reads) and `gone.md` (a line names it, and it is not there), then `ideas.md` (any .md file, with no line)
        assert_eq!(
            seen,
            vec![
                ("design.html".to_string(), false, false),
                ("gone.md".to_string(), false, true),
                ("ideas.md".to_string(), true, false),
                ("rules.md".to_string(), true, false),
            ]
            .into_iter()
            .collect::<Vec<_>>(),
            "{seen:?}"
        );
        // a `.txt` file with no line is never a document, and neither is `scratch.md` of the top, which is not always
        let top_files: Vec<String> = told(&plan, &plan.path_to(&part)[0], &notes).docs.iter().map(DocRef::called).collect();
        assert!(!top_files.contains(&"readme.txt".to_string()), "{top_files:?}");
    }

    #[test]
    fn a_pointer_names_a_file_of_a_task_above_by_its_file_with_or_without_md_and_a_path_a_url_and_a_file_are_named_never_printed() {
        let mut r = Rows::new();
        let top = r.raw(
            None,
            None,
            "title = \"Miniblog\"\n\n[[doc]]\nfile = \"storage.md\"\n\n[[doc]]\npath = \"docs/api.md\"\nname = \"api\"\nwhy = \"the routes\"\n\n[[doc]]\nurl = \"https://example.com/x\"\nname = \"x\"\n",
            &[],
        );
        let leaf = r.leaf_with(
            &top,
            "todo",
            "docs = [\"storage\", \"api\", \"x\"]\n",
            &[T::changes("blog/a.py::f", "change the thing a little")],
        );
        let plan = r.plan();
        let notes = ListNotes::new().file(&top, "storage.md", "where the store is");
        let got = told(&plan, &leaf, &notes);
        let seen: Vec<(String, Option<&str>, Option<&str>, bool)> = got
            .docs
            .iter()
            .map(|d| (d.called(), d.path.as_deref(), d.url.as_deref(), d.text.is_some()))
            .collect();
        assert_eq!(
            seen,
            vec![
                ("storage.md".to_string(), None, None, false),
                ("api".to_string(), Some("docs/api.md"), None, false),
                ("x".to_string(), None, Some("https://example.com/x"), false),
            ],
            "{seen:?}"
        );
        assert!(got.unknown_docs.is_empty());
    }

    // ---- children: how many a parent has before `plan` says so

    /// A top with `n` children of one leaf each, and the top's own extra lines.
    fn with_children(n: usize, top_rest: &str) -> (Rows, TaskId, Vec<TaskId>) {
        let mut r = Rows::new();
        let top = r.raw(None, None, &format!("title = \"Miniblog\"\n{top_rest}"), &[]);
        let kids: Vec<TaskId> = (0..n).map(|i| r.draft(&top, &format!("idea {i}"))).collect();
        (r, top, kids)
    }

    #[test]
    fn a_parent_has_two_to_five_children_built_in_and_is_named_wide_or_single_outside_it() {
        for (n, outside) in [(1, Some(Outside::Single)), (2, None), (5, None), (6, Some(Outside::Wide)), (7, Some(Outside::Wide))] {
            let (r, top, _) = with_children(n, "");
            let plan = r.plan();
            let seen = fit(&plan, &top).expect("a parent");
            assert_eq!((seen.count, seen.outside), (n, outside), "{n} children");
            assert_eq!(seen.limit.layer, Some(when::Layer::BuiltIn));
        }
        let (r, top, kids) = with_children(7, "");
        let plan = r.plan();
        assert_eq!(fit(&plan, &top).unwrap().tip(), "7 children: the limit is 2–5");
        assert_eq!(fit(&plan, &top).unwrap().says("Miniblog").as_deref(), Some("7 children under Miniblog: group them"));
        // a leaf has no limit to keep
        assert!(fit(&plan, &kids[0]).is_none());
        let (r, top, _) = with_children(1, "");
        let plan = r.plan();
        assert_eq!(fit(&plan, &top).unwrap().says("Miniblog").as_deref(), Some("1 child under Miniblog: is it a split?"));
    }

    #[test]
    fn a_draft_counts_as_a_child_and_a_dropped_task_does_not() {
        let (mut r, top, kids) = with_children(6, "");
        assert_eq!(fit(&r.plan(), &top).unwrap().count, 6, "six drafts: ideas count");
        r.restate(&kids[0], "dropped");
        let plan = r.plan();
        let seen = fit(&plan, &top).unwrap();
        assert_eq!((seen.count, seen.outside), (5, None), "one dropped: five are left");
        // all but one dropped: one child counts
        let (mut r, top, kids) = with_children(3, "");
        r.restate(&kids[0], "dropped");
        r.restate(&kids[1], "dropped");
        assert_eq!(fit(&r.plan(), &top).unwrap().outside, Some(Outside::Single));
    }

    #[test]
    fn a_line_on_a_task_wins_over_the_settings_and_each_side_it_leaves_out_is_the_next_lines() {
        // `{ max = 9 }` on the top: nine are fine, and the least is built in: two
        let (r, top, _) = with_children(7, "children = { max = 9 }\n");
        let plan = r.plan();
        let got = children(&plan, &top);
        assert_eq!((got.value, got.from, got.kind, got.layer), (Children::between(2, 9), None, None, None));
        assert_eq!(got.besides.map(|(side, at)| (side, at.layer)), Some((Side::Least, Some(when::Layer::BuiltIn))), "the least is from built in");
        assert_eq!(fit(&plan, &top).unwrap().outside, None);
        let (r, top, _) = with_children(1, "children = { max = 9 }\n");
        assert_eq!(fit(&r.plan(), &top).unwrap().outside, Some(Outside::Single), "the least of built in holds");
        // `{ min = 3 }` alone has the most of built in: five
        let (r, top, _) = with_children(12, "children = { min = 3 }\n");
        assert_eq!(fit(&r.plan(), &top).unwrap().outside, Some(Outside::Wide));
        let (r, top, _) = with_children(2, "children = { min = 3 }\n");
        let plan = r.plan();
        let seen = fit(&plan, &top).unwrap();
        assert_eq!((seen.outside, seen.count), (Some(Outside::Single), 2), "two are under the least of three");
        assert_eq!(seen.says("Miniblog").as_deref(), Some("2 children under Miniblog: the limit is 3–5"));
        assert_eq!(seen.tip(), "2 children: the limit is 3–5");
        let (r, top, _) = with_children(3, "children = { min = 3 }\n");
        assert_eq!(fit(&r.plan(), &top).unwrap().outside, None);
        // a line with both sides is one source
        let (r, top, _) = with_children(7, "children = { min = 1, max = 9 }\n");
        assert_eq!(children(&r.plan(), &top).besides, None);
        // a task above says it, for the parent under it: its source is that task
        let mut r = Rows::new();
        let top = r.raw(None, None, "title = \"Miniblog\"\nchildren = { min = 1, max = 3 }\n", &[]);
        let part = r.group(&top, "Likes");
        for i in 0..4 {
            r.draft(&part, &format!("idea {i}"));
        }
        let plan = r.plan();
        let got = children(&plan, &part);
        assert_eq!((got.value, got.from), (Children::between(1, 3), Some(&top)));
        assert_eq!(fit(&plan, &part).unwrap().outside, Some(Outside::Wide), "four under a limit of three");
        // and the part's own line is nearer: `"any"` says no limit on both sides, so nothing under it is asked
        let mut r = Rows::new();
        let top = r.raw(None, None, "title = \"Miniblog\"\nchildren = { min = 1, max = 3 }\n", &[]);
        let part = r.raw(Some(&top), None, "title = \"Likes\"\nchildren = \"any\"\n", &[]);
        for i in 0..9 {
            r.draft(&part, &format!("idea {i}"));
        }
        let plan = r.plan();
        assert_eq!(fit(&plan, &part).unwrap().outside, None);
        assert_eq!(children(&plan, &part).value, Children::Any);
        // a part that says one side takes the other from the task above, before the settings
        let mut r = Rows::new();
        let top = r.raw(None, None, "title = \"Miniblog\"\nchildren = { min = 3, max = 4 }\n", &[]);
        let part = r.raw(Some(&top), None, "title = \"Likes\"\nchildren = { max = 8 }\n", &[]);
        for i in 0..2 {
            r.draft(&part, &format!("idea {i}"));
        }
        let plan = r.plan();
        let got = children(&plan, &part);
        assert_eq!(got.value, Children::between(3, 8), "the most is the part's, the least is Miniblog's");
        assert_eq!(got.besides.map(|(side, at)| (side, at.from)), Some((Side::Least, Some(&top))));
        assert_eq!(fit(&plan, &part).unwrap().outside, Some(Outside::Single));
        // every child dropped: it has none, and says nothing
        let (mut r, top, kids) = with_children(2, "");
        r.restate(&kids[0], "dropped");
        r.restate(&kids[1], "dropped");
        assert_eq!(fit(&r.plan(), &top).unwrap().outside, None);
    }

    #[test]
    fn a_kind_is_any_by_its_table_and_a_clone_beats_the_project_beats_built_in() {
        // a kind of the project's own, `backlog`: `children = "any"` in its table
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let users = r.raw(Some(&top), None, "title = \"update every user\"\nkind = \"backlog\"\n", &[]);
        for i in 0..6 {
            r.draft(&users, &format!("user {i}"));
        }
        let plan = r.plan_with(crate::tasks::kinds::Kinds::parse("[tasks.kind.backlog]\nchildren = \"any\"\n"));
        let got = children(&plan, &users);
        assert_eq!((got.value, got.kind, got.from), (Children::Any, Some("backlog"), None));
        assert_eq!(fit(&plan, &users).unwrap().outside, None, "six under a backlog parent");
        // with no table for the kind, the word is a word and the built-in limit holds
        assert_eq!(fit(&r.plan(), &users).unwrap().outside, Some(Outside::Wide));
        // the files of settings: the project's, then the clone's over it
        let project = when::Settings::parse(Some("[tasks]\nchildren = { min = 2, max = 8 }\n"), None);
        let plan = r.plan_in(crate::tasks::kinds::Kinds::none(), project);
        let got = children(&plan, &users);
        assert_eq!((got.value, got.layer), (Children::between(2, 8), Some(when::Layer::Project)));
        assert_eq!(fit(&plan, &users).unwrap().outside, None);
        let both = when::Settings::parse(Some("[tasks]\nchildren = { min = 2, max = 8 }\n"), Some("children = { max = 4 }\n"));
        let plan = r.plan_in(crate::tasks::kinds::Kinds::none(), both);
        let got = children(&plan, &users);
        assert_eq!((got.value, got.layer), (Children::between(2, 4), Some(when::Layer::Clone)), "the most is the clone's, the least the project's");
        assert_eq!(got.besides.map(|(side, at)| (side, at.layer)), Some((Side::Least, Some(when::Layer::Project))));
        assert_eq!(fit(&plan, &users).unwrap().outside, Some(Outside::Wide));
        // the project says a most and no least: the least is built in
        let project = when::Settings::parse(Some("[tasks]\nchildren = { max = 8 }\n"), None);
        let plan = r.plan_in(crate::tasks::kinds::Kinds::none(), project);
        let got = children(&plan, &users);
        assert_eq!((got.value, got.layer), (Children::between(2, 8), Some(when::Layer::Project)));
        assert_eq!(got.besides.map(|(side, at)| (side, at.layer)), Some((Side::Least, Some(when::Layer::BuiltIn))));
    }

    // ---- kinds: a kind is lines on the task, under the task's own

    /// A top, a part of the kind `kind` (when given) and a leaf two levels under it, and the kinds of a project that has the six.
    fn kinded(kind: &str, leaf_rest: &str) -> (Plan, TaskId, TaskId, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let part = r.raw(Some(&top), None, &format!("title = \"Fix likes\"\nkind = \"{kind}\"\n"), &[]);
        let mid = r.group(&part, "Count them");
        let leaf = r.leaf_with(
            &mid,
            "todo",
            leaf_rest,
            &[T::changes("blog/store/likes.py::count_likes", "count each user once")],
        );
        (r.plan_with(crate::tasks::kinds::defaults()), top, part, leaf)
    }

    #[test]
    fn a_spike_is_an_experiment_with_no_reviewers_though_neither_line_is_typed_and_stops_being_one_when_its_table_loses_the_line() {
        let (plan, _, part, leaf) = kinded("spike", "");
        for id in [&part, &leaf] {
            let e = experiment(&plan, id).expect("the kind says it");
            assert!(e.value);
            assert_eq!(e.kind.as_deref(), Some("spike"));
            assert_eq!(reviewers(&plan, id).map(|h| h.value), Some(vec![]));
        }
        assert_eq!(experiment(&plan, &leaf).unwrap().from, Some(part.clone()), "from the part above, by its kind");
        assert_eq!(experiment(&plan, &part).unwrap().from, None, "its own kind");
        // the table without `experiment`
        let text = crate::tasks::kinds::defaults_text(&["spike"], true).replace("experiment  = true\n", "");
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let p = r.raw(Some(&top), None, "title = \"Try it\"\nkind = \"spike\"\n", &[]);
        let plan = r.plan_with(crate::tasks::kinds::Kinds::parse(&text));
        assert!(!is_experiment(&plan, &p));
        assert_eq!(experiment(&plan, &p), None);
        // a line typed on the task is the task's own and wins over its kind's
        let (plan, _, _, leaf) = kinded("spike", "experiment = false\n");
        assert_eq!(experiment(&plan, &leaf).map(|h| (h.value, h.kind)), Some((false, None)));
    }

    #[test]
    fn a_kind_on_a_parent_brings_its_instruction_to_a_leaf_two_levels_down_with_its_source_and_the_instructions_add_up_the_top_first() {
        let (plan, top, part, leaf) = kinded("bug", "kind = \"research\"\n");
        let got = instructions(&plan, &leaf);
        assert_eq!(
            got.iter().map(|i| (i.kind.as_str(), i.from.clone())).collect::<Vec<_>>(),
            vec![("bug", Some(part.clone())), ("research", None)],
            "the part's first, then the leaf's own kind's"
        );
        assert!(got[0].text.starts_with("Write the failing test first"));
        assert!(instructions(&plan, &top).is_empty());
        // the part's own: from no one
        assert_eq!(instructions(&plan, &part).len(), 1);
        assert_eq!(instructions(&plan, &part)[0].from, None);
    }

    #[test]
    fn research_is_no_code_and_a_question_is_assigned_to_you_with_no_line_typed_and_a_line_typed_wins() {
        let (plan, _, part, leaf) = kinded("research", "");
        assert!(is_no_code(&plan, &part), "research brings no-code");
        assert_eq!(assigned(&plan, &part), None, "and assigns it to nobody");
        let held = no_code(&plan, &leaf).expect("the leaf is under it");
        assert_eq!((held.from, held.kind.as_deref()), (Some(part.clone()), Some("research")));
        // a question: no-code and you
        let (plan, _, part, leaf) = kinded("question", "");
        assert!(is_yours(&plan, &leaf));
        assert_eq!(assigned(&plan, &leaf).unwrap().kind.as_deref(), Some("question"));
        // the leaf says `claude`: its own line wins over the kind of the part above
        let (plan, ..) = kinded("question", "assigned = \"claude\"\nno-code = false\n");
        let leaf = n(&plan, "1.1.1");
        assert_eq!(assigned(&plan, &leaf).map(|h| (h.value, h.kind)), Some(("claude".to_string(), None)));
        assert!(!is_no_code(&plan, &leaf));
        let _ = part;
    }

    #[test]
    fn a_word_with_no_table_brings_nothing_and_a_removed_table_takes_what_it_brought() {
        let (plan, _, part, _) = kinded("refactor", "");
        assert!(instructions(&plan, &part).is_empty());
        assert_eq!(plan.kinds.icon_of("refactor"), crate::tasks::kinds::PLAIN_ICON);
        // `bug` with the tables gone: the word is kept, and brings no instruction
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let p = r.raw(Some(&top), None, "title = \"Fix it\"\nkind = \"bug\"\n", &[]);
        let plan = r.plan();
        assert!(instructions(&plan, &p).is_empty());
        assert_eq!(plan.task(&p).unwrap().file.kind.as_deref(), Some("bug"));
    }

    #[test]
    fn a_kind_of_the_projects_own_has_its_icon_and_its_instruction() {
        let kinds = crate::tasks::kinds::Kinds::parse(
            "format = 1\n[tasks.kind.spec]\nicon = \"book\"\ninstruction = \"Write it before the code.\"\n",
        );
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let p = r.raw(Some(&top), None, "title = \"The spec\"\nkind = \"spec\"\n", &[]);
        let plan = r.plan_with(kinds);
        assert_eq!(plan.kinds.icon_of("spec"), "book");
        assert_eq!(instructions(&plan, &p)[0].text, "Write it before the code.");
    }

    #[test]
    fn a_bug_brings_review_to_a_leaf_two_levels_down_with_its_source_a_leaf_that_says_false_is_not_reviewed_and_the_nearest_branch_wins() {
        let (plan, top, part, leaf) = kinded("bug", "");
        assert!(is_reviewed(&plan, &leaf));
        let held = review(&plan, &leaf).unwrap();
        assert_eq!((held.from, held.kind.as_deref()), (Some(part.clone()), Some("bug")));
        assert_eq!(review(&plan, &part).unwrap().from, None, "its own kind");
        assert!(!is_reviewed(&plan, &top));
        // a feature is reviewed too (`model/00` §4: a feature and a bug are reviewed when they close); a spike is not
        let (plan, _, part, leaf) = kinded("feature", "");
        assert!(is_reviewed(&plan, &leaf));
        assert_eq!(review(&plan, &leaf).map(|h| (h.from, h.kind)), Some((Some(part), Some("feature".to_string()))));
        let (plan, _, _, leaf) = kinded("spike", "");
        assert!(!is_reviewed(&plan, &leaf));
        // `review = false` on the leaf: its own line wins over the kind of the part above
        let (plan, _, _, leaf) = kinded("bug", "review = false\n");
        assert_eq!(review(&plan, &leaf).map(|h| (h.value, h.kind)), Some((false, None)));
        assert!(!is_reviewed(&plan, &leaf));
        // a branch: the nearest wins, and it is a task's line (a kind may hold one too)
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let part = r.raw(Some(&top), None, "title = \"Fix likes\"\nbranch = \"fix-likes\"\n", &[]);
        let inner = r.raw(Some(&part), None, "title = \"Count them\"\nbranch = \"fix-count\"\n", &[]);
        let leaf = r.leaf(&inner, "todo", &[T::changes("blog/store/likes.py::count_likes", "count each user once")]);
        let other = r.leaf(&part, "todo", &[T::changes("blog/feed.py::rank_posts", "rank by likes first")]);
        let plan = r.plan();
        assert_eq!(branch(&plan, &leaf).map(|h| (h.value, h.from)), Some(("fix-count".to_string(), Some(inner))));
        assert_eq!(branch(&plan, &other).map(|h| (h.value, h.from)), Some(("fix-likes".to_string(), Some(part))));
        assert_eq!(branch(&plan, &top), None);
    }

    #[test]
    fn check_commit_and_a_row_of_when_in_a_kinds_table_are_read_as_if_written_on_the_task_and_the_tasks_own_line_wins() {
        let kinds = crate::tasks::kinds::Kinds::parse(
            "format = 1\n[tasks.kind.release]\nicon = \"tag\"\ncheck = \"pytest -q\"\ncommit = \"release: cut it\"\n[tasks.kind.release.when]\ngone = \"you\"\n",
        );
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let part = r.raw(Some(&top), None, "title = \"Cut 0.2\"\nkind = \"release\"\n", &[]);
        let leaf = r.leaf(&part, "todo", &[T::changes("blog/version.py::VERSION", "bump the version to 0.2")]);
        let own = r.raw(Some(&top), None, "title = \"Cut 0.3\"\nkind = \"release\"\ncheck = \"pytest tests/\"\ncommit = true\n\n[when]\ngone = \"agent\"\n", &[]);
        let plan = r.plan_with(kinds);
        // the task's kind brings them: it is the kind's, said so, and from no task above
        let held = check(&plan, &part).expect("its kind's check");
        assert_eq!((held.value.as_str(), held.from, held.kind.as_deref()), ("pytest -q", None, Some("release")));
        assert_eq!(commit(&plan, &part).map(|h| h.value), Some(CommitMark::Message("release: cut it".to_string())));
        // a check and a commit are not inherited: a leaf under the part has neither
        assert_eq!((check(&plan, &leaf), commit(&plan, &leaf)), (None, None));
        // a row of `[when]` is: the nearest wins
        let held = when(&plan, &leaf, "gone").expect("from the kind of the part above");
        assert_eq!((held.value.as_str(), held.from, held.kind.as_deref()), ("you", Some(part.clone()), Some("release")));
        assert_eq!(when(&plan, &leaf, "renamed"), None);
        // the task's own line wins over its kind's
        let held = check(&plan, &own).unwrap();
        assert_eq!((held.value.as_str(), held.kind), ("pytest tests/", None));
        assert_eq!(commit(&plan, &own).map(|h| h.value), Some(CommitMark::Auto));
        assert_eq!(when(&plan, &own, "gone").map(|h| (h.value, h.kind)), Some(("agent".to_string(), None)));
        // a word with no table brings none
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let bare = r.raw(Some(&top), None, "title = \"Cut\"\nkind = \"release\"\n", &[]);
        assert_eq!((check(&r.plan(), &bare), commit(&r.plan(), &bare)), (None, None));
    }

    // ---- a note as its file holds it

    #[test]
    fn a_note_is_read_from_its_file_with_its_header_its_title_and_its_words() {
        let note = Note::from_markdown(
            "---\nauthor: test\ntags: [rule, Models]\nskills: [pydantic-models, \"db\"]\ncheck: pytest tests/models\n---\n# Models\n\nEvery model has an id.\nOne model, one file.\n",
            "models",
        );
        assert_eq!(note.title, "Models");
        assert_eq!(note.tags, vec!["rule", "models"]);
        assert_eq!(note.skills, vec!["pydantic-models", "db"]);
        assert_eq!(note.check.as_deref(), Some("pytest tests/models"));
        assert_eq!(note.body, "Every model has an id.\nOne model, one file.");
        // no header, no heading: the file's name is the title, and the whole text the words
        let bare = Note::from_markdown("just words\r\n", "bare");
        assert_eq!(
            (bare.title.as_str(), bare.body.as_str()),
            ("bare", "just words")
        );
        assert!(bare.tags.is_empty() && bare.skills.is_empty());
        // the block form of a list
        let block = Note::from_markdown("---\nskills:\n  - a\n  - b\n---\n# T\n", "t");
        assert_eq!(block.skills, vec!["a", "b"]);
    }

    #[test]
    fn the_rules_that_reach_a_node_are_the_ones_above_it_by_path_with_no_task_and_no_id_asked() {
        let notes = ListNotes::new()
            .note("blog", Note::new("Layout", "tests beside").tagged("rule"))
            .note(
                "blog/models/post.py::Post",
                Note::new("Why", "history").tagged("plan"),
            );
        // `blog/models` has no note: it is a step on the way
        let (rules, skills) = reaching(&a("blog/models/post.py::Post"), &None, &notes);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].source, Source::Note(a("blog")));
        assert!(skills.is_empty());
    }
}
