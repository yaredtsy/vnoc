//! The views the extension asks for: the rows of the TASKS tree and the panel of one task, ready to draw (`docs/29-tasks/screens/01-first-screens.md` §6,
//! `build/05` TK21). **A page computes none of it**: a row's mark, its line, the word on its right, whether it exists, a count and the order of a
//! log are decided here, from what `list` and `show` are made of ([`brief`], [`compute`]).
//!
//! Nothing here writes: the views are built from what [`Plan`], [`Computed`] and the logs say, and a store that is not there is a view with no row.
//! **The buttons are the core's too** (TK24, `screens/01` §6): [`buttons`] asks [`act::act`] whether each of your verbs would be accepted on the task, so a button is
//! there exactly when the verb works, and what a click sends is the verb back (`vnoc/tasksDo`, `server/tasks.rs`).
//!
//! - [`tree`] is the rows: the units, each with what is under it, depth first, every row with its parent and its depth so that the page folds and unfolds
//!   with no walk of its own. A draft is a row; a dropped task is none (its parent's row counts it).
//! - [`panel`] is one task: its row, the brief as data and its parts as lines, its children and the ones dropped under it, its log; for a proposed one the
//!   plan's summary line and its widest ripples; for every one its buttons.
//! - [`turn`] is *Your turn*: the rows of [`super::turn::your_turn`], each with its mark, its line, how long it has waited and its button, and their count.
//! - [`Stamp`] and [`Kept`] are what the core keeps between two asks: the views are made again only when `rev` or the code moved.

use std::collections::{BTreeMap, HashMap};
use std::ops::Not;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde::Serialize;

use super::act::{self, Verb, Who};
use super::address::Address;
use super::brief::{self, Brief, Ctx};
use super::code::Code;
use super::compute::{Computed, Counts, Shown};
use super::day::Day;
use super::edit::{self, Allows};
use super::id::TaskId;
use super::log::{Log, Record};
use super::onnode::{self, OnNodeView, TouchView};
use super::plan::{Plan, Problem};
use super::sections::{self, NodeRef, Sections};
use super::store::Store;
use super::task::{Role, Stored};
use super::told::Notes;
use super::turn::{self, Kind};

/// What *Your turn* says when it has no row (the words of `vnoc task turn`).
pub const NOTHING_WAITS: &str = "nothing waits for you";

/// What every read says when there is no store: one line, and nothing is made.
pub const NO_TASKS: &str = "no tasks yet: `vnoc task plan --file …` or `vnoc task add`";

// ------------------------------------------------------------------------------------------------------------------ the rows

/// What a row is: a unit (what is worked and approved as one), a part of it, a leaf (one write), a ripple under its leaf.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RowKind {
    Unit,
    Part,
    Leaf,
    Ripple,
}

/// The one thing on the right of a row (`screens/02` §2): who has it, what it waits for, or that it is a plan nobody approved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Right {
    /// `held` · `needs` · `proposed` · `draft`
    pub kind: &'static str,
    pub text: String,
}

/// How many leaves of a parent are in one state: one piece of its bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BarPiece {
    /// the state's word: `done`, `doing`, …
    pub state: &'static str,
    pub mark: &'static str,
    pub count: usize,
}

/// A small count with its mark.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Chip {
    /// `↩`
    pub mark: &'static str,
    pub count: usize,
    /// what it counts, for its tooltip: `handed over 2 times`
    pub words: String,
}

/// The order of a bar: what is finished, what is being done, what waits for a person, what may be taken, what waits, and what is not yet a task.
const BAR: [Shown; 8] = [
    Shown::Done,
    Shown::Doing,
    Shown::Review,
    Shown::NeedsYou,
    Shown::Ready,
    Shown::Waiting,
    Shown::Proposed,
    Shown::Draft,
];

pub(super) fn bar_of(counts: Counts) -> Vec<BarPiece> {
    BAR.iter()
        .map(|&shown| {
            let count = match shown {
                Shown::Done => counts.done,
                Shown::Doing => counts.doing,
                Shown::Review => counts.review,
                Shown::NeedsYou => counts.needs_you,
                Shown::Ready => counts.ready,
                Shown::Waiting => counts.waiting,
                Shown::Proposed => counts.proposed,
                _ => counts.draft,
            };
            BarPiece {
                state: brief::shown_word(shown),
                mark: mark_of(shown),
                count,
            }
        })
        .filter(|piece| piece.count > 0)
        .collect()
}

/// One task as a row of the tree, and as the head of its panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RowView {
    pub id: String,
    pub number: Option<String>,
    /// the row it hangs under; none for a unit
    pub parent: Option<String>,
    pub depth: usize,
    pub kind: RowKind,
    /// `◇` proposed · `○` ready · `⊘` waiting · `◐` doing · `?` needs you · `◎` review · `✓` done · `◌` draft · `✕` dropped
    pub mark: &'static str,
    /// the word the brief says: `ready`, `waiting`, `needs you`, …
    pub state: String,
    /// a leaf's role: `+` creates · `✎` changes · `⊕` adds to · `−` removes; none for a leaf that writes nothing
    pub role: Option<&'static str>,
    /// a leaf: the node it writes (its title, if it has one); a part: its title; a ripple: `ripple · with · 0 of 4`
    pub line: String,
    pub right: Option<Right>,
    /// what the task does, in one line: its own, or the one of the nearest task above it (`model/00` §7). The core picks it; the page draws it
    pub description: Option<String>,
    /// the task above that says it, when it is not the task's own
    pub description_from: Option<super::sections::DescribedFrom>,
    /// a unit or a part: the leaves done, and all of them (the dropped not counted)
    pub done: Option<usize>,
    pub all: Option<usize>,
    /// a unit or a part: how many of the tasks directly under it were dropped
    pub dropped: usize,
    /// whether the page may unfold it: something is under it that a row is made of
    pub has_children: bool,
    /// a leaf with no title of its own: the node its line names, with its kind
    pub node: Option<NodeRef>,
    /// a unit or a part: how many of the leaves under it are in each state, in the bar's order (the dropped are not counted)
    pub bar: Vec<BarPiece>,
    /// small counts with their mark: `↩ 1`, the times it changed hands
    pub chips: Vec<Chip>,
    /// who has it
    pub held_by: Option<String>,
    /// which edits the commands allow on it now (`edit::allows`): a control is drawn where its edit is allowed
    pub allows: Allows,
    /// in an answer about a node (`screens/02` §8): how this task touches it. None on the rows above such a task, and in every other answer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub touch: Option<TouchView>,
}

/// The tree: every unit with what is under it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TreeView {
    /// whether there is a store at all
    pub store: bool,
    /// the store's `rev` these rows were made from; `0` with no store
    pub rev: u64,
    /// with no store: what to say instead of rows
    pub message: Option<String>,
    pub rows: Vec<RowView>,
    /// units that were dropped: they are no row and have no parent row to count them
    pub dropped: usize,
    /// what is wrong in the files, as `list` says it
    pub problems: Vec<String>,
    /// the marks and the roles with their words (`screens/02` §4): the same words every surface uses
    pub legend: Legend,
    /// asked about a node: what the rows are filtered by, and how many tasks touch it. None in the whole tree
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<OnNodeView>,
}

/// One state mark with its words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LegendMark {
    pub mark: &'static str,
    /// `proposed`, `ready`, …: the word a row's state has
    pub state: &'static str,
    pub words: &'static str,
}

/// One role mark with its words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LegendRole {
    pub mark: &'static str,
    /// `creates`, `changes`, …
    pub role: &'static str,
    pub words: &'static str,
}

/// What `?` in the head of TASKS lists: the nine marks of a state and the five of a role, each with its words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Legend {
    pub marks: Vec<LegendMark>,
    pub roles: Vec<LegendRole>,
}

/// The legend: in the order of `screens/02` §4.
pub fn legend() -> Legend {
    let mark = |shown: Shown, words: &'static str| LegendMark {
        mark: mark_of(shown),
        state: brief::shown_word(shown),
        words,
    };
    let role = |role: Role, words: &'static str| LegendRole {
        mark: brief::glyph_of(role),
        role: role.as_str(),
        words,
    };
    Legend {
        marks: vec![
            mark(Shown::Proposed, "a plan nobody has approved yet"),
            mark(Shown::Ready, "its needs are met: an agent may take it"),
            mark(Shown::Waiting, "waits for another task to finish"),
            mark(Shown::Doing, "an agent has it"),
            mark(Shown::NeedsYou, "waits for your answer"),
            mark(Shown::Review, "finished, and waits for your review"),
            mark(Shown::Done, "finished and passed"),
            mark(Shown::Draft, "a rough idea: it has no write of its own yet"),
            mark(Shown::Dropped, "taken out of the plan"),
        ],
        roles: vec![
            role(Role::Creates, "makes a node that is not in the code yet"),
            role(Role::Changes, "changes a node that is there"),
            role(
                Role::Adds,
                "puts something more into a node that is there, and takes nothing away",
            ),
            role(Role::Removes, "removes a node"),
            role(Role::Reads, "only reads a node, to know what it is"),
        ],
    }
}

/// The tree of a project with no store: no row, and what to say.
pub fn no_store() -> TreeView {
    TreeView {
        store: false,
        rev: 0,
        message: Some(NO_TASKS.to_string()),
        rows: Vec::new(),
        dropped: 0,
        problems: Vec::new(),
        legend: legend(),
        on: None,
    }
}

/// What the rows are drawn from.
pub(super) struct Draw<'a> {
    pub(super) plan: &'a Plan,
    pub(super) computed: &'a Computed<'a>,
    /// the logs of the tasks that have a claim: how many times each changed hands
    pub(super) logs: &'a BTreeMap<TaskId, Log>,
}

pub(super) fn mark_of(shown: Shown) -> &'static str {
    match shown {
        Shown::Draft => "◌",
        Shown::Proposed => "◇",
        Shown::Ready => "○",
        Shown::Waiting => "⊘",
        Shown::Doing => "◐",
        Shown::NeedsYou => "?",
        Shown::Review => "◎",
        Shown::Done => "✓",
        Shown::Dropped => "✕",
    }
}

fn is_dropped(computed: &Computed, id: &TaskId) -> bool {
    computed.shown(id) == Some(Shown::Dropped)
}

