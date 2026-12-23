//! What is computed from a plan and the code, and never stored (`docs/29-tasks/model/00-one-rule.md` §2 line 3, `model/01` §2 and §3, `model/02`, `model/03`;
//! `build/03` TK3): the ghosts, the needs, the order inside a task, ready and waiting, a parent's state, what a task waits for.
//!
//! Pure: it is given a [`Plan`] and a [`Code`], and reads no disk. The needs come from three places and are one list ([`Need`]):
//!
//! | kind | from |
//! |---|---|
//! | [`NeedKind::Ghost`] | a leaf that reads, changes or writes into a node another leaf creates (`model/02` §2, `model/03` §1) |
//! | [`NeedKind::Giver`] | a read or a change of a node nothing creates yet, `from` a task that will (a draft: never met), or would have (one that is gone) |
//! | [`NeedKind::Typed`] | `[[need]]` in a `task.toml`: by hand, or from an answer |
//!
//! Two open tasks whose touches name one node **meet** ([`Meeting`], `model/00` §5, `model/03` §3): information, never a need. They are kept for each leaf, and a parent has those of
//! the leaves under it with leaves outside it ([`Computed::meets_of`]).
//!
//! A need is on a **leaf**. A need typed on a task with subtasks holds for every leaf
//! under it (what is set on a task holds for everything under it). A need is *met* when the leaf it is on is in `review` or `done`, and when that leaf
//! writes no code (a question, a thing done by hand), when it is `done`: answered, or passed.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use super::address::{Address, Kind};
use super::code::{Code, Lie, chain, inside, lie};
use super::day::Day;
use super::ghost_tree::{GhostTree, Mark, Presence, is_dropped, marks};
use super::id::TaskId;
use super::plan::Plan;
use super::task::{Role, Stored, Touch};
use super::told;

// ------------------------------------------------------------------------------------------------------------------ refusals

/// What a refusal is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusalKind {
    /// a path that is a file in one place and a folder in another
    PathClash,
    /// a method planned in something that is not a class
    NotAClass,
    /// a function or a class planned in a file no driver reads
    NoDriver,
    /// two paths that differ only by case
    CaseClash,
    /// the needs make a loop
    Loop,
}

/// Something the plan may not say. Every reason is given at once, and the way out is named (`agents/02` §2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub kind: RefusalKind,
    /// the tasks it is about
    pub tasks: Vec<TaskId>,
    pub why: String,
    /// what would work
    pub fix: String,
}

// ------------------------------------------------------------------------------------------------------------------ needs

/// Where a need comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NeedKind {
    Ghost,
    Giver,
    Typed,
}

/// This task cannot start before that one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Need {
    /// the leaf that waits
    pub holder: TaskId,
    /// the task it waits for: a leaf, or a draft, or a task with subtasks
    pub on: TaskId,
    pub kind: NeedKind,
    /// what it is about: the nodes that are used
    pub nodes: Vec<Address>,
    /// a typed need's line
    pub why: Option<String>,
    pub met: bool,
}

// ------------------------------------------------------------------------------------------------------------------ states

/// What is shown of a task. `Quiet` (no beat) and a doing leaf with a question in its log need what is not in a plan: the logs (TK18).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shown {
    /// a task not yet split or given its write: neither ready nor waiting
    Draft,
    /// a plan not yet approved
    Proposed,
    Ready,
    /// a `todo` leaf that could be taken but for a claim on it or above it: ready for its holder only (`model/01` §2, `model/00` §8 C2)
    Reserved,
    Waiting,
    Doing,
    /// a question that is open, or a thing for you to do by hand
    NeedsYou,
    Review,
    Done,
    Dropped,
}

/// How the leaves under a task are, added up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    pub ready: usize,
    pub reserved: usize,
    pub waiting: usize,
    pub doing: usize,
    pub needs_you: usize,
    pub review: usize,
    pub done: usize,
    pub draft: usize,
    pub proposed: usize,
    pub dropped: usize,
}

impl Counts {
    fn add(&mut self, shown: Shown) {
        match shown {
            Shown::Ready => self.ready += 1,
            Shown::Reserved => self.reserved += 1,
            Shown::Waiting => self.waiting += 1,
            Shown::Doing => self.doing += 1,
            Shown::NeedsYou => self.needs_you += 1,
            Shown::Review => self.review += 1,
            Shown::Done => self.done += 1,
            Shown::Draft => self.draft += 1,
            Shown::Proposed => self.proposed += 1,
            Shown::Dropped => self.dropped += 1,
        }
    }

    /// The leaves that are still part of the work: all but the dropped.
    pub fn leaves(&self) -> usize {
        self.ready
            + self.reserved
            + self.waiting
            + self.doing
            + self.needs_you
            + self.review
            + self.done
            + self.draft
            + self.proposed
    }
}

/// What is computed of one task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub shown: Shown,
    /// the leaves under it, added up (a leaf: itself)
    pub counts: Counts,
    /// reads and changes of a node that is nowhere: not in the code, not planned, and no `from`
    pub unresolved: Vec<Address>,
}

/// A new node's container that its creation adds to: two tasks that each create a node in one container that exists meet on it, mildly (*both add*,
/// `model/01` §3). A container that is new and that no task creates is no meeting (`model/02` §2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpliedAdd {
    pub task: TaskId,
    pub container: Address,
    pub kind: Kind,
    /// the node the task creates in it
    pub node: Address,
}

// ------------------------------------------------------------------------------------------------------------------ meetings

/// What two tasks that meet on a node are to each other (`model/00` §5, `model/03` §3): the five families, planned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MeetName {
    /// two writes on one node, one of them a `changes`
    BothChange,
    /// two `adds` on one node, or two creations in one container that exists
    BothAdd,
    /// one reads what the other changes
    ReadWhileChanged,
    /// two `creates` on one named address
    BothCreate,
    /// one removes what the other reads, changes or adds to
    UsedWhileRemoved,
}

impl MeetName {
    /// The situation's name (`model/03` §3): `both-change`.
    pub fn as_str(self) -> &'static str {
        match self {
            MeetName::BothChange => "both-change",
            MeetName::BothAdd => "both-add",
            MeetName::ReadWhileChanged => "read-while-changed",
            MeetName::BothCreate => "both-create",
            MeetName::UsedWhileRemoved => "used-while-removed",
        }
    }

    /// The words of the flag, as a row says them: *both change it*.
    pub fn words(self) -> &'static str {
        match self {
            MeetName::BothChange => "both change it",
            MeetName::BothAdd => "both add to it",
            MeetName::ReadWhileChanged => "read while changed",
            MeetName::BothCreate => "both create it",
            MeetName::UsedWhileRemoved => "used while removed",
        }
    }
}

/// Two open leaves whose touches name one node: one record, the two tasks, the node and the name. A meeting is information and makes no need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    /// the one that comes first in the plan
    pub a: TaskId,
    pub b: TaskId,
    /// the node they meet on: the whole one, when one touch is inside the other's node
    pub node: Address,
    pub name: MeetName,
}

/// What a task meets, added up: the meetings of the leaves under it with leaves outside it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Meets {
    /// the tasks outside it that it meets, each named at its own level, in the order of the plan
    pub groups: Vec<MeetGroup>,
    /// how many nodes they meet on, each counted once
    pub nodes: usize,
}

/// One outside task, and where it meets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeetGroup {
    /// the task directly under the deepest task above both (*Rename Post.body*)
    pub outside: TaskId,
    pub with: Vec<Met>,
}

/// One meeting, from the side of the task that is asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Met {
    /// the leaf under the asked task (itself, when it is a leaf)
    pub mine: TaskId,
    /// the leaf outside it
    pub other: TaskId,
    pub node: Address,
    pub name: MeetName,
}

/// What two touches on one node are to each other, by the table of `model/03` §3: none when they do not collide.
fn meet_name(a: &Touch, b: &Touch) -> Option<MeetName> {
    use Role::{Adds, Changes, Creates, Reads, Removes};
    match (a.role, b.role) {
        (Creates, Creates) => (a.node == b.node).then_some(MeetName::BothCreate),
        (Creates, _) | (_, Creates) => None,
        (Reads, Reads) | (Reads, Adds) | (Adds, Reads) | (Removes, Removes) => None,
        (Reads, Changes) | (Changes, Reads) => Some(MeetName::ReadWhileChanged),
        (Removes, _) | (_, Removes) => Some(MeetName::UsedWhileRemoved),
        (Adds, Adds) => Some(MeetName::BothAdd),
        _ => Some(MeetName::BothChange),
    }
}

// ------------------------------------------------------------------------------------------------------------------ what a task waits for

/// What a task waits for, added up: the needs under it that point outside it (`model/03` §1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitsOn {
    /// the tasks outside it that it waits on, each named at its own level, in the order of the plan
    pub groups: Vec<WaitGroup>,
    /// the leaves under it that wait on something outside it
    pub waiting: Vec<TaskId>,
    /// the leaves under it that are ready
    pub ready: Vec<TaskId>,
}

/// One outside task, and what is wanted of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitGroup {
    /// the task at the same level as the one asked about (*add post*)
    pub outside: TaskId,
    /// what is wanted of it
    pub needed: Vec<Needed>,
}

/// One task that is waited for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Needed {
    /// from the outside task down to the one that is waited for, each level named: `add post › 1.1`
    pub path: Vec<TaskId>,
    /// the leaves under the asked task that wait for it
    pub waiters: Vec<TaskId>,
    /// the nodes that are used
    pub nodes: Vec<Address>,
}

// ------------------------------------------------------------------------------------------------------------------ meets

fn whole(touch: &Touch) -> bool {
    touch.role != Role::Adds
}

/// Whether two touches meet (`model/03` §3): they name one node, or one names a node above the other's and is a touch on the whole of it. An `adds`
/// on a file or a class is not a touch on the whole of it, so it does not meet a touch inside it; two touches under one node do not meet. It is the
/// one function for the order inside a task and for the flags between tasks.
pub fn meets(a: &Touch, b: &Touch) -> bool {
    match lie(&a.node, &b.node) {
        Lie::Same => true,
        Lie::FirstInSecond => whole(b),
        Lie::SecondInFirst => whole(a),
        Lie::Apart => false,
    }
}

// ------------------------------------------------------------------------------------------------------------------ due

/// A date is *due soon* when it is today or within this many days after (`storage/02` §2).
pub const DUE_SOON_DAYS: i64 = 7;

/// How near a date is, for a task that is not finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueMark {
    /// today is past the date
    Late,
    /// the date is today or within [`DUE_SOON_DAYS`]
    Soon,
}

/// The date that holds for a task (`model/00` §7: the nearest wins), and what is computed of it. Never stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Due {
    pub day: Day,
    /// the task that carries the date: the task itself, or the nearest one above it
    pub from: TaskId,
    /// `late` or `due soon` against the day it was asked for; none for a task that is done or dropped
    pub mark: Option<DueMark>,
    /// the task has a date of its own and it is after the one above it: the task that carries that one, and its day (*due after Add likes (20 Dec)*)
    pub after: Option<(TaskId, Day)>,
}

/// The nearest `due` at or above a task, and the task it is written on.
pub fn due_of(plan: &Plan, task: &TaskId) -> Option<(Day, TaskId)> {
    plan.path_to(task).into_iter().rev().find_map(|id| {
        plan.task(&id)
            .and_then(|n| n.file.due_day())
            .map(|day| (day, id))
    })
}

/// A task's date, with what is late or soon in it against `today`, which is **given**: the machine's local day in the product, a fixed day in a test.
/// `None` when neither the task nor anything above it has a date.
pub fn due(plan: &Plan, computed: &Computed, task: &TaskId, today: Day) -> Option<Due> {
    let (day, from) = due_of(plan, task)?;
    let open = !matches!(computed.shown(task), Some(Shown::Done | Shown::Dropped));
    let mark = if !open {
        None
    } else if today > day {
        Some(DueMark::Late)
    } else if day.since(today) <= DUE_SOON_DAYS {
        Some(DueMark::Soon)
    } else {
        None
    };
    let after = (from == *task)
        .then(|| plan.parent(task).and_then(|p| due_of(plan, p)))
        .flatten()
        .filter(|(above, _)| day > *above)
        .map(|(above, by)| (by, above));
    Some(Due {
        day,
        from,
        mark,
        after,
    })
}

// ------------------------------------------------------------------------------------------------------------------ the result

/// Everything that is computed. Borrows the code it was computed against, as the ghost tree does.
pub struct Computed<'c> {
    tree: GhostTree<'c>,
    needs: Vec<Need>,
    items: BTreeMap<TaskId, Item>,
    implied_adds: Vec<ImpliedAdd>,
    meetings: Vec<Meeting>,
    /// where in `meetings` each leaf's are
    meets_at: HashMap<TaskId, Vec<usize>>,
    refusals: Vec<Refusal>,
    order: BTreeMap<TaskId, usize>,
    /// the leaves of the work under each task, in the order of the plan
    under: BTreeMap<TaskId, Vec<TaskId>>,
    /// the tasks that are quiet, each with its words ([`beat::quiet`](super::beat::quiet)). Empty as computed: it takes the time now and the logs, and
    /// whoever reads for a screen or a list sets it
    pub quiet: BTreeMap<TaskId, String>,
}

