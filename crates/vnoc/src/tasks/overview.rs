//! The Overview, ready to draw (`docs/29-tasks/screens/02-the-screens-plan.md` §5.1, `build/05` TK33c): where the project, or the task in focus, stands, on one screen.
//! **Every part, count, order and word is made here** (P1): the page draws what it is given.
//!
//! The parts, in the order the page draws them: **the head** (the title, the size, one bar and the counts by state) · **your turn** · **late · due soon** · **the work**
//! (one card for each task directly under the focus) · **next up** · **stuck** · **busy nodes** · **lately** · **documents**. A part with nothing says so in its own words
//! (`empty`), but *late · due soon*, which is not drawn when there is none.
//!
//! *Under the focus* is the focus itself and everything under it (the dropped are none). At the top it is every task of the plan.
//!
//! A part has **every row**, not the first few: the page puts each part in a box that scrolls by itself, and the part's `count` is what its head says.
//!
//! **Stuck** is what will not move unless someone acts (`screens/02` §5.1): a leaf that waits for a task that is proposed (it needs a yes), a draft (it needs a plan) or dropped.
//! A leaf that waits for a task that can move is not stuck: waiting is the plan working.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;

use super::act;
use super::backlog::owners_of;
use super::brief;
use super::compute::{Computed, DueMark, Shown, due};
use super::day::{self, Day};
use super::ghost_tree::{Gone, gone};
use super::ghosts::{is_open, leaf_touches};
use super::id::TaskId;
use super::list::{
    self, Crumb, ListAsk, ListDue, ListRow, PlanHint, crumbs_of, gather, plan_hint, plural,
};
use super::log::{AnswerState, Log, Record};
use super::order::is_idea;
use super::plan::{Plan, Problem};
use super::sections::{self, NodeRef};
use super::serve::{
    BarPiece, Draw, Legend, NO_TASKS, NOTHING_WAITS, RowKind, RowView, TurnRowView, bar_of, legend,
    turn_row, waited_words,
};
use super::task::Stored;
use super::turn;

// ------------------------------------------------------------------------------------------------------------------ what is asked

/// What a request for the Overview asks: only where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverviewAsk {
    /// the task the page is focused on; none is the project
    pub focus: Option<TaskId>,
}

impl OverviewAsk {
    pub fn from_words(focus: Option<&str>) -> Result<OverviewAsk, String> {
        Ok(OverviewAsk {
            focus: match focus.filter(|f| !f.is_empty()) {
                Some(id) => Some(TaskId::parse(id).map_err(|_| format!("`{id}` is no task id"))?),
                None => None,
            },
        })
    }

    /// The ask as one text: what the core keeps an answer under.
    pub fn key(&self) -> String {
        self.focus
            .as_ref()
            .map_or(String::new(), ToString::to_string)
    }
}

// ------------------------------------------------------------------------------------------------------------------ what is answered

/// A part: every row of it, how many there are, and what to say when there are none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Part<T> {
    pub count: usize,
    pub rows: Vec<T>,
    pub empty: Option<String>,
    /// what the box shows, in what order, and what a click does (TK33f): the words of `ABOUT`, whole, also when the box is empty
    pub about: &'static str,
}

fn part<T>(name: &str, rows: Vec<T>, empty: &str) -> Part<T> {
    Part {
        count: rows.len(),
        empty: rows.is_empty().then(|| empty.to_string()),
        rows,
        about: about(name),
    }
}

/// What each box of the Overview says of itself (TK33f, `docs/29-tasks/build/05`): its `?` opens a card with these words. Written once, here, one line for each part: *no word of a box is the page's*. The key is the part's name in the answer.
pub const ABOUT: [(&str, &str); 8] = [
    (
        "your_turn",
        "Everything that waits for a person: plans to approve, questions to answer, leaves to review. The one that has waited longest is first. Look selects it; the other buttons act on it.",
    ),
    (
        "due",
        "Tasks that are late, then those due within 7 days, each with its date. Not drawn when there are none. A click selects the task.",
    ),
    (
        "work",
        "One card for each task directly under what you are looking at: those in work first, then the proposed. A click selects it; ⌖ or a double-click goes in. Drafts are one line below.",
    ),
    (
        "next_up",
        "The leaves that can start now. The one most other leaves wait for is first, then the plan's order.",
    ),
    (
        "stuck",
        "The leaves that will not move unless someone acts: they wait for a plan nobody approved, for a draft that needs a plan, or for a task that was dropped or deleted. The one that has waited longest is first. A click goes to the task that would move it.",
    ),
    (
        "busy",
        "The nodes with the most open tasks on them, whatever the tasks do to them. Where two tasks meet is where a plan goes wrong. A click opens the node's file.",
    ),
    (
        "lately",
        "The newest lines of the logs of everything under what you are looking at, from everyone, newest first.",
    ),
    (
        "documents",
        "The documents of the task you are looking at and of the tasks above it, each with what it is. A click opens it; an .html opens as a page.",
    ),
];

/// The words of a box: the part's name in the answer.
fn about(part: &str) -> &'static str {
    ABOUT
        .iter()
        .find(|(name, _)| *name == part)
        .map(|(_, words)| *words)
        .expect("every part has its words")
}

/// The head: what is in focus, how big it is, and where it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Head {
    /// the focus's title; at the top the project's name
    pub title: String,
    /// `3 tasks · 10 leaves`, or for a task `6 leaves · 5 nodes · 3 files`
    pub size: String,
    /// the counts by state, in the bar's words: `3 done · 1 doing · 2 ready`
    pub counts: String,
    /// the one bar: the same as the List's, on every level
    pub bar: Vec<BarPiece>,
    pub leaves: usize,
}

/// A task named by where it is: for a link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaskRef {
    pub id: String,
    pub number: Option<String>,
    pub line: String,
}

/// A task that is late or due soon, with its line of TK33a.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DueRow {
    #[serde(flatten)]
    pub row: RowView,
    pub due: ListDue,
    /// `late` · `due soon`
    pub when: &'static str,
}

/// *Late · due soon*: nothing is drawn when there is none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DuePart {
    pub count: usize,
    pub late: usize,
    pub soon: usize,
    pub rows: Vec<DueRow>,
    /// what the box shows (TK33f)
    pub about: &'static str,
}

/// Drafts, as one line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DraftsLine {
    pub count: usize,
    /// `3 drafts, not planned yet`
    pub text: String,
    /// where its click goes: `backlog` when they are ideas (drafts under the project, or a release), `list` for the draft parts of a task
    pub to: &'static str,
}

/// The work: a card for each task directly under the focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkPart {
    /// the cards there are
    pub count: usize,
    pub rows: Vec<ListRow>,
    pub drafts: Option<DraftsLine>,
    pub empty: Option<String>,
    /// what the box shows (TK33f)
    pub about: &'static str,
}

/// A ready leaf, and how many wait for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NextRow {
    #[serde(flatten)]
    pub row: RowView,
    pub waited_by: usize,
    /// `2 wait for it`; empty when none does
    pub words: String,
}

/// A leaf that will not move unless someone acts, and what would move it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StuckRow {
    #[serde(flatten)]
    pub row: RowView,
    /// the task the words name: the plan to approve, the draft to plan, the dropped task. A click on the words goes there
    pub waits: Option<TaskRef>,
    /// what would move it, in words: `needs your yes on Follow users`
    pub text: String,
    /// why the leaf waits for it, in the panel's words: `reads Post +1`
    pub why: String,
    /// since when it has waited (UTC)
    pub since: Option<String>,
    /// `40 min`
    pub waited: Option<String>,
}

