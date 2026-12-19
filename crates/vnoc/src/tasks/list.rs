//! The List, ready to draw (`docs/29-tasks/screens/02-the-screens-plan.md` §5.2, `build/05` TK33b): the plan as a table. **Focus, search, grouping and sorting
//! are made here** (P1, `screens/01` §6): the page sends what was asked and draws what it is given.
//!
//! A row is TK38's row ([`RowView`]: mark, number, role, line, right side, bar, chips, what it allows) with more columns: **size** (a parent: the nodes its leaves
//! write and the files they are in; a leaf: its node's folder), **due** (on the task that carries it, and below it only when late), **kind and labels** (stored
//! on units), and **changed** (the newest record of any log under it).
//!
//! The answer is a list of groups. At *the plan* it is one group with no head, and its rows are the tree, depth first (`show: all`), or the leaves alone
//! (`show: leaves`). Any other grouping lists **leaves** only, a head for each group with its count: a part has no one file, state or holder to be grouped by.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::Serialize;

use super::address::Address;
use super::brief::{self, DueLine};
use super::compute::{Computed, Counts, DueMark, Shown};
use super::day::Day;
use super::ghosts::How;
use super::id::TaskId;
use super::log::Log;
use super::onnode::{self, OnNodeView, TouchView};
use super::plan::{Plan, Problem};
use super::sections;
use super::serve::{BarPiece, Draw, Legend, NO_TASKS, RowKind, RowView, bar_of, legend};
use super::store::Store;

// ------------------------------------------------------------------------------------------------------------------ what is asked

/// What the rows are grouped by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Group {
    /// the tree, as the plan has it: no group heads
    Plan,
    State,
    /// the file of the node a leaf writes
    File,
    /// who has it
    Who,
    /// the unit's `kind` (feature, bug)
    Kind,
    /// the value of one of the unit's `[labels]`
    Label(String),
    /// *late · this week · later · none*
    Due,
}

impl Group {
    pub fn parse(word: &str) -> Result<Group, String> {
        Ok(match word {
            "" | "plan" => Group::Plan,
            "state" => Group::State,
            "file" => Group::File,
            "who" => Group::Who,
            "kind" => Group::Kind,
            "due" => Group::Due,
            other => match other.strip_prefix("label:") {
                Some(key) if !key.trim().is_empty() => Group::Label(key.trim().to_string()),
                _ => {
                    return Err(format!(
                        "`{other}` is not a way to group: plan · state · file · who · kind · label:<key> · due"
                    ));
                }
            },
        })
    }

    pub fn word(&self) -> String {
        match self {
            Group::Plan => "plan".to_string(),
            Group::State => "state".to_string(),
            Group::File => "file".to_string(),
            Group::Who => "who".to_string(),
            Group::Kind => "kind".to_string(),
            Group::Label(key) => format!("label:{key}"),
            Group::Due => "due".to_string(),
        }
    }
}

/// A column a head sorts by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Number,
    Task,
    State,
    Who,
    Size,
    Due,
    Kind,
    Changed,
}

impl Column {
    pub fn parse(word: &str) -> Result<Column, String> {
        Ok(match word {
            "number" => Column::Number,
            "task" => Column::Task,
            "state" => Column::State,
            "who" => Column::Who,
            "size" => Column::Size,
            "due" => Column::Due,
            "kind" => Column::Kind,
            "changed" => Column::Changed,
            other => {
                return Err(format!(
                    "`{other}` is not a column to sort by: number · task · state · who · size · due · kind · changed"
                ));
            }
        })
    }

    pub fn word(self) -> &'static str {
        match self {
            Column::Number => "number",
            Column::Task => "task",
            Column::State => "state",
            Column::Who => "who",
            Column::Size => "size",
            Column::Due => "due",
            Column::Kind => "kind",
            Column::Changed => "changed",
        }
    }
}

/// How the rows are sorted: by a column, inside each parent (over all when the list is flat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub by: Column,
    pub desc: bool,
}

/// A node the List is asked about (`screens/02` §8): only the open tasks that touch it. `prefix` is the opened folder, as `vnoc/tasksOnCode` has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeAsk {
    pub address: Address,
    pub prefix: String,
}