/// Whether a leaf writes code: a question, a piece of research and a thing done by hand do not (`no-code`, its own or the nearest above it): they are closed by words.
fn writes_code(plan: &Plan, id: &TaskId) -> bool {
    plan.task(id).is_some() && !told::is_no_code(plan, id)
}

fn stored(plan: &Plan, id: &TaskId) -> Stored {
    plan.state(id).unwrap_or(Stored::Proposed)
}

/// A leaf of the work: no subtasks, not dropped.
fn is_open_leaf(plan: &Plan, id: &TaskId) -> bool {
    plan.task(id).is_some() && plan.children(id).is_empty() && !is_dropped(plan, id)
}

/// A task that is assigned to you (`assigned`, its own or the nearest above it): when it is ready it is in *Your turn*.
fn is_yours(plan: &Plan, id: &TaskId) -> bool {
    plan.task(id).is_some() && told::is_yours(plan, id)
}

/// The needs, a task's task and what is under what, in one pass.
struct Builder<'p, 'c> {
    plan: &'p Plan,
    tree: &'p GhostTree<'c>,
    needs: Vec<Need>,
    refusals: Vec<Refusal>,
    unresolved: BTreeMap<TaskId, Vec<Address>>,
    order: BTreeMap<TaskId, usize>,
    under: BTreeMap<TaskId, Vec<TaskId>>,
    /// where in `needs` each (holder, on, kind) is: one need for each, found without walking the list (the square of a thousand tasks' needs)
    need_at: HashMap<(TaskId, TaskId, NeedKind), usize>,
}

impl Builder<'_, '_> {
    fn label(&self, id: &TaskId) -> String {
        self.plan.label(id)
    }

    /// One need for each (holder, on, kind); the nodes it is about are added up.
    fn need(
        &mut self,
        holder: &TaskId,
        on: &TaskId,
        kind: NeedKind,
        node: Option<&Address>,
        why: Option<&str>,
    ) {
        if holder == on {
            return;
        }
        let at = self
            .need_at
            .get(&(holder.clone(), on.clone(), kind))
            .copied();
        match at {
            Some(i) => {
                if let Some(node) = node
                    && !self.needs[i].nodes.contains(node)
                {
                    self.needs[i].nodes.push(node.clone());
                }
            }
            None => {
                self.need_at
                    .insert((holder.clone(), on.clone(), kind), self.needs.len());
                self.needs.push(Need {
                    holder: holder.clone(),
                    on: on.clone(),
                    kind,
                    nodes: node.cloned().into_iter().collect(),
                    why: why.map(str::to_string),
                    met: false,
                });
            }
        }
    }

    /// The leaves a need on `on` is a need on: the leaf itself, or every leaf under a task with subtasks.
    fn targets(&self, on: &TaskId) -> Vec<TaskId> {
        if self.plan.children(on).is_empty() {
            vec![on.clone()]
        } else {
            self.under.get(on).cloned().unwrap_or_default()
        }
    }

    fn closed_leaf(&self, id: &TaskId) -> bool {
        if is_dropped(self.plan, id) {
            return false;
        }
        match stored(self.plan, id) {
            Stored::Done => true,
            Stored::Review => writes_code(self.plan, id),
            _ => false,
        }
    }

    /// A need is met when what it is on is closed: a leaf by the rule above, a task with subtasks when every leaf under it is.
    fn closed(&self, id: &TaskId) -> bool {
        if self.plan.children(id).is_empty() {
            return self.closed_leaf(id);
        }
        let leaves = self.under.get(id).map(Vec::as_slice).unwrap_or(&[]);
        !leaves.is_empty() && leaves.iter().all(|l| self.closed_leaf(l))
    }

    // ---- from the code and the ghosts

    fn needs_from_ghosts(&mut self, marks: &[Mark]) {
        let tree = self.tree;
        for m in marks {
            let me = &m.owner;
            let kind = m.kind();
            let links = chain(&m.touch.node, &kind);
            let it_creates = m.touch.role == Role::Creates;
            for (i, (link, _)) in links.iter().enumerate().rev() {
                if it_creates && i + 1 == links.len() {
                    continue;
                }
                let id = (i + 1 == links.len())
                    .then_some(m.touch.id.as_ref())
                    .flatten();
                match tree.find(link, id) {
                    // what is in the code is there: everything above it is too
                    Presence::Here(_) => break,
                    Presence::Ghost(ghost) => {
                        let others: Vec<TaskId> = ghost
                            .creators
                            .iter()
                            .filter(|c| *c != me)
                            .cloned()
                            .collect();
                        if !others.is_empty() {
                            for c in others {
                                self.need(me, &c, NeedKind::Ghost, Some(link), None);
                            }
                            break;
                        }
                        if ghost.creators.contains(me) {
                            break;
                        }
                        // implied: nobody creates it yet; what is above it may be created
                    }
                    Presence::Nothing(_) => {}
                }
            }
            // a read or a change of a node that is nowhere
            if !it_creates
                && matches!(
                    tree.find(&m.touch.node, m.touch.id.as_ref()),
                    Presence::Nothing(_)
                )
            {
                // a giver that is gone, deleted too, is still waited for: `restore` can bring it back
                match m.touch.from.as_ref() {
                    Some(giver) => self.need(me, giver, NeedKind::Giver, Some(&m.touch.node), None),
                    None => self
                        .unresolved
                        .entry(me.clone())
                        .or_default()
                        .push(m.touch.node.clone()),
                }
            }
        }
    }

    // ---- typed

    fn typed(&mut self) {
        let plan = self.plan;
        for id in plan.depth_first() {
            if is_dropped(plan, &id) {
                continue;
            }
            let Some(node) = plan.task(&id) else { continue };
            // a need on a deleted task stays a need, not met: its line is in the file until `need --remove` takes it
            for need in &node.file.needs {
                let on = need.task.clone();
                let holders = if plan.children(&id).is_empty() {
                    vec![id.clone()]
                } else {
                    self.under.get(&id).cloned().unwrap_or_default()
                };
                for holder in holders {
                    self.need(&holder, &on, NeedKind::Typed, None, need.why.as_deref());
                }
            }
        }
    }

    /// The nodes that a creation puts something into, for each task: a function or a class created in a file or a class.
    fn implied_adds_of(marks: &[Mark]) -> Vec<ImpliedAdd> {
        let mut out = Vec::new();
        for m in marks {
            if m.touch.role == Role::Creates && matches!(m.kind(), Kind::Function | Kind::Class) {
                let links = chain(&m.touch.node, &m.kind());
                for (container, k) in links.iter().take(links.len() - 1) {
                    if matches!(k, Kind::File | Kind::Class) {
                        out.push(ImpliedAdd {
                            task: m.owner.clone(),
                            container: container.clone(),
                            kind: k.clone(),
                            node: m.touch.node.clone(),
                        });
                    }
                }
            }
        }
        out
    }

    // ---- meetings

    /// Every pair of open leaves whose touches meet (`model/03` §3), for any two tasks: the weak rule of [`meets`] and the table of [`meet_name`]. A creation puts something
    /// into the file or class it is in (an implied `adds`), but only into one that exists: two tasks that each write into a new file do not meet, whether a task creates the
    /// file or not (`model/02` §2). Two leaves that a need already puts in order do not meet: it is the order that says what they are.
    fn meetings(&self, marks: &[Mark]) -> Vec<Meeting> {
        struct E {
            owner: TaskId,
            touch: Touch,
        }
        let mut entries: Vec<E> = marks
            .iter()
            .map(|m| E {
                owner: m.owner.clone(),
                touch: m.touch.clone(),
            })
            .collect();
        for add in Self::implied_adds_of(marks) {
            if self.tree.ghost(&add.container).is_some() {
                continue;
            }
            let mut touch = Touch::new(Role::Adds, add.container.clone());
            touch.kind = Some(add.kind.clone());
            entries.push(E {
                owner: add.task,
                touch,
            });
        }
        // the leaves a need puts in order, either way
        let mut ordered: HashSet<(TaskId, TaskId)> = HashSet::new();
        for need in &self.needs {
            for target in self.targets(&need.on) {
                ordered.insert((need.holder.clone(), target.clone()));
                ordered.insert((target, need.holder.clone()));
            }
        }
        // only touches whose paths are one inside the other can meet: look each one up by the paths above it, and by its own
        let mut by_path: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, e) in entries.iter().enumerate() {
            by_path.entry(e.touch.node.path.as_str()).or_default().push(i);
        }
        let position = |t: &TaskId| self.order.get(t).copied().unwrap_or(usize::MAX);
        let mut seen: HashSet<(TaskId, TaskId, String, MeetName)> = HashSet::new();
        let mut out: Vec<Meeting> = Vec::new();
        for (i, e) in entries.iter().enumerate() {
            let path = e.touch.node.path.as_str();
            let mut paths: Vec<&str> = vec![path];
            let mut up = path;
            while let Some(at) = up.rfind('/') {
                up = &path[..at];
                paths.push(up);
            }
            for (depth, p) in paths.iter().enumerate() {
                let Some(others) = by_path.get(p) else {
                    continue;
                };
                for &j in others {
                    // the same path: once for the pair
                    if depth == 0 && j <= i {
                        continue;
                    }
                    let o = &entries[j];
                    if o.owner == e.owner || !meets(&e.touch, &o.touch) {
                        continue;
                    }
                    let Some(name) = meet_name(&e.touch, &o.touch) else {
                        continue;
                    };
                    if ordered.contains(&(e.owner.clone(), o.owner.clone())) {
                        continue;
                    }
                    let (first, second) = if position(&e.owner) <= position(&o.owner) {
                        (&e.owner, &o.owner)
                    } else {
                        (&o.owner, &e.owner)
                    };
                    let node = if inside(&e.touch.node, &o.touch.node) {
                        o.touch.node.clone()
                    } else {
                        e.touch.node.clone()
                    };
                    if seen.insert((first.clone(), second.clone(), node.to_string(), name)) {
                        out.push(Meeting {
                            a: first.clone(),
                            b: second.clone(),
                            node,
                            name,
                        });
                    }
                }
            }
        }
        out.sort_by_key(|m| (position(&m.a), position(&m.b)));
        out
    }

    // ---- loops

    fn loops(&mut self) {
        let plan = self.plan;
        let mut edges: BTreeMap<TaskId, BTreeSet<TaskId>> = BTreeMap::new();
        for need in &self.needs {
            for target in self.targets(&need.on) {
                if target != need.holder {
                    edges.entry(need.holder.clone()).or_default().insert(target);
                }
            }
        }
        // strongly connected parts, by Tarjan
        struct S<'e> {
            edges: &'e BTreeMap<TaskId, BTreeSet<TaskId>>,
            index: BTreeMap<TaskId, usize>,
            low: BTreeMap<TaskId, usize>,
            stack: Vec<TaskId>,
            on_stack: BTreeSet<TaskId>,
            next: usize,
            parts: Vec<Vec<TaskId>>,
        }
        fn visit(s: &mut S, v: &TaskId) {
            s.index.insert(v.clone(), s.next);
            s.low.insert(v.clone(), s.next);
            s.next += 1;
            s.stack.push(v.clone());
            s.on_stack.insert(v.clone());
            let next: Vec<TaskId> = s
                .edges
                .get(v)
                .map(|e| e.iter().cloned().collect())
                .unwrap_or_default();
            for w in next {
                if !s.index.contains_key(&w) {
                    visit(s, &w);
                    let low = s.low[v].min(s.low[&w]);
                    s.low.insert(v.clone(), low);
                } else if s.on_stack.contains(&w) {
                    let low = s.low[v].min(s.index[&w]);
                    s.low.insert(v.clone(), low);
                }
            }
            if s.low[v] == s.index[v] {
                let mut part = Vec::new();
                while let Some(w) = s.stack.pop() {
                    s.on_stack.remove(&w);
                    let done = w == *v;
                    part.push(w);
                    if done {
                        break;
                    }
                }
                if part.len() > 1 {
                    s.parts.push(part);
                }
            }
        }
        let mut s = S {
            edges: &edges,
            index: BTreeMap::new(),
            low: BTreeMap::new(),
            stack: Vec::new(),
            on_stack: BTreeSet::new(),
            next: 0,
            parts: Vec::new(),
        };
        let starts: Vec<TaskId> = plan
            .depth_first()
            .into_iter()
            .filter(|t| edges.contains_key(t))
            .collect();
        for v in &starts {
            if !s.index.contains_key(v) {
                visit(&mut s, v);
            }
        }
        let mut parts = std::mem::take(&mut s.parts);
        parts.sort_by_key(|p| p.iter().filter_map(|t| self.order.get(t)).min().copied());
        for part in parts {
            let members: BTreeSet<&TaskId> = part.iter().collect();
            let Some(start) = part
                .iter()
                .min_by_key(|t| self.order.get(*t).copied().unwrap_or(usize::MAX))
            else {
                continue;
            };
            // the shortest way back to the start, named
            let mut came: BTreeMap<TaskId, TaskId> = BTreeMap::new();
            let mut queue: VecDeque<TaskId> = VecDeque::from([start.clone()]);
            let mut closing: Option<TaskId> = None;
            'search: while let Some(v) = queue.pop_front() {
                let mut next: Vec<&TaskId> = edges
                    .get(&v)
                    .into_iter()
                    .flatten()
                    .filter(|w| members.contains(w))
                    .collect();
                next.sort_by_key(|t| self.order.get(*t).copied().unwrap_or(usize::MAX));
                for w in next {
                    if w == start {
                        closing = Some(v.clone());
                        break 'search;
                    }
                    if !came.contains_key(w) {
                        came.insert(w.clone(), v.clone());
                        queue.push_back(w.clone());
                    }
                }
            }
            let Some(last) = closing else { continue };
            let mut path = vec![last.clone()];
            let mut here = last;
            while let Some(prev) = came.get(&here) {
                path.push(prev.clone());
                here = prev.clone();
            }
            path.reverse(); // start … last
            let mut names: Vec<String> = path.iter().map(|t| self.label(t)).collect();
            names.push(self.label(start));
            let fix = "break it: move one of the tasks (`vnoc task move`), or take out a need you typed (`vnoc task need`)".to_string();
            self.refusals.push(Refusal {
                kind: RefusalKind::Loop,
                why: format!("a loop of needs: {}", names.join(" → ")),
                fix,
                tasks: path,
            });
        }
    }
}

