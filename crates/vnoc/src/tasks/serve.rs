//! The views the extension asks for: the rows of the TASKS tree and the panel of one task, ready to draw (`docs/29-tasks/screens/01-first-screens.md` §6,
//! `build/05` TK21). **A page computes none of it**: a row's mark, its line, the word on its right, whether it exists, a count and the order of a
//! log are decided here, from what `list` and `show` are made of ([`brief`], [`compute`]).
//!
//! Nothing here writes: the views are built from what [`Plan`], [`Computed`] and the logs say, and a store that is not there is a view with no row.
//!
//! - [`tree`] is the rows: the units, each with what is under it, depth first, every row with its parent and its depth so that the page folds and unfolds
//!   with no walk of its own. A draft is a row; a dropped task is none (its parent's row counts it).
//! - [`panel`] is one task: its row, the brief as data and its parts as lines, its children and the ones dropped under it, its log.
//! - [`Stamp`] and [`Kept`] are what the core keeps between two asks: the views are made again only when `rev` or the code moved.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde::Serialize;

use super::brief::{self, Brief, Ctx, Part};
use super::code::Code;
use super::compute::{Computed, Shown};
use super::id::TaskId;
use super::log::{Log, Record};
use super::plan::{Plan, Problem};
use super::store::Store;
use super::told::Notes;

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
    /// a unit or a part: the leaves done, and all of them (the dropped not counted)
    pub done: Option<usize>,
    pub all: Option<usize>,
    /// a unit or a part: how many of the tasks directly under it were dropped
    pub dropped: usize,
    /// whether the page may unfold it: something is under it that a row is made of
    pub has_children: bool,
    /// who has it
    pub held_by: Option<String>,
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
    }
}

/// What the rows are drawn from.
struct Draw<'a> {
    plan: &'a Plan,
    computed: &'a Computed<'a>,
    /// the logs of the tasks that have a claim: how many times each changed hands
    logs: &'a BTreeMap<TaskId, Log>,
}