/// A node that open tasks meet on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BusyRow {
    pub node: NodeRef,
    /// the file a click opens; none for a folder
    pub file: Option<String>,
    pub count: usize,
    /// `2 tasks`
    pub words: String,
    /// which tasks: `1.2.2 · 3`
    pub title: String,
}

/// One line of a log: when, who, what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LatelyRow {
    pub at: String,
    /// how long ago: `18 min ago`, `yesterday`, `1 Dec`
    pub words: String,
    pub by: String,
    /// `approved`, `finished`, …
    pub what: String,
    pub task: TaskRef,
    /// the line whole: `you approved 1 Add likes`
    pub text: String,
}

/// A document of the focus or of a task above it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocRow {
    /// `plan` (the focus's own `plan.md`) · `path` (a file of the project) · `url` (a page outside it)
    pub kind: &'static str,
    pub at: String,
    pub name: Option<String>,
    /// what it is: the document's why, or the first line of a plan
    pub why: String,
    /// whose it is: `this task`, `the project`, or the title of the task above
    pub from: String,
    pub from_id: String,
    /// a page for people: a `path` that ends in `.html` (`docs::is_page`); a click opens it live in a tab of its own
    pub html: bool,
}

/// The Overview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OverviewView {
    /// whether there is a store at all
    pub store: bool,
    pub rev: u64,
    /// the top task's title, else the folder the project is in
    pub project: String,
    /// the top task is outside its limit of children: a dim count after the project's name (the top has no row of its own at the top)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_children: Option<super::serve::ChildCount>,
    /// with no store, or no task: the words to say instead of the parts
    pub message: Option<String>,
    pub plan_hint: Option<PlanHint>,
    /// the task above the tasks (the project's); none when the plan has none
    pub top: Option<String>,
    pub focus: Option<String>,
    /// the focus the page asked for is not in the plan any more: this is the project
    pub focus_gone: Option<String>,
    pub crumbs: Vec<Crumb>,
    pub head: Head,
    pub your_turn: Part<TurnRowView>,
    pub due: DuePart,
    pub work: WorkPart,
    pub next_up: Part<NextRow>,
    pub stuck: Part<StuckRow>,
    pub busy: Part<BusyRow>,
    pub lately: Part<LatelyRow>,
    pub documents: Part<DocRow>,
    pub problems: Vec<String>,
    pub problems_line: Option<String>,
    pub legend: Legend,
    /// the day *late* and *due soon* were computed against
    pub today: String,
}

fn empty_head(title: &str) -> Head {
    Head {
        title: title.to_string(),
        size: String::new(),
        counts: String::new(),
        bar: Vec::new(),
        leaves: 0,
    }
}

fn nothing<T>(name: &str, words: &str) -> Part<T> {
    Part {
        count: 0,
        rows: Vec::new(),
        empty: Some(words.to_string()),
        about: about(name),
    }
}

const NOTHING_NEXT: &str = "nothing is ready to start";
const NOTHING_STUCK: &str = "nothing is stuck";
const NOTHING_BUSY: &str = "no node has two open tasks";
const NOTHING_LATELY: &str = "nothing has happened yet";
const NOTHING_DOCS: &str = "no document is pointed at";
pub(super) const NOTHING_UNDER: &str = "nothing under this task";

/// The Overview of a project with no store: no part, and what to say.
pub fn no_store(ask: &OverviewAsk, today: Day, folder: &str) -> OverviewView {
    OverviewView {
        store: false,
        rev: 0,
        project: folder.to_string(),
        project_children: None,
        message: Some(NO_TASKS.to_string()),
        plan_hint: Some(plan_hint()),
        top: None,
        focus: None,
        focus_gone: ask.focus.as_ref().map(ToString::to_string),
        crumbs: Vec::new(),
        head: empty_head(folder),
        your_turn: nothing("your_turn", NOTHING_WAITS),
        due: DuePart {
            count: 0,
            late: 0,
            soon: 0,
            rows: Vec::new(),
            about: about("due"),
        },
        work: WorkPart {
            count: 0,
            rows: Vec::new(),
            drafts: None,
            empty: Some(NOTHING_UNDER.to_string()),
            about: about("work"),
        },
        next_up: nothing("next_up", NOTHING_NEXT),
        stuck: nothing("stuck", NOTHING_STUCK),
        busy: nothing("busy", NOTHING_BUSY),
        lately: nothing("lately", NOTHING_LATELY),
        documents: nothing("documents", NOTHING_DOCS),
        problems: Vec::new(),
        problems_line: None,
        legend: legend(),
        today: today.to_string(),
    }
}

// ------------------------------------------------------------------------------------------------------------------ making it

/// The tasks at or under `id`, depth first, the dropped none.
fn walk(draw: &Draw, id: &TaskId, out: &mut Vec<TaskId>) {
    if draw.computed.shown(id) == Some(Shown::Dropped) {
        return;
    }
    out.push(id.clone());
    for child in draw.shown_under(id) {
        walk(draw, &child, out);
    }
}

/// The rank of a card: what needs a look first. A draft is no card (it is one line), a dropped task is none.
fn card_rank(shown: Option<Shown>) -> Option<usize> {
    match shown {
        Some(Shown::NeedsYou) => Some(0),
        Some(Shown::Review) => Some(1),
        Some(Shown::Doing) => Some(2),
        Some(Shown::Ready | Shown::Reserved) => Some(3),
        Some(Shown::Waiting) => Some(4),
        Some(Shown::Proposed) | None => Some(5),
        Some(Shown::Done) => Some(6),
        Some(Shown::Draft | Shown::Dropped) => None,
    }
}

/// When a log's first record was written, and when its task was last approved.
fn made_at(log: Option<&Log>) -> Option<&str> {
    log?.records.iter().find_map(|r| match r {
        Record::Made(m) => Some(m.head.at.as_str()),
        _ => None,
    })
}

fn approved_at(log: Option<&Log>) -> Option<&str> {
    log?.records.iter().rev().find_map(|r| match r {
        Record::State(s) if s.to == Stored::Todo && s.from == Stored::Proposed => {
            Some(s.head.at.as_str())
        }
        _ => None,
    })
}

/// What a record says, as one verb; none for a record that is only a trace of another (`finish` is `state → review`, `passed` is `state → done`, and the approval of a task is written on each
/// task under it). `root`: the task of the record is the first of its plan, as it was made.
fn verb_of(record: &Record, root: bool) -> Option<String> {
    Some(match record {
        Record::Made(m) => match m.how {
            super::log::How::Plan if root => "proposed".to_string(),
            super::log::How::Plan => return None,
            super::log::How::Add => "added".to_string(),
        },
        Record::State(s) if s.from == s.to => return None,
        Record::State(s) => match (s.from, s.to) {
            // approving a task writes the same record on each task under it: the task's own says `approved`, the others `approved with …`
            (Stored::Proposed, Stored::Todo) if s.why.as_deref() == Some("approved") => {
                "approved".to_string()
            }
            (Stored::Proposed, Stored::Todo) => return None,
            // a draft that was given subtasks (`plan --under`): it became the plan
            (Stored::Draft, _) => "planned".to_string(),
            (_, Stored::Doing) => "took".to_string(),
            (_, Stored::Review) => "finished".to_string(),
            (_, Stored::Done) => "passed".to_string(),
            (_, Stored::Dropped) => "dropped".to_string(),
            (_, Stored::Proposed) => "proposed again".to_string(),
            (_, to) => format!("moved to {}", to.as_str()),
        },
        Record::Ask(_) => "asked about".to_string(),
        Record::Answer(a) if a.state == AnswerState::Proposed => "proposed".to_string(),
        Record::Answer(_) => "answered".to_string(),
        Record::SentBack(_) => "sent back".to_string(),
        Record::Handoff(_) => "handed over".to_string(),
        Record::Reopen(_) => "reopened".to_string(),
        Record::Note(_) => "noted on".to_string(),
        _ => return None,
    })
}

