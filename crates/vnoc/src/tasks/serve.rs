//! The views the extension asks for: the rows of the TASKS tree and the panel of one task, ready to draw (`docs/29-tasks/screens/01-first-screens.md` §6,
//! `build/05` TK21). **A page computes none of it**: a row's mark, its line, the word on its right, whether it exists, a count and the order of a
//! log are decided here, from what `list` and `show` are made of ([`brief`], [`compute`]).
//!
//! Nothing here writes: the views are built from what [`Plan`], [`Computed`] and the logs say, and a store that is not there is a view with no row.
//! **The buttons are the core's too** (TK24, `screens/01` §6): [`buttons`] asks [`act::act`] whether each of your verbs would be accepted on the task, so a button is
//! there exactly when the verb works, and what a click sends is the verb back (`vnoc/tasksDo`, `server/tasks.rs`).
//!
//! - [`tree`] is the rows: the tasks, each with what is under it, depth first, every row with its parent and its depth so that the page folds and unfolds
//!   with no walk of its own. A draft is a row; a dropped task is none (its parent's row counts it). With a focus (`screens/02` §5) the rows are those under
//!   it, and *Your turn* what waits at or under it.
//! - [`panel`] is one task: its row, the brief as data and its parts as lines, its children and the ones dropped under it, its log; for a proposed one the
//!   plan's summary line; for every one its buttons.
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
use super::parts;
use super::check_run;
use super::code::Code;
use super::compute::{Computed, Counts, Shown};
use super::day::Day;
use super::edit::{self, Allows};
use super::frame;
use super::id::TaskId;
use super::list::{Crumb, crumbs_of};
use super::log::{Log, Record};
use super::onnode::{self, OnNodeView, TouchView};
use super::overview::{NOTHING_UNDER, OverviewAsk};
use super::plan::{Plan, Problem};
use super::sections::{self, NodeRef, Sections};
use super::store::Store;
use super::task::{Role, Stored};
use super::told::{self, Notes};
use super::turn::{self, Kind};

/// What *Your turn* says when it has no row (the words of `vnoc task turn`).
pub const NOTHING_WAITS: &str = "nothing waits for you";

/// What every read says when there is no store: one line, and nothing is made.
pub const NO_TASKS: &str = "no tasks yet: `vnoc task plan --file …` or `vnoc task add`";

// ------------------------------------------------------------------------------------------------------------------ the rows

/// What a row is: a parent (a task with tasks under it), or a leaf (one write, or none).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RowKind {
    Parent,
    Leaf,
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

/// A parent's children against its limit, when it is **outside** it (`wide`, `single`): a quiet mark, a dim count after the name, its tooltip the words. No colour and no sign: the core says
/// it and the page draws it (`build/06` FR8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChildCount {
    /// the tasks under it that are not dropped: a draft counts
    pub count: usize,
    /// `wide` · `single`
    pub situation: &'static str,
    /// `7 children: the limit is 2–5`
    pub words: String,
}

/// The quiet mark of a parent outside its limit of children: none for a leaf, a dropped task, a parent inside its limit, and a plain list.
pub(super) fn child_count(plan: &Plan, id: &TaskId) -> Option<ChildCount> {
    let fit = told::fit(plan, id)?;
    Some(ChildCount {
        count: fit.count,
        situation: fit.outside?.name(),
        words: fit.tip(),
    })
}

/// The order of a bar: what is finished, what is being done, what waits for a person, what may be taken, what is reserved, what waits, and what is not yet a task.
const BAR: [Shown; 9] = [
    Shown::Done,
    Shown::Doing,
    Shown::Review,
    Shown::NeedsYou,
    Shown::Ready,
    Shown::Reserved,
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
                Shown::Reserved => counts.reserved,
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
    /// the row it hangs under; none for a task
    pub parent: Option<String>,
    pub depth: usize,
    pub kind: RowKind,
    /// `◇` proposed · `○` ready or reserved · `⊘` waiting · `◐` doing · `?` needs you · `◎` review · `✓` done · `◌` draft · `✕` dropped
    pub mark: &'static str,
    /// the word the brief says: `ready`, `waiting`, `needs you`, …
    pub state: String,
    /// a leaf's role: `+` creates · `✎` changes · `⊕` adds to · `−` removes; none for a leaf that writes nothing
    pub role: Option<&'static str>,
    /// a leaf: the node it writes (its title, if it has one); a part: its title
    pub line: String,
    pub right: Option<Right>,
    /// what the task does, in one line: its own, or the one of the nearest task above it (`model/00` §7). The core picks it; the page draws it
    pub description: Option<String>,
    /// the task above that says it, when it is not the task's own
    pub description_from: Option<super::sections::DescribedFrom>,
    /// the icon of the task's kind (a codicon's name): its table's, or the plain one for a word with no table. None for a task with no kind. The core picks it (`tasks/kinds.rs`)
    pub kind_icon: Option<String>,
    /// a task or a part: the leaves done, and all of them (the dropped not counted)
    pub done: Option<usize>,
    pub all: Option<usize>,
    /// a task or a part: how many of the tasks directly under it were dropped
    pub dropped: usize,
    /// whether the page may unfold it: something is under it that a row is made of
    pub has_children: bool,
    /// a leaf with no title of its own: the node its line names, with its kind
    pub node: Option<NodeRef>,
    /// a task or a part: how many of the leaves under it are in each state, in the bar's order (the dropped are not counted)
    pub bar: Vec<BarPiece>,
    /// small counts with their mark: `↩ 1`, the times it changed hands
    pub chips: Vec<Chip>,
    /// a parent outside its limit of children: a dim count after its name. Absent for a task inside it, for a leaf, and for a plain list (`children = "any"`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<ChildCount>,
    /// who has it
    pub held_by: Option<String>,
    /// which edits the commands allow on it now (`edit::allows`): a control is drawn where its edit is allowed
    pub allows: Allows,
    /// in an answer about a node (`screens/02` §8): how this task touches it. None on the rows above such a task, and in every other answer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub touch: Option<TouchView>,
}