impl Draw<'_> {
    pub(super) fn kind_of(&self, id: &TaskId) -> RowKind {
        let Some(node) = self.plan.task(id) else {
            return RowKind::Leaf;
        };
        if node.file.is_ripple() {
            RowKind::Ripple
        } else if self.computed.item(id).and_then(|i| i.unit.as_ref()) == Some(id) {
            RowKind::Unit
        } else if self.plan.children(id).is_empty() {
            RowKind::Leaf
        } else {
            RowKind::Part
        }
    }

    /// The tasks directly under `id` that a row is made of: its children that are not dropped, and a leaf's ripples.
    pub(super) fn shown_under(&self, id: &TaskId) -> Vec<TaskId> {
        let plan = self.plan;
        plan.children(id)
            .iter()
            .chain(plan.ripples(id))
            .filter(|c| !is_dropped(self.computed, c))
            .cloned()
            .collect()
    }

    /// A leaf with no title of its own is named by the node it writes: its kind is what the page draws the name with.
    fn node_of(&self, id: &TaskId, kind: RowKind) -> Option<NodeRef> {
        if kind != RowKind::Leaf || self.plan.task(id)?.file.title.is_empty().not() {
            return None;
        }
        let write = self
            .plan
            .touches(id)
            .iter()
            .find(|t| t.role.is_write() && !t.found)?;
        Some(sections::node_ref(
            self.computed,
            &write.node,
            write.id.as_ref(),
            write.kind.as_ref(),
        ))
    }

    /// How many times the task changed hands, from its log.
    fn handed(&self, id: &TaskId) -> usize {
        self.logs.get(id).map_or(0, |log| {
            log.records
                .iter()
                .filter(|r| matches!(r, Record::Handoff(_)))
                .count()
        })
    }

    fn chips_of(&self, id: &TaskId) -> Vec<Chip> {
        let has_claim = self.plan.task(id).is_some_and(|n| n.file.claim.is_some());
        match self.handed(id) {
            n if has_claim && n > 0 => vec![Chip {
                mark: "↩",
                count: n,
                words: format!(
                    "changed hands {n} {}",
                    if n == 1 { "time" } else { "times" }
                ),
            }],
            _ => Vec::new(),
        }
    }

    fn right_of(&self, id: &TaskId, kind: RowKind) -> Option<Right> {
        let plan = self.plan;
        let claim = plan.task(id).and_then(|n| n.file.claim.as_ref());
        if let Some(claim) = claim {
            return Some(Right {
                kind: "held",
                text: claim.who.clone(),
            });
        }
        let mut waits: Vec<&TaskId> = Vec::new();
        for need in self.computed.unmet(id) {
            if !waits.contains(&&need.on) {
                waits.push(&need.on);
            }
        }
        if let Some(first) = waits.first() {
            let more = waits.len() - 1;
            return Some(Right {
                kind: "needs",
                text: if more == 0 {
                    format!("needs {}", plan.label(first))
                } else {
                    format!("needs {} +{more}", plan.label(first))
                },
            });
        }
        match self.computed.shown(id) {
            Some(Shown::Proposed) if kind == RowKind::Unit => Some(Right {
                kind: "proposed",
                text: "proposed".to_string(),
            }),
            Some(Shown::Draft) => Some(Right {
                kind: "draft",
                text: "draft".to_string(),
            }),
            _ => None,
        }
    }

    pub(super) fn row(&self, id: &TaskId, parent: Option<&TaskId>, depth: usize) -> RowView {
        let plan = self.plan;
        let kind = self.kind_of(id);
        let node = plan.task(id);
        let shown = self.computed.shown(id);
        let parent_kind = matches!(kind, RowKind::Unit | RowKind::Part);
        let (done, all) = if parent_kind {
            let (done, all) = self.computed.progress(id);
            (Some(done), Some(all))
        } else {
            (None, None)
        };
        let line = match kind {
            RowKind::Ripple => {
                let mode = match node.and_then(|n| n.file.mode) {
                    Some(super::task::Mode::After) => "after",
                    _ => "with",
                };
                let nodes = node.map_or(0, |n| n.file.touches.len());
                format!("ripple · {mode} · 0 of {nodes}")
            }
            _ => brief::title_of(plan, id),
        };
        let described = brief::description_line(plan, id);
        RowView {
            id: id.to_string(),
            number: plan.number(id).map(str::to_string),
            parent: parent.map(ToString::to_string),
            depth,
            kind,
            mark: shown.map_or("◇", mark_of),
            state: brief::shown_of(self.computed, plan, id).to_string(),
            role: (kind == RowKind::Leaf)
                .then(|| brief::leaf_role(plan, id))
                .flatten(),
            line,
            right: self.right_of(id, kind),
            description: described.as_ref().map(|d| d.text.clone()),
            description_from: described
                .as_ref()
                .and_then(|d| d.from.as_ref())
                .map(super::sections::DescribedFrom::of),
            done,
            all,
            dropped: if parent_kind {
                plan.children(id)
                    .iter()
                    .filter(|c| is_dropped(self.computed, c))
                    .count()
            } else {
                0
            },
            has_children: !self.shown_under(id).is_empty(),
            node: self.node_of(id, kind),
            bar: if parent_kind {
                bar_of(self.computed.counts(id))
            } else {
                Vec::new()
            },
            chips: self.chips_of(id),
            held_by: node
                .and_then(|n| n.file.claim.as_ref())
                .map(|c| c.who.clone()),
            allows: edit::allows(plan, id),
            touch: None,
        }
    }

    /// `id` and what is under it, depth first.
    fn walk(&self, id: &TaskId, parent: Option<&TaskId>, depth: usize, out: &mut Vec<RowView>) {
        out.push(self.row(id, parent, depth));
        for child in self.shown_under(id) {
            self.walk(&child, Some(id), depth + 1, out);
        }
    }

    /// [`Draw::walk`] about a node: only what `ranked` has, the touching rows saying how, each level in the order of the way its tasks touch.
    pub(super) fn walk_on(
        &self,
        id: &TaskId,
        parent: Option<&TaskId>,
        depth: usize,
        touching: &std::collections::HashMap<TaskId, TouchView>,
        ranked: &std::collections::HashMap<TaskId, super::ghosts::How>,
        out: &mut Vec<RowView>,
    ) {
        let mut kids: Vec<TaskId> = self
            .shown_under(id)
            .into_iter()
            .filter(|c| ranked.contains_key(c))
            .collect();
        kids.sort_by_key(|c| ranked[c]);
        let mut row = self.row(id, parent, depth);
        row.has_children = !kids.is_empty();
        row.touch = touching.get(id).cloned();
        out.push(row);
        for kid in kids {
            self.walk_on(&kid, Some(id), depth + 1, touching, ranked, out);
        }
    }

    /// What stands at the top of an answer about a node: the units that have a task of it, and a task of it that is in no unit (an idea, a draft under the task above the units: the tree has
    /// no row for it, an answer about a node does, as it is a task that touches the node).
    pub(super) fn tops_on(
        &self,
        ranked: &std::collections::HashMap<TaskId, super::ghosts::How>,
    ) -> Vec<TaskId> {
        fn go(
            draw: &Draw,
            id: &TaskId,
            ranked: &std::collections::HashMap<TaskId, super::ghosts::How>,
            tops: &mut Vec<TaskId>,
        ) {
            if !ranked.contains_key(id) {
                return;
            }
            let unit = draw.computed.item(id).and_then(|i| i.unit.as_ref()) == Some(id);
            if unit || draw.plan.children(id).is_empty() {
                tops.push(id.clone());
                return;
            }
            for child in draw.plan.children(id) {
                go(draw, child, ranked, tops);
            }
        }
        let mut tops = Vec::new();
        for root in self.plan.roots() {
            go(self, root, ranked, &mut tops);
        }
        tops
    }

    /// The units that are the top of the tree, in the order of the plan, and how many were dropped. A task above units (the project's) is no row: its
    /// units are, as `vnoc task list` has it.
    pub(super) fn tops(&self) -> (Vec<TaskId>, usize) {
        fn go(draw: &Draw, id: &TaskId, tops: &mut Vec<TaskId>, dropped: &mut usize) {
            let unit = draw.computed.item(id).and_then(|i| i.unit.as_ref()) == Some(id);
            if unit {
                if is_dropped(draw.computed, id) {
                    *dropped += 1;
                } else {
                    tops.push(id.clone());
                }
                return;
            }
            for child in draw.plan.children(id) {
                go(draw, child, tops, dropped);
            }
        }
        let (mut tops, mut dropped) = (Vec::new(), 0);
        for root in self.plan.roots() {
            go(self, root, &mut tops, &mut dropped);
        }
        (tops, dropped)
    }
}

/// The logs of the tasks that have a claim: all a row reads of a log (how many times a task changed hands).
pub fn claimed_logs(plan: &Plan, store: &Store) -> BTreeMap<TaskId, Log> {
    plan.depth_first()
        .into_iter()
        .filter(|id| plan.task(id).is_some_and(|n| n.file.claim.is_some()))
        .map(|id| {
            let log = store.read_log(&id);
            (id, log)
        })
        .collect()
}

/// The rows of the tree.
pub fn tree(
    plan: &Plan,
    problems: &[Problem],
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    rev: u64,
) -> TreeView {
    let draw = Draw {
        plan,
        computed,
        logs,
    };
    let (tops, dropped) = draw.tops();
    let mut rows = Vec::new();
    for top in &tops {
        draw.walk(top, None, 0, &mut rows);
    }
    TreeView {
        store: true,
        rev,
        message: None,
        rows,
        dropped,
        problems: problems.iter().map(ToString::to_string).collect(),
        legend: legend(),
        on: None,
    }
}

/// The tree about a node (`screens/02` §8): only the open tasks that touch `node`, each with its parents above it, and each touching row saying how. At every level the tasks that write
/// stand first, then those that read, then an idea about the node, then a ripple; inside one way, the plan's order.
pub fn tree_on(
    plan: &Plan,
    problems: &[Problem],
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    rev: u64,
    node: &Address,
    prefix: &str,
) -> TreeView {
    let draw = Draw {
        plan,
        computed,
        logs,
    };
    let touching = onnode::touching(plan, computed, node, prefix);
    let ranked = onnode::ranked(plan, &touching);
    let mut tops = draw.tops_on(&ranked);
    tops.sort_by_key(|t| ranked[t]);
    let mut rows = Vec::new();
    for top in &tops {
        draw.walk_on(top, None, 0, &touching, &ranked, &mut rows);
    }
    TreeView {
        store: true,
        rev,
        message: None,
        rows,
        dropped: 0,
        problems: problems.iter().map(ToString::to_string).collect(),
        legend: legend(),
        on: Some(OnNodeView::of(node, touching.len(), prefix)),
    }
}