/// A task as a link: its id, its number and its words.
fn task_ref(plan: &Plan, id: &TaskId) -> TaskRef {
    TaskRef {
        id: id.to_string(),
        number: plan.number(id).map(str::to_string),
        line: brief::title_of(plan, id),
    }
}

/// The file of a node's address: none for a folder.
fn file_of(node: &NodeRef) -> Option<String> {
    (node.kind != "folder").then(|| {
        node.address
            .split("::")
            .next()
            .unwrap_or(&node.address)
            .to_string()
    })
}

/// Whether a task that is waited for will not move unless someone acts: it is proposed (it needs a yes), a draft (it needs a plan), or gone (dropped or
/// deleted).
fn will_not_move(plan: &Plan, computed: &Computed, on: &TaskId) -> bool {
    gone(plan, on).is_some() || matches!(computed.shown(on), Some(Shown::Proposed | Shown::Draft | Shown::Dropped))
}

/// What would move a leaf that waits for `on`, in words, and the task the words name. A proposed task is approved with what is proposed under it: the words name the topmost proposed task
/// that holds it.
fn what_would_move(plan: &Plan, computed: &Computed, on: &TaskId) -> (String, TaskId) {
    match computed.shown(on) {
        Some(Shown::Proposed) => {
            let mut asked = on.clone();
            while let Some(parent) = plan.parent(&asked) {
                if plan.state(parent) != Some(Stored::Proposed) {
                    break;
                }
                asked = parent.clone();
            }
            (
                format!("needs your yes on {}", brief::title_of(plan, &asked)),
                asked,
            )
        }
        Some(Shown::Draft) => (
            format!("needs a plan for {}", brief::title_of(plan, on)),
            on.clone(),
        ),
        _ => {
            let task = task_ref(plan, on);
            (
                format!(
                    "needs {}{}, which was {}",
                    task.number
                        .as_deref()
                        .map_or(String::new(), |n| format!("{n} ")),
                    task.line,
                    gone(plan, on).unwrap_or(Gone::Dropped).word()
                ),
                on.clone(),
            )
        }
    }
}