/// What a request for the List asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListAsk {
    /// only what is under this task (the task itself is the head of the page, not a row)
    pub focus: Option<TaskId>,
    /// title, number, id, node name, label: the rows found, and their parents
    pub search: String,
    pub group: Group,
    pub sort: Option<Sort>,
    /// every level as a tree, or the leaves alone
    pub leaves_only: bool,
    /// only the open tasks that touch this node
    pub node: Option<NodeAsk>,
}

impl ListAsk {
    /// The ask of a request's words. A word that is none of the ones there are is refused with the ones there are.
    pub fn from_words(
        focus: Option<&str>,
        search: Option<&str>,
        group: Option<&str>,
        sort: Option<(&str, bool)>,
        show: Option<&str>,
        node: Option<NodeAsk>,
    ) -> Result<ListAsk, String> {
        Ok(ListAsk {
            focus: match focus.filter(|f| !f.is_empty()) {
                Some(id) => Some(TaskId::parse(id).map_err(|_| format!("`{id}` is no task id"))?),
                None => None,
            },
            search: search.unwrap_or("").trim().to_string(),
            group: Group::parse(group.unwrap_or("plan"))?,
            sort: match sort {
                Some((by, desc)) => Some(Sort {
                    by: Column::parse(by)?,
                    desc,
                }),
                None => None,
            },
            leaves_only: match show.unwrap_or("all") {
                "all" => false,
                "leaves" => true,
                other => return Err(format!("`{other}` is not a way to show: all · leaves")),
            },
            node,
        })
    }

    /// The ask as one text: what the core keeps an answer under.
    pub fn key(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}",
            self.focus
                .as_ref()
                .map_or(String::new(), ToString::to_string),
            self.search,
            self.group.word(),
            self.sort.map_or(String::new(), |s| format!(
                "{}{}",
                if s.desc { "-" } else { "" },
                s.by.word()
            )),
            if self.leaves_only { "leaves" } else { "all" },
            self.node
                .as_ref()
                .map_or(String::new(), |n| n.address.to_string())
        )
    }
}

// ------------------------------------------------------------------------------------------------------------------ what is answered

/// One step of the path from the top to the focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Crumb {
    pub id: String,
    pub number: Option<String>,
    pub title: String,
    /// as the brief says a task above: the top by its title, the others by their number and title: `1 Add likes`
    pub text: String,
    /// the task above the units (the project's): the page says *All tasks* in its place
    pub project: bool,
}

/// How big a task is: computed, never typed (`screens/02` §2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Size {
    /// a parent: the leaves under it (the dropped not counted); a leaf: 1
    pub leaves: usize,
    /// the distinct nodes those leaves write, and their ripples
    pub nodes: usize,
    /// the distinct files those nodes are in (a folder is no file)
    pub files: usize,
    /// a leaf: the folder of its node
    pub folder: Option<String>,
    /// what the column says: `3 nodes · 2 files`, or the leaf's folder
    pub text: String,
}

/// The newest record of a log under a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Changed {
    pub at: String,
    /// `10:44` for today, `yesterday`, else `Dec 1`
    pub words: String,
}

/// One label of a unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Label {
    pub key: String,
    pub value: String,
}

/// A date as the List draws it: the date's own parts, and the words, said whole by the core (the page joins nothing).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListDue {
    #[serde(flatten)]
    pub line: DueLine,
    /// the line: `Dec 20`, `Dec 20 · late`, `Dec 30 · after Add likes (Dec 20)`
    pub text: String,
    /// the hover: where the date comes from: `due 2026-12-20, from Add likes`
    pub title: String,
}

impl ListDue {
    pub(super) fn of(line: DueLine) -> ListDue {
        let mut text = line.short.clone();
        if let Some(mark) = line.mark {
            text += &format!(" · {mark}");
        }
        if let Some(after) = &line.after {
            text += &format!(" · after {} ({})", after.task, after.short);
        }
        let title = match &line.from {
            Some(from) => format!("due {}, from {from}", line.day),
            None => format!("due {}", line.day),
        };
        ListDue { line, text, title }
    }
}

/// One row of the List.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListRow {
    #[serde(flatten)]
    pub row: RowView,
    pub size: Size,
    /// its date, drawn: on the task that carries it, and below it only when late (`screens/02` §4). None where nothing is drawn
    pub due: Option<ListDue>,
    /// the unit's word for it (feature, bug): stored on units
    pub unit_kind: Option<String>,
    pub labels: Vec<Label>,
    pub changed: Option<Changed>,
    /// the row is what a search found; false for a parent kept only because something under it was found
    pub matched: bool,
}