fn mark_of(shown: Shown) -> &'static str {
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
    fn kind_of(&self, id: &TaskId) -> RowKind {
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
    fn shown_under(&self, id: &TaskId) -> Vec<TaskId> {
        let plan = self.plan;
        plan.children(id)
            .iter()
            .chain(plan.ripples(id))
            .filter(|c| !is_dropped(self.computed, c))
            .cloned()
            .collect()
    }

    fn right_of(&self, id: &TaskId, kind: RowKind) -> Option<Right> {
        let plan = self.plan;
        let claim = plan.task(id).and_then(|n| n.file.claim.as_ref());
        if let Some(claim) = claim {
            let handed = self.logs.get(id).map_or(0, |log| {
                log.records
                    .iter()
                    .filter(|r| matches!(r, Record::Handoff(_)))
                    .count()
            });
            return Some(Right {
                kind: "held",
                text: if handed > 0 {
                    format!("{} ↩{handed}", claim.who)
                } else {
                    claim.who.clone()
                },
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

    fn row(&self, id: &TaskId, parent: Option<&TaskId>, depth: usize) -> RowView {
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
            held_by: node
                .and_then(|n| n.file.claim.as_ref())
                .map(|c| c.who.clone()),
        }
    }

    /// `id` and what is under it, depth first.
    fn walk(&self, id: &TaskId, parent: Option<&TaskId>, depth: usize, out: &mut Vec<RowView>) {
        out.push(self.row(id, parent, depth));
        for child in self.shown_under(id) {
            self.walk(&child, Some(id), depth + 1, out);
        }
    }

    /// The units that are the top of the tree, in the order of the plan, and how many were dropped. A task above units (the project's) is no row: its
    /// units are, as `vnoc task list` has it.
    fn tops(&self) -> (Vec<TaskId>, usize) {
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

/// One task as its panel draws it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PanelView {
    /// its own row (depth 0): the number, the mark, the line, the state, who has it
    pub row: RowView,
    /// the tasks above it, from the top, as one line
    pub under: Option<String>,
    /// what `▶` copies
    pub handover: String,
    /// what the panel's left side says: `plan.md`, and for a leaf that has none its `why` (`storage/02` §3: such a leaf is its why)
    pub words: Option<String>,
    /// every part of the brief, as `vnoc task show --json` gives them
    pub brief: Brief,
    /// the brief's parts as lines, in the brief's order, without PLAN (the panel draws `brief.plan` whole) and without UNDER IT (`children` are rows)
    pub parts: Vec<Part>,
    /// a parent: the tasks directly under it, as rows
    pub children: Vec<RowView>,
    /// a parent: the ones that were dropped
    pub dropped: Vec<RowView>,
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
    };
    let brief = brief::make(&ctx, id)?;
    Some(panel_of(plan, computed, brief, id, &log))
}

fn panel_of(plan: &Plan, computed: &Computed, brief: Brief, id: &TaskId, log: &Log) -> PanelView {
    let mut logs = BTreeMap::new();
    logs.insert(id.clone(), log.clone());
    let draw = Draw {
        plan,
        computed,
        logs: &logs,
    };
    let row_under = |task: &TaskId| draw.row(task, Some(id), 0);
    let children = plan
        .children(id)
        .iter()
        .filter(|c| !is_dropped(computed, c))
        .map(row_under)
        .collect();
    let dropped = plan
        .children(id)
        .iter()
        .filter(|c| is_dropped(computed, c))
        .map(row_under)
        .collect();
    PanelView {
        row: draw.row(id, plan.parent(id), 0),
        under: brief.under.as_ref().map(brief::under_line),
        handover: format!("Work on task {id}: run `vnoc task show {id}` first"),
        words: brief
            .plan
            .clone()
            .or_else(|| brief.write.first().and_then(|w| w.why.clone())),
        parts: brief::parts(&brief)
            .into_iter()
            .filter(|p| p.name != brief::PLAN_PART && p.name != brief::UNDER_PART)
            .collect(),
        brief,
        children,
        dropped,
        log: entries(log),
        log_problems: log
            .problems
            .iter()
            .map(|p| format!("line {}: {}", p.line, p.why))
            .collect(),
    }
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
type KeptPanels = (Option<Stamp>, HashMap<String, Arc<serde_json::Value>>);

/// The views the core has made and the stamp each was made under, so that asking twice reads no store file when nothing moved; and what the editor was
/// last told, so that the core says `vnoc/tasksChanged` once for each move.
#[derive(Default)]
pub struct Kept {
    tree: Mutex<Kept1>,
    panels: Mutex<KeptPanels>,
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
        self.told_now(stamp);
        view
    }

    /// The panel of `id` under `stamp`, kept as the tree is. Panels of an older stamp are let go.
    pub fn panel(
        &self,
        id: &str,
        stamp: Option<Stamp>,
        make: impl FnOnce() -> serde_json::Value,
    ) -> Arc<serde_json::Value> {
        let mut kept = self.panels.lock().unwrap_or_else(|e| e.into_inner());
        if kept.0 != stamp {
            *kept = (stamp, HashMap::new());
        } else if let Some(view) = kept.1.get(id) {
            return view.clone();
        }
        let view = Arc::new(make());
        kept.1.insert(id.to_string(), view.clone());
        self.told_now(stamp);
        view
    }

    fn told_now(&self, stamp: Option<Stamp>) {
        *self.told.lock().unwrap_or_else(|e| e.into_inner()) = Some(stamp);
    }

    /// The poll found the store at `now`: whether that is a move from what the editor was last given. Before the editor was given anything there is no
    /// move to tell.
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
    use super::super::testplan::{Rows, T, n};
    use super::super::told::ListNotes;
    use super::*;

    const CODE: &str =
        "blog/models/post.py::Post\nblog/feed.py::rank_posts\nblog/feed.py::build_feed";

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
                "    ◐ 1.1.2 + save_like   [claude-A ↩1]",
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
        assert!(panel(&plan, &computed, &code, &notes, &store, &unknown).is_none());
        let likes = n(&plan, "1");
        let view = panel(&plan, &computed, &code, &notes, &store, &likes).unwrap();
        assert_eq!(view.row.line, "Add likes");
        let kids: Vec<&str> = view.children.iter().map(|r| r.line.as_str()).collect();
        assert_eq!(kids, ["Store likes", "Show them"]);
        assert!(view.dropped.is_empty());
        assert!(
            view.parts
                .iter()
                .all(|p| p.name != "PLAN" && p.name != "UNDER IT")
        );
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
        ask(Some(Stamp { rev: 2, code: 1 }));
        assert_eq!(made.get(), 2);
        assert!(
            !kept.moved(Some(Stamp { rev: 2, code: 1 })),
            "nothing moved"
        );
        assert!(kept.moved(Some(Stamp { rev: 3, code: 1 })));
        assert!(!kept.moved(Some(Stamp { rev: 3, code: 1 })), "told once");
        assert!(kept.moved(None), "the store went");
    }

    #[test]
    fn nothing_is_told_before_the_editor_was_given_something() {
        let kept = Kept::default();
        assert!(!kept.moved(Some(Stamp { rev: 5, code: 0 })));
    }
}