/// The Overview at `today`, with `now` (seconds since 1970) for how long things have waited. `logs` are the logs of every task; `plan_text` is the focus's `plan.md`.
#[allow(clippy::too_many_arguments)]
pub fn overview(
    plan: &Plan,
    problems: &[Problem],
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    plan_text: Option<&str>,
    rev: u64,
    ask: &OverviewAsk,
    today: Day,
    now: i64,
) -> OverviewView {
    let draw = Draw {
        plan,
        computed,
        logs,
    };
    let focus = ask
        .focus
        .as_ref()
        .filter(|f| plan.task(f).is_some() && computed.shown(f) != Some(Shown::Dropped))
        .cloned();
    let focus_gone = ask
        .focus
        .as_ref()
        .filter(|f| Some(*f) != focus.as_ref())
        .map(ToString::to_string);
    let (tops, _) = draw.tops();
    let children: Vec<TaskId> = match &focus {
        Some(f) => draw.shown_under(f),
        None => tops.clone(),
    };
    let top = plan.top().cloned();

    // everything at or under the focus, in the plan's order
    let order: HashMap<TaskId, usize> = plan
        .depth_first()
        .into_iter()
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect();
    let mut scope: Vec<TaskId> = Vec::new();
    match &focus {
        Some(f) => walk(&draw, f, &mut scope),
        None => {
            for root in plan.roots() {
                walk(&draw, root, &mut scope);
            }
        }
    }
    let in_scope: HashSet<&TaskId> = scope.iter().collect();
    let leaves: Vec<&TaskId> = scope
        .iter()
        .filter(|id| draw.kind_of(id) == RowKind::Leaf)
        .collect();

    // the head, and what the work's cards are made from
    let list_ask = ListAsk {
        focus: None,
        search: String::new(),
        group: list::Group::Plan,
        sort: None,
        leaves_only: false,
        node: None,
    };
    let (maker, under) = gather(
        Draw {
            plan,
            computed,
            logs,
        },
        &list_ask,
        today,
        now,
        &children,
    );
    let counts = match &focus {
        Some(f) => computed.counts(f),
        None => list::sum_counts(computed, &tops),
    };
    let bar = bar_of(counts);
    // at the top the tasks are counted (*3 tasks · 14 leaves*); inside one, what is under it is the leaves, their nodes and their files
    let parents = if focus.is_none() {
        children
            .iter()
            .filter(|c| draw.kind_of(c) == RowKind::Parent)
            .count()
    } else {
        0
    };
    let size = if parents > 0 {
        format!(
            "{} · {}",
            plural(parents, "task", "tasks"),
            plural(counts.leaves(), "leaf", "leaves")
        )
    } else {
        let mut parts = vec![plural(counts.leaves(), "leaf", "leaves")];
        if !under.nodes.is_empty() {
            parts.push(plural(under.nodes.len(), "node", "nodes"));
        }
        if !under.files.is_empty() {
            parts.push(plural(under.files.len(), "file", "files"));
        }
        parts.join(" · ")
    };
    let title = match &focus {
        Some(f) => brief::title_of(plan, f),
        None => top
            .as_ref()
            .map(|t| brief::title_of(plan, t))
            .unwrap_or_default(),
    };
    let head = Head {
        title,
        size,
        counts: bar
            .iter()
            .map(|p| format!("{} {}", p.count, p.state))
            .collect::<Vec<_>>()
            .join(" · "),
        bar,
        leaves: counts.leaves(),
    };

    // your turn: what waits for a person, under the focus
    let yours: Vec<TurnRowView> = turn::your_turn(plan, computed, logs)
        .into_iter()
        .filter(|row| {
            // a proposal may wait on a finished task: it is yours to answer all the same
            in_scope.contains(&row.task)
                && (row.proposal.is_some()
                    || !matches!(
                        act::stored_of(plan, &row.task),
                        Stored::Done | Stored::Dropped
                    ))
        })
        .map(|row| turn_row(plan, &row, now))
        .collect();
    let your_turn = Part {
        count: yours.len(),
        empty: yours.is_empty().then(|| NOTHING_WAITS.to_string()),
        rows: yours,
        about: about("your_turn"),
    };

    // late, then due soon: each on the task that carries the date
    let mut dated: Vec<(bool, Day, usize, TaskId)> = Vec::new();
    for id in &scope {
        let Some(d) = due(plan, computed, id, today) else {
            continue;
        };
        if d.from != *id {
            continue;
        }
        let late = match d.mark {
            Some(DueMark::Late) => true,
            Some(DueMark::Soon) => false,
            None => continue,
        };
        dated.push((!late, d.day, order[id], id.clone()));
    }
    dated.sort_by_key(|(soon, day, at, _)| (*soon, *day, *at));
    let late_count = dated.iter().filter(|(soon, ..)| !soon).count();
    let due_rows: Vec<DueRow> = dated
        .iter()
        .filter_map(|(soon, _, _, id)| {
            let line = brief::due_line(plan, computed, id, today)?;
            Some(DueRow {
                row: draw.row(id, plan.parent(id), 0),
                due: ListDue::of(line),
                when: if *soon { "due soon" } else { "late" },
            })
        })
        .collect();
    let due_part = DuePart {
        count: dated.len(),
        late: late_count,
        soon: dated.len() - late_count,
        rows: due_rows,
        about: about("due"),
    };

    // the work: the cards, those in work first, then the proposed; drafts are one line
    let mut cards: Vec<(usize, usize, &TaskId)> = Vec::new();
    let mut drafts = 0;
    for (at, child) in children.iter().enumerate() {
        match card_rank(computed.shown(child)) {
            Some(rank) => cards.push((rank, at, child)),
            None if computed.shown(child) == Some(Shown::Draft) => drafts += 1,
            None => {}
        }
    }
    // the drafts directly under a task that holds a list are ideas, and their line goes to the Backlog
    let owners = owners_of(plan, computed, focus.as_ref());
    let to = if owners.is_empty() { "list" } else { "backlog" };
    if !owners.is_empty() {
        drafts = owners
            .iter()
            .flat_map(|o| plan.children(o))
            .filter(|c| is_idea(plan, computed, c))
            .count();
    }
    cards.sort_by_key(|(rank, at, _)| (*rank, *at));
    let work = WorkPart {
        count: cards.len(),
        empty: (cards.is_empty() && drafts == 0).then(|| NOTHING_UNDER.to_string()),
        rows: cards
            .iter()
            .map(|(_, _, id)| maker.row_at(id, 0, None))
            .collect(),
        drafts: (drafts > 0).then(|| DraftsLine {
            count: drafts,
            text: format!("{}, not planned yet", plural(drafts, "draft", "drafts")),
            to,
        }),
        about: about("work"),
    };

    // next up: the ready leaves, in the order `next` takes them (`Computed::next_order`)
    let mut takeable: Vec<TaskId> = leaves
        .iter()
        .copied()
        .filter(|id| computed.shown(id) == Some(Shown::Ready))
        .cloned()
        .collect();
    computed.next_order(&mut takeable, |id| logs.get(id).is_some_and(super::work::handed_back_waiting));
    let ready: Vec<(usize, &TaskId)> = takeable
        .iter()
        .map(|id| (computed.waited_for_by(id).len(), id))
        .collect();
    let next_up = Part {
        count: ready.len(),
        empty: ready.is_empty().then(|| NOTHING_NEXT.to_string()),
        rows: ready
            .iter()
            .map(|(waited, id)| NextRow {
                row: draw.row(id, plan.parent(id), 0),
                waited_by: *waited,
                words: match waited {
                    0 => String::new(),
                    1 => "1 waits for it".to_string(),
                    n => format!("{n} wait for it"),
                },
            })
            .collect(),
        about: about("next_up"),
    };

    // stuck: what will not move unless someone acts. A leaf that waits, and has a need on a task that is proposed (it needs a yes), a draft (it needs a plan) or dropped.
    // One that waits for a task that can move is not stuck: waiting is the plan working. The longest first: a leaf has waited since it was made, or since its task was
    // approved, whichever is later
    let mut waiting: Vec<(Option<String>, usize, &TaskId, TaskId)> = leaves
        .iter()
        .copied()
        .filter(|id| computed.shown(id) == Some(Shown::Waiting))
        .filter_map(|id| {
            let on = computed
                .unmet(id)
                .map(|need| &need.on)
                .find(|on| will_not_move(plan, computed, on))?
                .clone();
            // the nearest task above it that was approved: the leaf was not worked on before that
            let approved = plan
                .path_to(id)
                .iter()
                .rev()
                .find_map(|t| approved_at(logs.get(t)));
            let since = [made_at(logs.get(id)), approved]
                .into_iter()
                .flatten()
                .max()
                .map(str::to_string);
            Some((since, order[id], id, on))
        })
        .collect();
    waiting.sort_by(|(a, oa, ..), (b, ob, ..)| match (a, b) {
        (Some(x), Some(y)) => x.cmp(y).then(oa.cmp(ob)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => oa.cmp(ob),
    });
    let stuck = part(
        "stuck",
        waiting
            .iter()
            .map(|(since, _, id, on)| {
                let (text, names) = what_would_move(plan, computed, on);
                let why = sections::waits_for(&draw, id)
                    .into_iter()
                    .find(|r| r.row.id == on.to_string())
                    .map(|r| {
                        let mut why = r.reason.words;
                        if let Some(node) = &r.reason.node {
                            why += &format!(" {}", node.name);
                        }
                        if r.reason.more > 0 {
                            why += &format!(" +{}", r.reason.more);
                        }
                        why
                    })
                    .unwrap_or_default();
                StuckRow {
                    row: draw.row(id, plan.parent(id), 0),
                    waits: Some(task_ref(plan, &names)),
                    text,
                    why,
                    waited: since
                        .as_deref()
                        .and_then(crate::tours::time::parse)
                        .map(|t| waited_words(t, now)),
                    since: since.clone(),
                }
            })
            .collect(),
        NOTHING_STUCK,
    );

    // busy nodes: where two open tasks meet, any role
    let mut meets: HashMap<String, (NodeRef, Vec<TaskId>)> = HashMap::new();
    for leaf in leaves.iter().copied().filter(|id| is_open(computed, id)) {
        for (touch, _) in leaf_touches(plan, leaf) {
            let key = touch.node.to_string();
            let entry = meets.entry(key).or_insert_with(|| {
                (
                    sections::node_ref(
                        computed,
                        &touch.node,
                        touch.id.as_ref(),
                        touch.kind.as_ref(),
                    ),
                    Vec::new(),
                )
            });
            if !entry.1.contains(leaf) {
                entry.1.push(leaf.clone());
            }
        }
    }
    let mut busy: Vec<(NodeRef, Vec<TaskId>)> = meets
        .into_values()
        .filter(|(_, tasks)| tasks.len() >= 2)
        .collect();
    busy.sort_by(|(a, ta), (b, tb)| tb.len().cmp(&ta.len()).then(a.address.cmp(&b.address)));
    let busy = Part {
        count: busy.len(),
        empty: busy.is_empty().then(|| NOTHING_BUSY.to_string()),
        rows: busy
            .into_iter()
            .map(|(node, mut tasks)| {
                tasks.sort_by_key(|t| order[t]);
                BusyRow {
                    file: file_of(&node),
                    count: tasks.len(),
                    words: plural(tasks.len(), "task", "tasks"),
                    title: tasks
                        .iter()
                        .map(|t| plan.label(t))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    node,
                }
            })
            .collect(),
        about: about("busy"),
    };

    // lately: the newest lines of the logs under the focus, from everyone
    let mut lines: Vec<(&str, usize, usize, &str, String, &TaskId)> = Vec::new();
    for id in &scope {
        let Some(log) = logs.get(id) else { continue };
        for (at, record) in log.records.iter().enumerate() {
            // the first of its plan: the task above it was not made in the same write
            let root = match (record, plan.parent(id).and_then(|p| logs.get(p))) {
                (Record::Made(m), Some(above)) => !above.records.iter().any(
                    |r| matches!(r, Record::Made(a) if a.head.at == m.head.at && a.how == m.how),
                ),
                _ => true,
            };
            let (Some(head), Some(verb)) = (record.head(), verb_of(record, root)) else {
                continue;
            };
            lines.push((head.at.as_str(), order[id], at, head.by.as_str(), verb, id));
        }
    }
    // times are to the second: of two lines in one second, the one written later in its log is the newer
    lines.sort_by(|a, b| b.0.cmp(a.0).then(a.1.cmp(&b.1)).then(b.2.cmp(&a.2)));
    let lately = Part {
        count: lines.len(),
        empty: lines.is_empty().then(|| NOTHING_LATELY.to_string()),
        rows: lines
            .iter()
            .map(|(at, _, _, by, what, id)| {
                let task = task_ref(plan, id);
                LatelyRow {
                    at: (*at).to_string(),
                    words: day::ago(at, now),
                    by: (*by).to_string(),
                    text: format!(
                        "{by} {what} {}{}",
                        task.number
                            .as_deref()
                            .map_or(String::new(), |n| format!("{n} ")),
                        task.line
                    ),
                    what: what.clone(),
                    task,
                }
            })
            .collect(),
        about: about("lately"),
    };

    // documents: the focus's own plan first, then its documents, then those of the tasks above it
    let mut docs: Vec<DocRow> = Vec::new();
    let chain: Vec<TaskId> = match &focus {
        Some(f) => plan.path_to(f).into_iter().rev().collect(),
        None => top.iter().cloned().collect(),
    };
    if let (Some(f), Some(text)) = (&focus, plan_text) {
        let first = text
            .lines()
            .map(|l| l.trim().trim_start_matches('#').trim())
            .find(|l| !l.is_empty())
            .unwrap_or_default();
        docs.push(DocRow {
            kind: "plan",
            at: "plan.md".to_string(),
            name: None,
            why: first.to_string(),
            from: "this task".to_string(),
            from_id: f.to_string(),
            html: false,
        });
    }
    for id in &chain {
        let Some(node) = plan.task(id) else { continue };
        let from = if Some(id) == focus.as_ref() {
            "this task".to_string()
        } else if Some(id) == top.as_ref() {
            "the project".to_string()
        } else {
            brief::title_of(plan, id)
        };
        // the files of a task's folder are the panel's: this box has the focus's plan, and what is outside the folder
        for d in node.file.docs.iter().filter(|d| d.file.is_none()) {
            let at = d.path.clone().or_else(|| d.url.clone()).unwrap_or_default();
            docs.push(DocRow {
                kind: if d.path.is_some() { "path" } else { "url" },
                html: d.path.is_some() && super::docs::is_page(&at),
                at,
                name: d.name.clone(),
                why: d.why.clone().unwrap_or_default(),
                from: from.clone(),
                from_id: id.to_string(),
            });
        }
    }
    let documents = part("documents", docs, NOTHING_DOCS);

    let empty = tops.is_empty() && focus.is_none();
    OverviewView {
        store: true,
        rev,
        project: top
            .as_ref()
            .map(|t| brief::title_of(plan, t))
            .unwrap_or_default(),
        project_children: top.as_ref().and_then(|t| super::serve::child_count(plan, t)),
        message: empty.then(|| NO_TASKS.to_string()),
        plan_hint: empty.then(plan_hint),
        top: top.as_ref().map(ToString::to_string),
        focus: focus.as_ref().map(ToString::to_string),
        focus_gone,
        crumbs: match &focus {
            Some(f) => crumbs_of(plan, f),
            None => Vec::new(),
        },
        head,
        your_turn,
        due: due_part,
        work,
        next_up,
        stuck,
        busy,
        lately,
        documents,
        problems: problems.iter().map(ToString::to_string).collect(),
        problems_line: (!problems.is_empty()).then(|| {
            format!(
                "{} in the files",
                plural(problems.len(), "problem", "problems")
            )
        }),
        legend: legend(),
        today: today.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::compute::compute;
    use super::super::log;
    use super::super::testplan::{Rows, T, n};
    use super::*;

    const CODE: &str =
        "blog/models/post.py::Post\nblog/feed.py::rank_posts\nblog/feed.py::build_feed";

    fn today() -> Day {
        Day::parse("2026-12-14").unwrap()
    }

    fn now() -> i64 {
        crate::tours::time::parse("2026-12-14T11:00:00Z").unwrap()
    }

    /// A project task above two tasks. *Add likes* (approved): *Store likes* (`Like`, then `save_like` that reads it) and *Show them* (`rank_posts` reads
    /// `save_like`, and a draft). *Follow users* (nobody approved it) changes `rank_posts` too.
    fn rows() -> Rows {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let likes = r.group(&top, "Add likes");
        let store = r.group(&likes, "Store likes");
        r.leaf(
            &store,
            "todo",
            &[T::creates("blog/models/like.py::Like", "one like")],
        );
        r.leaf(
            &store,
            "todo",
            &[
                T::creates("blog/store/likes.py::save_like", "keep a like"),
                T::reads("blog/models/like.py::Like", "what it holds"),
            ],
        );
        let show = r.group(&likes, "Show them");
        r.leaf(
            &show,
            "todo",
            &[
                T::changes("blog/feed.py::rank_posts", "rank by likes"),
                T::reads("blog/store/likes.py::save_like", "to count"),
            ],
        );
        r.draft(&show, "think about paging");
        let follows = r.proposed(&top, "Follow users");
        r.leaf(
            &follows,
            "proposed",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "only followed users",
            )],
        );
        r
    }

    fn view_of(rows: &Rows, logs: &[(&TaskId, &str)], focus: Option<&TaskId>) -> OverviewView {
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let mut by: BTreeMap<TaskId, String> = BTreeMap::new();
        for (id, line) in logs {
            let text = by.entry((*id).clone()).or_default();
            text.push_str(line);
            text.push('\n');
        }
        let logs: BTreeMap<TaskId, Log> = by
            .into_iter()
            .map(|(id, text)| (id, log::read(&text)))
            .collect();
        overview(
            &plan,
            &[],
            &computed,
            &logs,
            None,
            3,
            &OverviewAsk {
                focus: focus.cloned(),
            },
            today(),
            now(),
        )
    }

    fn lines(rows: &[RowView]) -> Vec<String> {
        rows.iter()
            .map(|r| {
                format!(
                    "{} {} {}",
                    r.mark,
                    r.number.clone().unwrap_or_default(),
                    r.line
                )
            })
            .collect()
    }

    #[test]
    fn the_head_counts_what_is_under_the_focus_as_the_list_does() {
        let rows = rows();
        let plan = rows.plan();
        let v = view_of(&rows, &[], None);
        assert_eq!(v.head.title, "Minicart");
        assert_eq!(v.head.size, "2 tasks · 5 leaves");
        assert_eq!(v.head.leaves, 5);
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let none = BTreeMap::new();
        let list = list::list(
            &plan,
            &[],
            &computed,
            &none,
            3,
            &ListAsk::from_words(None, None, None, None, None, None).unwrap(),
            today(),
            now(),
        );
        assert_eq!(v.head.bar, list.bar);
        // focused on a task: the task's title, and its leaves, nodes and files
        let likes = n(&plan, "1");
        let v = view_of(&rows, &[], Some(&likes));
        assert_eq!(v.head.title, "Add likes");
        assert_eq!(v.head.size, "4 leaves · 3 nodes · 3 files");
        assert_eq!(v.focus.as_deref(), Some(likes.as_str()));
        assert_eq!(v.crumbs.last().unwrap().text, "1 Add likes");
    }

    #[test]
    fn the_work_is_a_card_for_each_task_under_the_focus_and_drafts_are_one_line() {
        let rows = rows();
        let plan = rows.plan();
        let top = view_of(&rows, &[], None);
        let cards: Vec<(&str, &str)> = top
            .work
            .rows
            .iter()
            .map(|c| (c.row.line.as_str(), c.row.state.as_str()))
            .collect();
        // in work first, then the proposed
        assert_eq!(
            cards,
            [("Add likes", "waiting"), ("Follow users", "proposed")]
        );
        assert_eq!(top.work.rows[0].size.text, "3 nodes · 3 files");
        assert!(top.work.drafts.is_none());
        let likes = n(&plan, "1");
        let v = view_of(&rows, &[], Some(&likes));
        assert_eq!(
            v.work
                .rows
                .iter()
                .map(|c| c.row.line.as_str())
                .collect::<Vec<_>>(),
            ["Store likes", "Show them"]
        );
        let show = n(&plan, "1.2");
        let v = view_of(&rows, &[], Some(&show));
        assert_eq!(
            v.work.drafts.as_ref().unwrap().text,
            "1 draft, not planned yet"
        );
        // a draft child of the focus is an idea of it: its line goes to the Backlog of the focus
        assert_eq!(v.work.drafts.as_ref().unwrap().to, "backlog");
        assert_eq!(v.work.rows.len(), 1);
    }

    /// What a claim reserves is nobody else's to take: it is not in *Next up*, and its row says who has it. A leaf handed back as waiting is listed last,
    /// as `next` takes it last.
    #[test]
    fn next_up_leaves_out_what_is_reserved_and_puts_a_leaf_handed_back_as_waiting_last() {
        let mut rows = rows();
        let plan = rows.plan();
        let (likes, like) = (n(&plan, "1"), n(&plan, "1.1.1"));
        let loose = rows.leaf(
            &likes,
            "todo",
            &[T::changes("blog/feed.py::build_feed", "show the count")],
        );
        let first = |v: &OverviewView| -> Vec<String> {
            v.next_up.rows.iter().map(|r| r.row.line.clone()).collect()
        };
        assert_eq!(first(&view_of(&rows, &[], None)), ["Like", "build_feed"]);
        let waiting = r#"{"type":"handoff","id":"e1","by":"claude-A","at":"2026-12-14T10:00:00Z","why":"waiting"}"#;
        assert_eq!(
            first(&view_of(&rows, &[(&like, waiting)], None)),
            ["build_feed", "Like"],
            "after the others, though another waits for it"
        );
        let other = r#"{"type":"handoff","id":"e1","by":"claude-A","at":"2026-12-14T10:00:00Z","why":"out-of-context"}"#;
        assert_eq!(
            first(&view_of(&rows, &[(&like, other)], None)),
            ["Like", "build_feed"]
        );

        let store = n(&rows.plan(), "1.1");
        rows.also(&store, "[claim]\nwho = \"claude-A\"");
        let v = view_of(&rows, &[], None);
        assert_eq!(first(&v), ["build_feed"]);
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        assert_eq!(computed.shown(&like), Some(Shown::Reserved));
        assert_eq!(computed.shown(&loose), Some(Shown::Ready));
        assert_eq!(computed.holder(&plan, &like), Some("claude-A"));
        assert_eq!(computed.holder(&plan, &loose), None);
    }

    #[test]
    fn next_up_is_the_ready_leaves_the_one_most_others_wait_for_first() {
        let rows = rows();
        let v = view_of(&rows, &[], None);
        // only `Like` is ready; `save_like` waits for it, and `rank_posts` for `save_like`
        assert_eq!(
            lines(
                &v.next_up
                    .rows
                    .iter()
                    .map(|r| r.row.clone())
                    .collect::<Vec<_>>()
            ),
            ["○ 1.1.1 Like"]
        );
        assert_eq!(v.next_up.rows[0].waited_by, 1);
        assert_eq!(v.next_up.rows[0].words, "1 waits for it");
        assert_eq!(v.next_up.count, 1);
    }

    /// *Add likes* (approved), with a leaf for each way of waiting: for a leaf of a task nobody has approved (`User`), for a draft, for a task that was dropped, and for
    /// leaves that can move. *Follow users* is proposed.
    fn waiting_rows() -> (Rows, [TaskId; 8]) {
        let mut r = Rows::new();
        let top = r.top("Shop");
        let likes = r.group(&top, "Add likes");
        let like = r.leaf(
            &likes,
            "todo",
            &[T::creates("blog/models/like.py::Like", "one like")],
        );
        let draft = r.draft(&likes, "think about paging");
        let dropped = r.leaf(
            &likes,
            "dropped",
            &[T::creates("blog/gone.py::gone", "what was dropped")],
        );
        // waits for a leaf that can move: not stuck
        let count = r.leaf(
            &likes,
            "todo",
            &[
                T::creates("blog/store/likes.py::count", "how many"),
                T::reads("blog/models/like.py::Like", "what it counts"),
            ],
        );
        let follows = r.proposed(&top, "Follow users");
        let user = r.leaf(
            &follows,
            "proposed",
            &[T::creates("blog/models/user.py::User", "who follows")],
        );
        // waits for a leaf of a task nobody has approved
        let by_user = r.leaf(
            &likes,
            "todo",
            &[
                T::creates("blog/store/likes.py::by_user", "likes of one user"),
                T::reads("blog/models/user.py::User", "whose"),
            ],
        );
        // waits for a draft, and for a task that was dropped
        let paged = r.leaf(
            &likes,
            "todo",
            &[
                T::creates("blog/store/likes.py::paged", "a page of likes"),
                T::reads("blog/paging.py::page", "the page").from(&draft),
            ],
        );
        let gone = r.leaf(
            &likes,
            "todo",
            &[
                T::creates("blog/store/likes.py::kept", "what stays"),
                T::reads("blog/gone.py::gone", "what was there").from(&dropped),
            ],
        );
        (r, [likes, follows, like, count, user, by_user, paged, gone])
    }

    #[test]
    fn stuck_is_what_will_not_move_unless_someone_acts_each_with_what_would_move_it_the_longest_first()
     {
        let (rows, [likes, follows, _like, count, user, by_user, paged, gone]) = waiting_rows();
        let v = view_of(
            &rows,
            &[
                (
                    &likes,
                    r#"{"type":"state","id":"e1","by":"you","at":"2026-12-14T10:00:00Z","from":"proposed","to":"todo"}"#,
                ),
                (
                    &paged,
                    r#"{"type":"made","id":"e2","by":"claude-A","at":"2026-12-14T10:20:00Z","how":"add"}"#,
                ),
            ],
            None,
        );
        let stuck: Vec<(String, &str)> = v
            .stuck
            .rows
            .iter()
            .map(|r| (r.row.id.clone(), r.text.as_str()))
            .collect();
        // `count` waits for a leaf that can move, so it is not here. The others have waited since the task was approved (10:00), `paged` since it was made (10:20): last
        let order = [&by_user, &gone, &paged];
        assert_eq!(
            stuck.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(),
            order.iter().map(|t| t.as_str()).collect::<Vec<_>>(),
            "{stuck:?}"
        );
        assert!(
            !v.stuck.rows.iter().any(|r| r.row.id == count.to_string()),
            "a leaf that waits for one that can move is not stuck"
        );
        assert_eq!(v.stuck.count, 3);
        assert_eq!(stuck[0].1, "needs your yes on Follow users");
        assert_eq!(stuck[1].1, "needs 1.3 gone, which was dropped");
        assert_eq!(stuck[2].1, "needs a plan for think about paging");
        // the words name what a click goes to: the task to approve, not its leaf
        assert_eq!(
            v.stuck.rows[0].waits.as_ref().unwrap().id,
            follows.to_string()
        );
        assert_ne!(v.stuck.rows[0].waits.as_ref().unwrap().id, user.to_string());
        assert_eq!(v.stuck.rows[0].why, "reads User");
        assert_eq!(v.stuck.rows[0].waited.as_deref(), Some("1 h"));
        assert_eq!(v.stuck.rows[2].waited.as_deref(), Some("40 min"));
    }

    #[test]
    fn a_leaf_is_stuck_no_more_when_the_unit_it_waits_for_is_approved_and_with_nothing_stuck_the_box_says_so()
     {
        let (mut rows, [_, _, _, _, user, by_user, paged, gone]) = waiting_rows();
        rows.restate(&user, "todo");
        let v = view_of(&rows, &[], None);
        let ids: Vec<String> = v.stuck.rows.iter().map(|r| r.row.id.clone()).collect();
        assert!(
            !ids.contains(&by_user.to_string()),
            "{ids:?}: Follow users is approved: it can move"
        );
        assert!(ids.contains(&paged.to_string()) && ids.contains(&gone.to_string()));
        // a plan where every leaf waits for one that can move: nothing is stuck
        let mut plain = Rows::new();
        let top = plain.top("Shop");
        let whole = plain.group(&top, "Add likes");
        plain.leaf(
            &whole,
            "todo",
            &[T::creates("blog/models/like.py::Like", "one like")],
        );
        plain.leaf(
            &whole,
            "todo",
            &[
                T::creates("blog/store/likes.py::count", "how many"),
                T::reads("blog/models/like.py::Like", "what it counts"),
            ],
        );
        let v = view_of(&plain, &[], None);
        assert_eq!(v.stuck.count, 0);
        assert!(v.stuck.rows.is_empty());
        assert_eq!(v.stuck.empty.as_deref(), Some("nothing is stuck"));
    }

    #[test]
    fn a_part_has_every_row_and_no_cut() {
        let mut r = Rows::new();
        let top = r.top("Shop");
        let whole = r.group(&top, "Add likes");
        for i in 0..30 {
            r.leaf(
                &whole,
                "todo",
                &[T::creates(&format!("blog/likes/l{i}.py::l{i}"), "a like")],
            );
        }
        let v = view_of(&r, &[], None);
        assert_eq!(v.next_up.count, 30);
        assert_eq!(v.next_up.rows.len(), 30, "every row, not the first eight");
    }

    #[test]
    fn busy_nodes_are_where_two_open_tasks_meet_with_any_role() {
        let rows = rows();
        let v = view_of(&rows, &[], None);
        let busy: Vec<(&str, usize, &str)> = v
            .busy
            .rows
            .iter()
            .map(|b| (b.node.name.as_str(), b.count, b.title.as_str()))
            .collect();
        // `rank_posts`: changed by 1.2.1 and by 2.1. `Like` and `save_like` are each in two leaves of one task (a create and a read)
        assert!(busy.contains(&("rank_posts", 2, "1.2.1 · 2.1")), "{busy:?}");
        assert!(
            busy.contains(&("save_like", 2, "1.1.2 · 1.2.1")),
            "{busy:?}"
        );
        assert_eq!(v.busy.rows[0].words, "2 tasks");
        assert!(v.busy.rows[0].file.is_some());
        // a task that is done holds no node busy
        let plan = rows.plan();
        let mut rows = rows;
        rows.restate(&n(&plan, "2.1"), "done");
        let v = view_of(&rows, &[], None);
        assert!(v.busy.rows.iter().all(|b| b.node.name != "rank_posts"));
    }

    #[test]
    fn late_and_due_soon_are_on_the_task_that_carries_the_date_and_not_on_what_is_under_it() {
        let mut rows = rows();
        let plan = rows.plan();
        rows.due(&n(&plan, "1"), "2026-12-20");
        rows.due(&n(&plan, "2"), "2026-12-13");
        let v = view_of(&rows, &[], None);
        let got: Vec<(&str, &str, &str)> = v
            .due
            .rows
            .iter()
            .map(|d| (d.row.line.as_str(), d.when, d.due.text.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                ("Follow users", "late", "13 Dec · late"),
                ("Add likes", "due soon", "20 Dec · due soon"),
            ]
        );
        assert_eq!((v.due.count, v.due.late, v.due.soon), (2, 1, 1));
        // seven days ahead is soon, the eighth is not
        let mut rows = self::rows();
        rows.due(&n(&plan, "1"), "2026-12-22");
        assert_eq!(view_of(&rows, &[], None).due.count, 0);
        let mut rows = self::rows();
        rows.due(&n(&plan, "1"), "2026-12-21");
        assert_eq!(view_of(&rows, &[], None).due.soon, 1);
    }

    #[test]
    fn lately_is_the_newest_records_from_everyone_with_a_word_for_each() {
        let rows = rows();
        let plan = rows.plan();
        let likes = n(&plan, "1");
        let follows = n(&plan, "2");
        let like = n(&plan, "1.1.1");
        let v = view_of(
            &rows,
            &[
                (
                    &likes,
                    r#"{"type":"made","id":"e1","by":"claude-a","at":"2026-12-14T10:40:00Z","how":"plan"}"#,
                ),
                (
                    &likes,
                    r#"{"type":"state","id":"e2","by":"you","at":"2026-12-14T10:42:00Z","from":"proposed","to":"todo","why":"approved"}"#,
                ),
                (
                    &follows,
                    r#"{"type":"made","id":"e3","by":"claude-b","at":"2026-12-13T09:00:00Z","how":"plan"}"#,
                ),
                (
                    &n(&plan, "1.1"),
                    r#"{"type":"made","id":"e7","by":"claude-a","at":"2026-12-14T10:40:00Z","how":"plan"}"#,
                ),
                (
                    &like,
                    r#"{"type":"made","id":"e4","by":"claude-a","at":"2026-12-14T10:40:00Z","how":"plan"}"#,
                ),
                (
                    &like,
                    r#"{"type":"state","id":"e6","by":"you","at":"2026-12-14T10:42:00Z","from":"proposed","to":"todo","why":"approved with 1 Add likes"}"#,
                ),
                (
                    &like,
                    r#"{"type":"seen","id":"e5","by":"claude-a","at":"2026-12-14T10:50:00Z","node":"blog/models/like.py::Like","hash":"x"}"#,
                ),
            ],
            None,
        );
        let got: Vec<(&str, &str)> = v
            .lately
            .rows
            .iter()
            .map(|r| (r.words.as_str(), r.text.as_str()))
            .collect();
        // a `made` of a task made by a plan is the plan's first task's, the approval written on a task under the one approved is that one's, a `seen` is a trace: none is a line
        assert_eq!(
            got,
            [
                ("18 min ago", "you approved 1 Add likes"),
                ("20 min ago", "claude-a proposed 1 Add likes"),
                ("yesterday", "claude-b proposed 2 Follow users"),
            ]
        );
        assert_eq!(v.lately.rows[0].task.id, likes.to_string());
        // focused on the second task: only its lines
        let v = view_of(
            &rows,
            &[
                (
                    &follows,
                    r#"{"type":"made","id":"e3","by":"claude-b","at":"2026-12-13T09:00:00Z","how":"plan"}"#,
                ),
                (
                    &likes,
                    r#"{"type":"state","id":"e2","by":"you","at":"2026-12-14T10:42:00Z","from":"proposed","to":"todo"}"#,
                ),
            ],
            Some(&follows),
        );
        assert_eq!(v.lately.count, 1);
    }

    #[test]
    fn your_turn_has_what_waits_for_you_under_the_focus_and_how_many_in_all() {
        let rows = rows();
        let plan = rows.plan();
        let v = view_of(&rows, &[], None);
        assert_eq!(v.your_turn.count, 1);
        assert_eq!(v.your_turn.rows[0].line, "Follow users");
        let likes = n(&plan, "1");
        let v = view_of(&rows, &[], Some(&likes));
        assert_eq!(v.your_turn.count, 0);
        assert_eq!(v.your_turn.empty.as_deref(), Some(NOTHING_WAITS));
        // focused on the plan itself: it waits for you, so it is in it
        let follows = n(&plan, "2");
        assert_eq!(view_of(&rows, &[], Some(&follows)).your_turn.count, 1);
    }

    #[test]
    fn documents_are_the_focuss_and_those_above_it_with_the_plan_first() {
        let mut rows = rows();
        let plan = rows.plan();
        let top = plan.roots()[0].clone();
        rows.also(&top, "[[doc]]\npath = \"docs/style.md\"\nwhy = \"how the blog is written\"\n\n[[doc]]\nurl = \"https://example.com/api\"\nname = \"api\"\nwhy = \"their routes\"");
        let likes = n(&plan, "1");
        rows.also(
            &likes,
            "[[doc]]\npath = \"docs/likes.html\"\nwhy = \"what a like is\"\n\n[[doc]]\npath = \"docs/old.htm\"\nwhy = \"not a page\"\n\n[[doc]]\nurl = \"https://example.com/x.html\"\nwhy = \"a url is never a page\"",
        );
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let none = BTreeMap::new();
        let ask = OverviewAsk {
            focus: Some(likes.clone()),
        };
        let v = overview(
            &plan,
            &[],
            &computed,
            &none,
            Some("# Likes\n\nA like is one user on one post."),
            1,
            &ask,
            today(),
            now(),
        );
        let got: Vec<(&str, &str, &str, &str)> = v
            .documents
            .rows
            .iter()
            .map(|d| (d.kind, d.at.as_str(), d.why.as_str(), d.from.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                ("plan", "plan.md", "Likes", "this task"),
                ("path", "docs/likes.html", "what a like is", "this task"),
                ("path", "docs/old.htm", "not a page", "this task"),
                ("url", "https://example.com/x.html", "a url is never a page", "this task"),
                (
                    "path",
                    "docs/style.md",
                    "how the blog is written",
                    "the project"
                ),
                (
                    "url",
                    "https://example.com/api",
                    "their routes",
                    "the project"
                ),
            ]
        );
        assert!(v.documents.rows[1].html && !v.documents.rows[2].html && !v.documents.rows[3].html);
        // a page is a path that ends in `.html` (`docs::is_page`): `.htm` is not one, and a url never is
        let html: Vec<(&str, bool)> = v.documents.rows.iter().map(|r| (r.at.as_str(), r.html)).collect();
        assert!(html.contains(&("docs/old.htm", false)) && html.contains(&("https://example.com/x.html", false)), "{html:?}");
        // at the top: the project's own
        let v = overview(
            &plan,
            &[],
            &computed,
            &none,
            None,
            1,
            &OverviewAsk { focus: None },
            today(),
            now(),
        );
        assert_eq!(v.documents.count, 2);
        // none: it says so
        let bare = view_of(&self::rows(), &[], None);
        assert_eq!(bare.documents.empty.as_deref(), Some(NOTHING_DOCS));
    }

    #[test]
    fn a_focus_that_is_gone_is_the_project_and_a_plan_with_no_task_says_so() {
        let rows = rows();
        let plan = rows.plan();
        let gone = TaskId::parse("zzzz").unwrap();
        let v = view_of(&rows, &[], Some(&gone));
        assert_eq!(v.focus, None);
        assert_eq!(v.focus_gone.as_deref(), Some("zzzz"));
        assert_eq!(v.head.title, "Minicart");
        let _ = plan;
        let none = Rows::new();
        let v = view_of(&none, &[], None);
        assert_eq!(v.message.as_deref(), Some(NO_TASKS));
        assert!(v.plan_hint.is_some());
        let v = no_store(&OverviewAsk { focus: None }, today(), "folder");
        assert!(!v.store);
        assert_eq!(v.head.title, "folder");
    }
    /// The eight boxes' words, as `build/05` TK33f gives them, with the markup of the document (`*Look*`, `` `⌖` ``, `` `.html` ``) taken off: a card shows words, not markdown.
    const WORDS: [(&str, &str); 8] = [
        (
            "your_turn",
            "Everything that waits for a person: plans to approve, questions to answer, leaves to review. The one that has waited longest is first. Look selects it; the other buttons act on it.",
        ),
        (
            "due",
            "Tasks that are late, then those due within 7 days, each with its date. Not drawn when there are none. A click selects the task.",
        ),
        (
            "work",
            "One card for each task directly under what you are looking at: those in work first, then the proposed. A click selects it; ⌖ or a double-click goes in. Drafts are one line below.",
        ),
        (
            "next_up",
            "The leaves that can start now. The one most other leaves wait for is first, then the plan's order.",
        ),
        (
            "stuck",
            "The leaves that will not move unless someone acts: they wait for a plan nobody approved, for a draft that needs a plan, or for a task that was dropped or deleted. The one that has waited longest is first. A click goes to the task that would move it.",
        ),
        (
            "busy",
            "The nodes with the most open tasks on them, whatever the tasks do to them. Where two tasks meet is where a plan goes wrong. A click opens the node's file.",
        ),
        (
            "lately",
            "The newest lines of the logs of everything under what you are looking at, from everyone, newest first.",
        ),
        (
            "documents",
            "The documents of the task you are looking at and of the tasks above it, each with what it is. A click opens it; an .html opens as a page.",
        ),
    ];

    /// The `about` of the eight parts of a view, by the part's name.
    fn abouts(v: &OverviewView) -> Vec<(&'static str, &'static str)> {
        vec![
            ("your_turn", v.your_turn.about),
            ("due", v.due.about),
            ("work", v.work.about),
            ("next_up", v.next_up.about),
            ("stuck", v.stuck.about),
            ("busy", v.busy.about),
            ("lately", v.lately.about),
            ("documents", v.documents.about),
        ]
    }

    #[test]
    fn each_of_the_eight_boxes_has_its_words_written_once_at_the_top_focused_empty_and_with_no_store()
     {
        assert_eq!(
            ABOUT, WORDS,
            "the table is what build/05 says, word for word"
        );
        let rows = rows();
        let plan = rows.plan();
        let whole = n(&plan, "1");
        for focus in [None, Some(&whole)] {
            let v = view_of(&rows, &[], focus);
            assert_eq!(abouts(&v), WORDS, "focus {focus:?}");
        }
        // a part with nothing in it keeps its words: the `?` explains an empty box too
        let v = view_of(&rows, &[], None);
        assert!(v.stuck.rows.is_empty() && v.stuck.empty.is_some());
        assert_eq!(v.stuck.about, WORDS[4].1);
        // with no store, and with no task, the boxes are the same
        let bare = view_of(&Rows::new(), &[], None);
        assert_eq!(abouts(&bare), WORDS);
        assert_eq!(
            abouts(&no_store(&OverviewAsk { focus: None }, today(), "folder")),
            WORDS
        );
        // and they are in the answer as `about`
        let json = serde_json::to_value(&v).unwrap();
        for (part, words) in WORDS {
            let key = if part == "busy" { "busy" } else { part };
            assert_eq!(json[key]["about"], words, "{part}");
        }
    }
}