// ------------------------------------------------------------------------------------------------------------------ the panel

/// One record of a task's log: when, who, and its words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LogEntry {
    pub id: String,
    /// UTC, as written: `2026-12-01T10:44:00Z`
    pub at: String,
    /// as the lists print it: `2026-12-01 10:44`
    pub when: String,
    pub by: String,
    /// the record's type: `note`, `state`, `claim`, `handoff`, …
    pub kind: String,
    /// what it says, without its type
    pub text: String,
}

/// How many rows each block of a panel has (`screens/02` §6, layout A: a block's name has its count). The core counts; the page draws the number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PanelCounts {
    pub touches: usize,
    pub waits_for: usize,
    pub waited_for_by: usize,
    /// a parent: the tasks under it that are not dropped
    pub under: usize,
    pub dropped: usize,
    /// rules, a line of a `rules.md` or a note each
    pub rules: usize,
    pub documents: usize,
}

/// One task as its panel draws it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PanelView {
    /// its own row (depth 0): the number, the mark, the line, the state, who has it
    pub row: RowView,
    /// the tasks above it, from the top, as one line
    pub under: Option<String>,
    /// what `▶` copies
    pub handover: String,
    /// who has it, in words: `claude-A has it`, `nobody has it` for an open leaf; none for what is not taken by anyone (a part, a ripple, a finished task)
    pub holder: Option<String>,
    /// every part of the brief, as `vnoc task show --json` gives them: what `plan.md` is read from
    pub brief: Brief,
    /// what a person reads, in the order of the panel (`screens/02` §6): made from the brief's data, never from the lines the command line prints
    pub sections: Sections,
    /// how many rows each block of the panel has, for the number at the block's name
    pub counts: PanelCounts,
    /// what the agent reads: the text `vnoc task show <id>` prints, whole
    pub agent_brief: String,
    /// the task's own `rules.md`, whole: what its editor tab shows (`vnoc-task:/<id>/rules.md`); none when it has none
    pub own_rules: Option<String>,
    /// a parent: the tasks directly under it, as rows
    pub children: Vec<RowView>,
    /// a parent: the ones that were dropped
    pub dropped: Vec<RowView>,
    /// a proposed task: what the plan would do, in one line (`4 leaves · changes 6 nodes · creates 1 · reads 3`)
    pub plan: Option<PlanSummary>,
    /// a proposed task: its ripples with the most nodes, each with its why and the line it gave for `wide-ripple` (`screens/01` §3)
    pub widest: Vec<WideRipple>,
    /// the verbs of yours the task has now, in the order they are drawn: the page draws these and only these
    pub buttons: Vec<Button>,
    /// its own title as written (a leaf's may be empty: its line is then its node's name), for the field that edits it
    pub title: String,
    /// oldest first
    pub log: Vec<LogEntry>,
    /// the lines of the log that were not read
    pub log_problems: Vec<String>,
}

/// What `vnoc/task` answers: the task, or none when the store has no task with that id (it was dropped and trashed since the row was drawn).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaskAnswer {
    pub store: bool,
    pub message: Option<String>,
    pub task: Option<PanelView>,
}

impl TaskAnswer {
    pub fn no_store() -> TaskAnswer {
        TaskAnswer {
            store: false,
            message: Some(NO_TASKS.to_string()),
            task: None,
        }
    }

    pub fn no_task(id: &str) -> TaskAnswer {
        TaskAnswer {
            store: true,
            message: Some(format!("no task {id}")),
            task: None,
        }
    }

    pub fn of(task: PanelView) -> TaskAnswer {
        TaskAnswer {
            store: true,
            message: None,
            task: Some(task),
        }
    }
}

/// The panel of one task; `None` for an id the plan does not have. What it reads from the store is this task's log and the plans `brief::make` asks for.
pub fn panel(
    plan: &Plan,
    computed: &Computed,
    code: &dyn Code,
    notes: &dyn Notes,
    store: &Store,
    id: &TaskId,
    today: Day,
) -> Option<PanelView> {
    plan.task(id)?;
    let log = store.read_log(id);
    let mut plans: BTreeMap<TaskId, String> = BTreeMap::new();
    for task in [Some(id.clone()), plan.path_to(id).first().cloned()]
        .into_iter()
        .flatten()
    {
        if let Some(text) = store.read_plan(&task) {
            plans.insert(task, text);
        }
    }
    let mut logs = BTreeMap::new();
    logs.insert(id.clone(), log.clone());
    let ctx = Ctx {
        plan,
        computed,
        code,
        notes,
        plans: &plans,
        logs: &logs,
        today,
    };
    let brief = brief::make(&ctx, id)?;
    Some(panel_of(&ctx, brief, id, &log))
}

fn panel_of(ctx: &Ctx, brief: Brief, id: &TaskId, log: &Log) -> PanelView {
    let (plan, computed) = (ctx.plan, ctx.computed);
    let proposed = act::stored_of(plan, id) == Stored::Proposed && !is_ripple_of(plan, id);
    let mut logs = BTreeMap::new();
    logs.insert(id.clone(), log.clone());
    let draw = Draw {
        plan,
        computed,
        logs: &logs,
    };
    let row_under = |task: &TaskId| draw.row(task, Some(id), 0);
    let children: Vec<RowView> = plan
        .children(id)
        .iter()
        .filter(|c| !is_dropped(computed, c))
        .map(row_under)
        .collect();
    let dropped: Vec<RowView> = plan
        .children(id)
        .iter()
        .filter(|c| is_dropped(computed, c))
        .map(row_under)
        .collect();
    let sections = sections::sections(ctx, &draw, &brief, id, &edit::allows(plan, id), log);
    let counts = PanelCounts {
        touches: sections.touches.len(),
        waits_for: sections.waits_for.flat.len(),
        waited_for_by: sections.waited_for_by.flat.len(),
        under: children.len(),
        dropped: dropped.len(),
        rules: sections.rules.len(),
        documents: sections.documents.len(),
    };
    PanelView {
        row: draw.row(id, plan.parent(id), 0),
        under: brief.under.as_ref().map(brief::under_line),
        handover: format!("Work on task {id}: run `vnoc task show {id}` first"),
        holder: holder_words(&draw, id),
        sections,
        counts,
        agent_brief: brief::print(&brief, &brief::Plain),
        own_rules: ctx.notes.task_rules(id),
        brief,
        children,
        dropped,
        plan: proposed.then(|| plan_summary(plan, id)),
        widest: if proposed {
            widest_ripples(plan, id)
        } else {
            Vec::new()
        },
        buttons: buttons(plan, computed, id),
        title: plan
            .task(id)
            .map_or(String::new(), |n| n.file.title.clone()),
        log: entries(log),
        log_problems: log
            .problems
            .iter()
            .map(|p| format!("line {}: {}", p.line, p.why))
            .collect(),
    }
}

/// Who has it, in words: the holder's name, or that nobody has an open leaf. Nothing of a part, a ripple or a task that is finished or dropped.
fn holder_words(draw: &Draw, id: &TaskId) -> Option<String> {
    if let Some(claim) = draw.plan.task(id).and_then(|n| n.file.claim.as_ref()) {
        return Some(format!("{} has it", claim.who));
    }
    let open = !matches!(
        draw.computed.shown(id),
        None | Some(Shown::Done | Shown::Dropped)
    );
    (draw.kind_of(id) == RowKind::Leaf && open).then(|| "nobody has it".to_string())
}

/// `2026-12-01T09:00:00Z` → `2026-12-01 09:00`.
pub fn time_of(at: &str) -> String {
    at.get(..16).map_or(at.to_string(), |t| t.replace('T', " "))
}

fn entries(log: &Log) -> Vec<LogEntry> {
    log.records
        .iter()
        .filter_map(|r| {
            let head = r.head()?;
            let words = log_words(r);
            let (kind, text) = words
                .split_once(" · ")
                .map_or((words.trim(), ""), |(k, t)| (k, t));
            Some(LogEntry {
                id: head.id.to_string(),
                at: head.at.clone(),
                when: time_of(&head.at),
                by: head.by.clone(),
                kind: kind.to_string(),
                text: text.trim().to_string(),
            })
        })
        .collect()
}

/// A record as one line: its type, and what it says.
pub fn log_words(record: &Record) -> String {
    let join = |parts: &[Option<String>]| -> String {
        parts
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let word = |value: Result<serde_json::Value, serde_json::Error>| {
        value.map_or(String::new(), |v| {
            v.as_str().unwrap_or_default().to_string()
        })
    };
    match record {
        Record::Made(r) => format!("made · {}", word(serde_json::to_value(r.how))),
        Record::Note(r) => format!("note · {}", r.text),
        Record::State(r) => format!(
            "state · {} → {}{}",
            r.from,
            r.to,
            r.why
                .as_ref()
                .map(|w| format!(" · {w}"))
                .unwrap_or_default()
        ),
        Record::Claim(r) => format!(
            "claim · {}{}",
            r.who,
            r.branch
                .as_ref()
                .map(|b| format!(" on {b}"))
                .unwrap_or_default()
        ),
        Record::Release(r) => format!("release · {}", word(serde_json::to_value(r.how))),
        Record::Ask(r) => format!("ask · {}", r.text),
        Record::Answer(r) => format!(
            "answer · {}",
            join(&[
                r.pick.map(|p| format!("option {p}")),
                r.option.clone(),
                r.text.clone(),
                r.why.clone()
            ])
        ),
        Record::Finish(r) => format!(
            "finish · round {}{}",
            r.round,
            r.changed
                .as_ref()
                .map(|c| format!(" · {c}"))
                .unwrap_or_default()
        ),
        Record::Handoff(r) => format!(
            "handoff · {}",
            join(&[r.next.as_ref().map(|n| format!("next: {n}"))])
        ),
        Record::SentBack(r) => format!("sent back · {}", r.text),
        Record::Touch(r) => format!(
            "touch · {} {}",
            word(serde_json::to_value(r.how)),
            r.touch.node
        ),
        Record::Seen(r) => format!("seen · {}", r.node),
        Record::Passed(r) => format!("passed · {} nodes", r.nodes.len()),
        Record::Reopen(r) => format!("reopen · round {} · {}", r.round, r.why),
        Record::Recheck(r) => format!("recheck · exit {}", r.exit),
        Record::Read(r) => format!("read · up to {}", r.upto),
        Record::Other => String::new(),
    }
}

// ------------------------------------------------------------------------------------------------------------------ your verbs, as buttons

/// What a button asks before it sends its verb (`build/01` §6, TK24: VS Code's input box at the top of the window; Escape cancels).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Ask {
    /// one line of words, Enter sends: the line of a send-back, the why of a drop
    Line { title: String, prompt: String },
    /// a pick of some of the task's children, to leave out
    Pick {
        title: String,
        prompt: String,
        choices: Vec<Choice>,
    },
    /// one question, answered yes or Escape
    Confirm { text: String, yes: String },
}