/// A head with its count, and the rows under it. At *the plan* there is one group, with no title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListGroup {
    pub key: String,
    pub title: String,
    pub count: usize,
    pub rows: Vec<ListRow>,
}

/// What a plan is, and the line to hand an agent, said where there are no tasks (`screens/02` §9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanHint {
    pub lines: Vec<String>,
    pub copy: String,
}

pub(super) fn plan_hint() -> PlanHint {
    PlanHint {
        lines: vec![
            "A plan is a project's work cut into tasks: each one changes a node of the code, and says in one line what it does.".to_string(),
            "An agent writes it, you read it and approve it, and then the work is taken leaf by leaf.".to_string(),
        ],
        copy: "Plan this as tasks: run `vnoc guide task` first".to_string(),
    }
}

/// The List.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListView {
    /// whether there is a store at all
    pub store: bool,
    pub rev: u64,
    /// what the page's head says at the top, as a title: the top task's title when the plan has one, else the folder the project is in (`screens/02` §5, *the focus*)
    pub project: String,
    /// with no store, or no task: the words to say instead of rows
    pub message: Option<String>,
    pub plan_hint: Option<PlanHint>,
    /// the task above the units (the project's), where `+` puts a new unit; none when the plan has no task above its units
    pub top: Option<String>,
    /// the focus as the core has it; none at *All tasks*
    pub focus: Option<String>,
    /// the focus the page asked for is not in the plan any more (it was deleted): the list is at *All tasks*
    pub focus_gone: Option<String>,
    /// from the top to the focus, the focus last; empty at *All tasks*
    pub crumbs: Vec<Crumb>,
    /// `6 leaves · 1 done · 1 ready`: what is under the focus
    pub summary: String,
    pub bar: Vec<BarPiece>,
    /// the tasks under the focus, before a search
    pub total: usize,
    /// with a search: how many rows it found
    pub found: Option<usize>,
    pub group: String,
    pub show: String,
    pub sort: Option<String>,
    /// the keys of the labels under the focus: what *group by a label* may name
    pub label_keys: Vec<String>,
    pub groups: Vec<ListGroup>,
    /// what is wrong in the files, as `list` says it
    pub problems: Vec<String>,
    /// the quiet line over the rows that opens them: `2 problems in the files`; none when there are none
    pub problems_line: Option<String>,
    pub legend: Legend,
    /// the day *late* and *due soon* were computed against
    pub today: String,
    /// asked about a node: what the rows are filtered by and how many tasks touch it; none when it was not asked
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<OnNodeView>,
}

/// The List of a project with no store.
pub fn no_store(ask: &ListAsk, today: Day, folder: &str) -> ListView {
    ListView {
        store: false,
        rev: 0,
        project: folder.to_string(),
        message: Some(NO_TASKS.to_string()),
        plan_hint: Some(plan_hint()),
        top: None,
        focus: None,
        focus_gone: ask.focus.as_ref().map(ToString::to_string),
        crumbs: Vec::new(),
        summary: String::new(),
        bar: Vec::new(),
        total: 0,
        found: None,
        group: ask.group.word(),
        show: show_word(ask),
        sort: sort_word(ask),
        label_keys: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
        problems_line: None,
        legend: legend(),
        today: today.to_string(),
        on: None,
    }
}

fn show_word(ask: &ListAsk) -> String {
    if ask.leaves_only { "leaves" } else { "all" }.to_string()
}

fn sort_word(ask: &ListAsk) -> Option<String> {
    ask.sort
        .map(|s| format!("{}{}", if s.desc { "-" } else { "" }, s.by.word()))
}

// ------------------------------------------------------------------------------------------------------------------ making it

/// What is known of a task and of what is under it: one pass, bottom up.
#[derive(Debug, Clone, Default)]
pub(super) struct Agg {
    pub(super) leaves: usize,
    pub(super) nodes: BTreeSet<String>,
    pub(super) files: BTreeSet<String>,
    /// the newest `at` of a record
    pub(super) changed: Option<String>,
}

impl Agg {
    fn add(&mut self, other: &Agg) {
        self.leaves += other.leaves;
        self.nodes.extend(other.nodes.iter().cloned());
        self.files.extend(other.files.iter().cloned());
        self.changed = newest(self.changed.take(), other.changed.clone());
    }
}