/// Computes everything from the plan and the code.
pub fn compute<'c>(plan: &Plan, code: &'c dyn Code) -> Computed<'c> {
    let tree = GhostTree::build(plan, code);
    let marks = marks(plan);

    let order: BTreeMap<TaskId, usize> = plan
        .depth_first()
        .into_iter()
        .enumerate()
        .map(|(i, t)| (t, i))
        .collect();
    let mut under: BTreeMap<TaskId, Vec<TaskId>> = BTreeMap::new();
    for leaf in plan
        .leaf_ids()
        .into_iter()
        .filter(|l| is_open_leaf(plan, l))
    {
        for above in plan.path_to(&leaf) {
            under.entry(above).or_default().push(leaf.clone());
        }
    }

    let mut b = Builder {
        plan,
        tree: &tree,
        needs: Vec::new(),
        refusals: tree.refusals().to_vec(),
        unresolved: BTreeMap::new(),
        order,
        under,
        need_at: HashMap::new(),
    };
    b.needs_from_ghosts(&marks);
    b.typed();
    let implied_adds = Builder::implied_adds_of(&marks);
    let meetings = b.meetings(&marks);
    let mut meets_at: HashMap<TaskId, Vec<usize>> = HashMap::new();
    for (i, m) in meetings.iter().enumerate() {
        meets_at.entry(m.a.clone()).or_default().push(i);
        meets_at.entry(m.b.clone()).or_default().push(i);
    }
    b.loops();

    // met
    let met: Vec<bool> = b.needs.iter().map(|n| b.closed(&n.on)).collect();
    for (need, met) in b.needs.iter_mut().zip(met) {
        need.met = met;
    }

    // the leaves, then the tasks above them
    let mut items: BTreeMap<TaskId, Item> = BTreeMap::new();
    let unmet = |id: &TaskId, needs: &[Need]| needs.iter().any(|n| n.holder == *id && !n.met);
    let leaf_shown =
        |id: &TaskId, needs: &[Need], unresolved: &BTreeMap<TaskId, Vec<Address>>| -> Shown {
            if is_dropped(plan, id) {
                return Shown::Dropped;
            }
            match stored(plan, id) {
                Stored::Draft => Shown::Draft,
                Stored::Proposed => Shown::Proposed,
                Stored::Dropped => Shown::Dropped,
                Stored::Doing => Shown::Doing,
                Stored::Review => Shown::Review,
                Stored::Done => Shown::Done,
                Stored::Todo => {
                    if unmet(id, needs) || unresolved.contains_key(id) {
                        Shown::Waiting
                    } else if is_yours(plan, id) {
                        Shown::NeedsYou
                    } else if plan.holder_of(id).is_some() {
                        Shown::Reserved
                    } else {
                        Shown::Ready
                    }
                }
            }
        };
    for id in plan.depth_first() {
        let is_leaf = plan.children(&id).is_empty();
        if !is_leaf {
            continue;
        }
        let shown = leaf_shown(&id, &b.needs, &b.unresolved);
        let mut counts = Counts::default();
        counts.add(shown);
        items.insert(
            id.clone(),
            Item {
                shown,
                counts,
                unresolved: b.unresolved.get(&id).cloned().unwrap_or_default(),
            },
        );
    }
    // a parent is its leaves added up, and shows the state that most needs a look. The leaves under each task, found in one pass over the leaves (a walk of
    // every leaf for every parent is the square of the plan: 200 ms for a thousand tasks)
    let mut all_under: BTreeMap<TaskId, Vec<TaskId>> = BTreeMap::new();
    for leaf in plan.leaf_ids() {
        for above in plan.path_to(&leaf) {
            all_under.entry(above).or_default().push(leaf.clone());
        }
    }
    for id in plan.depth_first() {
        if plan.children(&id).is_empty() {
            continue;
        }
        let mut counts = Counts::default();
        for leaf in all_under.get(&id).into_iter().flatten() {
            counts.add(items[leaf].shown);
        }
        let shown = match plan.state(&id) {
            Some(Stored::Draft) => Shown::Draft,
            Some(Stored::Proposed) => Shown::Proposed,
            Some(Stored::Dropped) => Shown::Dropped,
            _ => rolled(&counts),
        };
        items.insert(
            id.clone(),
            Item {
                shown,
                counts,
                unresolved: Vec::new(),
            },
        );
    }

    let Builder {
        needs,
        refusals,
        order,
        under,
        ..
    } = b;
    Computed {
        tree,
        needs,
        items,
        implied_adds,
        meetings,
        meets_at,
        refusals,
        order,
        under,
        quiet: BTreeMap::new(),
    }
}

/// The state of a task with subtasks that most needs a look among its leaves: needs you, review, doing, waiting, ready, reserved, done
/// ([`vnoc_playground/tasks/01-model.md`] §2.1). A draft or a proposed leaf shows only when nothing else does.
fn rolled(counts: &Counts) -> Shown {
    [
        (counts.needs_you, Shown::NeedsYou),
        (counts.review, Shown::Review),
        (counts.doing, Shown::Doing),
        (counts.waiting, Shown::Waiting),
        (counts.ready, Shown::Ready),
        (counts.reserved, Shown::Reserved),
        (counts.done, Shown::Done),
        (counts.draft, Shown::Draft),
        (counts.proposed, Shown::Proposed),
    ]
    .into_iter()
    .find(|(n, _)| *n > 0)
    .map_or(Shown::Dropped, |(_, s)| s)
}

/// A loop of needs: what the order of the plan may not be (`model/03` §2).
pub fn check_order(plan: &Plan, code: &dyn Code) -> Vec<Refusal> {
    compute(plan, code)
        .refusals
        .into_iter()
        .filter(|r| r.kind == RefusalKind::Loop)
        .collect()
}