/// One of the things a pick offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub id: String,
    pub label: String,
}

/// One button: the verb it sends back, its label, and what is asked first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Button {
    /// `approve` · `approve-without` · `send-back` · `delete` · `drop`, and `look` (select the task: no verb of the store)
    pub verb: &'static str,
    pub label: String,
    /// the one the screen leads with
    pub primary: bool,
    pub ask: Option<Ask>,
}

fn is_ripple_of(plan: &Plan, id: &TaskId) -> bool {
    plan.task(id).is_some_and(|n| n.file.is_ripple())
}

/// A task as a sentence in a title or a label: its number and its line (`1.1 Store likes`).
fn numbered(plan: &Plan, id: &TaskId) -> String {
    match plan.number(id) {
        Some(n) => format!("{n} {}", brief::title_of(plan, id)),
        None => brief::title_of(plan, id),
    }
}

/// Every task under `id` (a leaf is itself), and what its dropped ones are not: how many tasks go to the trash with a unit.
fn live_tree(plan: &Plan, id: &TaskId) -> Vec<TaskId> {
    act::tree_of(plan, id)
        .into_iter()
        .filter(|t| act::stored_of(plan, t) != Stored::Dropped)
        .collect()
}

/// **The buttons of a task**: each of your verbs that [`act::act`] would accept now, in the order they are drawn: Approve · Approve without… · Send back · Delete
/// (a proposed task), then Drop (an open one). The answer is asked of the verb's own function, so a button and the refusal of its verb cannot disagree
/// (`model/00`). A ripple has none: it goes with its leaf.
pub fn buttons(plan: &Plan, computed: &Computed, id: &TaskId) -> Vec<Button> {
    if plan.task(id).is_none() || is_ripple_of(plan, id) {
        return Vec::new();
    }
    let you = Who::You { through: None };
    let works = |verb: Verb| act::act(plan, computed, &you, &verb).is_ok();
    let at = act::stored_of(plan, id);
    let name = numbered(plan, id);
    let mut out = Vec::new();
    if at == Stored::Proposed {
        if works(Verb::Approve {
            id: id.clone(),
            without: Vec::new(),
        }) {
            out.push(Button {
                verb: "approve",
                label: "Approve".to_string(),
                primary: true,
                ask: None,
            });
            // what may be left out: the tasks directly under it that are still a proposal or a draft
            let choices: Vec<Choice> = plan
                .children(id)
                .iter()
                .filter(|c| {
                    !is_ripple_of(plan, c)
                        && matches!(act::stored_of(plan, c), Stored::Proposed | Stored::Draft)
                })
                .map(|c| Choice {
                    id: c.to_string(),
                    label: numbered(plan, c),
                })
                .collect();
            // a part to leave out of several: with one there is nothing left to approve
            if choices.len() >= 2 {
                out.push(Button {
                    verb: "approve-without",
                    label: "Approve without…".to_string(),
                    primary: false,
                    ask: Some(Ask::Pick {
                        title: format!("Approve {name} without…"),
                        prompt: "What is left out is dropped, with what is under it. Pick none to approve all.".to_string(),
                        choices,
                    }),
                });
            }
        }
        if works(Verb::SendBack {
            id: id.clone(),
            line: "x".to_string(),
            on: act::proposal_of(&Log::default()),
        }) {
            out.push(Button {
                verb: "send-back",
                label: "Send back".to_string(),
                primary: false,
                ask: Some(Ask::Line {
                    title: format!("Send back {name}"),
                    prompt: "What should change? One line: it is the first thing its agent reads."
                        .to_string(),
                }),
            });
        }
        if works(Verb::Delete { id: id.clone() }) {
            out.push(Button {
                verb: "delete",
                label: "Delete".to_string(),
                primary: false,
                ask: Some(Ask::Confirm {
                    text: format!(
                        "Delete {} and its {} tasks? It goes to the trash: `vnoc task restore` brings it back.",
                        brief::title_of(plan, id),
                        live_tree(plan, id).len() - 1
                    ),
                    yes: "Delete".to_string(),
                }),
            });
        }
    }
    // what is open is dropped; what is done stays in the plan (a done leaf is dropped by the command, not from a button)
    if at != Stored::Done
        && works(Verb::Drop {
            id: id.clone(),
            why: "x".to_string(),
        })
    {
        out.push(Button {
            verb: "drop",
            label: "Drop".to_string(),
            primary: false,
            ask: Some(Ask::Line {
                title: format!("Drop {name}"),
                prompt: "Why is it dropped? One line: the plan keeps it.".to_string(),
            }),
        });
    }
    out
}

/// What a proposed plan would do, counted over the leaves under it that are not dropped: its leaves (a step is a task whose leaves one agent takes together: `model/00` §9), the nodes it changes, creates, adds to, removes, and reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanSummary {
    pub leaves: usize,
    pub changes: usize,
    pub creates: usize,
    pub adds: usize,
    pub removes: usize,
    pub reads: usize,
    /// `4 leaves · changes 6 nodes · creates 1 · reads 3`: a count of nothing is left out
    pub text: String,
}

/// The summary of the plan under `id`.
pub fn plan_summary(plan: &Plan, id: &TaskId) -> PlanSummary {
    let leaves: Vec<TaskId> = live_tree(plan, id)
        .into_iter()
        .filter(|t| !is_ripple_of(plan, t) && plan.children(t).is_empty())
        .collect();
    let nodes = |role: Role| -> usize {
        let mut seen: Vec<String> = Vec::new();
        for leaf in &leaves {
            for touch in plan.touches(leaf) {
                let node = touch.node.to_string();
                if touch.role == role && !seen.contains(&node) {
                    seen.push(node);
                }
            }
        }
        seen.len()
    };
    let (changes, creates, adds, removes, reads) = (
        nodes(Role::Changes),
        nodes(Role::Creates),
        nodes(Role::Adds),
        nodes(Role::Removes),
        nodes(Role::Reads),
    );
    let count = leaves.len();
    let mut parts = vec![format!(
        "{count} {}",
        if count == 1 { "leaf" } else { "leaves" }
    )];
    if changes > 0 {
        parts.push(format!(
            "changes {changes} {}",
            if changes == 1 { "node" } else { "nodes" }
        ));
    }
    for (word, n) in [
        ("creates", creates),
        ("adds to", adds),
        ("removes", removes),
        ("reads", reads),
    ] {
        if n > 0 {
            parts.push(format!("{word} {n}"));
        }
    }
    PlanSummary {
        leaves: count,
        changes,
        creates,
        adds,
        removes,
        reads,
        text: parts.join(" · "),
    }
}

/// A ripple that reaches many nodes, shown above Approve so that abuse is one glance (`screens/01` §3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WideRipple {
    pub id: String,
    /// `1.2.1↳`
    pub number: Option<String>,
    /// the leaf it hangs on
    pub leaf: String,
    pub nodes: usize,
    pub why: Option<String>,
    /// the line the plan gave for `wide-ripple`
    pub said: Option<String>,
}

/// How many wide ripples a plan's panel shows.
const WIDEST: usize = 3;

/// The ripples under `id` with the most nodes (two at least), widest first.
pub fn widest_ripples(plan: &Plan, id: &TaskId) -> Vec<WideRipple> {
    let mut ripples: Vec<WideRipple> = live_tree(plan, id)
        .into_iter()
        .filter(|t| is_ripple_of(plan, t))
        .filter_map(|t| {
            let node = plan.task(&t)?;
            let nodes = node
                .file
                .touches
                .iter()
                .filter(|x| x.skip.is_none())
                .count();
            (nodes >= 2).then(|| WideRipple {
                id: t.to_string(),
                number: plan.number(&t).map(str::to_string),
                leaf: plan
                    .parent(&t)
                    .map_or_else(String::new, |l| numbered(plan, l)),
                nodes,
                why: node.file.why.clone(),
                said: node.file.ok.get("wide-ripple").map(str::to_string),
            })
        })
        .collect();
    // widest first; a tie keeps the plan's order
    ripples.sort_by(|a, b| b.nodes.cmp(&a.nodes));
    ripples.truncate(WIDEST);
    ripples
}

// ------------------------------------------------------------------------------------------------------------------ Your turn

/// One thing that waits for you, as the list draws it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TurnRowView {
    pub id: String,
    pub number: Option<String>,
    /// `proposed` · `review` · `question` · `proposal`: what it is (`turn.rs`)
    pub kind: &'static str,
    /// `◇` a plan · `◎` a review · `?` a question or a proposal
    pub mark: &'static str,
    /// the state word the mark has, so that the page colours it as any row's: `proposed`, `review`, `needs you`
    pub state: &'static str,
    pub line: String,
    /// what it is, in a few words: `a plan · 4 leaves · changes 6 nodes`
    pub about: String,
    /// UTC, when it began to wait
    pub since: Option<String>,
    /// how long it has waited: `18 min`, `2 h`, `3 days`; none when nothing says since when
    pub waited: Option<String>,
    /// the leaves that wait for this one
    pub holds_up: usize,
    /// what its button sends: `look` selects the task, and its panel has the verbs
    pub buttons: Vec<Button>,
}

/// *Your turn*: the rows, the longest waiting first (`turn.rs` sorted them), and their count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TurnView {
    pub store: bool,
    /// the store's `rev` these rows were made from; `0` with no store
    pub rev: u64,
    pub message: Option<String>,
    /// the number of rows: on the TASKS title and in the status bar
    pub count: usize,
    pub rows: Vec<TurnRowView>,
}

/// *Your turn* of a project with no store: nothing waits, and what to say.
pub fn no_store_turn() -> TurnView {
    TurnView {
        store: false,
        rev: 0,
        message: Some(NO_TASKS.to_string()),
        count: 0,
        rows: Vec::new(),
    }
}