fn newest(a: Option<String>, b: Option<String>) -> Option<String> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if b > a { b } else { a }),
        (a, None) => a,
        (None, b) => b,
    }
}

/// The folder a node is in: the folder of its file, and a folder's own path. `.` for a file at the top of the project.
fn folder_of(address: &str, kind: &str) -> String {
    let path = address.split("::").next().unwrap_or(address);
    if kind == "folder" {
        return path.to_string();
    }
    match path.rsplit_once('/') {
        Some((folder, _)) => folder.to_string(),
        None => ".".to_string(),
    }
}

pub(super) fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The sort rank of a state: what needs a look first.
fn state_rank(shown: Option<Shown>) -> usize {
    match shown {
        Some(Shown::NeedsYou) => 0,
        Some(Shown::Review) => 1,
        Some(Shown::Doing) => 2,
        Some(Shown::Ready) => 3,
        Some(Shown::Waiting) => 4,
        Some(Shown::Proposed) => 5,
        Some(Shown::Draft) => 6,
        Some(Shown::Done) => 7,
        _ => 8,
    }
}

/// Everything the page is told of one task and the keys it is sorted and grouped by.
pub(super) struct Item {
    row: ListRow,
    /// the position in the plan: the order of *number*
    order: usize,
    shown: Option<Shown>,
    /// the date that holds, shown or not
    due_day: Option<Day>,
    due_mark: Option<DueMark>,
    /// the node a leaf writes, and its file
    file: Option<String>,
    agg: Agg,
}

pub(super) struct Maker<'a> {
    pub(super) draw: Draw<'a>,
    ask: &'a ListAsk,
    today: Day,
    pub(super) items: HashMap<TaskId, Item>,
    /// the tasks to draw, when there is a search: what it found and the tasks above that
    keep: Option<BTreeSet<TaskId>>,
    /// when asked about a node: how each task touches it, and the tasks that are shown with the way they are first (`onnode`)
    on: Option<(HashMap<TaskId, TouchView>, HashMap<TaskId, How>)>,
}