/// The tree: every task with what is under it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TreeView {
    /// whether there is a store at all
    pub store: bool,
    /// the store's `rev` these rows were made from; `0` with no store
    pub rev: u64,
    /// with no store, or a focus with nothing under it: what to say instead of rows
    pub message: Option<String>,
    /// the task the rows are under; none is the whole tree
    pub focus: Option<String>,
    /// the focus that was asked for is not in the plan any more: these are the rows of the whole tree
    pub focus_gone: Option<String>,
    /// what the path starts with: the top task's title, else the folder the project is in
    pub project: String,
    /// from the top to the focus, the focus last; empty with no focus
    pub crumbs: Vec<Crumb>,
    pub rows: Vec<RowView>,
    /// tasks directly under the top, or under the focus, that were dropped: they are no row and have no parent row to count them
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
pub fn no_store(focus: Option<&TaskId>, folder: &str) -> TreeView {
    TreeView {
        store: false,
        rev: 0,
        message: Some(NO_TASKS.to_string()),
        focus: None,
        focus_gone: focus.map(ToString::to_string),
        project: folder.to_string(),
        crumbs: Vec::new(),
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
        Shown::Ready | Shown::Reserved => "○",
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
        if self.plan.task(id).is_none() {
            return RowKind::Leaf;
        }
        if self.plan.children(id).is_empty() {
            RowKind::Leaf
        } else {
            RowKind::Parent
        }
    }

    /// The tasks directly under `id` that a row is made of: its children that are not dropped.
    pub(super) fn shown_under(&self, id: &TaskId) -> Vec<TaskId> {
        let plan = self.plan;
        plan.children(id)
            .iter()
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

    /// The quiet mark of a parent outside its limit of children.
    fn children_of(&self, id: &TaskId) -> Option<ChildCount> {
        child_count(self.plan, id)
    }

    fn chips_of(&self, id: &TaskId) -> Vec<Chip> {
        let has_claim = self.plan.task(id).is_some_and(|n| n.file.claim.is_some());
        let mut chips = Vec::new();
        let meets = self.computed.meets_of(self.plan, id);
        if meets.nodes > 0 {
            chips.push(Chip {
                mark: "meets",
                count: meets.nodes,
                words: format!(
                    "meets other tasks on {} {}",
                    meets.nodes,
                    if meets.nodes == 1 { "node" } else { "nodes" }
                ),
            });
        }
        match self.handed(id) {
            n if has_claim && n > 0 => chips.push(Chip {
                mark: "↩",
                count: n,
                words: format!(
                    "changed hands {n} {}",
                    if n == 1 { "time" } else { "times" }
                ),
            }),
            _ => {}
        }
        chips
    }

    /// `check ✗ 1 failed`: the task is finished (or in review), and the check of its last `finish` did not pass.
    pub(super) fn failed(&self, id: &TaskId) -> Option<String> {
        if !matches!(self.computed.shown(id), Some(Shown::Done | Shown::Review)) {
            return None;
        }
        check_run::failed_words(&self.logs.get(id)?.records)
    }

    fn right_of(&self, id: &TaskId, kind: RowKind) -> Option<Right> {
        let plan = self.plan;
        // a finished task whose check failed says so before anything else
        if let Some(text) = self.failed(id) {
            return Some(Right {
                kind: "check",
                text,
            });
        }
        // a claim on the task itself; or, for a leaf that is reserved, started or in review, the claim above it. A leaf that waits says what it waits for
        let own = plan.task(id).and_then(|n| n.file.claim.as_ref());
        let above = matches!(
            self.computed.shown(id),
            Some(Shown::Reserved | Shown::Doing | Shown::Review)
        );
        let held = own
            .map(|c| c.who.as_str())
            .or_else(|| above.then(|| self.computed.holder(plan, id)).flatten());
        if let Some(who) = held {
            return Some(Right {
                kind: "held",
                text: who.to_string(),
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
            // the topmost task that is proposed: what *approve* is about
            Some(Shown::Proposed)
                if kind == RowKind::Parent
                    && plan.state(id) == Some(Stored::Proposed)
                    && plan
                        .parent(id)
                        .is_none_or(|p| plan.state(p) != Some(Stored::Proposed)) =>
            {
                Some(Right {
                    kind: "proposed",
                    text: "proposed".to_string(),
                })
            }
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
        let parent_kind = kind == RowKind::Parent;
        let (done, all) = if parent_kind {
            let (done, all) = self.computed.progress(id);
            (Some(done), Some(all))
        } else {
            (None, None)
        };
        let line = brief::title_of(plan, id);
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
            kind_icon: node
                .and_then(|n| n.file.kind.as_deref())
                .map(|k| plan.kinds.icon_of(k).to_string()),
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
            children: self.children_of(id),
            held_by: self.computed.holder(plan, id).map(str::to_string),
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

    /// What stands at the top of an answer about a node: the tasks one level under the top that hold a task that touches it (a draft idea too: the tree has a row for it).
    pub(super) fn tops_on(
        &self,
        ranked: &std::collections::HashMap<TaskId, super::ghosts::How>,
    ) -> Vec<TaskId> {
        let level = self.plan.level(None);
        let holding: std::collections::HashSet<TaskId> = ranked
            .keys()
            .filter_map(|d| self.plan.path_to(d).into_iter().find(|t| level.contains(t)))
            .collect();
        level.into_iter().filter(|t| holding.contains(t)).collect()
    }

    /// The tasks that are the top of the tree, in the order of the plan, and how many were dropped: the top task's children, or each top when the plan has several. The top task
    /// itself is no row (it is the project); every task under it is, an idea too.
    pub(super) fn tops(&self) -> (Vec<TaskId>, usize) {
        let (mut tops, mut dropped) = (Vec::new(), 0);
        for task in self.plan.level(None) {
            if is_dropped(self.computed, &task) {
                dropped += 1;
            } else {
                tops.push(task);
            }
        }
        (tops, dropped)
    }
}

/// The logs a row reads: of the tasks that have a claim (how many times a task changed hands), and of the ones that have a check (whether it failed).
pub fn claimed_logs(plan: &Plan, store: &Store) -> BTreeMap<TaskId, Log> {
    plan.depth_first()
        .into_iter()
        .filter(|id| {
            plan.task(id).is_some_and(|n| n.file.claim.is_some()) || told::check(plan, id).is_some()
        })
        .map(|id| {
            let log = store.read_log(&id);
            (id, log)
        })
        .collect()
}

/// The focus a view of the TASKS section was asked for, as the plan has it (the page's rule: [`frame::focus_of`]).
fn focus_in(
    plan: &Plan,
    computed: &Computed,
    asked: Option<&TaskId>,
) -> (Option<TaskId>, Option<String>) {
    let ask = OverviewAsk {
        focus: asked.cloned(),
    };
    frame::focus_of(plan, computed, &ask)
}

/// A tree view with no row yet: where it is, and what is wrong in the files.
fn tree_frame(
    plan: &Plan,
    problems: &[Problem],
    rev: u64,
    focus: Option<&TaskId>,
    focus_gone: Option<String>,
) -> TreeView {
    TreeView {
        store: true,
        rev,
        message: None,
        focus: focus.map(ToString::to_string),
        focus_gone,
        project: plan
            .top()
            .map(|t| brief::title_of(plan, t))
            .unwrap_or_default(),
        crumbs: focus.map_or_else(Vec::new, |f| crumbs_of(plan, f)),
        rows: Vec::new(),
        dropped: 0,
        problems: problems.iter().map(ToString::to_string).collect(),
        legend: legend(),
        on: None,
    }
}

/// The rows of the tree; with a focus, the rows under it.
pub fn tree(
    plan: &Plan,
    problems: &[Problem],
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    rev: u64,
    asked: Option<&TaskId>,
) -> TreeView {
    let draw = Draw {
        plan,
        computed,
        logs,
    };
    let (focus, gone) = focus_in(plan, computed, asked);
    let (tops, dropped) = match &focus {
        Some(f) => {
            let under = draw.shown_under(f);
            let dropped = plan.children(f).len() - under.len();
            (under, dropped)
        }
        None => draw.tops(),
    };
    let mut view = tree_frame(plan, problems, rev, focus.as_ref(), gone);
    for top in &tops {
        draw.walk(top, None, 0, &mut view.rows);
    }
    view.message = (focus.is_some() && view.rows.is_empty()).then(|| NOTHING_UNDER.to_string());
    view.dropped = dropped;
    view
}

/// The tree about a node (`screens/02` §8): only the open tasks that touch `node`, each with its parents above it, and each touching row saying how. At every level the tasks that write
/// stand first, then those that read, then an idea about the node; inside one way, the plan's order. With a focus, only the tasks under it.
#[allow(clippy::too_many_arguments)]
pub fn tree_on(
    plan: &Plan,
    problems: &[Problem],
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    rev: u64,
    node: &Address,
    prefix: &str,
    asked: Option<&TaskId>,
) -> TreeView {
    let draw = Draw {
        plan,
        computed,
        logs,
    };
    let (focus, gone) = focus_in(plan, computed, asked);
    let mut touching = onnode::touching(plan, computed, node, prefix);
    if let Some(f) = &focus {
        touching.retain(|id, _| id != f && plan.path_to(id).contains(f));
    }
    let ranked = onnode::ranked(plan, &touching);
    let mut tops = match &focus {
        Some(f) => {
            let mut under = draw.shown_under(f);
            under.retain(|t| ranked.contains_key(t));
            under
        }
        None => draw.tops_on(&ranked),
    };
    tops.sort_by_key(|t| ranked[t]);
    let mut view = tree_frame(plan, problems, rev, focus.as_ref(), gone);
    for top in &tops {
        draw.walk_on(top, None, 0, &touching, &ranked, &mut view.rows);
    }
    view.on = Some(OnNodeView::of(node, touching.len(), prefix));
    view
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
    pub write: usize,
    pub reads: usize,
    /// a draft's `about` nodes
    pub about: usize,
    pub waits_for: usize,
    pub waited_for_by: usize,
    /// the meetings
    pub meets: usize,
    /// a parent: the tasks under it that are not dropped
    pub under: usize,
    pub dropped: usize,
    /// the rule notes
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
    /// who has it, in words: `claude-A has it`, `nobody has it` for an open leaf; none for what is not taken by anyone (a part, a finished task)
    pub holder: Option<String>,
    /// every part of the brief, as `vnoc task show --json` gives them
    pub brief: Brief,
    /// what a person reads, in the order of the panel (`screens/02` §6): made from the brief's data, never from the lines the command line prints
    pub sections: Sections,
    /// how many rows each block of the panel has, for the number at the block's name
    pub counts: PanelCounts,
    /// what the agent reads: the text `vnoc task show <id>` prints, whole
    pub agent_brief: String,
    /// its size, as the brief's last line says it: `612 tokens (est.)`
    pub agent_size: String,
    /// a parent: the tasks directly under it, as rows
    pub children: Vec<RowView>,
    /// a parent: the ones that were dropped
    pub dropped: Vec<RowView>,
    /// a proposed task: what the plan would do, in one line (`4 leaves · changes 6 nodes · creates 1 · reads 3`)
    pub plan: Option<PlanSummary>,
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
    let mut logs = BTreeMap::new();
    logs.insert(id.clone(), log.clone());
    let ctx = Ctx {
        plan,
        computed,
        code,
        notes,
        logs: &logs,
        today,
    };
    let brief = brief::make(&ctx, id)?;
    Some(panel_of(&ctx, brief, id, &log))
}

fn panel_of(ctx: &Ctx, brief: Brief, id: &TaskId, log: &Log) -> PanelView {
    let (plan, computed) = (ctx.plan, ctx.computed);
    let proposed = act::stored_of(plan, id) == Stored::Proposed;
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
        write: sections.write.len(),
        reads: sections.reads.len(),
        about: sections.about.len(),
        waits_for: sections.waits_for.flat.len(),
        waited_for_by: sections.waited_for_by.flat.len(),
        meets: sections.meets.len(),
        under: children.len(),
        dropped: dropped.len(),
        rules: sections.rules.len(),
        documents: sections.documents.docs.len() + sections.documents.unknown.len(),
    };
    PanelView {
        row: draw.row(id, plan.parent(id), 0),
        under: (!brief.path.is_empty()).then(|| brief::under_line(&brief.path)),
        handover: format!("Work on task {id}: run `vnoc task show {id}` first"),
        holder: holder_words(&draw, id),
        sections,
        counts,
        agent_brief: brief::print(&brief, &brief::Plain),
        agent_size: format!("{} tokens (est.)", parts::thousands(brief.size)),
        brief,
        children,
        dropped,
        plan: proposed.then(|| plan_summary(plan, id)),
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

/// Who has it, in words: the holder's name, or that nobody has an open leaf. Nothing of a part or a task that is finished or dropped.
fn holder_words(draw: &Draw, id: &TaskId) -> Option<String> {
    if let Some(who) = draw.computed.holder(draw.plan, id) {
        return Some(format!("{who} has it"));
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
        Record::Claim(r) => format!("claim · {}", r.who),
        Record::Release(r) => format!("release · {}", word(serde_json::to_value(r.how))),
        Record::Ask(r) => format!("ask · {}", r.text),
        Record::Answer(r) => {
            // a proposal says what it would change
            let words = turn::proposal_words(r);
            format!(
                "answer · {}",
                join(&[
                    r.pick.map(|p| format!("option {p}")),
                    r.option.clone(),
                    if words.is_empty() {
                        r.text.clone()
                    } else {
                        Some(words.join(" · "))
                    },
                    r.why.clone()
                ])
            )
        }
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
    /// `approve` · `approve-without` · `send-back` · `delete` · `drop` · `accept-<of>` · `refuse-<of>` (your answer to a proposal, `of` = `renamed` |
    /// `replanned`), and `look` (select the task: no verb of the store)
    pub verb: &'static str,
    pub label: String,
    /// the one the screen leads with
    pub primary: bool,
    pub ask: Option<Ask>,
}

/// A task as a sentence in a title or a label: its number and its line (`1.1 Store likes`).
pub(crate) fn numbered(plan: &Plan, id: &TaskId) -> String {
    match plan.number(id) {
        Some(n) => format!("{n} {}", brief::title_of(plan, id)),
        None => brief::title_of(plan, id),
    }
}

/// Every task under `id` (a leaf is itself), and what its dropped ones are not: how many tasks go to the trash with a task.
fn live_tree(plan: &Plan, id: &TaskId) -> Vec<TaskId> {
    act::tree_of(plan, id)
        .into_iter()
        .filter(|t| act::stored_of(plan, t) != Stored::Dropped)
        .collect()
}

/// **The buttons of a task**: each of your verbs that [`act::act`] would accept now, in the order they are drawn: Approve · Approve without… · Send back · Delete
/// (a proposed task), then Drop (an open one). The answer is asked of the verb's own function, so a button and the refusal of its verb cannot disagree
/// (`model/00`).
pub fn buttons(plan: &Plan, computed: &Computed, id: &TaskId) -> Vec<Button> {
    if plan.task(id).is_none() {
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
                .filter(|c| matches!(act::stored_of(plan, c), Stored::Proposed | Stored::Draft))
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
            waiting: Vec::new(),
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
        .filter(|t| plan.children(t).is_empty())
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
    /// a proposal: what would change, each word with what it says now, one line each
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<String>,
    /// what its buttons send: `look` selects the task, and its panel has the verbs; a proposal has your yes and your no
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

/// `18 min`, `2 h`, `3 days`: whole tasks of the time between `since` and `now` (seconds since 1970); under a minute, `<1 min`.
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
    /// the task that was deleted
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

/// The logs *Your turn* reads: those of the tasks that are not dropped (`storage/01` §4). A finished task has one too: an agent's proposal may wait on it.
pub fn turn_logs(plan: &Plan, store: &Store) -> BTreeMap<TaskId, Log> {
    plan.depth_first()
        .into_iter()
        .filter(|id| act::stored_of(plan, id) != Stored::Dropped)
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
        Kind::Review => (
            "◎",
            "review",
            row.text
                .as_ref()
                .map_or("a leaf in review".to_string(), |failed| {
                    format!("a leaf in review · {failed}")
                }),
        ),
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
            row.proposal.as_ref().map_or_else(
                || "a proposal".to_string(),
                |p| {
                    let why = p.why.as_ref().map_or(String::new(), |w| format!(" · {w}"));
                    format!("a proposal · {}{why}", p.by)
                },
            ),
        ),
        Kind::Assigned => ("▸", "needs you", "assigned to you".to_string()),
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
        words: row
            .proposal
            .as_ref()
            .map_or_else(Vec::new, |p| p.words.clone()),
        buttons: match &row.proposal {
            Some(p) => answer_buttons(plan, id, &p.name),
            None => vec![Button {
                verb: "look",
                label: "Look".to_string(),
                primary: true,
                ask: None,
            }],
        },
    }
}

/// Your yes and your no to a proposal (`vnoc task answer`): the no asks why, as a send-back does.
fn answer_buttons(plan: &Plan, id: &TaskId, of: &str) -> Vec<Button> {
    let (accept, refuse) = match of {
        "renamed" => ("accept-renamed", "refuse-renamed"),
        _ => ("accept-replanned", "refuse-replanned"),
    };
    vec![
        Button {
            verb: accept,
            label: "Accept".to_string(),
            primary: true,
            ask: None,
        },
        Button {
            verb: refuse,
            label: "Refuse".to_string(),
            primary: false,
            ask: Some(Ask::Line {
                title: format!("Refuse what is proposed for {}", numbered(plan, id)),
                prompt: "Why not, in a line (the log keeps it)".to_string(),
            }),
        },
    ]
}

/// The view of *Your turn*, at `now` (seconds since 1970). With a focus, the rows are what waits at or under it; the count stays all of it: it is the number on the TASKS title
/// and in the status bar.
pub fn turn(
    plan: &Plan,
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    now: i64,
    rev: u64,
    asked: Option<&TaskId>,
) -> TurnView {
    let (focus, _) = focus_in(plan, computed, asked);
    let all = turn::your_turn(plan, computed, logs);
    let count = all.len();
    let rows: Vec<TurnRowView> = all
        .into_iter()
        .filter(|row| {
            focus
                .as_ref()
                .is_none_or(|f| plan.path_to(&row.task).contains(f))
        })
        .map(|row| turn_row(plan, &row, now))
        .collect();
    let message = rows.is_empty().then(|| match &focus {
        Some(f) if count > 0 => {
            format!("nothing under {} waits for you", brief::title_of(plan, f))
        }
        _ => NOTHING_WAITS.to_string(),
    });
    TurnView {
        store: true,
        rev,
        message,
        count,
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
/// The Lists, each under the ask it answers: they are kept under the stamp and the day (a date's *late* moves at midnight). A few are kept, the page asks the same one again.
type KeptLists = (Option<Stamp>, Day, Vec<(String, Arc<serde_json::Value>)>);

/// The Overviews, and *Your turn*, each under the ask it answers: kept under the stamp and the minute (how long a row has waited is words that move, and a day's end is a minute's end).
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
    turn: Mutex<KeptOverviews>,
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

    /// *Your turn* asked as `ask` (the focus, or nothing), under `stamp`, in the minute `minute`: made again when a minute has passed (its waiting times moved).
    pub fn turn(
        &self,
        ask: &str,
        stamp: Option<Stamp>,
        minute: i64,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        self.by_minute(&self.turn, ask, stamp, minute, make)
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
        self.by_minute(&self.overviews, ask, stamp, minute, make)
    }

    /// What `slot` keeps for `ask` under `stamp` and `minute`, else made by `make` and kept.
    fn by_minute(
        &self,
        slot: &Mutex<KeptOverviews>,
        ask: &str,
        stamp: Option<Stamp>,
        minute: i64,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        let mut kept = slot.lock().unwrap_or_else(|e| e.into_inner());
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

    /// A project task above a task of two parts: *Store* (two leaves, the second waiting for the first) and *Show* (a leaf, a draft and a leaf), and a
    /// second task that nobody approved.
    fn plan() -> (Rows, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let likes = r.group(&top, "Add likes");
        let store = r.group(&likes, "Store likes");
        r.leaf(
            &store,
            "done",
            &[T::creates("blog/models/like.py::Like", "one like")],
        );
        r.leaf_with(
            &store,
            "doing",
            "[claim]\nwho = \"claude-A\"\n",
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
        r.leaf(
            &show,
            "todo",
            &[T::adds("blog/api/app.py::create_app", "register it")],
        );
        let follows = r.proposed(&top, "Follow users");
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
        (tree(&plan, &[], &computed, &logs, 7, None), plan)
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

    /// A finished task whose check failed says so on its row, leaf and parent alike; one that passed says nothing, and one not finished says nothing.
    #[test]
    fn a_finished_task_whose_check_failed_says_so_on_its_row() {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let store = r.group(&top, "Store likes");
        let write = |name: &str| [T::creates(name, "one like")];
        let failed = r.leaf(&store, "done", &write("blog/models/like.py::Like"));
        let passed = r.leaf(&store, "done", &write("blog/store/likes.py::save_like"));
        let show = r.group(&top, "Show them");
        let open = r.leaf(&show, "todo", &write("blog/store/likes.py::count_likes"));
        let finish = |exit: i32| {
            log::read(&format!(
                "{{\"type\":\"finish\",\"id\":\"e1\",\"by\":\"claude-A\",\"at\":\"2026-12-01T10:40:00Z\",\"round\":1,\"check\":{{\"command\":\"pytest\",\"exit\":{exit},\"tail\":\"{exit} failed\"}}}}\n"
            ))
        };
        let logs: BTreeMap<TaskId, Log> = [
            (failed.clone(), finish(1)),
            (passed.clone(), finish(0)),
            (store.clone(), finish(2)),
            (open.clone(), finish(1)),
        ]
        .into_iter()
        .collect();
        let plan = r.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let drawn = tree(&plan, &[], &computed, &logs, 7, None);
        let right = |id: &TaskId| {
            drawn
                .rows
                .iter()
                .find(|row| row.id == id.as_str())
                .and_then(|row| row.right.as_ref())
                .map(|right| (right.kind, right.text.clone()))
        };
        assert_eq!(
            right(&failed),
            Some(("check", "check ✗ 1 failed".to_string()))
        );
        assert_eq!(right(&passed), None);
        assert_eq!(
            right(&store),
            Some(("check", "check ✗ 2 failed".to_string()))
        );
        assert_eq!(right(&open), None, "not finished");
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
                "    ◌ 1.2.2  think about paging   [draft]",
                "    ⊘ 1.2.3 ⊕ create_app",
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
            (Some(1), Some(5))
        );
        assert_eq!((of("save_like").done, of("save_like").all), (None, None));
        assert!(of("Add likes").has_children);
        assert!(!of("rank_posts").has_children);
        assert!(!of("save_like").has_children);
        assert_eq!(
            of("rank_posts").parent.as_deref(),
            Some(of("Show them").id.as_str())
        );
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

    /// The tree of [`plan`]'s rows under the task numbered `focus`, or about `node` under it; and *Your turn* there.
    fn focused(rows: &Rows, focus: &TaskId, node: Option<&str>) -> (TreeView, TurnView) {
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let logs = BTreeMap::new();
        let asked = Some(focus);
        let tree = match node {
            Some(node) => {
                let node = Address::parse(node).unwrap();
                tree_on(&plan, &[], &computed, &logs, 7, &node, "", asked)
            }
            None => tree(&plan, &[], &computed, &logs, 7, asked),
        };
        (tree, turn(&plan, &computed, &logs, 0, 7, asked))
    }

    #[test]
    fn a_focus_has_the_rows_under_it_as_the_top_and_the_path_to_it() {
        let (rows, _) = plan();
        let likes = n(&rows.plan(), "1");
        let (view, _) = focused(&rows, &likes, None);
        let lines: Vec<String> = view.rows.iter().map(line).collect();
        assert_eq!(
            lines,
            [
                "◐ 1.1  Store likes",
                "  ✓ 1.1.1 + Like",
                "  ◐ 1.1.2 + save_like   [claude-A]",
                "⊘ 1.2  Show them",
                "  ⊘ 1.2.1 ✎ rank_posts   [needs 1.1.2]",
                "  ◌ 1.2.2  think about paging   [draft]",
                "  ⊘ 1.2.3 ⊕ create_app",
            ]
        );
        assert!(view.rows.iter().filter(|r| r.depth == 0).all(|r| r.parent.is_none()));
        assert_eq!(view.focus.as_deref(), Some(likes.as_str()));
        assert_eq!(view.project, "Minicart");
        let path: Vec<(&str, bool)> = view.crumbs.iter().map(|c| (c.text.as_str(), c.project)).collect();
        assert_eq!(path, [("Minicart", true), ("1 Add likes", false)]);
        assert_eq!((view.focus_gone, view.message, view.dropped), (None, None, 0));
    }

    #[test]
    fn a_focus_counts_what_was_dropped_under_it_and_says_when_nothing_is_there() {
        let (mut rows, _) = plan();
        let plan = rows.plan();
        let (store, draft) = (n(&plan, "1.1"), n(&plan, "1.2.2"));
        let doing = n(&plan, "1.1.2");
        rows.restate(&doing, "dropped");
        let (view, _) = focused(&rows, &store, None);
        assert_eq!((view.rows.len(), view.dropped), (1, 1));
        let (view, _) = focused(&rows, &draft, None);
        assert_eq!(view.message.as_deref(), Some(NOTHING_UNDER));
        assert!(view.rows.is_empty());
    }

    #[test]
    fn a_focus_that_is_gone_gives_the_whole_tree_and_says_so() {
        let (rows, _) = plan();
        let gone = TaskId::parse("zzzz").unwrap();
        let (view, turn) = focused(&rows, &gone, None);
        assert_eq!((view.focus, view.focus_gone.as_deref()), (None, Some("zzzz")));
        assert!(view.crumbs.is_empty());
        assert_eq!(view.rows.iter().filter(|r| r.parent.is_none()).count(), 2);
        assert_eq!(turn.rows.len(), 1);
    }

    #[test]
    fn your_turn_under_a_focus_is_what_waits_at_or_under_it_and_counts_all() {
        let (rows, _) = plan();
        let plan = rows.plan();
        let (likes, follows) = (n(&plan, "1"), n(&plan, "2"));
        let (_, turn) = focused(&rows, &likes, None);
        assert_eq!((turn.rows.len(), turn.count), (0, 1));
        assert_eq!(
            turn.message.as_deref(),
            Some("nothing under Add likes waits for you")
        );
        // the focus itself is in it
        let (_, turn) = focused(&rows, &follows, None);
        assert_eq!((turn.rows.len(), turn.count, turn.message), (1, 1, None));
    }

    #[test]
    fn the_tree_about_a_node_is_about_the_tasks_under_the_focus() {
        let (rows, _) = plan();
        let plan = rows.plan();
        let (store, follows) = (n(&plan, "1.1"), n(&plan, "2"));
        // `save_like`: 1.1.2 creates it and 1.2.1 reads it
        let (view, _) = focused(&rows, &store, Some("blog/store/likes.py::save_like"));
        assert_eq!(
            view.rows.iter().map(|r| r.line.as_str()).collect::<Vec<_>>(),
            ["save_like"]
        );
        assert_eq!(view.on.as_ref().map(|o| o.count), Some(1));
        let (view, _) = focused(&rows, &follows, Some("blog/store/likes.py::save_like"));
        assert!(view.rows.is_empty());
        assert_eq!(
            view.on.and_then(|o| o.none),
            Some(crate::tasks::onnode::NOTHING_PLANNED)
        );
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
        assert!(view.sections.write.is_empty(), "a part writes nothing");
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

    /// A proposed task of two parts: *Store* has two leaves, *Show* has one leaf; and a task of another project's plan that is approved.
    fn proposed() -> (Rows, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let whole = r.raw(
            Some(&top),
            None,
            "title = \"Likes\"\nstate = \"proposed\"\n",
            &[],
        );
        let store = r.raw(
            Some(&whole),
            None,
            "title = \"Store\"\nstate = \"proposed\"\n",
            &[],
        );
        r.leaf(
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
        let show = r.raw(
            Some(&whole),
            None,
            "title = \"Show\"\nstate = \"proposed\"\n",
            &[],
        );
        r.leaf(
            &show,
            "proposed",
            &[T::changes("blog/feed.py::build_feed", "the page")],
        );
        (r, whole)
    }

    #[test]
    fn any_proposed_task_has_approve_and_a_part_of_it_has_it_too() {
        let (rows, _) = proposed();
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let whole = n(&plan, "1");
        assert_eq!(
            verbs(&plan, &computed, &whole),
            ["approve", "approve-without", "send-back", "delete", "drop"]
        );
        let all = buttons(&plan, &computed, &whole);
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
        // a task in the middle of the plan is approved like any other: what is proposed under it
        let middle = n(&plan, "1.1.1");
        assert_eq!(
            verbs(&plan, &computed, &middle),
            ["approve", "send-back", "delete", "drop"]
        );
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
    fn a_plan_says_its_leaves_and_what_it_changes_creates_adds_and_reads() {
        let (rows, _) = proposed();
        let plan = rows.plan();
        let whole = n(&plan, "1");
        let summary = plan_summary(&plan, &whole);
        // three leaves: Like (creates, reads Post), rank_posts, build_feed
        assert_eq!(
            summary.text,
            "3 leaves · changes 2 nodes · creates 1 · reads 1"
        );
        assert_eq!((summary.leaves, summary.reads), (3, 1));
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
        let view = turn(&plan, &computed, &logs, now, 5, None);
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

    /// The panel of a task with the notes and files the test gives it, and a `plan.md` in its folder.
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
        let notes = match plan_text {
            Some(text) => notes.file(&id, "plan.md", text),
            None => notes,
        };
        let view = panel(&plan, &computed, &code, &notes, &store, &id, TODAY).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        (view, plan)
    }

    #[test]
    fn a_note_is_one_rule_of_its_lines_with_its_source_as_data_and_a_file_marked_always_is_a_document_and_no_rule()
     {
        let (mut rows, top) = plan();
        let whole = n(&rows.plan(), "1");
        rows.also(&top, "[[doc]]\nfile = \"rules.md\"\nalways = true");
        rows.also(&whole, "[[doc]]\nfile = \"conventions.md\"\nalways = true");
        let notes = ListNotes::new()
            .file(
                &top,
                "rules.md",
                "stage files by path\nnever touch snapshots by hand\n",
            )
            .file(&whole, "conventions.md", "a like is never deleted\n")
            .note(
                "blog/store/likes.py",
                Note::new("Keep stores small", "first line\nsecond line\n").tagged("rule"),
            );
        let (panel, _) = panel_with(&rows, "1.1.2", notes, None);
        let rules = &panel.sections.rules;
        assert_eq!(rules.len(), 1, "the rules are the notes on the code");
        assert_eq!(rules[0].lines, ["first line", "second line"]);
        assert_eq!(
            rules[0].source,
            RuleSource::Node {
                address: "blog/store/likes.py".to_string(),
                file: Some("blog/store/likes.py".to_string())
            }
        );
        // the files are one block: the top's first, each with its source as data
        let files = &panel.sections.documents.docs;
        let said: Vec<(&str, &str, Option<&str>)> = files
            .iter()
            .map(|f| {
                (
                    f.at.as_str(),
                    f.text.as_deref().unwrap_or("").trim_end(),
                    f.from.as_ref().map(|from| from.title.as_str()),
                )
            })
            .collect();
        assert_eq!(
            said,
            [
                (
                    "rules.md",
                    "stage files by path\nnever touch snapshots by hand",
                    Some("Minicart")
                ),
                (
                    "conventions.md",
                    "a like is never deleted",
                    Some("Add likes")
                ),
            ]
        );
        assert!(files[0].always && files[1].always);
        assert_eq!(files[0].from.as_ref().unwrap().id, top.to_string());
        assert_eq!(
            (panel.counts.rules, panel.counts.documents),
            (1, 2),
            "counted as the block draws them"
        );
    }

    #[test]
    fn the_core_says_which_documents_are_pages_and_the_panel_gets_a_page_as_a_row_with_its_text_for_the_tab_that_opens_it_and_never_as_words() {
        let (mut rows, top) = plan();
        let whole = n(&rows.plan(), "1");
        rows.also(&top, "[[doc]]\nfile = \"map.html\"\nalways = true");
        rows.also(&whole, "[[doc]]\npath = \"docs/flow/likes.html\"\nname = \"the flow\"");
        let page = "<p>the path of a like</p><script>document.title = 'x'</script>";
        let notes = ListNotes::new().file(&top, "map.html", "<p>the whole map</p>").file(&whole, "likes-flow.html", page).file(&whole, "spec.md", "the spec\n");
        // the task's own page, a note, and the page of the top that is always, and the path page of the task itself
        let (panel, _) = panel_with(&rows, "1", notes, None);
        let documents = &panel.sections.documents;
        // its own in their order: the line (the path page) first, then the files with no line, the page before the note; then the top's, from above
        let seen: Vec<_> = documents.docs.iter().map(|d| (d.n, d.kind.as_str(), d.at.as_str(), d.page, d.from.as_ref().map(|from| from.title.as_str()))).collect();
        assert_eq!(
            seen,
            [
                (Some(1), "path", "docs/flow/likes.html", true, None),
                (Some(2), "file", "likes-flow.html", true, None),
                (Some(3), "file", "spec.md", false, None),
                (None, "file", "map.html", true, Some("Minicart")),
            ]
        );
        assert_eq!(documents.docs[1].text.as_deref(), Some(page), "the page is there for the tab that opens it");
        assert_eq!(documents.docs[1].lines, 1);
        assert_eq!(documents.docs[0].text, None, "a path is named: the core never reads the repository");
        assert_eq!(panel.counts.documents, 4);
        // and the agent's brief names the three pages and prints none of them
        assert!(!panel.agent_brief.contains("document.title") && !panel.agent_brief.contains("the whole map"), "{}", panel.agent_brief);
        assert!(panel.agent_brief.contains("a page for people: open it on screen"), "{}", panel.agent_brief);
    }

    #[test]
    fn a_block_has_the_count_the_core_gives_and_a_long_plan_is_one_whole_document() {
        let (rows, _) = plan();
        let (rank, _) = panel_of_task(&rows, "1.2.1");
        let c = rank.counts;
        assert_eq!(
            (c.write, c.reads, c.waits_for, c.waited_for_by, c.under, c.dropped),
            (1, 1, 1, 0, 0, 0)
        );
        let (whole, _) = panel_of_task(&rows, "1");
        assert_eq!(whole.counts.under, whole.children.len());
        // no plan: no file; eight lines: shown whole; twelve: the first eight, and the count
        assert!(rank.sections.documents.docs.is_empty());
        let twelve: String = (1..=12).map(|i| format!("line {i}\n")).collect();
        let (long, _) = panel_with(&rows, "1.2.1", ListNotes::new(), Some(&twelve));
        let plan = &long.sections.documents.docs[0];
        assert_eq!((plan.at.as_str(), plan.n, plan.lines), ("plan.md", Some(1), 12));
        assert_eq!(plan.text.as_deref(), Some(twelve.as_str()), "the whole text: the viewer scrolls it");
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
        for legend in [&tree.legend, &no_store(None, "cart").legend] {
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
    fn the_sections_of_a_leaf_are_its_write_and_its_reads_and_what_it_waits_for_and_is_waited_for_by()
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
        let said = |rows: &[sections::TouchRow]| -> Vec<String> {
            rows.iter()
                .map(|t| {
                    format!(
                        "{} {} {} {} {} · {}",
                        t.mark,
                        t.word,
                        t.node.address,
                        t.node.kind,
                        t.file.clone().unwrap_or_default(),
                        t.place.text
                    )
                })
                .collect()
        };
        assert_eq!(
            said(&s.write),
            ["✎ changes blog/feed.py::rank_posts function blog/feed.py · here"]
        );
        assert_eq!(
            said(&s.reads),
            [
                "· reads blog/store/likes.py::save_like function blog/store/likes.py · planned 1.1.2 · waits for it"
            ]
        );
        assert!(s.about.is_empty());
        assert_eq!((panel.counts.write, panel.counts.reads), (1, 1));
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
        // a node another task makes and that is not waited for says only who makes it: 1.1.1 is done
        assert_eq!(said_places(&save.sections.reads), ["planned 1.1.1"]);
        assert_eq!(said_places(&save.sections.write), ["planned"], "its own");
    }

    fn said_places(rows: &[sections::TouchRow]) -> Vec<&str> {
        rows.iter().map(|t| t.place.text.as_str()).collect()
    }

    #[test]
    fn a_draft_has_no_write_and_the_nodes_it_is_about_are_apart_from_its_reads() {
        let (mut rows, _) = plan();
        let top = rows.plan().top().unwrap().clone();
        let idea = rows.raw(
            Some(&top),
            None,
            "title = \"an idea\"\nstate = \"draft\"\n",
            &[T::about("blog/feed.py::rank_posts", "page it")],
        );
        let number = rows.plan().number(&idea).unwrap().to_string();
        let (panel, _) = panel_of_task(&rows, &number);
        let s = &panel.sections;
        assert!(s.write.is_empty() && s.reads.is_empty());
        assert_eq!(s.about.len(), 1);
        assert_eq!(
            (s.about[0].word, s.about[0].mark, panel.counts.about),
            ("is about", "○", 1)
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
        kept.turn("", b, 0, json);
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