/// `18 min`, `2 h`, `3 days`: whole units of the time between `since` and `now` (seconds since 1970); under a minute, `<1 min`.
pub fn waited_words(since: i64, now: i64) -> String {
    let seconds = (now - since).max(0);
    match seconds {
        0..=59 => "<1 min".to_string(),
        60..=3599 => format!("{} min", seconds / 60),
        3600..=86_399 => format!("{} h", seconds / 3600),
        _ => {
            let days = seconds / 86_400;
            format!("{days} {}", if days == 1 { "day" } else { "days" })
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ the trash

/// One entry of the trash, as a pick lists it (`build/05` TK24a, *Restore a deleted plan…*).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TrashRowView {
    /// the entry's folder: what `restore` is given
    pub entry: String,
    /// the unit that was deleted
    pub id: String,
    /// its title
    pub line: String,
    /// how many tasks come back with it
    pub tasks: usize,
    /// UTC, when it was deleted
    pub at: String,
    /// as the lists print it: `2026-12-01 10:15`
    pub when: String,
    /// how long ago: `18 min`, `2 h`, `3 days`
    pub ago: String,
}

/// The trash: every entry, the newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TrashView {
    pub store: bool,
    /// with nothing to restore: what to say
    pub message: Option<String>,
    pub rows: Vec<TrashRowView>,
}

/// What the trash holds now. `now`: seconds since 1970.
pub fn trash(store: &Store, now: i64) -> TrashView {
    if !store.exists() {
        return TrashView {
            store: false,
            message: Some(NO_TASKS.to_string()),
            rows: Vec::new(),
        };
    }
    let mut rows: Vec<TrashRowView> = store
        .trashed()
        .into_iter()
        .map(|e| TrashRowView {
            line: store.trashed_title(&e).unwrap_or_else(|| e.id.to_string()),
            tasks: e.tasks.len(),
            when: time_of(&e.at),
            ago: crate::tours::time::parse(&e.at).map_or(String::new(), |t| waited_words(t, now)),
            id: e.id.to_string(),
            at: e.at,
            entry: e.entry,
        })
        .collect();
    // the entry's folder name begins with the time it went: the newest first
    rows.sort_by(|a, b| b.entry.cmp(&a.entry));
    let message = rows.is_empty().then(|| "the trash is empty".to_string());
    TrashView {
        store: true,
        message,
        rows,
    }
}

/// The logs *Your turn* reads: those of the tasks that are not done or dropped (`storage/01` §4).
pub fn turn_logs(plan: &Plan, store: &Store) -> BTreeMap<TaskId, Log> {
    plan.depth_first()
        .into_iter()
        .filter(|id| !matches!(act::stored_of(plan, id), Stored::Done | Stored::Dropped))
        .map(|id| {
            let log = store.read_log(&id);
            (id, log)
        })
        .collect()
}

/// One thing that waits for you, as a list draws it, at `now` (seconds since 1970). *Your turn* and the Overview's part of it are made by this.
pub(super) fn turn_row(plan: &Plan, row: &turn::Row, now: i64) -> TurnRowView {
    let id = &row.task;
    let (mark, state, about) = match row.kind {
        Kind::Proposed => (
            "◇",
            "proposed",
            format!("a plan · {}", plan_summary(plan, id).text),
        ),
        Kind::Review => ("◎", "review", "a leaf in review".to_string()),
        Kind::Question => (
            "?",
            "needs you",
            match (&row.text, row.options.len()) {
                (Some(text), 0) => format!("question · {text}"),
                (Some(text), n) => format!("question · {text} · {n} options"),
                (None, _) => "a question".to_string(),
            },
        ),
        Kind::Proposal => (
            "?",
            "needs you",
            format!("a proposal · {}", row.text.clone().unwrap_or_default()),
        ),
    };
    TurnRowView {
        id: id.to_string(),
        number: plan.number(id).map(str::to_string),
        kind: row.kind.as_str(),
        mark,
        state,
        line: brief::title_of(plan, id),
        about,
        waited: row
            .since
            .as_deref()
            .and_then(crate::tours::time::parse)
            .map(|since| waited_words(since, now)),
        since: row.since.clone(),
        holds_up: row.holds_up,
        buttons: vec![Button {
            verb: "look",
            label: "Look".to_string(),
            primary: true,
            ask: None,
        }],
    }
}

/// The view of *Your turn*, at `now` (seconds since 1970).
pub fn turn(
    plan: &Plan,
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    now: i64,
    rev: u64,
) -> TurnView {
    let rows: Vec<TurnRowView> = turn::your_turn(plan, computed, logs)
        .into_iter()
        .map(|row| turn_row(plan, &row, now))
        .collect();
    TurnView {
        store: true,
        rev,
        message: rows.is_empty().then(|| NOTHING_WAITS.to_string()),
        count: rows.len(),
        rows,
    }
}

// ------------------------------------------------------------------------------------------------------------------ one verb of yours

/// What `vnoc/tasksDo` answers: what the command said, or every reason it was refused. Nothing is written when `ok` is false.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DoAnswer {
    pub ok: bool,
    /// the command's own answer text; for a refusal, its reasons as the command prints them
    pub text: String,
    pub refusals: Vec<DoRefusal>,
}

/// One reason a verb was refused, and the command that would work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DoRefusal {
    pub task: Option<String>,
    pub why: String,
    pub fix: String,
}

// ------------------------------------------------------------------------------------------------------------------ keeping the views

/// What a view was made from: the store's `rev`, and the index's revision (a ghost that the code now has is a different row). **A task never moves the
/// index's revision**; this holds the two side by side so that either moving is a new view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub rev: u64,
    pub code: u64,
}

/// The stamp of the store now: `None` when there is no store. One stat for `store.toml` and one read of `rev` (and a stat for a journal a crash may have
/// left): no task is read.
pub fn stamp(store: &Store, code: u64) -> Option<Stamp> {
    store.exists().then(|| Stamp {
        rev: store.rev(),
        code,
    })
}

type Kept1 = Option<(Option<Stamp>, Arc<serde_json::Value>)>;
/// Panels are kept under the stamp and the day: a date's *late* moves at midnight.
type KeptPanels = (Option<Stamp>, Day, HashMap<String, Arc<serde_json::Value>>);
/// *Your turn* is kept under the stamp and the minute it was made in: how long a row has waited is words that move.
type KeptTurn = Option<(Option<Stamp>, i64, Arc<serde_json::Value>)>;
/// The Lists, each under the ask it answers: they are kept under the stamp and the day (a date's *late* moves at midnight). A few are kept, the page asks the same one again.
type KeptLists = (Option<Stamp>, Day, Vec<(String, Arc<serde_json::Value>)>);

/// The Overviews, each under the ask it answers: kept under the stamp and the minute (how long a row has waited is words that move, and a day's end is a minute's end).
type KeptOverviews = (Option<Stamp>, i64, Vec<(String, Arc<serde_json::Value>)>);

/// The views that carry a day, each under the ask it answers: the Order, the Backlog and the Board (a date's *late* moves at midnight). A few are kept.
type KeptDaily = (Option<Stamp>, Day, Vec<(String, Arc<serde_json::Value>)>);

/// What is on the code, each ask under the stamp: the index's revision is in it (a ghost the code has now is no ghost), and a few are kept.
type KeptKeyed = (Option<Stamp>, Vec<(String, Arc<serde_json::Value>)>);

/// How many different asks of the List are kept at once.
const KEPT_LISTS: usize = 8;

/// The views the core has made and the stamp each was made under, so that asking twice reads no store file when nothing moved; and what the editor was
/// last told, so that the core says `vnoc/tasksChanged` once for each move. What it was told is moved by the poll, by a write's own notice
/// ([`Kept::moved`]) and by the first answer while it is empty ([`Kept::told_first`]); **a request never moves it**.
#[derive(Default)]
pub struct Kept {
    tree: Mutex<Kept1>,
    panels: Mutex<KeptPanels>,
    turn: Mutex<KeptTurn>,
    lists: Mutex<KeptLists>,
    overviews: Mutex<KeptOverviews>,
    orders: Mutex<KeptDaily>,
    backlogs: Mutex<KeptDaily>,
    boards: Mutex<KeptDaily>,
    on_code: Mutex<KeptKeyed>,
    nodes: Mutex<KeptKeyed>,
    tree_on: Mutex<KeptKeyed>,
    told: Mutex<Option<Option<Stamp>>>,
    /// the poll of `rev` is running
    pub watching: AtomicBool,
}

impl Kept {
    /// The tree under `stamp`: the one kept when it was made under the same stamp, else made by `make` and kept.
    pub fn tree(
        &self,
        stamp: Option<Stamp>,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        let mut kept = self.tree.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((at, view)) = kept.as_ref()
            && *at == stamp
        {
            return view.clone();
        }
        let view = Arc::new(make());
        *kept = Some((stamp, view.clone()));
        self.told_first(stamp);
        view
    }

    /// *Your turn* under `stamp`, in the minute `minute`: kept as the tree is, and made again when a minute has passed (its waiting times moved).
    pub fn turn(
        &self,
        stamp: Option<Stamp>,
        minute: i64,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        let mut kept = self.turn.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((at, when, view)) = kept.as_ref()
            && *at == stamp
            && *when == minute
        {
            return view.clone();
        }
        let view = Arc::new(make());
        *kept = Some((stamp, minute, view.clone()));
        self.told_first(stamp);
        view
    }

    /// The List asked as `ask`, under `stamp` and the day: the one kept when it was made under the same, else made by `make` and kept.
    pub fn list(
        &self,
        ask: &str,
        stamp: Option<Stamp>,
        today: Day,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        let mut kept = self.lists.lock().unwrap_or_else(|e| e.into_inner());
        if kept.0 != stamp || kept.1 != today {
            *kept = (stamp, today, Vec::new());
        } else if let Some((_, view)) = kept.2.iter().find(|(a, _)| a == ask) {
            return view.clone();
        }
        let view = Arc::new(make());
        if kept.2.len() >= KEPT_LISTS {
            kept.2.remove(0);
        }
        kept.2.push((ask.to_string(), view.clone()));
        self.told_first(stamp);
        view
    }