impl<'c> Computed<'c> {
    /// The ghost tree: the code, with what is planned laid over it.
    pub fn tree(&self) -> &GhostTree<'c> {
        &self.tree
    }

    /// Every need, typed and computed together.
    pub fn needs(&self) -> &[Need] {
        &self.needs
    }

    /// The needs of one leaf.
    pub fn needs_of<'s>(&'s self, task: &'s TaskId) -> impl Iterator<Item = &'s Need> {
        self.needs.iter().filter(move |n| n.holder == *task)
    }

    /// What a leaf waits for: the needs that are not met.
    pub fn unmet<'s>(&'s self, task: &'s TaskId) -> impl Iterator<Item = &'s Need> {
        self.needs_of(task).filter(|n| !n.met)
    }

    pub fn item(&self, task: &TaskId) -> Option<&Item> {
        self.items.get(task)
    }

    pub fn shown(&self, task: &TaskId) -> Option<Shown> {
        self.items.get(task).map(|i| i.shown)
    }

    /// The leaves under a task, added up (a leaf: itself).
    pub fn counts(&self, task: &TaskId) -> Counts {
        self.items.get(task).map(|i| i.counts).unwrap_or_default()
    }

    /// Leaves done of leaves, the dropped not counted.
    pub fn progress(&self, task: &TaskId) -> (usize, usize) {
        let c = self.counts(task);
        (c.done, c.leaves())
    }

    /// Ready to be taken: a leaf whose needs are met; a parent with a leaf like that under it (`model/00` §4).
    pub fn is_ready(&self, task: &TaskId) -> bool {
        let Some(item) = self.items.get(task) else {
            return false;
        };
        if self
            .under
            .get(task)
            .is_some_and(|l| l.len() == 1 && l[0] == *task)
        {
            item.shown == Shown::Ready
        } else {
            item.counts.ready > 0
        }
    }

    /// Every ghost, and the ones no leaf creates (*implied*), are in [`Computed::tree`]; this is what a creation in a container that exists adds to it.
    pub fn implied_adds(&self) -> &[ImpliedAdd] {
        &self.implied_adds
    }

    /// Every meeting of two open leaves, in the order of the plan (`model/00` §5). Information: no need comes from one.
    pub fn meetings(&self) -> &[Meeting] {
        &self.meetings
    }

    /// What a task meets, for **any** task: the meetings of the leaves under it with leaves outside it, added up, each outside task named at its own level. Two leaves under
    /// one parent that meet show it on themselves, and the parent has nothing of it. At every level the same.
    pub fn meets_of(&self, plan: &Plan, task: &TaskId) -> Meets {
        let leaves: Vec<&TaskId> = match self.under.get(task) {
            Some(l) => l.iter().collect(),
            None => return Meets::default(),
        };
        let mine = plan.path_to(task);
        let by_order = |t: &TaskId| self.order.get(t).copied().unwrap_or(usize::MAX);
        let mut groups: BTreeMap<usize, MeetGroup> = BTreeMap::new();
        let mut nodes: HashSet<&Address> = HashSet::new();
        for leaf in leaves {
            for &i in self.meets_at.get(leaf).into_iter().flatten() {
                let m = &self.meetings[i];
                let other = if m.a == *leaf { &m.b } else { &m.a };
                let theirs = plan.path_to(other);
                // under the asked task: that is not outside
                if theirs.starts_with(&mine) {
                    continue;
                }
                let common = mine.iter().zip(&theirs).take_while(|(a, b)| a == b).count();
                let outside = theirs[common.min(theirs.len() - 1)].clone();
                let group = groups.entry(by_order(&outside)).or_insert_with(|| MeetGroup {
                    outside,
                    with: Vec::new(),
                });
                nodes.insert(&m.node);
                group.with.push(Met {
                    mine: leaf.clone(),
                    other: other.clone(),
                    node: m.node.clone(),
                    name: m.name,
                });
            }
        }
        let mut groups: Vec<MeetGroup> = groups.into_values().collect();
        for g in &mut groups {
            g.with
                .sort_by_key(|m| (by_order(&m.other), by_order(&m.mine), m.name));
        }
        Meets {
            groups,
            nodes: nodes.len(),
        }
    }

    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }

    /// The leaves under a task, or itself, that are ready, in the order of the plan.
    pub fn ready_under(&self, task: &TaskId) -> Vec<TaskId> {
        self.under
            .get(task)
            .into_iter()
            .flatten()
            .filter(|l| self.shown(l) == Some(Shown::Ready))
            .cloned()
            .collect()
    }

    /// Whether a leaf has not started: one that is in hand, in review or done does not wait for what it was waiting for.
    pub(super) fn not_started(&self, holder: &TaskId) -> bool {
        !matches!(
            self.shown(holder),
            Some(Shown::Doing | Shown::Review | Shown::Done | Shown::Dropped)
        )
    }

    /// Who has a task: the name on its own claim; for a leaf that is still open, else the name on a claim above it ([`Plan::holder_of`]): that leaf is
    /// theirs too, and nobody else's. What a row says of it.
    pub fn holder<'p>(&self, plan: &'p Plan, task: &TaskId) -> Option<&'p str> {
        if let Some(claim) = plan.task(task).and_then(|n| n.file.claim.as_ref()) {
            return Some(&claim.who);
        }
        let open = !matches!(self.shown(task), None | Some(Shown::Done | Shown::Dropped));
        (open && plan.children(task).is_empty())
            .then(|| plan.holder_of(task).map(|(_, c)| c.who.as_str()))
            .flatten()
    }

    /// **The order leaves are taken in**, of `next` and of *Next up*: the one most others wait for first, then the plan's order. A leaf that was handed back
    /// as `waiting` and not started since (`back`) comes after the others, whatever it is waited for by: it was just put down for something that was not there.
    pub fn next_order(&self, leaves: &mut [TaskId], back: impl Fn(&TaskId) -> bool) {
        leaves.sort_by_cached_key(|leaf| {
            (
                back(leaf),
                std::cmp::Reverse(self.waited_for_by(leaf).len()),
                self.order.get(leaf).copied().unwrap_or(usize::MAX),
            )
        });
    }

    /// The leaves that wait for this one: those that have not started and have a need on it that is not met.
    pub fn waited_for_by(&self, leaf: &TaskId) -> Vec<TaskId> {
        let mut waiting: Vec<TaskId> = self
            .needs
            .iter()
            .filter(|n| n.on == *leaf && !n.met && self.not_started(&n.holder))
            .map(|n| n.holder.clone())
            .collect();
        waiting.sort_by_key(|t| self.order.get(t).copied().unwrap_or(usize::MAX));
        waiting.dedup();
        waiting
    }

    /// What a task waits for, for **any** task: the needs under it that point outside it, added up, each with the outside task named at every level,
    /// the leaves that wait, the nodes (`model/03` §1, *what a parent waits for*). At every level the same.
    pub fn waits_on(&self, plan: &Plan, task: &TaskId) -> WaitsOn {
        let mine = plan.path_to(task);
        let at_or_under = |t: &TaskId| plan.path_to(t).starts_with(&mine);
        // by the plan's order, then by id: two deleted tasks have no place in the order, and are not one
        let mut groups: BTreeMap<(usize, TaskId), WaitGroup> = BTreeMap::new();
        let mut waiting: Vec<TaskId> = Vec::new();
        for need in self
            .needs
            .iter()
            .filter(|n| !n.met && at_or_under(&n.holder) && self.not_started(&n.holder))
        {
            // a deleted task is outside everything, on its own
            let mut theirs = plan.path_to(&need.on);
            if theirs.is_empty() {
                theirs = vec![need.on.clone()];
            }
            let common = mine.iter().zip(&theirs).take_while(|(a, b)| a == b).count();
            // what it waits on is the task, or above it: not outside it
            if common >= theirs.len() || common >= mine.len() {
                continue;
            }
            let outside = theirs[common].clone();
            let group = groups
                .entry((self.order.get(&outside).copied().unwrap_or(usize::MAX), outside.clone()))
                .or_insert_with(|| WaitGroup {
                    outside,
                    needed: Vec::new(),
                });
            let path: Vec<TaskId> = theirs[common..].to_vec();
            let at = match group.needed.iter().position(|n| n.path == path) {
                Some(i) => i,
                None => {
                    group.needed.push(Needed {
                        path,
                        waiters: Vec::new(),
                        nodes: Vec::new(),
                    });
                    group.needed.len() - 1
                }
            };
            let needed = &mut group.needed[at];
            if !needed.waiters.contains(&need.holder) {
                needed.waiters.push(need.holder.clone());
            }
            for node in &need.nodes {
                if !needed.nodes.contains(node) {
                    needed.nodes.push(node.clone());
                }
            }
            if !waiting.contains(&need.holder) {
                waiting.push(need.holder.clone());
            }
        }
        let by_order = |t: &TaskId| self.order.get(t).copied().unwrap_or(usize::MAX);
        waiting.sort_by_key(by_order);
        let mut groups: Vec<WaitGroup> = groups.into_values().collect();
        for g in &mut groups {
            g.needed
                .sort_by_key(|n| n.path.last().map_or(usize::MAX, by_order));
            for n in &mut g.needed {
                n.waiters.sort_by_key(by_order);
            }
        }
        WaitsOn {
            groups,
            waiting,
            ready: self.ready_under(task),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::task::{Role, Touch};
    use super::super::testplan::{Rows, T, n};
    use super::super::why;
    use super::*;

    fn a(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    /// What Miniblog has, built (`build/01` §4): the nodes the three plans touch.
    fn miniblog() -> ListCode {
        ListCode::parse(
            "blog/models/base.py::Model\n\
             blog/models/post.py::Post.body\n\
             blog/models/user.py::User\n\
             blog/store/posts.py::save_post\n\
             blog/store/posts.py::get_post\n\
             blog/api/app.py::create_app\n\
             blog/api/posts.py::create_post\n\
             blog/feed.py::build_feed\n\
             blog/feed.py::rank_posts\n\
             blog/text.py::clean_text\n\
             tests/test_feed.py::test_feed",
        )
    }

    /// What Miniblog has, without the post: the story's start, before add post is built.
    fn miniblog_without_posts() -> ListCode {
        ListCode::parse(
            "blog/feed.py::rank_posts\nblog/feed.py::build_feed\nblog/text.py::clean_text",
        )
    }

    /// `(on, kind)` of the needs of the task with this number, by number.
    fn needs_of(plan: &Plan, c: &Computed, number: &str) -> Vec<(String, NeedKind)> {
        let id = n(plan, number);
        let mut out: Vec<(String, NeedKind)> = c
            .needs_of(&id)
            .map(|need| (plan.label(&need.on), need.kind))
            .collect();
        out.sort();
        out
    }

    /// The labels of what a leaf has a need of one kind on, sorted.
    /// Every meeting as text, in the order of the plan: `1 + 2 on blog/feed.py::rank_posts: both-change`.
    fn meetings_text(plan: &Plan, c: &Computed) -> Vec<String> {
        c.meetings()
            .iter()
            .map(|m| {
                format!(
                    "{} + {} on {}: {}",
                    plan.number(&m.a).unwrap(),
                    plan.number(&m.b).unwrap(),
                    m.node,
                    m.name.as_str()
                )
            })
            .collect()
    }

    fn needs_kind(plan: &Plan, c: &Computed, number: &str, kind: NeedKind) -> Vec<String> {
        let id = n(plan, number);
        let mut out: Vec<String> = c
            .needs_of(&id)
            .filter(|need| need.kind == kind)
            .map(|need| plan.label(&need.on))
            .collect();
        out.sort();
        out
    }

    /// The leaf whose own write is on this node.
    fn by_node(plan: &Plan, node: &str) -> TaskId {
        plan.leaf_ids()
            .into_iter()
            .find(|t| plan.touches(t).first().is_some_and(|x| x.node == a(node)))
            .unwrap_or_else(|| panic!("no leaf writes {node}"))
    }

    fn shown(plan: &Plan, c: &Computed, number: &str) -> Shown {
        c.shown(&n(plan, number)).unwrap()
    }

    fn pairs(list: &[(&str, NeedKind)]) -> Vec<(String, NeedKind)> {
        list.iter().map(|(t, k)| (t.to_string(), *k)).collect()
    }

    /// The likes plan of `build/01` §4. `creation`: a leaf the plan itself names for `blog/store/likes.py`, the first in *Store likes* (1.1). `states`: for `Like`, `save_like`, `count_likes`, 2.1, 2.2.
    fn likes(creation: bool, states: [&str; 5]) -> Rows {
        let mut r = Rows::new();
        let top = r.top("Add likes");
        let store = r.group(&top, "Store likes");
        if creation {
            r.leaf(
                &store,
                "todo",
                &[T::creates_file(
                    "blog/store/likes.py",
                    "where likes are kept; the only file that knows the table",
                )],
            );
        }
        r.leaf(
            &store,
            states[0],
            &[T::creates_class(
                "blog/models/like.py::Like",
                "who liked which post, and when",
            )],
        );
        r.leaf(
            &store,
            states[1],
            &[
                T::creates(
                    "blog/store/likes.py::save_like",
                    "keep one like, once for each user and post",
                ),
                T::reads(
                    "blog/models/like.py::Like",
                    "what is kept, and how it is keyed",
                ),
            ],
        );
        r.leaf(
            &store,
            states[2],
            &[
                T::creates(
                    "blog/store/likes.py::count_likes",
                    "how many likes a post has",
                ),
                T::reads("blog/models/like.py::Like", "what is counted"),
            ],
        );
        let show = r.group(&top, "Show them");
        r.leaf(
            &show,
            states[3],
            &[
                T::creates(
                    "blog/api/likes.py::like_post",
                    "the route that likes a post",
                ),
                T::reads("blog/store/likes.py::save_like", "the call the route makes"),
            ],
        );
        r.leaf(
            &show,
            states[4],
            &[
                T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first on a tie",
                ),
                T::reads("blog/store/likes.py::count_likes", "the number to rank by"),
            ],
        );
        r.leaf(
            &show,
            states[3],
            &[T::adds(
                "blog/api/app.py::create_app",
                "register the likes router",
            )],
        );
        r
    }

    fn ghost_lines(plan: &Plan, c: &Computed) -> Vec<String> {
        c.tree()
            .ghosts()
            .map(|g| {
                let by: Vec<&str> = g
                    .creators
                    .iter()
                    .map(|t| plan.number(t).unwrap_or("?"))
                    .collect();
                format!(
                    "{} {} {}",
                    g.address,
                    g.kind.as_str(),
                    if by.is_empty() {
                        "implied".to_string()
                    } else {
                        by.join("+")
                    }
                )
            })
            .collect()
    }

    #[test]
    fn the_likes_plan_has_seven_ghosts_and_three_files_implied_with_the_leaves_that_write_into_each()
     {
        let plan = likes(false, ["todo"; 5]).plan();
        assert_eq!(plan.problems, vec![]);
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(
            ghost_lines(&plan, &c),
            vec![
                "blog/api/likes.py file implied",
                "blog/api/likes.py::like_post function 2.1",
                "blog/models/like.py file implied",
                "blog/models/like.py::Like class 1.1",
                "blog/store/likes.py file implied",
                "blog/store/likes.py::count_likes function 1.3",
                "blog/store/likes.py::save_like function 1.2",
            ]
        );
        // the implied files, each with the leaves that write into it: one writer or many
        let implied: Vec<(String, Vec<&str>)> = c
            .tree()
            .implied_files()
            .into_iter()
            .map(|(address, _, writers)| {
                (
                    address.to_string(),
                    writers.iter().map(|t| plan.number(t).unwrap()).collect(),
                )
            })
            .collect();
        assert_eq!(
            implied,
            vec![
                ("blog/api/likes.py".to_string(), vec!["2.1"]),
                ("blog/models/like.py".to_string(), vec!["1.1"]),
                ("blog/store/likes.py".to_string(), vec!["1.2", "1.3"]),
            ]
        );
        assert_eq!(c.refusals(), &[], "the plan is right");
        // every read of the plan has a why the check lets through; every write has the description of its leaf, and no why
        for id in plan.depth_first() {
            for t in plan.touches(&id) {
                if t.role == Role::Reads {
                    assert_eq!(
                        why::check(t.why.as_deref()),
                        Ok(()),
                        "{} {}",
                        t.role.as_str(),
                        t.node
                    );
                } else {
                    assert_eq!(t.why, None, "{} {}", t.role.as_str(), t.node);
                    let own = plan.task(&id).and_then(|n| n.file.description.as_deref());
                    assert_eq!(
                        why::description(own.unwrap_or(""), Some((t.role, &t.node))),
                        Ok(()),
                        "{} {}",
                        t.role.as_str(),
                        t.node
                    );
                }
            }
        }
    }

    #[test]
    fn in_the_likes_plan_what_is_read_is_waited_for_and_what_is_written_into_a_new_file_is_no_meeting()
     {
        let plan = likes(false, ["todo"; 5]).plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        // the file has no leaf: 1.2 and 1.3 wait for what they read, and nothing else: two creations in one new file that no task creates are no order and no meeting
        assert_eq!(needs_of(&plan, &c, "1.1"), vec![]);
        assert_eq!(
            needs_of(&plan, &c, "1.2"),
            pairs(&[("1.1", NeedKind::Ghost)])
        );
        assert_eq!(
            needs_of(&plan, &c, "1.3"),
            pairs(&[("1.1", NeedKind::Ghost)])
        );
        assert_eq!(c.meetings(), &[], "1.2 and 1.3 do not meet on likes.py");
        assert_eq!(
            needs_of(&plan, &c, "2.1"),
            pairs(&[("1.2", NeedKind::Ghost)])
        );
        assert_eq!(
            needs_of(&plan, &c, "2.2"),
            pairs(&[("1.3", NeedKind::Ghost)])
        );
        // 2.3 adds to a function that is there: nothing more
        assert_eq!(
            c.implied_adds()
                .iter()
                .map(|i| format!("{} adds to {}", plan.number(&i.task).unwrap(), i.container))
                .collect::<Vec<_>>(),
            vec![
                "1.1 adds to blog/models/like.py",
                "1.2 adds to blog/store/likes.py",
                "1.3 adds to blog/store/likes.py",
                "2.1 adds to blog/api/likes.py",
            ],
            "each creation in a file adds to it, ghost or not; the `adds` of 2.3 is a touch of its own"
        );
    }

    #[test]
    fn with_a_creation_leaf_the_plan_names_1_2_and_1_3_wait_for_it_2_1_needs_1_2_and_2_2_needs_1_3()
    {
        // 1.1 done, 1.2 in review, the rest to do; the creation leaf is not started
        let plan = likes(true, ["done", "review", "todo", "todo", "todo"]).plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let file = by_node(&plan, "blog/store/likes.py");
        let (like, save, count) = (
            by_node(&plan, "blog/models/like.py::Like"),
            by_node(&plan, "blog/store/likes.py::save_like"),
            by_node(&plan, "blog/store/likes.py::count_likes"),
        );
        let (like_post, rank) = (
            by_node(&plan, "blog/api/likes.py::like_post"),
            by_node(&plan, "blog/feed.py::rank_posts"),
        );
        assert!(
            c.tree()
                .implied_files()
                .iter()
                .all(|(address, _, _)| *address != a("blog/store/likes.py")),
            "the file has its leaf now"
        );
        let ghost_on = |t: &TaskId| -> Vec<TaskId> {
            let mut on: Vec<TaskId> = c
                .needs_of(t)
                .filter(|x| x.kind == NeedKind::Ghost)
                .map(|x| x.on.clone())
                .collect();
            on.sort();
            on
        };
        let sorted = |mut v: Vec<TaskId>| {
            v.sort();
            v
        };
        // 1.2 and 1.3 wait for the file's creation leaf, and for Like
        assert_eq!(ghost_on(&save), sorted(vec![like.clone(), file.clone()]));
        assert_eq!(ghost_on(&count), sorted(vec![like.clone(), file.clone()]));
        let on_file = |t: &TaskId| {
            c.needs_of(t).any(|x| {
                x.on == file
                    && x.kind == NeedKind::Ghost
                    && x.nodes == vec![a("blog/store/likes.py")]
            })
        };
        assert!(on_file(&save) && on_file(&count));
        // 2.1 needs 1.2, and 2.2 needs 1.3: what they read, and nothing wider
        assert_eq!(ghost_on(&like_post), vec![save.clone()]);
        assert_eq!(ghost_on(&rank), vec![count.clone()]);
        assert!(!on_file(&like_post) && !on_file(&rank));
        // with 1.2 in review, 2.1 is ready and 2.2 is not
        assert_eq!(c.shown(&like_post), Some(Shown::Ready));
        assert_eq!(c.shown(&rank), Some(Shown::Waiting));
        // the creation leaf is not done: 1.2 and 1.3 still wait for it (1.2 is in review already: it is not asked)
        assert_eq!(c.shown(&count), Some(Shown::Waiting));
        let unmet: Vec<TaskId> = c
            .unmet(&count)
            .filter(|x| x.kind == NeedKind::Ghost)
            .map(|x| x.on.clone())
            .collect();
        assert_eq!(unmet, vec![file.clone()], "Like is done: met");
        assert_eq!(c.waited_for_by(&count), vec![rank.clone()]);
        assert_eq!(
            c.waited_for_by(&file),
            vec![count.clone()],
            "1.2 is in review, and what it was waiting for is not asked again"
        );
    }

    #[test]
    fn a_ghost_that_is_here_makes_no_need_and_the_touch_stays() {
        let mut r = Rows::new();
        let top = r.top("Likes");
        r.leaf(
            &top,
            "todo",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        r.leaf(
            &top,
            "todo",
            &[T::changes(
                "blog/text.py::clean_text",
                "strip the markup before counting",
            )],
        );
        r.leaf(
            &top,
            "todo",
            &[
                T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first",
                ),
                T::reads("blog/likes.py::count_likes", "the number to rank by"),
            ],
        );
        let plan = r.plan();
        let mut code = miniblog();
        let there = ListCode::parse("blog/likes.py::count_likes");
        // the address is in the list: no ghost
        let list = [code.addresses(), there.addresses()].concat();
        code = ListCode::parse(
            &list
                .iter()
                .map(|a| a.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        );
        let c = compute(&plan, &code);
        assert_eq!(ghost_lines(&plan, &c), Vec::<String>::new());
        assert_eq!(
            needs_of(&plan, &c, "3"),
            vec![],
            "nothing to wait for: it is here"
        );
        assert_eq!(shown(&plan, &c, "3"), Shown::Ready);
        assert_eq!(shown(&plan, &c, "1"), Shown::Ready);
        assert_eq!(
            c.tree().created_here(),
            &[(a("blog/likes.py::count_likes"), n(&plan, "1"))],
            "created by 1: the touch stays"
        );
        // and without it in the code, it is a ghost, and 3 waits
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "3"), pairs(&[("1", NeedKind::Ghost)]));
        assert_eq!(shown(&plan, &c, "3"), Shown::Waiting);
    }

    // ---- the ghost tree's needs

    #[test]
    fn the_functions_need_the_file_and_the_file_needs_the_folder() {
        let mut r = Rows::new();
        let top = r.top("Likes");
        r.leaf(
            &top,
            "todo",
            &[T::creates_folder("blog/likes", "everything about likes")],
        );
        r.leaf(
            &top,
            "todo",
            &[T::creates_file(
                "blog/likes/store.py",
                "where likes are kept; the only file that knows the table",
            )],
        );
        for f in ["save_like", "count_likes", "has_liked"] {
            r.leaf(
                &top,
                "todo",
                &[T::creates(
                    &format!("blog/likes/store.py::{f}"),
                    &format!("the {f} of the store"),
                )],
            );
        }
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let g = |number: &str| needs_kind(&plan, &c, number, NeedKind::Ghost);
        assert_eq!(g("1"), Vec::<String>::new());
        assert_eq!(g("2"), vec!["1"], "the file's needs the folder's");
        for function in ["3", "4", "5"] {
            assert_eq!(g(function), vec!["2"], "the functions' need the file's");
        }
        // and between them, three writes into one new file: no order and no meeting
        assert_eq!(c.meetings(), &[]);
        assert_eq!(c.refusals(), &[]);
        assert_eq!(
            (
                shown(&plan, &c, "1"),
                shown(&plan, &c, "2"),
                shown(&plan, &c, "3")
            ),
            (Shown::Ready, Shown::Waiting, Shown::Waiting)
        );
    }

    #[test]
    fn with_no_leaf_for_the_file_the_functions_wait_for_the_folders_leaf_and_the_file_is_implied() {
        let mut r = Rows::new();
        let top = r.top("Likes");
        r.leaf(
            &top,
            "todo",
            &[T::creates_folder("blog/likes", "everything about likes")],
        );
        for f in ["save_like", "count_likes"] {
            r.leaf(
                &top,
                "todo",
                &[T::creates(
                    &format!("blog/likes/store.py::{f}"),
                    &format!("the {f} of the store"),
                )],
            );
        }
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(
            needs_kind(&plan, &c, "2", NeedKind::Ghost),
            vec!["1"],
            "the nearest leaf that gives what is above it"
        );
        assert_eq!(
            c.tree().implied_files().len(),
            1,
            "the file is implied: nothing waits for it, and no task is made for it"
        );
    }

    #[test]
    fn a_folder_that_exists_makes_no_ghost_need() {
        let mut r = Rows::new();
        let top = r.top("Likes");
        for f in ["save_like", "count_likes"] {
            r.leaf(
                &top,
                "todo",
                &[T::creates(
                    &format!("blog/likes/store.py::{f}"),
                    &format!("the {f} of the store"),
                )],
            );
        }
        let plan = r.plan();
        let code = ListCode::parse("folder blog/likes");
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "1"), vec![]);
        assert_eq!(
            needs_of(&plan, &c, "2"),
            vec![],
            "two creations in one new file: no order"
        );
        assert_eq!(c.meetings(), &[], "and no meeting");
        let implied = c.tree().implied_files();
        assert_eq!(implied.len(), 1);
        assert_eq!(implied[0].2.len(), 2, "two leaves write into one new file");
    }

    // ---- meetings

    /// A plan of one top task: the touches of its leaves, one leaf each.
    fn one_part(touches: Vec<Vec<T>>) -> Rows {
        let mut r = Rows::new();
        let top = r.top("One unit");
        for t in touches {
            r.leaf(&top, "todo", &t);
        }
        r
    }

    #[test]
    fn two_leaves_on_post_meet_and_nobody_waits() {
        let plan = one_part(vec![
            vec![T::adds(
                "blog/models/post.py::Post",
                "a field likes, as a number",
            )],
            vec![T::adds(
                "blog/models/post.py::Post",
                "a field pinned, as a flag",
            )],
            vec![T::changes(
                "blog/models/post.py::Post",
                "the title is cut at 80 characters",
            )],
        ])
        .plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[], "a meeting is no need");
        assert_eq!(
            meetings_text(&plan, &c),
            vec![
                "1 + 2 on blog/models/post.py::Post: both-add",
                "1 + 3 on blog/models/post.py::Post: both-change",
                "2 + 3 on blog/models/post.py::Post: both-change",
            ],
            "two adds to one node are mild; an add and a change are both-change"
        );
        assert_eq!(
            (
                shown(&plan, &c, "1"),
                shown(&plan, &c, "2"),
                shown(&plan, &c, "3")
            ),
            (Shown::Ready, Shown::Ready, Shown::Ready)
        );
    }

    #[test]
    fn a_leaf_on_a_function_and_a_leaf_on_its_file_meet_on_the_file() {
        let plan = one_part(vec![
            vec![T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
            vec![T::changes(
                "blog/feed.py",
                "the module reads its settings once",
            )],
        ])
        .plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
        assert_eq!(
            meetings_text(&plan, &c),
            vec!["1 + 2 on blog/feed.py: both-change"]
        );
        // and the other way round: the file first, then the function in it
        let plan = one_part(vec![
            vec![T::changes(
                "blog/feed.py",
                "the module reads its settings once",
            )],
            vec![T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
        ])
        .plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(
            meetings_text(&plan, &c),
            vec!["1 + 2 on blog/feed.py: both-change"]
        );
    }

    #[test]
    fn two_functions_of_one_file_do_not_meet_and_neither_does_an_adds_on_the_file_and_a_function_in_it()
     {
        let plan = one_part(vec![
            vec![T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
            vec![T::changes(
                "blog/feed.py::build_feed",
                "only the posts of users one follows",
            )],
            vec![T::adds(
                "blog/feed.py",
                "a constant for the page size, shared by both",
            )],
        ])
        .plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
        assert_eq!(
            c.meetings(),
            &[],
            "two weak marks never meet, and an adds on a file takes nothing from the functions in it"
        );
    }

    #[test]
    fn two_leaves_of_different_units_on_one_node_meet_and_that_is_no_need() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let u1 = r.group(&top, "likes");
        let u2 = r.group(&top, "rename");
        r.leaf(
            &u1,
            "todo",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
        );
        r.leaf(
            &u2,
            "todo",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "read the text field, not the body",
            )],
        );
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
        assert_eq!(
            meetings_text(&plan, &c),
            vec!["1.1 + 2.1 on blog/feed.py::rank_posts: both-change"]
        );
        assert_eq!(
            (shown(&plan, &c, "1.1"), shown(&plan, &c, "2.1")),
            (Shown::Ready, Shown::Ready)
        );
    }

    #[test]
    fn a_creation_in_a_file_that_exists_is_an_implied_adds_kept_and_a_meeting_like_two_adds_on_one_node()
     {
        let plan = one_part(vec![
            vec![T::creates(
                "blog/feed.py::top_posts",
                "the posts with most likes",
            )],
            vec![T::creates("blog/feed.py::new_posts", "the newest posts")],
            vec![T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
            vec![T::creates_class(
                "blog/models/post.py::Draft",
                "a post not yet published",
            )],
        ])
        .plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(
            c.implied_adds()
                .iter()
                .map(|i| format!(
                    "{} adds to {} ({})",
                    plan.number(&i.task).unwrap(),
                    i.container,
                    i.node
                ))
                .collect::<Vec<_>>(),
            vec![
                "1 adds to blog/feed.py (blog/feed.py::top_posts)",
                "2 adds to blog/feed.py (blog/feed.py::new_posts)",
                "4 adds to blog/models/post.py (blog/models/post.py::Draft)",
            ]
        );
        assert_eq!(c.needs(), &[]);
        assert_eq!(
            meetings_text(&plan, &c),
            vec!["1 + 2 on blog/feed.py: both-add"],
            "an adds on a file does not meet a function in it"
        );
    }

    #[test]
    fn a_method_adds_to_its_class_and_to_its_file() {
        let plan = one_part(vec![vec![T::creates(
            "blog/models/post.py::Post.likes",
            "how many likes the post has",
        )]])
        .plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(
            c.implied_adds()
                .iter()
                .map(|i| i.container.to_string())
                .collect::<Vec<_>>(),
            vec!["blog/models/post.py", "blog/models/post.py::Post"]
        );
    }

    #[test]
    fn meets_is_one_function_for_the_order_and_the_flags() {
        let t = |role: Role, node: &str| Touch::new(role, a(node));
        let cases = [
            // (one, the other, meets)
            (
                (Role::Changes, "a/b.py::f"),
                (Role::Changes, "a/b.py::f"),
                true,
                "one node",
            ),
            (
                (Role::Reads, "a/b.py::f"),
                (Role::Reads, "a/b.py::f"),
                true,
                "one node, geometry only",
            ),
            (
                (Role::Changes, "a/b.py::f"),
                (Role::Changes, "a/b.py::g"),
                false,
                "two functions of one file",
            ),
            (
                (Role::Changes, "a/b.py::f"),
                (Role::Changes, "a/b.py"),
                true,
                "a function and a changes of its file",
            ),
            (
                (Role::Changes, "a/b.py"),
                (Role::Changes, "a/b.py::f"),
                true,
                "the same, the other way",
            ),
            (
                (Role::Changes, "a/b.py::f"),
                (Role::Adds, "a/b.py"),
                false,
                "a function and an adds on its file",
            ),
            (
                (Role::Adds, "a/b.py"),
                (Role::Changes, "a/b.py::f"),
                false,
                "the same, the other way",
            ),
            (
                (Role::Adds, "a/b.py"),
                (Role::Adds, "a/b.py"),
                true,
                "two adds on one node",
            ),
            (
                (Role::Changes, "a/b.py::C.m"),
                (Role::Adds, "a/b.py::C"),
                false,
                "a method and an adds on its class",
            ),
            (
                (Role::Changes, "a/b.py::C.m"),
                (Role::Changes, "a/b.py::C"),
                true,
                "a method and a changes of its class",
            ),
            (
                (Role::Changes, "a/b.py::f"),
                (Role::Removes, "a"),
                true,
                "anything under a folder and its removal",
            ),
            (
                (Role::Reads, "a/b.py::f"),
                (Role::Removes, "a/b.py"),
                true,
                "a read and the removal of its file",
            ),
            (
                (Role::Changes, "a/b.py::f"),
                (Role::Adds, "a"),
                false,
                "an adds on a folder takes nothing from what is under it",
            ),
            (
                (Role::Changes, "a/b.py"),
                (Role::Changes, "ab"),
                false,
                "a name that only begins like the folder's",
            ),
            (
                (Role::Creates, "a/b.py"),
                (Role::Changes, "a/b.py::f"),
                true,
                "the file's creation and a change in it",
            ),
        ];
        for (x, y, want, what) in cases {
            assert_eq!(meets(&t(x.0, x.1), &t(y.0, y.1)), want, "{what}");
            assert_eq!(meets(&t(y.0, y.1), &t(x.0, x.1)), want, "{what}, reversed");
        }
    }

    #[test]
    fn the_five_names_come_from_the_table_of_model_03() {
        use Role::{Adds, Changes, Creates, Reads, Removes};
        let t = |role: Role| Touch::new(role, a("a/b.py::f"));
        let name = |x: Role, y: Role| {
            let (one, other) = (meet_name(&t(x), &t(y)), meet_name(&t(y), &t(x)));
            assert_eq!(one, other, "{x:?} and {y:?}, either way round");
            one.map(MeetName::as_str)
        };
        assert_eq!(name(Changes, Changes), Some("both-change"));
        assert_eq!(name(Adds, Changes), Some("both-change"));
        assert_eq!(name(Adds, Adds), Some("both-add"));
        assert_eq!(name(Reads, Changes), Some("read-while-changed"));
        assert_eq!(name(Creates, Creates), Some("both-create"));
        for other in [Reads, Adds, Changes, Removes] {
            assert_eq!(name(Removes, other).is_some(), other != Removes);
            if other != Removes {
                assert_eq!(name(Removes, other), Some("used-while-removed"));
            }
        }
        assert_eq!(name(Reads, Reads), None);
        assert_eq!(name(Reads, Adds), None, "a read of a node another adds to is no flag");
        assert_eq!(name(Removes, Removes), None, "the second finds it gone");
        for other in [Reads, Adds, Changes, Removes] {
            assert_eq!(name(Creates, other), None, "a creation meets only another creation");
        }
        // two creations of different addresses are no meeting
        assert_eq!(
            meet_name(
                &Touch::new(Creates, a("a/b.py::f")),
                &Touch::new(Creates, a("a/b.py::g"))
            ),
            None
        );
    }

    #[test]
    fn two_leaves_that_create_one_address_meet_and_each_in_its_own_plan() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let one = r.group(&top, "badges");
        let two = r.group(&top, "medals");
        r.leaf(&one, "todo", &[T::creates("blog/badges.py::Badge", "a badge")]);
        r.leaf(&two, "todo", &[T::creates("blog/badges.py::Badge", "a medal")]);
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(
            meetings_text(&plan, &c),
            vec!["1.1 + 2.1 on blog/badges.py::Badge: both-create"]
        );
        assert_eq!(c.needs(), &[]);
    }

    #[test]
    fn a_leaf_a_need_already_orders_with_another_does_not_meet_it() {
        // a leaf that creates `rank_by_likes` and the leaf that changes it: the second waits for the first, and what they are to each other is that wait
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let one = r.group(&top, "a");
        r.leaf(&one, "todo", &[T::creates("blog/feed.py::rank_by_likes", "rank by likes")]);
        r.leaf(&one, "todo", &[T::changes("blog/feed.py::rank_by_likes", "break ties by date")]);
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "1.2"), pairs(&[("1.1", NeedKind::Ghost)]));
        assert_eq!(c.meetings(), &[]);
    }

    #[test]
    fn a_removal_is_a_write_like_any_other_it_waits_for_nothing_and_meets_what_uses_its_node_in_either_order() {
        for first_is_removal in [true, false] {
            let mut r = Rows::new();
            let top = r.top("Miniblog");
            let one = r.group(&top, "a");
            let removal = T::removes("blog/legacy/counts.py::old_count", "nothing calls it");
            let user = T::changes("blog/api/posts.py::create_post", "stop calling the old counter");
            let reader = T::reads("blog/legacy/counts.py::old_count", "what it returns");
            let leaves = if first_is_removal { [removal, user, reader] } else { [reader, user, removal] };
            for l in leaves {
                r.leaf(&one, "todo", &[l]);
            }
            let plan = r.plan();
            let code = ListCode::parse(
                "blog/legacy/counts.py::old_count | def old_count(): return 0\nblog/api/posts.py::create_post | total = old_count()",
            );
            let c = compute(&plan, &code);
            assert_eq!(c.needs().len(), 0, "no need from a removal");
            assert_eq!(c.refusals(), &[], "no refusal, whatever the order");
            // the read of the removed node meets it: used while removed. The caller's own node is another node: no meeting
            let names: Vec<&str> = c.meetings().iter().map(|m| m.name.as_str()).collect();
            assert_eq!(names, vec!["used-while-removed"], "first_is_removal={first_is_removal}");
        }
    }

    #[test]
    fn a_dropped_leaf_meets_nobody() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let one = r.group(&top, "a");
        r.leaf(&one, "todo", &[T::changes("blog/feed.py::rank_posts", "rank by likes")]);
        r.leaf(&one, "dropped", &[T::changes("blog/feed.py::rank_posts", "rank by date")]);
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(c.meetings(), &[]);
    }

    #[test]
    fn a_parent_has_the_meetings_of_its_leaves_with_leaves_outside_it_and_two_siblings_show_it_on_themselves() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let first = r.group(&top, "likes");
        let second = r.group(&top, "rename");
        r.leaf(&first, "todo", &[T::changes("blog/feed.py::rank_posts", "rank by likes")]);
        r.leaf(&first, "todo", &[T::changes("blog/feed.py::rank_posts", "rank by likes, newest first")]);
        r.leaf(
            &second,
            "todo",
            &[
                T::changes("blog/feed.py::rank_posts", "read text, not body"),
                T::reads("blog/models/post.py::Post", "the field"),
            ],
        );
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(
            meetings_text(&plan, &c),
            vec![
                "1.1 + 1.2 on blog/feed.py::rank_posts: both-change",
                "1.1 + 2.1 on blog/feed.py::rank_posts: both-change",
                "1.2 + 2.1 on blog/feed.py::rank_posts: both-change",
            ]
        );
        let shape = |m: &Meets| {
            m.groups
                .iter()
                .map(|g| {
                    (
                        plan.number(&g.outside).unwrap().to_string(),
                        g.with
                            .iter()
                            .map(|w| {
                                format!(
                                    "{}~{} {} {}",
                                    plan.number(&w.mine).unwrap(),
                                    plan.number(&w.other).unwrap(),
                                    w.node,
                                    w.name.as_str()
                                )
                            })
                            .collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>()
        };
        // a leaf: its sibling, and the leaf of the other part
        let m = c.meets_of(&plan, &n(&plan, "1.1"));
        assert_eq!(
            shape(&m),
            vec![
                ("1.2".to_string(), vec!["1.1~1.2 blog/feed.py::rank_posts both-change".to_string()]),
                ("2".to_string(), vec!["1.1~2.1 blog/feed.py::rank_posts both-change".to_string()]),
            ]
        );
        assert_eq!(m.nodes, 1);
        // the part: only what is outside it. The two siblings under it are not there
        let m = c.meets_of(&plan, &first);
        assert_eq!(
            shape(&m),
            vec![(
                "2".to_string(),
                vec![
                    "1.1~2.1 blog/feed.py::rank_posts both-change".to_string(),
                    "1.2~2.1 blog/feed.py::rank_posts both-change".to_string()
                ]
            )]
        );
        assert_eq!(m.nodes, 1, "one node, however many leaves meet on it");
        // the other part has the same, from its side, and the top has nothing: it has no task outside it
        assert_eq!(c.meets_of(&plan, &second).groups.len(), 1);
        assert_eq!(c.meets_of(&plan, &top), Meets::default());
    }

    // ---- typed needs, and loops

    #[test]
    fn a_typed_need_is_a_need_and_is_met_when_the_leaf_is_in_review() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let u1 = r.group(&top, "likes");
        let u2 = r.group(&top, "rename");
        let first = r.leaf(
            &u1,
            "review",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
        );
        let second = r.leaf(
            &u2,
            "todo",
            &[T::changes(
                "blog/text.py::clean_text",
                "strip the markup before counting",
            )],
        );
        r.needs(&second, &first);
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(
            needs_of(&plan, &c, "2.1"),
            pairs(&[("1.1", NeedKind::Typed)])
        );
        assert_eq!(
            shown(&plan, &c, "2.1"),
            Shown::Ready,
            "1.1 is in review: met"
        );
        let mut r2 = Rows::new();
        let top = r2.top("Miniblog");
        let u1 = r2.group(&top, "likes");
        let u2 = r2.group(&top, "rename");
        let first = r2.leaf(
            &u1,
            "doing",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
        );
        let second = r2.leaf(
            &u2,
            "todo",
            &[T::changes(
                "blog/text.py::clean_text",
                "strip the markup before counting",
            )],
        );
        r2.needs(&second, &first);
        let plan = r2.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(shown(&plan, &c, "2.1"), Shown::Waiting);
    }

    #[test]
    fn a_typed_need_that_makes_a_loop_is_refused_with_the_loop_named() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let g1 = r.group(&top, "one");
        r.leaf(
            &g1,
            "todo",
            &[T::changes(
                "blog/text.py::clean_text",
                "strip the markup before counting",
            )],
        );
        let g2 = r.group(&top, "two");
        let reader = r.leaf(
            &g2,
            "todo",
            &[
                T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first",
                ),
                T::reads("blog/likes.py::count_likes", "the number to show"),
            ],
        );
        let g3 = r.group(&top, "three");
        r.leaf(
            &g3,
            "todo",
            &[T::changes(
                "blog/feed.py::build_feed",
                "only the posts of users one follows",
            )],
        );
        let giver = r.leaf(
            &g3,
            "todo",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        r.needs(&giver, &reader);
        let plan = r.plan();
        assert_eq!(plan.number(&reader), Some("2.1"));
        assert_eq!(plan.number(&giver), Some("3.2"));
        let code = miniblog();
        let c = compute(&plan, &code);
        let loops: Vec<&Refusal> = c
            .refusals()
            .iter()
            .filter(|x| x.kind == RefusalKind::Loop)
            .collect();
        assert_eq!(loops.len(), 1, "{:?}", c.refusals());
        assert_eq!(loops[0].why, "a loop of needs: 2.1 → 3.2 → 2.1");
        assert_eq!(loops[0].tasks, vec![reader.clone(), giver.clone()]);
        assert!(loops[0].fix.contains("vnoc task"), "{}", loops[0].fix);
        // check_order says the same, and nothing else
        let only = check_order(&plan, &miniblog());
        assert_eq!(only.len(), 1);
        assert_eq!(only[0].kind, RefusalKind::Loop);
        // neither of the two is ready: a loop never starts
        assert_eq!(
            (shown(&plan, &c, "2.1"), shown(&plan, &c, "3.2")),
            (Shown::Waiting, Shown::Waiting)
        );
    }

    #[test]
    fn a_loop_through_a_task_with_subtasks_is_found_too() {
        // 1 reads what 2.1 creates; 2.2 is typed to need 1 (the whole of it, so every leaf under it)
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let one = r.leaf(
            &top,
            "todo",
            &[
                T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first",
                ),
                T::reads("blog/likes.py::count_likes", "the number to show"),
            ],
        );
        let two = r.group(&top, "two");
        r.leaf(
            &two,
            "todo",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        r.needs(&two, &one);
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert!(
            c.refusals()
                .iter()
                .any(|x| x.kind == RefusalKind::Loop && x.why == "a loop of needs: 1 → 2.1 → 1"),
            "{:?}",
            c.refusals()
        );
    }

    #[test]
    fn a_draft_is_never_ready_and_never_waiting_and_three_leaves_waiting_on_it_are_not_ready() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let post = r.raw(
            Some(&top),
            None,
            "title = \"add post\"\nstate = \"draft\"\n",
            &[],
        );
        let comment = r.group(&top, "add comment");
        for (own, node, why) in [
            (
                "blog/text.py::clean_text",
                "blog/models/post.py::Post",
                "a comment belongs to a post",
            ),
            (
                "blog/feed.py::rank_posts",
                "blog/store/posts.py::get_post",
                "the post a comment is on",
            ),
            (
                "blog/feed.py::build_feed",
                "blog/store/posts.py::save_post",
                "where the comment's post is kept",
            ),
        ] {
            r.leaf(
                &comment,
                "todo",
                &[
                    T::changes(own, "keep the comment's text as it is"),
                    T::reads(node, why).from(&post),
                ],
            );
        }
        let plan = r.plan();
        // nothing creates what is read, and the code does not have it
        let code = miniblog_without_posts();
        let c = compute(&plan, &code);
        assert_eq!(
            shown(&plan, &c, "1"),
            Shown::Draft,
            "never ready, never waiting"
        );
        for number in ["2.1", "2.2", "2.3"] {
            assert_eq!(
                needs_of(&plan, &c, number),
                pairs(&[("1", NeedKind::Giver)]),
                "{number}"
            );
            assert_eq!(
                shown(&plan, &c, number),
                Shown::Waiting,
                "{number}: a draft is never met"
            );
        }
        assert_eq!(c.ready_under(&n(&plan, "2")), vec![]);
        assert!(!c.is_ready(&n(&plan, "2")));
        // a draft's own state does not change when it is waited for
        assert_eq!(c.waited_for_by(&n(&plan, "1")).len(), 3);
    }

    // ---- a parent's state

    /// One top of leaves in the states given (`question` is a leaf that is a question), with a doing leaf beside it that `waiting` leaves wait for.
    fn mix(states: &[&str]) -> (Shown, Counts, (usize, usize)) {
        let nodes = [
            "blog/feed.py::rank_posts",
            "blog/feed.py::build_feed",
            "blog/text.py::clean_text",
            "blog/store/posts.py::save_post",
            "blog/store/posts.py::get_post",
            "blog/api/posts.py::create_post",
        ];
        let mut r = Rows::new();
        let other = r.top("somebody else's work");
        let busy = r.leaf(
            &other,
            "doing",
            &[T::changes(
                "blog/api/app.py::create_app",
                "register the router of the work",
            )],
        );
        let top = r.top("the unit");
        for (i, state) in states.iter().enumerate() {
            let own = T::changes(nodes[i], "keep it as it is, for this test");
            match *state {
                "question" => {
                    r.question(&top, &format!("A{i}"), "todo");
                }
                "waiting" => {
                    let id = r.leaf(&top, "todo", &[own]);
                    r.needs(&id, &busy);
                }
                "ready" => {
                    r.leaf(&top, "todo", &[own]);
                }
                "draft" => {
                    r.draft(&top, "not sharp yet");
                }
                other => {
                    r.leaf(&top, other, &[own]);
                }
            }
        }
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let whole = plan.roots()[1].clone();
        (c.shown(&whole).unwrap(), c.counts(&whole), c.progress(&whole))
    }

    #[test]
    fn a_parents_state_is_the_one_that_most_needs_a_look_for_each_mix_of_children() {
        // (the children, the parent shows)
        let cases: Vec<(Vec<&str>, Shown)> = vec![
            (vec!["ready", "ready"], Shown::Ready),
            (vec!["ready", "waiting"], Shown::Waiting),
            (vec!["done", "ready"], Shown::Ready),
            (vec!["done", "done"], Shown::Done),
            (vec!["doing", "ready"], Shown::Doing),
            (vec!["doing", "waiting", "ready"], Shown::Doing),
            (vec!["review", "doing", "ready", "waiting"], Shown::Review),
            (vec!["question", "review", "doing"], Shown::NeedsYou),
            (vec!["question", "done", "done"], Shown::NeedsYou),
            (vec!["draft", "ready"], Shown::Ready),
            (vec!["draft", "draft"], Shown::Draft),
            (vec!["proposed", "proposed"], Shown::Proposed),
            (vec!["dropped", "done"], Shown::Done),
            (vec!["dropped"], Shown::Dropped),
        ];
        for (children, want) in cases {
            let (got, _, _) = mix(&children);
            assert_eq!(got, want, "{children:?}");
        }
    }

    #[test]
    fn a_parent_with_something_ready_under_it_is_not_only_waiting_both_counts_are_there() {
        let (shown, counts, progress) =
            mix(&["ready", "waiting", "waiting", "done", "dropped", "draft"]);
        assert_eq!(shown, Shown::Waiting);
        assert_eq!(
            counts,
            Counts {
                ready: 1,
                waiting: 2,
                done: 1,
                dropped: 1,
                draft: 1,
                ..Counts::default()
            }
        );
        assert_eq!(
            progress,
            (1, 5),
            "the leaves done of the leaves: the dropped are not counted"
        );
    }

    #[test]
    fn a_unit_with_one_question_in_it_needs_you_and_so_does_what_is_above_it() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let u1 = r.group(&top, "add post");
        let u2 = r.group(&top, "add comment");
        r.leaf(
            &u1,
            "done",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "keep it as it is, for this test",
            )],
        );
        r.leaf(
            &u2,
            "todo",
            &[T::changes(
                "blog/text.py::clean_text",
                "keep it as it is, for this test",
            )],
        );
        r.question(&u2, "A9", "todo");
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(c.shown(&u1), Some(Shown::Done));
        assert_eq!(c.shown(&u2), Some(Shown::NeedsYou));
        assert_eq!(
            c.shown(&top),
            Some(Shown::NeedsYou),
            "a root with one question in it shows it"
        );
        assert_eq!(c.counts(&top).needs_you, 1);
    }

    #[test]
    fn a_parent_that_stores_proposed_draft_or_dropped_shows_that() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        r.also(&top, "state = \"proposed\"");
        r.leaf(
            &top,
            "proposed",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "keep it as it is, for this test",
            )],
        );
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(c.shown(&top), Some(Shown::Proposed));
        // a proposed leaf is neither ready nor waiting
        assert_eq!(c.shown(&n(&plan, "1")), Some(Shown::Proposed));
    }

    // ---- no-code leaves: anything can need one

    #[test]
    fn a_leaf_that_needs_an_open_question_is_waiting_for_the_answer_and_when_it_is_answered_it_is_ready()
     {
        let build = |state: &str| {
            let mut r = Rows::new();
            let top = r.top("Miniblog");
            let q = r.question(&top, "A9", state);
            let x = r.leaf(
                &top,
                "todo",
                &[T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first",
                )],
            );
            r.needs(&x, &q);
            (r.plan(), q, x)
        };
        let code = miniblog();
        let (plan, q, x) = build("todo");
        let c = compute(&plan, &code);
        assert_eq!(c.shown(&q), Some(Shown::NeedsYou), "the question is yours");
        assert_eq!(c.shown(&x), Some(Shown::Waiting));
        let unmet: Vec<(String, NeedKind)> =
            c.unmet(&x).map(|n| (plan.label(&n.on), n.kind)).collect();
        assert_eq!(
            unmet,
            pairs(&[("A9", NeedKind::Typed)]),
            "for your answer to A9"
        );
        assert!(!c.is_ready(&x));
        let (plan, q, x) = build("done");
        let c = compute(&plan, &code);
        assert_eq!(c.shown(&q), Some(Shown::Done));
        assert_eq!(c.shown(&x), Some(Shown::Ready), "answered: the need is met");
        // a question is not closed by being in review: it is answered, or it is not
        let (plan, _, x) = build("review");
        assert_eq!(compute(&plan, &code).shown(&x), Some(Shown::Waiting));
    }

    #[test]
    fn a_question_makes_no_ghost_and_no_order_and_research_is_a_leaf_like_any() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        r.question(&top, "A1", "todo");
        let finding = r.raw(
            Some(&top),
            None,
            "title = \"is the feed slow\"\nno-code = true\nstate = \"todo\"\n",
            &[],
        );
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
        assert_eq!(c.tree().ghosts().count(), 0);
        assert_eq!(
            c.shown(&finding),
            Some(Shown::Ready),
            "research is assigned to nobody: it is ready for whoever takes it, and needs nobody"
        );
        // a need on research is met when it is done, not when it is in review
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let finding = r.raw(
            Some(&top),
            None,
            "title = \"is the feed slow\"\nno-code = true\nstate = \"review\"\n",
            &[],
        );
        let x = r.leaf(
            &top,
            "todo",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
        );
        r.needs(&x, &finding);
        let plan = r.plan();
        assert_eq!(compute(&plan, &code).shown(&x), Some(Shown::Waiting));
    }

    // ---- what a task waits for (story 1)

    /// Story 1 of `stories/03`: *add comment* reads what *add post* gives. `split`: add post is split into three leaves; before, it is a draft.
    fn story1(split: bool) -> (Rows, TaskId, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let (post, comment);
        if split {
            post = r.raw(Some(&top), None, "title = \"add post\"\n", &[]);
        } else {
            post = r.raw(
                Some(&top),
                None,
                "title = \"add post\"\nstate = \"draft\"\n",
                &[],
            );
        }
        comment = r.raw(
            Some(&top),
            None,
            "title = \"add comment\"\n",
            &[],
        );
        r.leaf(
            &comment,
            "todo",
            &[
                T::creates_class(
                    "blog/models/comment.py::Comment",
                    "a comment belongs to a post",
                ),
                T::reads("blog/models/post.py::Post", "a comment belongs to a post").from(&post),
            ],
        );
        r.leaf(
            &comment,
            "todo",
            &[
                T::creates(
                    "blog/api/comments.py::add_comment",
                    "the route that adds a comment to a post",
                ),
                T::reads("blog/store/posts.py::get_post", "the post a comment is on").from(&post),
            ],
        );
        r.leaf(
            &comment,
            "todo",
            &[T::changes(
                "blog/text.py::clean_text",
                "strip the markup of a comment too",
            )],
        );
        if split {
            r.leaf(
                &post,
                "todo",
                &[T::creates_class(
                    "blog/models/post.py::Post",
                    "the post: a title and a body",
                )],
            );
            r.leaf(
                &post,
                "todo",
                &[T::creates(
                    "blog/store/posts.py::save_post",
                    "keep a post in the dictionary",
                )],
            );
            r.leaf(
                &post,
                "todo",
                &[T::creates(
                    "blog/store/posts.py::get_post",
                    "find a post by its id",
                )],
            );
        }
        (r, post, comment)
    }

    /// *add post › 1.1, 1.3 · 2 wait · 1 ready*, as `model/03` §1 draws it.
    fn render(plan: &Plan, w: &WaitsOn) -> String {
        let mut parts: Vec<String> = Vec::new();
        for g in &w.groups {
            let title = plan.task(&g.outside).unwrap().file.title.clone();
            let leaves: Vec<String> = g
                .needed
                .iter()
                .filter(|n| n.path.len() > 1)
                .map(|n| plan.label(n.path.last().unwrap()))
                .collect();
            parts.push(if leaves.is_empty() {
                title
            } else {
                format!("{title} › {}", leaves.join(", "))
            });
        }
        format!(
            "{} · {} wait · {} ready",
            parts.join(" · "),
            w.waiting.len(),
            w.ready.len()
        )
    }

    #[test]
    fn add_comment_waits_on_the_draft_add_post_and_after_the_split_on_1_1_and_1_3() {
        let code = ListCode::parse("blog/text.py::clean_text");
        // the draft
        let (rows, post, comment) = story1(false);
        let plan = rows.plan();
        assert_eq!(plan.problems, vec![]);
        let c = compute(&plan, &code);
        assert_eq!(c.shown(&post), Some(Shown::Draft));
        let w = c.waits_on(&plan, &comment);
        assert_eq!(render(&plan, &w), "add post · 2 wait · 1 ready");
        assert_eq!(w.groups[0].outside, post);
        assert_eq!(w.groups[0].needed.len(), 1);
        assert_eq!(
            w.groups[0].needed[0].path,
            vec![post.clone()],
            "on the draft itself"
        );
        assert_eq!(
            w.groups[0].needed[0].nodes,
            vec![
                a("blog/models/post.py::Post"),
                a("blog/store/posts.py::get_post")
            ]
        );
        assert_eq!(plan.number(&w.ready[0]), Some("2.3"));
        // a draft is never met
        assert_eq!(c.shown(&n(&plan, "2.1")), Some(Shown::Waiting));
        assert_eq!(c.shown(&n(&plan, "2.2")), Some(Shown::Waiting));
        assert_eq!(c.shown(&n(&plan, "2.3")), Some(Shown::Ready));

        // after the split
        let (rows, post, comment) = story1(true);
        let plan = rows.plan();
        assert_eq!(plan.problems, vec![]);
        let c = compute(&plan, &code);
        let w = c.waits_on(&plan, &comment);
        assert_eq!(render(&plan, &w), "add post › 1.1, 1.3 · 2 wait · 1 ready");
        assert_eq!(w.groups.len(), 1);
        assert_eq!(w.groups[0].outside, post);
        let paths: Vec<Vec<String>> = w.groups[0]
            .needed
            .iter()
            .map(|n| n.path.iter().map(|t| plan.label(t)).collect())
            .collect();
        assert_eq!(
            paths,
            vec![
                vec!["1".to_string(), "1.1".to_string()],
                vec!["1".to_string(), "1.3".to_string()]
            ],
            "each level named"
        );
        assert_eq!(w.groups[0].needed[0].waiters, vec![n(&plan, "2.1")]);
        assert_eq!(w.groups[0].needed[1].waiters, vec![n(&plan, "2.2")]);
        assert_eq!(
            w.groups[0].needed[1].nodes,
            vec![a("blog/store/posts.py::get_post")]
        );
        // the other side
        assert_eq!(c.waited_for_by(&n(&plan, "1.1")), vec![n(&plan, "2.1")]);
        assert_eq!(c.waited_for_by(&n(&plan, "1.3")), vec![n(&plan, "2.2")]);
        assert_eq!(
            c.waited_for_by(&n(&plan, "1.2")),
            vec![],
            "1.3 and 1.2 write into one new file: nobody waits for the first"
        );
        // the whole of it: nothing points outside it
        let top = plan.roots()[0].clone();
        let w = c.waits_on(&plan, &top);
        assert_eq!(
            (w.groups.len(), w.waiting.len()),
            (0, 0),
            "waits_on(Miniblog) is empty"
        );
        // a leaf waits on what it reads; add post waits on nothing outside it
        let w = c.waits_on(&plan, &n(&plan, "2.1"));
        assert_eq!(render(&plan, &w), "add post › 1.1 · 1 wait · 0 ready");
        let w = c.waits_on(&plan, &post);
        assert_eq!(w.groups.len(), 0);
        assert_eq!(
            w.ready.len(),
            3,
            "1.1, 1.2 and 1.3 are ready: 1.2 and 1.3 write into one new file, and that is no order"
        );
        // no need between the two features is typed anywhere
        assert!(
            plan.depth_first()
                .iter()
                .all(|t| plan.task(t).unwrap().file.needs.is_empty())
        );
        assert!(
            c.needs()
                .iter()
                .all(|n| matches!(n.kind, NeedKind::Ghost | NeedKind::Giver))
        );
    }

    #[test]
    fn when_a_leaf_of_the_split_is_in_review_what_waited_for_it_is_ready_and_stops_being_waited_for()
     {
        let code = ListCode::parse("blog/text.py::clean_text");
        let (rows, _post, comment) = story1(true);
        let mut plan = rows.plan();
        let c = compute(&plan, &code);
        assert_eq!(
            c.counts(&comment),
            Counts {
                waiting: 2,
                ready: 1,
                ..Counts::default()
            }
        );
        // 1.1 goes to review
        let (mut rows, _, _) = story1(true);
        let one_one = n(&plan, "1.1");
        rows.restate(&one_one, "review");
        plan = rows.plan();
        let c = compute(&plan, &code);
        assert_eq!(c.shown(&n(&plan, "2.1")), Some(Shown::Ready));
        assert_eq!(c.shown(&n(&plan, "2.2")), Some(Shown::Waiting));
        assert_eq!(
            render(&plan, &c.waits_on(&plan, &comment)),
            "add post › 1.3 · 1 wait · 2 ready"
        );
        assert_eq!(c.waited_for_by(&one_one), vec![]);
    }

    // ---- what is read and not there

    #[test]
    fn a_read_of_a_node_that_is_nowhere_is_waiting_and_so_is_one_whose_giver_is_dropped() {
        let code = miniblog();
        let mut r = Rows::new();
        let top = r.top("Likes");
        r.leaf(
            &top,
            "todo",
            &[
                T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first",
                ),
                T::reads("blog/likes.py::count_likes", "the number to rank by"),
            ],
        );
        let plan = r.plan();
        let c = compute(&plan, &code);
        assert_eq!(c.shown(&n(&plan, "1")), Some(Shown::Waiting));
        assert_eq!(
            c.item(&n(&plan, "1")).unwrap().unresolved,
            vec![a("blog/likes.py::count_likes")]
        );
        // the giver is dropped: its ghost is gone
        let mut r = Rows::new();
        let top = r.top("Likes");
        r.leaf(
            &top,
            "dropped",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        r.leaf(
            &top,
            "todo",
            &[
                T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first",
                ),
                T::reads("blog/likes.py::count_likes", "the number to rank by"),
            ],
        );
        let plan = r.plan();
        let c = compute(&plan, &code);
        assert_eq!(c.tree().ghosts().count(), 0);
        assert_eq!(c.shown(&n(&plan, "2")), Some(Shown::Waiting));
        // from a dropped task: a need that is never met
        let mut r = Rows::new();
        let top = r.top("Likes");
        let gone = r.leaf(
            &top,
            "dropped",
            &[T::creates("blog/likes.py::other", "not wanted any more")],
        );
        r.leaf(
            &top,
            "todo",
            &[
                T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first",
                ),
                T::reads("blog/likes.py::count_likes", "the number to rank by").from(&gone),
            ],
        );
        let plan = r.plan();
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Giver)]));
        assert_eq!(c.shown(&n(&plan, "2")), Some(Shown::Waiting));
    }

    // ---- side effects

    #[test]
    fn a_side_effect_is_a_leaf_under_a_list_that_waits_for_what_it_changes_and_has_its_own_state() {
        let code = miniblog();
        let build = |giver_state: &str| {
            let mut r = Rows::new();
            let top = r.top("Likes");
            let giver = r.leaf(
                &top,
                giver_state,
                &[T::creates(
                    "blog/likes.py::count_likes",
                    "how many likes a post has",
                )],
            );
            let users = r.raw(
                Some(&top),
                None,
                "title = \"update every user\"\n",
                &[],
            );
            let user = r.leaf(
                &users,
                "todo",
                &[T::changes(
                    "blog/likes.py::count_likes",
                    "count in the same call",
                )],
            );
            let other = r.leaf(
                &users,
                "todo",
                &[T::changes(
                    "blog/text.py::clean_text",
                    "strip the markup before counting",
                )],
            );
            (r.plan(), giver, users, user, other)
        };
        let (plan, giver, users, user, other) = build("todo");
        let c = compute(&plan, &code);
        // the node is a ghost's: its leaf waits for the giver, whatever the parent it is under
        assert!(
            c.needs_of(&user)
                .any(|n| n.on == giver && n.kind == NeedKind::Ghost),
            "the leaf changes a node that another leaf creates"
        );
        assert!(c.needs_of(&user).all(|n| n.holder == user));
        assert_eq!(c.shown(&user), Some(Shown::Waiting));
        // a sibling that touches nothing the giver makes is ready, and the parent shows both counts
        assert_eq!(c.shown(&other), Some(Shown::Ready));
        assert_eq!(c.counts(&users).leaves(), 2);
        assert_eq!(c.counts(&users).waiting, 1);
        assert_eq!(c.counts(&users).ready, 1);
        // the giver in review: the leaf that waited for it is ready
        let (plan, _, _, user, _) = build("review");
        let c = compute(&plan, &code);
        assert_eq!(c.shown(&user), Some(Shown::Ready));
        let top = plan.roots()[0].clone();
        assert_eq!(c.counts(&top).leaves(), 3);
    }

    // ---- tasks

    #[test]
    fn a_leaf_is_ready_when_its_needs_are_met_and_a_parent_when_a_leaf_under_it_is_at_any_depth() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let part = r.group(&top, "add post");
        let inside = r.leaf(
            &part,
            "todo",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
        );
        let loose = r.leaf(
            &top,
            "todo",
            &[T::changes(
                "blog/text.py::clean_text",
                "strip the markup of a comment too",
            )],
        );
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(c.refusals(), &[], "a leaf directly under the top is a task like any");
        assert!(c.is_ready(&top), "the top has a ready leaf under it");
        assert!(c.is_ready(&part), "a parent with a ready leaf");
        assert!(c.is_ready(&inside) && c.is_ready(&loose));
        // a lone top with a leaf under it
        let mut r = Rows::new();
        let top = r.top("Likes");
        let leaf = r.leaf(
            &top,
            "todo",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
        );
        let plan = r.plan();
        let c = compute(&plan, &code);
        assert_eq!(c.refusals(), &[]);
        assert!(c.is_ready(&top) && c.is_ready(&leaf));
        // a task that waits for what is not met is not ready, and a parent of such leaves only is not either
        let mut r = Rows::new();
        let top = r.top("Likes");
        let part = r.group(&top, "store");
        let first = r.leaf(
            &part,
            "todo",
            &[T::creates("blog/store/likes.py::save_like", "keep one like")],
        );
        let second = r.leaf(
            &part,
            "todo",
            &[
                T::changes("blog/feed.py::rank_posts", "rank by likes"),
                T::reads("blog/store/likes.py::save_like", "to rank by it"),
            ],
        );
        let plan = r.plan();
        let c = compute(&plan, &code);
        assert!(c.is_ready(&first) && !c.is_ready(&second));
        assert!(c.is_ready(&part), "one leaf of it is");
    }

    #[test]
    fn a_need_across_two_units_is_a_need_and_two_writes_of_one_node_are_a_meeting_only() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let u1 = r.group(&top, "likes");
        let u2 = r.group(&top, "feed");
        r.leaf(
            &u1,
            "todo",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        r.leaf(
            &u2,
            "todo",
            &[
                T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first",
                ),
                T::reads("blog/likes.py::count_likes", "the number to rank by"),
            ],
        );
        r.leaf(
            &u2,
            "todo",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "and cut the page at twenty posts",
            )],
        );
        let plan = r.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(
            needs_of(&plan, &c, "2.1"),
            pairs(&[("1.1", NeedKind::Ghost)])
        );
        assert_eq!(
            needs_of(&plan, &c, "2.2"),
            vec![],
            "two writes of one node are no need"
        );
        assert_eq!(
            meetings_text(&plan, &c),
            vec!["2.1 + 2.2 on blog/feed.py::rank_posts: both-change"]
        );
        assert_eq!(c.waits_on(&plan, &u2).groups.len(), 1);
        assert_eq!(
            render(&plan, &c.waits_on(&plan, &u2)),
            "likes › 1.1 · 1 wait · 1 ready",
            "2.2 waits for nothing: it is ready, and meets 2.1"
        );
    }

    // ---- due

    fn day(text: &str) -> Day {
        Day::parse(text).unwrap()
    }

    /// `Miniblog` › `Add likes` (a task) › `1 Store likes` (a part) › a leaf; the dates are set by the caller.
    fn dated() -> (Rows, TaskId, TaskId, TaskId, TaskId) {
        let mut rows = Rows::new();
        let top = rows.top("Miniblog");
        let whole = rows.group(&top, "Add likes");
        let part = rows.group(&whole, "Store likes");
        let leaf = rows.leaf(
            &part,
            "todo",
            &[T::changes(
                "blog/store/posts.py::save_post",
                "keep the likes of a post",
            )],
        );
        (rows, top, whole, part, leaf)
    }

    #[test]
    fn a_task_has_the_nearest_date_at_or_above_it_and_says_which_task_it_is_from() {
        let (mut rows, top, whole, part, leaf) = dated();
        rows.due(&whole, "2026-12-20");
        let plan = rows.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let today = day("2026-12-01");
        // nothing above the task has a date
        assert_eq!(due(&plan, &c, &top, today), None);
        for id in [&whole, &part, &leaf] {
            let d = due(&plan, &c, id, today).unwrap();
            assert_eq!((d.day, d.from.clone()), (day("2026-12-20"), whole.clone()));
            assert_eq!(d.mark, None, "eleven days away is neither soon nor late");
            assert_eq!(d.after, None);
        }
        // a date of its own wins
        let (mut rows, _, whole, _, leaf) = dated();
        rows.due(&whole, "2026-12-20");
        rows.due(&leaf, "2026-12-10");
        let plan = rows.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let d = due(&plan, &c, &leaf, today).unwrap();
        assert_eq!((d.day, d.from), (day("2026-12-10"), leaf.clone()));
        assert_eq!(
            due_of(&plan, &leaf),
            Some((day("2026-12-10"), leaf.clone()))
        );
        assert_eq!(
            due(&plan, &c, &leaf, today).unwrap().after,
            None,
            "earlier than its unit: nothing to say"
        );
    }

    #[test]
    fn a_child_due_after_its_parent_has_the_quiet_mark_and_the_parent_is_named() {
        let (mut rows, _, whole, part, leaf) = dated();
        rows.due(&whole, "2026-12-20");
        rows.due(&leaf, "2026-12-28");
        let plan = rows.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let today = day("2026-12-01");
        let d = due(&plan, &c, &leaf, today).unwrap();
        assert_eq!(d.day, day("2026-12-28"));
        assert_eq!(d.from, leaf);
        assert_eq!(
            d.after,
            Some((whole.clone(), day("2026-12-20"))),
            "the nearest date above it"
        );
        // the part has no date of its own: it has the task's, and is not after anything
        assert_eq!(due(&plan, &c, &part, today).unwrap().after, None);
        // the same day is not after
        let (mut rows, _, whole, _, leaf) = dated();
        rows.due(&whole, "2026-12-20");
        rows.due(&leaf, "2026-12-20");
        let plan = rows.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(due(&plan, &c, &leaf, today).unwrap().after, None);
    }

    #[test]
    fn late_and_due_soon_are_against_the_day_that_is_given_and_a_done_task_is_neither() {
        let (mut rows, _, whole, _, leaf) = dated();
        rows.due(&whole, "2026-12-20");
        let plan = rows.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let mark = |today: &str| due(&plan, &c, &leaf, day(today)).unwrap().mark;
        assert_eq!(mark("2026-12-21"), Some(DueMark::Late), "the day after");
        assert_eq!(mark("2027-03-01"), Some(DueMark::Late));
        assert_eq!(
            mark("2026-12-20"),
            Some(DueMark::Soon),
            "the day itself is not late yet"
        );
        assert_eq!(mark("2026-12-15"), Some(DueMark::Soon));
        assert_eq!(mark("2026-12-13"), Some(DueMark::Soon), "seven days away");
        assert_eq!(mark("2026-12-12"), None, "eight days away");
        // a done leaf is never late, and not soon either
        let (mut rows, _, whole, _, leaf) = dated();
        rows.due(&whole, "2026-12-20");
        rows.restate(&leaf, "done");
        // another leaf of the task is still open, so the task is not done with the first
        rows.leaf(
            &whole,
            "todo",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "rank the posts by their likes",
            )],
        );
        let plan = rows.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let d = due(&plan, &c, &leaf, day("2026-12-21")).unwrap();
        assert_eq!((d.day, d.mark), (day("2026-12-20"), None));
        // its task is not done: it is late
        assert_eq!(
            due(&plan, &c, &whole, day("2026-12-21")).unwrap().mark,
            Some(DueMark::Late)
        );
    }
}