impl Maker<'_> {
    fn plan(&self) -> &Plan {
        self.draw.plan
    }

    fn computed(&self) -> &Computed<'_> {
        self.draw.computed
    }

    /// The tasks directly under `id` that a row is made of (the dropped are none), as the tree has them.
    fn under(&self, id: &TaskId) -> Vec<TaskId> {
        self.draw.shown_under(id)
    }

    fn write_nodes(&self, id: &TaskId) -> Vec<(String, String)> {
        self.plan()
            .touches(id)
            .iter()
            .filter(|t| t.role.is_write() && !t.found)
            .map(|t| {
                let node =
                    sections::node_ref(self.computed(), &t.node, t.id.as_ref(), t.kind.as_ref());
                (node.address, node.kind)
            })
            .collect()
    }

    /// Fills `items` for `id` and everything under it, bottom up. Gives what is under it.
    fn make(&mut self, id: &TaskId, order: &mut usize) -> Agg {
        let at = *order;
        *order += 1;
        let kind = self.draw.kind_of(id);
        let mut agg = Agg::default();
        // what its own log says
        if let Some(log) = self.draw.logs.get(id) {
            agg.changed = log
                .records
                .iter()
                .filter_map(|r| r.head().map(|h| h.at.clone()))
                .max();
        }
        if kind == RowKind::Leaf {
            agg.leaves = 1;
        }
        let mut own_file = None;
        let mut own_folder = None;
        let writes = self.write_nodes(id);
        if matches!(kind, RowKind::Leaf | RowKind::Ripple) {
            for (address, node_kind) in &writes {
                agg.nodes.insert(address.clone());
                if node_kind != "folder" {
                    agg.files
                        .insert(address.split("::").next().unwrap_or(address).to_string());
                }
            }
            if let Some((address, node_kind)) = writes.first() {
                own_file = Some(address.split("::").next().unwrap_or(address).to_string());
                own_folder = Some(folder_of(address, node_kind));
            }
        }
        for child in self.under(id) {
            let theirs = self.make(&child, order);
            agg.add(&theirs);
        }
        let row = self.draw.row(id, self.plan().parent(id), 0);
        let node = self.plan().task(id);
        let due_line = brief::due_line(self.plan(), self.computed(), id, self.today);
        let due_shown = due_line
            .clone()
            .filter(|d| d.from.is_none() || d.mark == Some(brief::LATE))
            .map(ListDue::of);
        let due = super::compute::due(self.plan(), self.computed(), id, self.today);
        let size = match kind {
            RowKind::Unit | RowKind::Part => Size {
                leaves: agg.leaves,
                nodes: agg.nodes.len(),
                files: agg.files.len(),
                folder: None,
                text: if agg.nodes.is_empty() {
                    String::new()
                } else {
                    format!(
                        "{} · {}",
                        plural(agg.nodes.len(), "node", "nodes"),
                        plural(agg.files.len(), "file", "files")
                    )
                },
            },
            RowKind::Leaf => Size {
                leaves: 1,
                nodes: agg.nodes.len(),
                files: agg.files.len(),
                folder: own_folder.clone(),
                text: own_folder.clone().unwrap_or_default(),
            },
            RowKind::Ripple => Size {
                leaves: 0,
                nodes: agg.nodes.len(),
                files: agg.files.len(),
                folder: None,
                text: if agg.nodes.is_empty() {
                    String::new()
                } else {
                    plural(agg.nodes.len(), "node", "nodes")
                },
            },
        };
        let item = Item {
            row: ListRow {
                row,
                size,
                due: due_shown,
                unit_kind: node.and_then(|n| n.file.kind.clone()),
                labels: node
                    .map(|n| {
                        n.file
                            .labels
                            .0
                            .iter()
                            .map(|(key, value)| Label {
                                key: key.clone(),
                                value: value.clone(),
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                changed: agg.changed.as_ref().map(|at| self.changed(at)),
                matched: true,
            },
            order: at,
            shown: self.computed().shown(id),
            due_day: due.as_ref().map(|d| d.day),
            due_mark: due.as_ref().and_then(|d| d.mark),
            file: own_file,
            agg: agg.clone(),
        };
        self.items.insert(id.clone(), item);
        agg
    }

    fn changed(&self, at: &str) -> Changed {
        Changed {
            at: at.to_string(),
            words: time_words(at, self.today),
        }
    }

    // ---- search

    fn is_found(&self, id: &TaskId, query: &str) -> bool {
        let Some(item) = self.items.get(id) else {
            return false;
        };
        let q = query.to_lowercase();
        let row = &item.row.row;
        if row.line.to_lowercase().contains(&q) {
            return true;
        }
        if let Some(number) = &row.number {
            let n = number.to_lowercase();
            if n == q || n.starts_with(&format!("{q}.")) {
                return true;
            }
        }
        if row.id.to_lowercase().starts_with(&q) {
            return true;
        }
        if item.row.row.kind == RowKind::Leaf
            && self.plan().touches(id).iter().any(|t| {
                t.role.is_write() && !t.found && t.node.to_string().to_lowercase().contains(&q)
            })
        {
            return true;
        }
        item.row
            .labels
            .iter()
            .any(|l| l.key.to_lowercase().contains(&q) || l.value.to_lowercase().contains(&q))
    }

    /// The tasks a search keeps: what it found, and the tasks above those, as far as `top`.
    fn search(&mut self, scope: &[TaskId], query: &str) {
        let mut keep = BTreeSet::new();
        let mut found: BTreeSet<TaskId> = BTreeSet::new();
        let in_scope: HashSet<&TaskId> = scope.iter().collect();
        for id in scope {
            if self.is_found(id, query) {
                found.insert(id.clone());
            }
        }
        for id in &found {
            let mut here = Some(id);
            while let Some(task) = here {
                if !in_scope.contains(task) || !keep.insert(task.clone()) {
                    break;
                }
                here = self.plan().parent(task);
            }
        }
        for (id, item) in &mut self.items {
            item.row.matched = found.contains(id);
        }
        self.keep = Some(keep);
    }

    fn kept(&self, id: &TaskId) -> bool {
        self.keep.as_ref().is_none_or(|k| k.contains(id))
            && self
                .on
                .as_ref()
                .is_none_or(|(_, ranked)| ranked.contains_key(id))
    }

    // ---- sorting

    fn compare(&self, column: Column, a: &TaskId, b: &TaskId) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        let (x, y) = (&self.items[a], &self.items[b]);
        // an empty value is last, in either direction of the sort: the caller flips the whole comparison, so an empty one is put last by its own rank
        fn opt<T: Ord>(a: &Option<T>, b: &Option<T>) -> Ordering {
            match (a, b) {
                (Some(a), Some(b)) => a.cmp(b),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            }
        }
        let by = match column {
            Column::Number => x.order.cmp(&y.order),
            Column::Task => x
                .row
                .row
                .line
                .to_lowercase()
                .cmp(&y.row.row.line.to_lowercase()),
            Column::State => state_rank(x.shown).cmp(&state_rank(y.shown)),
            Column::Who => opt(
                &x.row.row.right.as_ref().map(|r| r.text.to_lowercase()),
                &y.row.row.right.as_ref().map(|r| r.text.to_lowercase()),
            ),
            Column::Size => {
                (x.agg.nodes.len(), x.agg.files.len()).cmp(&(y.agg.nodes.len(), y.agg.files.len()))
            }
            Column::Due => opt(&x.due_day, &y.due_day),
            Column::Kind => opt(&x.row.unit_kind, &y.row.unit_kind),
            Column::Changed => opt(&x.agg.changed, &y.agg.changed),
        };
        by.then(x.order.cmp(&y.order))
    }

    fn sorted(&self, mut ids: Vec<TaskId>) -> Vec<TaskId> {
        // about a node, with no column asked for: the tasks that write first, then those that read, then the ripples (`screens/02` §8)
        if self.ask.sort.is_none()
            && let Some((_, ranked)) = &self.on
        {
            ids.sort_by_key(|id| ranked.get(id).copied());
        }
        if let Some(sort) = self.ask.sort {
            ids.sort_by(|a, b| {
                let ordering = self.compare(sort.by, a, b);
                if sort.desc {
                    ordering.reverse()
                } else {
                    ordering
                }
            });
        }
        ids
    }

    // ---- rows

    /// `id`'s row, as it is drawn at `depth` (the tree) or flat (depth 0).
    pub(super) fn row_at(&self, id: &TaskId, depth: usize, parent: Option<&TaskId>) -> ListRow {
        let mut row = self.items[id].row.clone();
        row.row.depth = depth;
        row.row.parent = parent.map(ToString::to_string);
        if let Some((touching, _)) = &self.on {
            // a leaf that is on the node by its ripple, in a flat list, says so (in the tree the ripple is its own row)
            let flat = self.ask.leaves_only || self.ask.group != Group::Plan;
            row.row.touch = touching.get(id).cloned().or_else(|| {
                flat.then(|| {
                    self.plan()
                        .ripples(id)
                        .iter()
                        .find_map(|r| touching.get(r).cloned())
                })
                .flatten()
            });
        }
        row
    }

    /// The rows of the tree under `ids`, each task before what is under it; each level sorted inside its parent.
    fn tree(
        &self,
        ids: Vec<TaskId>,
        depth: usize,
        parent: Option<&TaskId>,
        out: &mut Vec<ListRow>,
    ) {
        for id in self.sorted(ids) {
            if !self.kept(&id) {
                continue;
            }
            out.push(self.row_at(&id, depth, parent));
            self.tree(self.under(&id), depth + 1, Some(&id), out);
        }
    }

    /// The leaves under `ids`, flat: in the plan's order, or sorted over all.
    fn leaves(&self, ids: &[TaskId], out: &mut Vec<TaskId>) {
        for id in ids {
            if self.items[id].row.row.kind == RowKind::Leaf {
                out.push(id.clone());
            }
            self.leaves(&self.under(id), out);
        }
    }

    fn group_of(&self, id: &TaskId) -> (usize, String, String) {
        let item = &self.items[id];
        // the unit the leaf is in: its kind and its labels
        let unit = self
            .computed()
            .item(id)
            .and_then(|i| i.unit.clone())
            .and_then(|u| self.items.get(&u).map(|i| (u, i)));
        match &self.ask.group {
            Group::Plan => (0, String::new(), String::new()),
            Group::State => {
                let shown = item.shown;
                let word = shown.map_or("proposed", brief::shown_word);
                (state_rank(shown), word.to_string(), word.to_string())
            }
            Group::File => match &item.file {
                Some(file) => (0, file.clone(), file.clone()),
                None => (1, "~".to_string(), "no file".to_string()),
            },
            Group::Who => match item.row.row.held_by.as_ref() {
                Some(who) => (0, who.to_lowercase(), who.clone()),
                None => (1, "~".to_string(), "nobody".to_string()),
            },
            Group::Kind => match unit.and_then(|(_, i)| i.row.unit_kind.clone()) {
                Some(kind) => (0, kind.to_lowercase(), kind),
                None => (1, "~".to_string(), "no kind".to_string()),
            },
            Group::Label(key) => {
                let value = unit.and_then(|(_, i)| {
                    i.row
                        .labels
                        .iter()
                        .find(|l| &l.key == key)
                        .map(|l| l.value.clone())
                });
                match value {
                    Some(value) => (0, value.to_lowercase(), value),
                    None => (1, "~".to_string(), format!("no {key}")),
                }
            }
            Group::Due => {
                let open = !matches!(item.shown, Some(Shown::Done | Shown::Dropped));
                match (item.due_day, item.due_mark) {
                    (Some(_), Some(DueMark::Late)) if open => {
                        (0, "late".to_string(), "late".to_string())
                    }
                    (Some(_), Some(DueMark::Soon)) if open => {
                        (1, "this week".to_string(), "this week".to_string())
                    }
                    (Some(_), None) if open => (2, "later".to_string(), "later".to_string()),
                    _ => (3, "none".to_string(), "none".to_string()),
                }
            }
        }
    }
}

/// A time as a row says it: `10:44` for today, `yesterday`, else `Dec 1`.
pub(super) fn time_words(at: &str, today: Day) -> String {
    match crate::tours::time::parse(at).map(Day::of_time) {
        Some(day) if day == today => at.get(11..16).unwrap_or(at).to_string(),
        Some(day) if day.plus(1) == today => "yesterday".to_string(),
        Some(day) => day.short(),
        None => at.to_string(),
    }
}

/// What the List and the Overview know of the tasks under `tops`: one pass, bottom up. Gives the maker, and what is under all of `tops` added up.
pub(super) fn gather<'a>(
    draw: Draw<'a>,
    ask: &'a ListAsk,
    today: Day,
    tops: &[TaskId],
) -> (Maker<'a>, Agg) {
    let mut maker = Maker {
        draw,
        ask,
        today,
        items: HashMap::new(),
        keep: None,
        on: None,
    };
    let mut order = 0;
    let mut under = Agg::default();
    for top in tops {
        let a = maker.make(top, &mut order);
        under.add(&a);
    }
    (maker, under)
}

/// The sum of what a list of tasks counts.
pub(super) fn sum_counts(computed: &Computed, ids: &[TaskId]) -> Counts {
    let mut sum = Counts::default();
    for id in ids {
        let c = computed.counts(id);
        sum.ready += c.ready;
        sum.waiting += c.waiting;
        sum.doing += c.doing;
        sum.needs_you += c.needs_you;
        sum.review += c.review;
        sum.done += c.done;
        sum.draft += c.draft;
        sum.proposed += c.proposed;
        sum.dropped += c.dropped;
    }
    sum
}

/// `6 leaves · 1 done · 1 ready`.
fn summary_of(counts: Counts) -> String {
    let mut parts = vec![plural(counts.leaves(), "leaf", "leaves")];
    for piece in bar_of(counts) {
        parts.push(format!("{} {}", piece.count, piece.state));
    }
    parts.join(" · ")
}

/// The logs of every task: what *changed* reads (one file for each task).
pub fn all_logs(plan: &Plan, store: &Store) -> BTreeMap<TaskId, Log> {
    plan.depth_first()
        .into_iter()
        .map(|id| {
            let log = store.read_log(&id);
            (id, log)
        })
        .collect()
}

/// The List at `today`. `logs` are the logs of every task: what *changed* reads.
pub fn list(
    plan: &Plan,
    problems: &[Problem],
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    rev: u64,
    ask: &ListAsk,
    today: Day,
) -> ListView {
    let draw = Draw {
        plan,
        computed,
        logs,
    };
    // the focus: a task that is in the plan, and is not dropped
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
    let tops: Vec<TaskId> = match &focus {
        Some(f) => draw.shown_under(f),
        None => draw.tops().0,
    };
    let (mut maker, _) = gather(draw, ask, today, &tops);
    if let Some(node) = &ask.node {
        let touching = onnode::touching(plan, computed, &node.address, &node.prefix);
        let ranked = onnode::ranked(plan, &touching);
        maker.on = Some((touching, ranked));
    }
    // every task under the focus, in the plan's order
    let mut scope: Vec<TaskId> = maker.items.keys().cloned().collect();
    scope.sort_by_key(|id| maker.items[id].order);
    let total = scope.len();
    let found = (!ask.search.is_empty()).then(|| {
        maker.search(&scope, &ask.search);
        maker.items.values().filter(|i| i.row.matched).count()
    });

    let groups = match (&ask.group, ask.leaves_only) {
        (Group::Plan, false) => {
            let mut rows = Vec::new();
            maker.tree(tops.clone(), 0, None, &mut rows);
            vec![ListGroup {
                key: String::new(),
                title: String::new(),
                count: rows.len(),
                rows,
            }]
        }
        (group, _) => {
            let mut leaves = Vec::new();
            maker.leaves(&tops, &mut leaves);
            leaves.retain(|id| maker.kept(id) && maker.items[id].row.matched);
            let leaves = maker.sorted(leaves);
            if *group == Group::Plan {
                let rows: Vec<ListRow> =
                    leaves.iter().map(|id| maker.row_at(id, 0, None)).collect();
                vec![ListGroup {
                    key: String::new(),
                    title: String::new(),
                    count: rows.len(),
                    rows,
                }]
            } else {
                let mut made: BTreeMap<(usize, String), ListGroup> = BTreeMap::new();
                for id in &leaves {
                    let (rank, key, title) = maker.group_of(id);
                    let group = made
                        .entry((rank, key.clone()))
                        .or_insert_with(|| ListGroup {
                            key,
                            title,
                            count: 0,
                            rows: Vec::new(),
                        });
                    group.rows.push(maker.row_at(id, 0, None));
                    group.count += 1;
                }
                made.into_values().collect()
            }
        }
    };

    let (counts, crumbs) = match &focus {
        Some(f) => (computed.counts(f), crumbs_of(plan, computed, f)),
        None => (sum_counts(computed, &tops), Vec::new()),
    };
    let mut label_keys: BTreeSet<String> = BTreeSet::new();
    for item in maker.items.values() {
        for label in &item.row.labels {
            label_keys.insert(label.key.clone());
        }
    }
    let empty = total == 0 && focus.is_none();
    let top = plan
        .roots()
        .iter()
        .find(|r| computed.item(r).is_some_and(|i| i.unit.is_none()))
        .cloned();
    ListView {
        store: true,
        rev,
        // the top task's title; a plan with none leaves it to the caller, who knows the project's folder
        project: top
            .as_ref()
            .map(|t| brief::title_of(plan, t))
            .unwrap_or_default(),
        message: empty.then(|| NO_TASKS.to_string()),
        plan_hint: empty.then(plan_hint),
        top: top.as_ref().map(ToString::to_string),
        focus: focus.as_ref().map(ToString::to_string),
        focus_gone,
        crumbs,
        summary: summary_of(counts),
        bar: bar_of(counts),
        total,
        found,
        group: ask.group.word(),
        show: show_word(ask),
        sort: sort_word(ask),
        label_keys: label_keys.into_iter().collect(),
        groups,
        problems: problems.iter().map(ToString::to_string).collect(),
        problems_line: (!problems.is_empty()).then(|| {
            format!(
                "{} in the files",
                plural(problems.len(), "problem", "problems")
            )
        }),
        legend: legend(),
        today: today.to_string(),
        on: ask.node.as_ref().map(|node| {
            let count = maker.on.as_ref().map_or(0, |(t, _)| {
                t.keys().filter(|id| maker.items.contains_key(*id)).count()
            });
            OnNodeView::of(&node.address, count, &node.prefix)
        }),
    }
}

pub(super) fn crumbs_of(plan: &Plan, computed: &Computed, focus: &TaskId) -> Vec<Crumb> {
    plan.path_to(focus)
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let title = brief::title_of(plan, id);
            let number = plan.number(id).map(str::to_string);
            let text = match (&number, i) {
                (Some(n), 1..) => format!("{n} {title}"),
                _ => title.clone(),
            };
            Crumb {
                id: id.to_string(),
                number,
                title,
                text,
                project: computed.item(id).is_some_and(|i| i.unit.is_none()),
            }
        })
        .collect()
}