    /// The Overview asked as `ask`, under `stamp` and in the minute `minute`: the one kept when it was made under the same, else made by `make` and kept.
    pub fn overview(
        &self,
        ask: &str,
        stamp: Option<Stamp>,
        minute: i64,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        let mut kept = self.overviews.lock().unwrap_or_else(|e| e.into_inner());
        if kept.0 != stamp || kept.1 != minute {
            *kept = (stamp, minute, Vec::new());
        } else if let Some((_, view)) = kept.2.iter().find(|(a, _)| a == ask) {
            return view.clone();
        }
        let view = Arc::new(make());
        if kept.2.len() >= KEPT_LISTS {
            kept.2.remove(0);
        }
        kept.2.push((ask.to_string(), view.clone()));
        self.told_first(stamp);
        view
    }

    fn daily(
        &self,
        slot: &Mutex<KeptDaily>,
        ask: &str,
        stamp: Option<Stamp>,
        today: Day,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        let mut kept = slot.lock().unwrap_or_else(|e| e.into_inner());
        if kept.0 != stamp || kept.1 != today {
            *kept = (stamp, today, Vec::new());
        } else if let Some((_, view)) = kept.2.iter().find(|(a, _)| a == ask) {
            return view.clone();
        }
        let view = Arc::new(make());
        if kept.2.len() >= KEPT_LISTS {
            kept.2.remove(0);
        }
        kept.2.push((ask.to_string(), view.clone()));
        self.told_first(stamp);
        view
    }

    /// The Order asked as `ask`, under `stamp` and the day: the one kept when it was made under the same, else made by `make` and kept.
    pub fn order(
        &self,
        ask: &str,
        stamp: Option<Stamp>,
        today: Day,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        self.daily(&self.orders, ask, stamp, today, make)
    }

    /// The Backlog asked as `ask`, under `stamp` and the day, kept as the Order is.
    pub fn backlog(
        &self,
        ask: &str,
        stamp: Option<Stamp>,
        today: Day,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        self.daily(&self.backlogs, ask, stamp, today, make)
    }

    /// The Board asked as `ask`, under `stamp` and the day, kept as the Order is.
    pub fn board(
        &self,
        ask: &str,
        stamp: Option<Stamp>,
        today: Day,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        self.daily(&self.boards, ask, stamp, today, make)
    }

    fn keyed(
        &self,
        slot: &Mutex<KeptKeyed>,
        ask: &str,
        stamp: Option<Stamp>,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        let mut kept = slot.lock().unwrap_or_else(|e| e.into_inner());
        if kept.0 != stamp {
            *kept = (stamp, Vec::new());
        } else if let Some((_, view)) = kept.1.iter().find(|(a, _)| a == ask) {
            return view.clone();
        }
        let view = Arc::new(make());
        if kept.1.len() >= KEPT_LISTS {
            kept.1.remove(0);
        }
        kept.1.push((ask.to_string(), view.clone()));
        self.told_first(stamp);
        view
    }

    /// What is on the code, asked as `ask` (the node it is under, or nothing), under `stamp`.
    pub fn on_code(
        &self,
        ask: &str,
        stamp: Option<Stamp>,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        self.keyed(&self.on_code, ask, stamp, make)
    }

    /// The tree about a node (the node as a tree id), under `stamp`.
    pub fn tree_on(
        &self,
        node: &str,
        stamp: Option<Stamp>,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        self.keyed(&self.tree_on, node, stamp, make)
    }

    /// The nodes a task lights, under `stamp`.
    pub fn task_nodes(
        &self,
        id: &str,
        stamp: Option<Stamp>,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        self.keyed(&self.nodes, id, stamp, make)
    }

    /// The panel of `id` under `stamp`, kept as the tree is. Panels of an older stamp are let go.
    pub fn panel(
        &self,
        id: &str,
        stamp: Option<Stamp>,
        today: Day,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        let mut kept = self.panels.lock().unwrap_or_else(|e| e.into_inner());
        if kept.0 != stamp || kept.1 != today {
            *kept = (stamp, today, HashMap::new());
        } else if let Some(view) = kept.2.get(id) {
            return view.clone();
        }
        let view = Arc::new(make());
        kept.2.insert(id.to_string(), view.clone());
        self.told_first(stamp);
        view
    }

    /// The first answer the editor is given says where the store was: it is kept as what the editor was told, **only while nothing is**. A request after
    /// that does not move it: a look at the core by anything but the page (the host's *Move to…* list, a test) must not take a change's news from the page.
    fn told_first(&self, stamp: Option<Stamp>) {
        let mut told = self.told.lock().unwrap_or_else(|e| e.into_inner());
        if told.is_none() {
            *told = Some(stamp);
        }
    }

    /// The poll (or a write's own notice) found the store at `now`: whether that is a move from what the editor was last told, which it then is. Before the
    /// editor was given anything there is no move to tell.
    pub fn moved(&self, now: Option<Stamp>) -> bool {
        let mut told = self.told.lock().unwrap_or_else(|e| e.into_inner());
        match *told {
            Some(before) if before != now => {
                *told = Some(now);
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::compute::compute;
    use super::super::log;
    use super::super::sections::RuleSource;
    use super::super::testplan::{Rows, T, n};
    use super::super::told::{ListNotes, Note};
    use super::*;

    const CODE: &str =
        "blog/models/post.py::Post\nblog/feed.py::rank_posts\nblog/feed.py::build_feed";

    /// The day the tests ask at: a fixed one, never the machine's.
    const TODAY: Day = Day(20_800);

    /// A project task above a unit of two parts: *Store* (two leaves, the second waiting for the first) and *Show* (one leaf and its ripple), a draft, and a
    /// second unit that nobody approved.
    fn plan() -> (Rows, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let likes = r.unit(&top, "Add likes");
        let store = r.group(&likes, "Store likes");
        r.leaf(
            &store,
            "done",
            &[T::creates("blog/models/like.py::Like", "one like")],
        );
        r.leaf_with(
            &store,
            "doing",
            "[claim]\nwho = \"claude-A\"\nworktree = \"/w\"\n",
            &[
                T::creates("blog/store/likes.py::save_like", "keep a like"),
                T::reads("blog/models/like.py::Like", "what it holds"),
            ],
        );
        let show = r.group(&likes, "Show them");
        let rank = r.leaf(
            &show,
            "todo",
            &[
                T::changes("blog/feed.py::rank_posts", "rank by likes"),
                T::reads("blog/store/likes.py::save_like", "to count"),
            ],
        );
        r.ripple(
            &rank,
            "with",
            "todo",
            &[T::adds("blog/api/app.py::create_app", "register it")],
        );
        r.draft(&show, "think about paging");
        let follows = r.unit(&top, "Follow users");
        r.leaf(
            &follows,
            "proposed",
            &[T::changes(
                "blog/feed.py::build_feed",
                "only followed users",
            )],
        );
        (r, top)
    }

    fn view(rows: &Rows) -> (TreeView, Plan) {
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let held = log::read(
            "{\"type\":\"handoff\",\"id\":\"e1\",\"by\":\"claude-B\",\"at\":\"2026-12-01T10:40:00Z\",\"why\":\"out-of-context\"}\n",
        );
        let mut logs = BTreeMap::new();
        for id in plan.depth_first() {
            if plan.task(&id).is_some_and(|t| t.file.claim.is_some()) {
                logs.insert(id, held.clone());
            }
        }
        (tree(&plan, &[], &computed, &logs, 7), plan)
    }

    fn line(row: &RowView) -> String {
        format!(
            "{}{} {} {} {}{}",
            "  ".repeat(row.depth),
            row.mark,
            row.number.clone().unwrap_or_default(),
            row.role.unwrap_or(""),
            row.line,
            row.right
                .as_ref()
                .map_or(String::new(), |r| format!("   [{}]", r.text)),
        )
    }

    #[test]
    fn the_units_are_the_top_rows_and_the_project_task_is_none() {
        let (rows, _) = plan();
        let (tree, _) = view(&rows);
        let tops: Vec<&str> = tree
            .rows
            .iter()
            .filter(|r| r.parent.is_none())
            .map(|r| r.line.as_str())
            .collect();
        assert_eq!(tops, ["Add likes", "Follow users"]);
        assert!(tree.rows.iter().all(|r| r.line != "Minicart"));
        assert_eq!(tree.rev, 7);
        assert!(tree.store);
    }

    #[test]
    fn a_row_has_its_mark_its_number_its_line_and_the_one_thing_on_its_right() {
        let (rows, _) = plan();
        let (tree, _) = view(&rows);
        let lines: Vec<String> = tree.rows.iter().map(line).collect();
        assert_eq!(
            lines,
            [
                "◐ 1  Add likes",
                "  ◐ 1.1  Store likes",
                "    ✓ 1.1.1 + Like",
                "    ◐ 1.1.2 + save_like   [claude-A]",
                "  ⊘ 1.2  Show them",
                "    ⊘ 1.2.1 ✎ rank_posts   [needs 1.1.2]",
                "      ⊘ 1.2.1↳  ripple · with · 0 of 1",
                "    ◌ 1.2.2  think about paging   [draft]",
                "◇ 2  Follow users   [proposed]",
                "  ◇ 2.1 ✎ build_feed",
            ]
        );
    }

    #[test]
    fn a_parent_counts_its_leaves_a_leaf_does_not_and_a_row_unfolds_when_something_is_under_it() {
        let (rows, _) = plan();
        let (tree, _) = view(&rows);
        let of = |text: &str| tree.rows.iter().find(|r| r.line == text).unwrap();
        assert_eq!(
            (of("Add likes").done, of("Add likes").all),
            (Some(1), Some(4))
        );
        assert_eq!((of("save_like").done, of("save_like").all), (None, None));
        assert!(of("Add likes").has_children);
        assert!(of("rank_posts").has_children, "its ripple is under it");
        assert!(!of("save_like").has_children);
        assert_eq!(
            of("rank_posts").parent.as_deref(),
            Some(of("Show them").id.as_str())
        );
        assert_eq!(of("ripple · with · 0 of 1").depth, 3);
    }

    #[test]
    fn a_dropped_task_is_no_row_and_its_parent_says_how_many() {
        let mut rows = {
            let (rows, _) = plan();
            rows
        };
        let plan = rows.plan();
        let store = plan.children(&n(&plan, "1"))[0].clone();
        let done_leaf = n(&plan, "1.1.1");
        let doing = n(&plan, "1.1.2");
        let _ = (store, done_leaf);
        rows.restate(&doing, "dropped");
        let (tree, _) = view(&rows);
        assert!(tree.rows.iter().all(|r| r.line != "save_like"));
        let parent = tree.rows.iter().find(|r| r.line == "Store likes").unwrap();
        assert_eq!(parent.dropped, 1);
        assert_eq!(parent.all, Some(1), "the dropped is not counted");
        assert_eq!(tree.dropped, 0);
    }

    #[test]
    fn a_dropped_unit_is_counted_on_the_tree() {
        let (mut rows, _) = plan();
        let plan = rows.plan();
        let follows = n(&plan, "2");
        rows.restate(&follows, "dropped");
        let leaf = n(&plan, "2.1");
        rows.restate(&leaf, "dropped");
        let (tree, _) = view(&rows);
        assert_eq!(tree.rows.iter().filter(|r| r.parent.is_none()).count(), 1);
        assert_eq!(tree.dropped, 1);
    }

    #[test]
    fn a_task_that_was_not_asked_for_is_none_and_a_parent_has_its_children_as_rows() {
        let (rows, _) = plan();
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let dir = std::env::temp_dir().join(format!("vnoc-serve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(super::super::place::Place::NoGit { root: dir.clone() });
        let notes = ListNotes::new();
        let unknown = TaskId::parse("zzzz").unwrap();
        assert!(panel(&plan, &computed, &code, &notes, &store, &unknown, TODAY).is_none());
        let likes = n(&plan, "1");
        let view = panel(&plan, &computed, &code, &notes, &store, &likes, TODAY).unwrap();
        assert_eq!(view.row.line, "Add likes");
        let kids: Vec<&str> = view.children.iter().map(|r| r.line.as_str()).collect();
        assert_eq!(kids, ["Store likes", "Show them"]);
        assert!(view.dropped.is_empty());
        assert!(view.sections.touches.is_empty(), "a part writes nothing");
        assert_eq!(
            view.handover,
            format!("Work on task {likes}: run `vnoc task show {likes}` first")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_log_entry_has_its_time_its_author_its_kind_and_its_words_oldest_first() {
        let log = log::read(concat!(
            "{\"type\":\"made\",\"id\":\"e1\",\"by\":\"you\",\"at\":\"2026-12-01T09:00:00Z\",\"how\":\"plan\"}\n",
            "{\"type\":\"note\",\"id\":\"e2\",\"by\":\"claude-A\",\"at\":\"2026-12-01T10:44:30Z\",\"text\":\"the store is a dictionary\"}\n",
        ));
        let entries = entries(&log);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].kind, "made");
        assert_eq!(entries[1].when, "2026-12-01 10:44");
        assert_eq!(entries[1].by, "claude-A");
        assert_eq!(entries[1].kind, "note");
        assert_eq!(entries[1].text, "the store is a dictionary");
    }

    fn verbs(plan: &Plan, computed: &Computed, id: &TaskId) -> Vec<&'static str> {
        buttons(plan, computed, id).iter().map(|b| b.verb).collect()
    }

    /// A proposed unit of two parts: *Store* has two leaves and a ripple of three nodes, *Show* has one leaf; and a unit of another project's plan that is approved.
    fn proposed() -> (Rows, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let unit = r.raw(
            Some(&top),
            None,
            "title = \"Likes\"\nunit = true\nstate = \"proposed\"\n",
            &[],
        );
        let store = r.raw(
            Some(&unit),
            None,
            "title = \"Store\"\nstate = \"proposed\"\n",
            &[],
        );
        let first = r.leaf(
            &store,
            "proposed",
            &[
                T::creates("blog/models/like.py::Like", "one like"),
                T::reads("blog/models/post.py::Post", "what a post is"),
            ],
        );
        r.leaf(
            &store,
            "proposed",
            &[T::changes("blog/feed.py::rank_posts", "rank by likes")],
        );
        r.ripple(
            &first,
            "with",
            "proposed",
            &[
                T::adds("blog/api/app.py::create_app", "register it"),
                T::changes("blog/feed.py::build_feed", "show the count"),
                T::changes("blog/text.py::clean_text", "keep the count"),
            ],
        );
        let show = r.raw(
            Some(&unit),
            None,
            "title = \"Show\"\nstate = \"proposed\"\n",
            &[],
        );
        r.leaf(
            &show,
            "proposed",
            &[T::changes("blog/feed.py::build_feed", "the page")],
        );
        (r, unit)
    }

    #[test]
    fn the_top_of_what_is_proposed_has_approve_without_send_back_delete_and_drop_and_a_task_in_the_middle_has_no_approve()
     {
        let (rows, _) = proposed();
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let unit = n(&plan, "1");
        assert_eq!(
            verbs(&plan, &computed, &unit),
            ["approve", "approve-without", "send-back", "delete", "drop"]
        );
        let all = buttons(&plan, &computed, &unit);
        assert!(all[0].primary && all[0].ask.is_none());
        let Some(Ask::Pick { choices, .. }) = &all[1].ask else {
            panic!("a pick")
        };
        assert_eq!(
            choices.iter().map(|c| c.label.as_str()).collect::<Vec<_>>(),
            ["1.1 Store", "1.2 Show"]
        );
        let Some(Ask::Confirm { text, .. }) = &all[3].ask else {
            panic!("a confirm")
        };
        assert!(text.starts_with("Delete Likes and its "), "{text}");
        assert!(matches!(&all[2].ask, Some(Ask::Line { .. })));
        assert!(matches!(&all[4].ask, Some(Ask::Line { .. })));
        // in the middle of the plan: refused by `approve`, so no button; it may be sent back and dropped
        let middle = n(&plan, "1.1.1");
        assert_eq!(verbs(&plan, &computed, &middle), ["send-back", "drop"]);
        // a ripple has none
        assert!(buttons(&plan, &computed, &n(&plan, "1.1.1↳")).is_empty());
    }

    #[test]
    fn an_approved_open_task_has_drop_only_and_a_done_one_has_none() {
        let (rows, _) = plan();
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        assert_eq!(verbs(&plan, &computed, &n(&plan, "1")), ["drop"]);
        assert_eq!(verbs(&plan, &computed, &n(&plan, "1.1.2")), ["drop"]);
        assert!(
            buttons(&plan, &computed, &n(&plan, "1.1.1")).is_empty(),
            "done"
        );
    }

    #[test]
    fn a_plan_says_its_leaves_and_what_it_changes_creates_adds_and_reads_and_names_its_widest_ripples()
     {
        let (rows, _) = proposed();
        let plan = rows.plan();
        let unit = n(&plan, "1");
        let summary = plan_summary(&plan, &unit);
        // three leaves: Like (creates, reads Post), rank_posts, build_feed
        assert_eq!(
            summary.text,
            "3 leaves · changes 2 nodes · creates 1 · reads 1"
        );
        assert_eq!((summary.leaves, summary.reads), (3, 1));
        let wide = widest_ripples(&plan, &unit);
        assert_eq!(wide.len(), 1);
        assert_eq!(
            (wide[0].nodes, wide[0].number.as_deref()),
            (3, Some("1.1.1↳"))
        );
        assert_eq!(wide[0].why.as_deref(), Some("what hangs on the leaf"));
    }

    #[test]
    fn your_turn_is_the_plan_nobody_approved_with_its_line_its_waiting_and_a_button_and_a_count() {
        let (rows, _) = plan();
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let id = n(&plan, "2");
        let logs = {
            let mut m = BTreeMap::new();
            m.insert(
                id.clone(),
                log::read(
                    "{\"type\":\"made\",\"id\":\"e1\",\"by\":\"claude-C\",\"at\":\"2026-12-01T09:00:00Z\",\"how\":\"plan\"}\n",
                ),
            );
            m
        };
        let now = crate::tours::time::parse("2026-12-01T09:18:30Z").unwrap();
        let view = turn(&plan, &computed, &logs, now, 5);
        assert_eq!((view.store, view.count, view.rev), (true, 1, 5));
        let row = &view.rows[0];
        assert_eq!(
            (row.kind, row.mark, row.line.as_str()),
            ("proposed", "◇", "Follow users")
        );
        assert_eq!(row.about, "a plan · 1 leaf · changes 1 node");
        assert_eq!(row.waited.as_deref(), Some("18 min"));
        assert_eq!(
            row.buttons.iter().map(|b| b.verb).collect::<Vec<_>>(),
            ["look"]
        );
        let none = no_store_turn();
        assert_eq!((none.store, none.count, none.rows.len()), (false, 0, 0));
    }

    #[test]
    fn how_long_a_row_has_waited_is_in_whole_units() {
        assert_eq!(waited_words(100, 130), "<1 min");
        assert_eq!(waited_words(0, 18 * 60 + 30), "18 min");
        assert_eq!(waited_words(0, 2 * 3600 + 59), "2 h");
        assert_eq!(waited_words(0, 86_400), "1 day");
        assert_eq!(waited_words(0, 3 * 86_400), "3 days");
        assert_eq!(
            waited_words(500, 100),
            "<1 min",
            "a clock that moved back is not negative"
        );
    }

    fn panel_of_task(rows: &Rows, number: &str) -> (PanelView, Plan) {
        panel_with(rows, number, ListNotes::new(), None)
    }

    /// The panel of a task with notes and rules the test gives it, and a `plan.md` written in its folder.
    fn panel_with(
        rows: &Rows,
        number: &str,
        notes: ListNotes,
        plan_text: Option<&str>,
    ) -> (PanelView, Plan) {
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let dir = std::env::temp_dir().join(format!(
            "vnoc-serve-{}-{}",
            std::process::id(),
            number.replace('.', "-")
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(super::super::place::Place::NoGit { root: dir.clone() });
        let id = n(&plan, number);
        if let Some(text) = plan_text {
            let folder = store.dir().join("tasks").join(id.as_str());
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("plan.md"), text).unwrap();
        }
        let view = panel(&plan, &computed, &code, &notes, &store, &id, TODAY).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        (view, plan)
    }

    #[test]
    fn each_line_of_a_rules_file_is_a_rule_with_its_source_as_data_and_a_note_is_one_rule_of_its_lines()
     {
        let (rows, top) = plan();
        let plan = rows.plan();
        let unit = n(&plan, "1");
        let notes = ListNotes::new()
            .rules(&top, "stage files by path\nnever touch snapshots by hand\n")
            .rules(&unit, "a like is never deleted\n")
            .note(
                "blog/store/likes.py",
                Note::new("Keep stores small", "first line\nsecond line\n").tagged("rule"),
            );
        let (panel, _) = panel_with(&rows, "1.1.2", notes, None);
        let rules = &panel.sections.rules;
        let said: Vec<(Vec<&str>, &str)> = rules
            .iter()
            .map(|r| {
                (
                    r.lines.iter().map(String::as_str).collect(),
                    r.from.as_str(),
                )
            })
            .collect();
        assert_eq!(
            said,
            [
                (vec!["first line", "second line"], "blog/store/likes.py"),
                (vec!["stage files by path"], "the project"),
                (vec!["never touch snapshots by hand"], "the project"),
                (vec!["a like is never deleted"], "Add likes"),
            ],
            "a note first (the code's rules come before the work's), then each line of each rules.md, the top first"
        );
        assert_eq!(
            rules[0].source,
            RuleSource::Node {
                address: "blog/store/likes.py".to_string(),
                file: Some("blog/store/likes.py".to_string())
            }
        );
        assert_eq!(
            rules[1].source,
            RuleSource::Task {
                id: top.to_string()
            }
        );
        assert_eq!(
            rules[3].source,
            RuleSource::Task {
                id: unit.to_string()
            }
        );
        assert_eq!(
            panel.counts.rules, 4,
            "the count is of rules, not of rules files"
        );
    }

    #[test]
    fn a_block_has_the_count_the_core_gives_and_a_long_plan_has_its_first_eight_lines() {
        let (rows, _) = plan();
        let (rank, _) = panel_of_task(&rows, "1.2.1");
        let c = rank.counts;
        assert_eq!(
            (c.touches, c.waits_for, c.waited_for_by, c.under, c.dropped),
            (3, 1, 0, 0, 0)
        );
        let (unit, _) = panel_of_task(&rows, "1");
        assert_eq!(unit.counts.under, unit.children.len());
        // no plan: no lines; eight lines: shown whole; twelve: the first eight, and the count
        assert_eq!(
            (rank.sections.plan_lines, rank.sections.plan_head),
            (0, None)
        );
        let eight: String = (1..=8).map(|i| format!("line {i}\n")).collect();
        let twelve: String = (1..=12).map(|i| format!("line {i}\n")).collect();
        let (short, _) = panel_with(&rows, "1.2.1", ListNotes::new(), Some(&eight));
        assert_eq!(
            (short.sections.plan_lines, short.sections.plan_head),
            (8, None)
        );
        let (long, _) = panel_with(&rows, "1.2.1", ListNotes::new(), Some(&twelve));
        assert_eq!(long.sections.plan_lines, 12);
        assert_eq!(
            long.sections.plan_head.as_deref(),
            Some("line 1\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8")
        );
        assert_eq!(
            long.sections.plan.as_deref(),
            Some(twelve.as_str()),
            "the whole plan is still there for Show all"
        );
    }

    #[test]
    fn a_parents_bar_adds_up_to_its_count_in_the_bars_order_and_leaves_have_none() {
        let (rows, _) = plan();
        let (tree, _) = view(&rows);
        let of = |text: &str| tree.rows.iter().find(|r| r.line == text).unwrap();
        for text in ["Add likes", "Store likes", "Show them", "Follow users"] {
            let row = of(text);
            let sum: usize = row.bar.iter().map(|p| p.count).sum();
            assert_eq!(Some(sum), row.all, "{text}: the bar is the leaves counted");
        }
        let words: Vec<&str> = of("Add likes").bar.iter().map(|p| p.state).collect();
        assert_eq!(words, ["done", "doing", "waiting", "draft"]);
        assert_eq!(of("Add likes").bar[0].mark, "✓");
        assert!(of("save_like").bar.is_empty());
    }

    #[test]
    fn the_legend_has_nine_marks_and_five_roles_with_their_words_on_every_tree() {
        let (rows, _) = plan();
        let (tree, _) = view(&rows);
        for legend in [&tree.legend, &no_store().legend] {
            assert_eq!(legend.marks.len(), 9);
            assert_eq!(legend.roles.len(), 5);
            assert_eq!(
                legend.marks.iter().map(|m| m.mark).collect::<String>(),
                "◇○⊘◐?◎✓◌✕"
            );
            assert_eq!(
                legend.roles.iter().map(|r| r.mark).collect::<String>(),
                "+✎⊕−·"
            );
            assert!(legend.marks.iter().all(|m| !m.words.is_empty()));
            assert!(legend.roles.iter().all(|r| !r.words.is_empty()));
            // `adds` is a write that puts something more into a node and takes nothing away (`model/01` §3), not a word about other leaves
            let adds = legend.roles.iter().find(|r| r.role == "adds").unwrap();
            assert!(adds.words.contains("takes nothing away"), "{}", adds.words);
        }
    }

    #[test]
    fn the_times_a_task_changed_hands_is_a_chip_and_not_a_word_of_the_row() {
        let (rows, _) = plan();
        let (tree, _) = view(&rows);
        let save = tree.rows.iter().find(|r| r.line == "save_like").unwrap();
        assert_eq!(save.right.as_ref().unwrap().text, "claude-A");
        assert_eq!(
            save.chips,
            [Chip {
                mark: "↩",
                count: 1,
                words: "changed hands 1 time".to_string()
            }]
        );
        let like = tree.rows.iter().find(|r| r.line == "Like").unwrap();
        assert!(like.chips.is_empty());
    }

    #[test]
    fn a_leaf_with_no_title_is_named_by_its_node_with_the_kind_the_code_or_the_ghost_has() {
        let (rows, _) = plan();
        let (tree, _) = view(&rows);
        let node = |text: &str| {
            tree.rows
                .iter()
                .find(|r| r.line == text)
                .unwrap()
                .node
                .clone()
        };
        // a node that is in the code: the code's kind; a ghost: the kind it was planned with
        assert_eq!(node("rank_posts").unwrap().kind, "function");
        assert_eq!(
            node("rank_posts").unwrap().address,
            "blog/feed.py::rank_posts"
        );
        assert_eq!(node("Like").unwrap().address, "blog/models/like.py::Like");
        assert!(
            node("Add likes").is_none(),
            "a part has a title, not a node"
        );
    }

    #[test]
    fn the_sections_of_a_leaf_are_touches_with_their_place_and_what_it_waits_for_and_is_waited_for_by()
     {
        let (rows, _) = plan();
        let (panel, _) = panel_of_task(&rows, "1.2.1");
        let s = &panel.sections;
        assert_eq!(
            s.description.as_deref(),
            Some("rank by likes"),
            "its leaf's description"
        );
        assert!(s.description_from.is_none(), "its own");
        let touches: Vec<String> = s
            .touches
            .iter()
            .map(|t| {
                format!(
                    "{}{} {} {} {} · {}",
                    "  ".repeat(t.depth),
                    t.mark,
                    t.node.address,
                    t.node.kind,
                    t.file.clone().unwrap_or_default(),
                    t.place.text
                )
            })
            .collect();
        assert_eq!(
            touches,
            [
                "✎ blog/feed.py::rank_posts function blog/feed.py · here",
                "  ⊕ blog/api/app.py::create_app function blog/api/app.py · nowhere",
                "· blog/store/likes.py::save_like function blog/store/likes.py · planned 1.1.2",
            ]
        );
        assert!(
            !s.touches[1].edit,
            "a ripple's node is edited in its own task"
        );
        assert_eq!(s.waits_for.flat.len(), 1);
        assert_eq!(s.waits_for.flat[0].row.number.as_deref(), Some("1.1.2"));
        assert_eq!(s.waits_for.flat[0].reason.words, "reads");
        assert_eq!(
            s.waits_for.flat[0].reason.node.as_ref().unwrap().name,
            "save_like"
        );
        // and the other way: the leaf it waits for knows who waits for it, and why
        let (save, _) = panel_of_task(&rows, "1.1.2");
        let by: Vec<(&str, &str)> = save
            .sections
            .waited_for_by
            .flat
            .iter()
            .map(|r| (r.row.number.as_deref().unwrap(), r.reason.words.as_str()))
            .collect();
        assert_eq!(by, [("1.2.1", "reads")]);
        assert_eq!(save.holder.as_deref(), Some("claude-A has it"));
        assert_eq!(panel.holder.as_deref(), Some("nobody has it"));
        // the agent's brief is the text `show` prints, whole
        assert!(panel.agent_brief.contains(" WRITE "));
        assert!(
            panel.agent_brief.contains(" LEAVE "),
            "the agent has it; the panel has none"
        );
    }

    #[test]
    fn views_are_kept_under_a_stamp_and_a_move_is_told_once() {
        let kept = Kept::default();
        let a = Some(Stamp { rev: 1, code: 1 });
        let made = std::cell::Cell::new(0);
        let ask = |stamp| {
            kept.tree(stamp, || {
                made.set(made.get() + 1);
                serde_json::json!({ "n": 1 })
            })
        };
        ask(a);
        ask(a);
        assert_eq!(made.get(), 1, "the same stamp is not made again");
        assert!(!kept.moved(a), "nothing moved");
        assert!(kept.moved(Some(Stamp { rev: 3, code: 1 })));
        assert!(!kept.moved(Some(Stamp { rev: 3, code: 1 })), "told once");
        assert!(kept.moved(None), "the store went");
    }

    #[test]
    fn a_request_does_not_move_what_the_editor_was_told() {
        let kept = Kept::default();
        let (a, b) = (
            Some(Stamp { rev: 1, code: 1 }),
            Some(Stamp { rev: 2, code: 1 }),
        );
        let json = || serde_json::json!({});
        kept.tree(a, json);
        // the store moved, and another asker looks before the poll does: the views are made again, and the editor was told nothing
        kept.tree(b, json);
        kept.panel("k7f3", b, TODAY, json);
        kept.turn(b, 0, json);
        assert!(kept.moved(b), "the poll's next look still has the news");
        assert!(!kept.moved(b), "told once");
        // with no change, nothing is told
        kept.tree(b, json);
        assert!(!kept.moved(b));
    }

    #[test]
    fn the_first_answer_says_where_the_store_was_and_only_while_nothing_was_told() {
        let kept = Kept::default();
        let json = || serde_json::json!({});
        kept.panel("k7f3", None, TODAY, json);
        assert!(!kept.moved(None), "told: no store");
        assert!(
            kept.moved(Some(Stamp { rev: 1, code: 0 })),
            "the store appeared"
        );
    }

    #[test]
    fn nothing_is_told_before_the_editor_was_given_something() {
        let kept = Kept::default();
        assert!(!kept.moved(Some(Stamp { rev: 5, code: 0 })));
    }
}
