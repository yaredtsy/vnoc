//! What is computed from a plan and the code, and never stored (`docs/29-tasks/model/00-one-rule.md` §2 line 3, `model/01` §2 and §3, `model/02`, `model/03`;
//! `build/03` TK3): the ghosts, the needs, the order inside a unit, ready and waiting, a parent's state, what a task waits for.
//!
//! Pure: it is given a [`Plan`] and a [`Code`], and reads no disk. The needs come from five places and are one list ([`Need`]):
//!
//! | kind | from |
//! |---|---|
//! | [`NeedKind::Ghost`] | a leaf that reads, changes or writes into a node another leaf creates (`model/02` §2, `model/03` §1) |
//! | [`NeedKind::Giver`] | a read or a change of a node nothing creates yet, `from` a task that will (a draft: never met) |
//! | [`NeedKind::Order`] | two leaves of one unit that write one node, or one inside the other (`model/03` §2) |
//! | [`NeedKind::Removal`] | a `removes` leaf waits for everything of its unit that reads or changes what it removes, or writes a node that names it (`model/01` §3) |
//! | [`NeedKind::Typed`] | `[[need]]` in a `task.toml`: by hand, or from an answer |
//! | [`NeedKind::After`] | an `after` ripple waits for its leaf |
//!
//! A need is on a **leaf**: a `with` ripple is worked with its leaf and has none of its own. A need typed on a task with subtasks holds for every leaf
//! under it (what is set on a task holds for everything under it). A need is *met* when the leaf it is on is in `review` or `done`, and when that leaf
//! writes no code (a question, a thing done by hand), when it is `done`: answered, or passed.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use super::address::{Address, Kind};
use super::code::{Code, Lie, chain, inside, lie, split_name};
use super::day::Day;
use super::ghost_tree::{GhostTree, Mark, Presence, is_dropped, marks, owner_of};
use super::id::TaskId;
use super::plan::Plan;
use super::task::{Mode, Role, Stored, TaskType, Touch};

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
    /// a leaf that changes or reads what an earlier leaf of its unit removes, or whose write is on a node that names it
    RemovedBefore,
    /// the ripple of a `removes` leaf is not `with`
    RemovalRipple,
    /// a leaf that writes code under no unit, with units beside it
    NoUnit,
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

/// Something the plan may say and is told of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub tasks: Vec<TaskId>,
    pub why: String,
}

// ------------------------------------------------------------------------------------------------------------------ needs

/// Where a need comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NeedKind {
    Ghost,
    Giver,
    Order,
    Removal,
    Typed,
    After,
}

/// This task cannot start before that one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Need {
    /// the leaf that waits (or the `after` ripple)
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
    /// the unit it is worked in; `None` for a task above units
    pub unit: Option<TaskId>,
    /// the leaves under it, added up (a leaf: itself)
    pub counts: Counts,
    /// reads and changes of a node that is nowhere: not in the code, not planned, and no `from`
    pub unresolved: Vec<Address>,
}

/// A new node's container that its creation adds to: kept for the flags between units (TK14), and an order like any two writes on one node inside a
/// unit (`model/01` §3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpliedAdd {
    pub task: TaskId,
    pub container: Address,
    pub kind: Kind,
    /// the node the task creates in it
    pub node: Address,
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

/// What a touch does, for a refusal's words.
fn role_verb(role: Role) -> &'static str {
    match role {
        Role::Reads => "reads",
        Role::Changes => "changes",
        Role::Adds => "adds to",
        Role::Creates => "creates",
        Role::Removes => "removes",
        _ => "touches",
    }
}

/// The name a removed node is searched for by (`model/01` §3, *which names are searched*): a function or a class at the top of its file, by its own
/// name. **A method, a nested function and a nested class are never searched**: a method is called through a variable (`store.get(…)`), so its bare
/// name finds what is not a use and its full name finds nothing, and a wrong wait costs more than the caller the leaf's check catches. A planner who
/// wants the order says it, with a `reads` on the method in the caller's leaf. A file or a folder has no name of that kind: the names at its top are.
fn removed_name(node: &Address) -> Option<String> {
    let name = node.name.as_deref()?;
    (split_name(name).len() == 1 && !name.contains("<locals>")).then(|| name.to_string())
}

/// The nodes that name what `removed` takes away, each with the removed node it names (the first, when it names several): for a function or a class
/// the node itself, for a file or a folder every function and class in it (`Code::nodes_in`, the one list the `still-used` check will use too).
/// **A node inside `removed` is not a caller**: it goes with it.
pub fn callers_of(code: &dyn Code, removed: &Address) -> Vec<(Address, Address)> {
    let gone = match removed.name {
        Some(_) => vec![removed.clone()],
        None => code.nodes_in(removed),
    };
    // one question to the code for each name, whatever the number of nodes that have it
    let mut by_name: BTreeMap<String, Address> = BTreeMap::new();
    for node in gone {
        if let Some(name) = removed_name(&node) {
            by_name.entry(name).or_insert(node);
        }
    }
    let mut callers: Vec<(Address, Address)> = Vec::new();
    for (name, node) in &by_name {
        for a in code.named_in(name) {
            if a != *removed
                && !inside(&a, removed)
                && !callers.iter().any(|(known, _)| *known == a)
            {
                callers.push((a, node.clone()));
            }
        }
    }
    callers
}

/// What a refusal says to do when a leaf that uses a node is placed after the leaf that removes it: either move.
fn both_moves(user: &str, remover: &str) -> String {
    format!(
        "the caller before the removal (`vnoc task move {user} --before {remover}`), or the removal after the caller (`vnoc task move {remover} --after {user}`): what uses a node comes before the leaf that removes it"
    )
}

fn whole(touch: &Touch) -> bool {
    touch.role != Role::Adds
}

/// Whether two touches meet (`model/03` §3): they name one node, or one names a node above the other's and is a touch on the whole of it. An `adds`
/// on a file or a class is not a touch on the whole of it, so it does not meet a touch inside it; two touches under one node do not meet. It is the
/// one function for the order inside a unit and for the flags between units.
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
    /// the task that carries the date: the task itself, or the nearest one above it (a ripple: its leaf, or above)
    pub from: TaskId,
    /// `late` or `due soon` against the day it was asked for; none for a task that is done or dropped
    pub mark: Option<DueMark>,
    /// the task has a date of its own and it is after the one above it: the task that carries that one, and its day (*due after Add likes (Dec 20)*)
    pub after: Option<(TaskId, Day)>,
}

/// The nearest `due` at or above a task, and the task it is written on. A ripple has its leaf's: its path goes through the leaf.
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
    refusals: Vec<Refusal>,
    warnings: Vec<Warning>,
    order: BTreeMap<TaskId, usize>,
    /// the leaves of the work under each task, in the order of the plan
    under: BTreeMap<TaskId, Vec<TaskId>>,
}

/// Whether a leaf writes code: a question, a finding and a thing done by hand do not (they are closed by words).
fn writes_code(plan: &Plan, id: &TaskId) -> bool {
    plan.task(id)
        .is_some_and(|n| n.file.task_type != TaskType::NoCode)
}

fn stored(plan: &Plan, id: &TaskId) -> Stored {
    plan.state(id).unwrap_or(Stored::Proposed)
}

/// A leaf of the work: no subtasks, not a ripple, not dropped.
fn is_open_leaf(plan: &Plan, id: &TaskId) -> bool {
    plan.task(id).is_some_and(|n| !n.file.is_ripple())
        && plan.children(id).is_empty()
        && !is_dropped(plan, id)
}

/// A question or a thing for you to do by hand: written with no code, and not closed by an agent (`closes = "agent"` is a finding).
fn is_yours(plan: &Plan, id: &TaskId) -> bool {
    plan.task(id).is_some_and(|n| {
        n.file.task_type == TaskType::NoCode && n.file.closes.as_deref() != Some("agent")
    })
}

/// The needs, a task's unit and what is under what, in one pass.
struct Builder<'p, 'c> {
    plan: &'p Plan,
    code: &'p dyn Code,
    tree: &'p GhostTree<'c>,
    needs: Vec<Need>,
    refusals: Vec<Refusal>,
    warnings: Vec<Warning>,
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
        let (plan, tree) = (self.plan, self.tree);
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
                match m.touch.from.as_ref().filter(|f| plan.task(f).is_some()) {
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

    // ---- typed, and after

    fn typed_and_after(&mut self) {
        let plan = self.plan;
        for id in plan.depth_first() {
            if is_dropped(plan, &id) {
                continue;
            }
            let Some(node) = plan.task(&id) else { continue };
            if node.file.is_ripple() {
                if node.file.mode == Some(Mode::After)
                    && let Some(leaf) = plan.parent(&id).cloned()
                {
                    self.need(&id, &leaf, NeedKind::After, None, None);
                }
                continue;
            }
            for need in &node.file.needs {
                let Some(on) = plan.task(&need.task).map(|_| owner_of(plan, &need.task)) else {
                    continue;
                };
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

    // ---- inside a unit

    fn inside_a_unit(&mut self, marks: &[Mark]) -> Vec<ImpliedAdd> {
        let plan = self.plan;
        // the work of each owner: what its touches ask, and the adds that its creations imply
        struct M {
            touch: Touch,
            implied: bool,
        }
        let mut implied_adds = Vec::new();
        let mut by_owner: BTreeMap<TaskId, Vec<M>> = BTreeMap::new();
        for m in marks {
            let list = by_owner.entry(m.owner.clone()).or_default();
            list.push(M {
                touch: m.touch.clone(),
                implied: false,
            });
            if m.touch.role == Role::Creates && matches!(m.kind(), Kind::Function | Kind::Class) {
                let links = chain(&m.touch.node, &m.kind());
                for (container, k) in links.iter().take(links.len() - 1) {
                    if matches!(k, Kind::File | Kind::Class) {
                        let mut touch = Touch::new(Role::Adds, container.clone());
                        touch.kind = Some(k.clone());
                        list.push(M {
                            touch,
                            implied: true,
                        });
                        implied_adds.push(ImpliedAdd {
                            task: m.owner.clone(),
                            container: container.clone(),
                            kind: k.clone(),
                            node: m.touch.node.clone(),
                        });
                    }
                }
            }
        }
        // owners of one unit, in the order of the plan
        let mut units: BTreeMap<Option<TaskId>, Vec<TaskId>> = BTreeMap::new();
        for owner in by_owner.keys() {
            units
                .entry(plan.unit_of(owner))
                .or_default()
                .push(owner.clone());
        }
        for (unit, mut owners) in units {
            if unit.is_none() {
                continue;
            }
            owners.sort_by_key(|o| self.order.get(o).copied().unwrap_or(usize::MAX));
            for j in 0..owners.len() {
                for i in 0..j {
                    let (early, late) = (&owners[i], &owners[j]);
                    for a in &by_owner[early] {
                        for b in &by_owner[late] {
                            self.pair(early, &a.touch, a.implied, late, &b.touch, b.implied);
                        }
                    }
                }
            }
            // a removal also waits for the callers: the leaves whose write is on a node that names what it removes. A file or a folder removes
            // everything in it, so it waits for the callers of every function and class in it (`model/01` §3, one level up)
            for remover in &owners {
                for r in by_owner[remover]
                    .iter()
                    .filter(|m| !m.implied && m.touch.role == Role::Removes)
                {
                    let callers = self.callers_of(&r.touch.node);
                    if callers.is_empty() {
                        continue;
                    }
                    for user in &owners {
                        // its own leaf, and its own ripple (a `with` one is the leaf itself; an `after` one hangs on it)
                        if user == remover || plan.parent(user) == Some(remover) {
                            continue;
                        }
                        for u in by_owner[user]
                            .iter()
                            .filter(|m| !m.implied && m.touch.role.is_write())
                        {
                            // the node itself, what is inside it and what holds it are the rules of `pair`, not this one
                            if lie(&u.touch.node, &r.touch.node) != Lie::Apart {
                                continue;
                            }
                            // `named_in` is by name (as for a tie): a node of the same name elsewhere can add a wait, and that is accepted
                            let names = callers
                                .iter()
                                .find(|(a, _)| *a == u.touch.node || inside(a, &u.touch.node));
                            if let Some((_, named)) = names {
                                self.caller(remover, &r.touch, named, user, &u.touch);
                            }
                        }
                    }
                }
            }
        }
        implied_adds
    }

    /// See [`callers_of`].
    fn callers_of(&self, removed: &Address) -> Vec<(Address, Address)> {
        callers_of(self.code, removed)
    }

    /// `remover` removes `r.node`, and the node of `user`'s touch `u` names `named`, which is `r.node` or a node in it: the removal waits for that leaf,
    /// and the plan may not say the user comes after it (`model/01` §3).
    fn caller(&mut self, remover: &TaskId, r: &Touch, named: &Address, user: &TaskId, u: &Touch) {
        self.need(remover, user, NeedKind::Removal, Some(&r.node), None);
        let later = self.order.get(user) > self.order.get(remover);
        if !later {
            return;
        }
        let (r_label, u_label) = (self.label(remover), self.label(user));
        let held = if *named == r.node {
            String::new()
        } else {
            format!(", in `{}`", r.node)
        };
        let refusal = Refusal {
            kind: RefusalKind::RemovedBefore,
            tasks: vec![user.clone(), remover.clone()],
            why: format!(
                "{u_label} {} `{}`, which names `{named}`{held}, which {r_label} removes before it",
                role_verb(u.role),
                u.node,
            ),
            fix: both_moves(&u_label, &r_label),
        };
        if !self.refusals.contains(&refusal) {
            self.refusals.push(refusal);
        }
    }

    /// Two touches of one unit, `early` before `late` in the plan: what order they need.
    fn pair(
        &mut self,
        early: &TaskId,
        a: &Touch,
        a_implied: bool,
        late: &TaskId,
        b: &Touch,
        b_implied: bool,
    ) {
        // a removal waits for what uses what it removes, and a file or a folder is removed after what it holds
        if !a_implied && !b_implied {
            if a.role == Role::Removes && (a.node == b.node || inside(&b.node, &a.node)) {
                self.removal(early, a, late, b, true);
                return;
            }
            if b.role == Role::Removes && (a.node == b.node || inside(&a.node, &b.node)) {
                self.removal(late, b, early, a, false);
                return;
            }
        }
        if a.role.is_write() && b.role.is_write() && meets(a, b) {
            let upper = if inside(&a.node, &b.node) {
                &b.node
            } else {
                &a.node
            };
            self.need(late, early, NeedKind::Order, Some(upper), None);
        }
    }

    /// `remover` removes `r.node`; `user` has the touch `u`, at that node or inside it. `user_is_later`: the user comes after the removal in the plan.
    fn removal(
        &mut self,
        remover: &TaskId,
        r: &Touch,
        user: &TaskId,
        u: &Touch,
        user_is_later: bool,
    ) {
        let strictly_inside = u.node != r.node;
        if u.role == Role::Removes {
            // two removals of one node: the second finds it gone. One inside the other: the inner goes first, whatever the plan said
            if strictly_inside {
                self.need(remover, user, NeedKind::Removal, Some(&u.node), None);
            }
            return;
        }
        self.need(remover, user, NeedKind::Removal, Some(&r.node), None);
        let (r_label, u_label) = (self.label(remover), self.label(user));
        let verb = role_verb(u.role);
        let target = if strictly_inside {
            format!("`{}`, inside `{}`", u.node, r.node)
        } else {
            format!("`{}`", r.node)
        };
        if user_is_later {
            let r = Refusal {
                kind: RefusalKind::RemovedBefore,
                tasks: vec![user.clone(), remover.clone()],
                why: format!("{u_label} {verb} {target}, which {r_label} removes before it"),
                fix: both_moves(&u_label, &r_label),
            };
            if !self.refusals.contains(&r) {
                self.refusals.push(r);
            }
        } else if strictly_inside && u.role != Role::Reads {
            let w = Warning {
                tasks: vec![user.clone(), remover.clone()],
                why: format!(
                    "{u_label} {verb} `{}`, inside `{}`, which {r_label} removes after it: the work is thrown away",
                    u.node, r.node
                ),
            };
            if !self.warnings.contains(&w) {
                self.warnings.push(w);
            }
        }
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
            // removals whose nodes name each other: each waits for the others, so no order is right, and moving a task only moves the refusal.
            // The way out is in how the removals are made (`model/01` §3: a removal's own leaf and its own ripple are not callers)
            let removals = path.iter().enumerate().all(|(i, t)| {
                let next = &path[(i + 1) % path.len()];
                plan.touches(t).iter().any(|x| x.role == Role::Removes)
                    && self
                        .needs
                        .iter()
                        .any(|n| n.holder == *t && n.on == *next && n.kind == NeedKind::Removal)
            });
            let fix = if removals {
                // the refusals of "a caller placed after its removal" are the same loop, said from one side
                self.refusals.retain(|x| {
                    x.kind != RefusalKind::RemovedBefore
                        || !x.tasks.iter().all(|t| path.contains(t))
                });
                "these removals name each other, so none can go first: make them one leaf (all their `removes` touches in it), or put one in the other's ripple (`with`)".to_string()
            } else {
                "break it: move one of the tasks (`vnoc task move`), or take out a need you typed (`vnoc task need`)".to_string()
            };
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
        code,
        tree: &tree,
        needs: Vec::new(),
        refusals: tree.refusals().to_vec(),
        warnings: Vec::new(),
        unresolved: BTreeMap::new(),
        order,
        under,
        need_at: HashMap::new(),
    };
    b.needs_from_ghosts(&marks);
    b.typed_and_after();
    let implied_adds = b.inside_a_unit(&marks);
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
                    } else {
                        Shown::Ready
                    }
                }
            }
        };
    for id in plan.depth_first() {
        let node = plan.task(&id).expect("a task of the plan");
        let is_leaf = plan.children(&id).is_empty();
        if !is_leaf {
            continue;
        }
        let shown = if node.file.is_ripple() && node.file.mode == Some(Mode::With) {
            // taken with its leaf: its leaf's
            let leaf = owner_of(plan, &id);
            leaf_shown(&leaf, &b.needs, &b.unresolved)
        } else {
            leaf_shown(&id, &b.needs, &b.unresolved)
        };
        let mut counts = Counts::default();
        counts.add(shown);
        items.insert(
            id.clone(),
            Item {
                shown,
                unit: plan.unit_of(&id),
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
                unit: plan.unit_of(&id),
                counts,
                unresolved: Vec::new(),
            },
        );
    }

    // a leaf that writes code under no unit, with units beside it
    for leaf in plan.leaf_ids() {
        let has_write = plan.task(&leaf).is_some_and(|n| n.file.has_write());
        if has_write && !is_dropped(plan, &leaf) && plan.unit_of(&leaf).is_none() {
            b.refusals.push(Refusal {
                kind: RefusalKind::NoUnit,
                tasks: vec![leaf.clone()],
                why: format!(
                    "{} writes code under no unit, with units beside it: a leaf with no branch has nowhere to be worked",
                    plan.label(&leaf)
                ),
                fix: "put it under a unit (`vnoc task move <id> --under <unit>`)".to_string(),
            });
        }
        // the ripple of a removal is `with`, never `after`
        let removes = plan
            .task(&leaf)
            .and_then(|n| n.file.write())
            .is_some_and(|t| t.role == Role::Removes);
        if removes {
            for ripple in plan.ripples(&leaf) {
                if plan
                    .task(ripple)
                    .is_some_and(|r| r.file.mode == Some(Mode::After))
                {
                    b.refusals.push(Refusal {
                        kind: RefusalKind::RemovalRipple,
                        tasks: vec![leaf.clone(), ripple.clone()],
                        why: format!(
                            "the ripple of {}, which removes, is `after`: callers that still call what is gone do not run, so it is `with`",
                            plan.label(&leaf)
                        ),
                        fix: "make the ripple `with` its leaf (`vnoc task edit <leaf> --ripple with`)".to_string(),
                    });
                }
            }
        }
    }

    let Builder {
        needs,
        refusals,
        warnings,
        order,
        under,
        ..
    } = b;
    Computed {
        tree,
        needs,
        items,
        implied_adds,
        refusals,
        warnings,
        order,
        under,
    }
}

/// The state of a task with subtasks that most needs a look among its leaves: needs you, review, doing, waiting, ready, done
/// ([`vnoc_playground/tasks/01-model.md`] §2.1). A draft or a proposed leaf shows only when nothing else does.
fn rolled(counts: &Counts) -> Shown {
    [
        (counts.needs_you, Shown::NeedsYou),
        (counts.review, Shown::Review),
        (counts.doing, Shown::Doing),
        (counts.waiting, Shown::Waiting),
        (counts.ready, Shown::Ready),
        (counts.done, Shown::Done),
        (counts.draft, Shown::Draft),
        (counts.proposed, Shown::Proposed),
    ]
    .into_iter()
    .find(|(n, _)| *n > 0)
    .map_or(Shown::Dropped, |(_, s)| s)
}

/// A loop of needs, a leaf that changes or reads what an earlier leaf of its unit removes (or whose node names it), the ripple of a removal that is not `with`: what the order of
/// the plan may not be (`model/03` §2, `model/01` §3).
pub fn check_order(plan: &Plan, code: &dyn Code) -> Vec<Refusal> {
    compute(plan, code)
        .refusals
        .into_iter()
        .filter(|r| {
            matches!(
                r.kind,
                RefusalKind::Loop | RefusalKind::RemovedBefore | RefusalKind::RemovalRipple
            )
        })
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

    /// Ready to be taken: a leaf whose needs are met, in a unit; a unit with a leaf like that. A task above units is never ready (`build/03` TK3).
    pub fn is_ready(&self, task: &TaskId) -> bool {
        match self.items.get(task) {
            Some(item) if item.unit.is_some() => {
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
            _ => false,
        }
    }

    /// Every ghost, and the ones no leaf creates (*implied*), are in [`Computed::tree`]; this is what a creation in a container that exists adds to it.
    pub fn implied_adds(&self) -> &[ImpliedAdd] {
        &self.implied_adds
    }

    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }

    pub fn warnings(&self) -> &[Warning] {
        &self.warnings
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
        let mut groups: BTreeMap<usize, WaitGroup> = BTreeMap::new();
        let mut waiting: Vec<TaskId> = Vec::new();
        for need in self
            .needs
            .iter()
            .filter(|n| !n.met && at_or_under(&n.holder) && self.not_started(&n.holder))
        {
            let theirs = plan.path_to(&need.on);
            let common = mine.iter().zip(&theirs).take_while(|(a, b)| a == b).count();
            // what it waits on is the task, or above it: not outside it
            if common >= theirs.len() || common >= mine.len() {
                continue;
            }
            let outside = theirs[common].clone();
            let group = groups
                .entry(self.order.get(&outside).copied().unwrap_or(usize::MAX))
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

    /// The leaf whose own write is on this node (a number is no help where the plan has a step at place 0).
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

    /// The likes plan of `build/01` §4. `creation`: the leaf TK5 would add for `blog/store/likes.py`, in a step at place 0. `states`: for 1.1, 1.2, 1.3, 2.1, 2.2.
    fn likes(creation: bool, states: [&str; 5]) -> Rows {
        let mut r = Rows::new();
        let top = r.top("Add likes");
        if creation {
            let step = r.step0(&top);
            r.leaf(
                &step,
                "todo",
                &[T::creates_file(
                    "blog/store/likes.py",
                    "where likes are kept; the only file that knows the table",
                )],
            );
        }
        let store = r.group(&top, "Store likes");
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
        let like_post = r.leaf(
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
        r.ripple(
            &like_post,
            "with",
            states[3],
            &[T::adds("blog/api/app.py::create_app", "register the likes router").tie("list")],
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
    fn the_likes_plan_has_seven_ghosts_and_one_file_implied_once_with_two_leaves_in_it() {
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
        let unmade = c.tree().unmade();
        assert_eq!(unmade.len(), 1);
        assert_eq!(unmade[0].0, a("blog/store/likes.py"));
        assert_eq!(
            unmade[0]
                .2
                .iter()
                .map(|t| plan.number(t).unwrap())
                .collect::<Vec<_>>(),
            vec!["1.2", "1.3"]
        );
        assert_eq!(c.refusals(), &[], "the plan is right");
        // every read of the plan has a why the check lets through; every write has the description of its leaf, and no why
        for id in plan.depth_first() {
            // a ripple's node keeps its why until FR2
            let in_ripple = plan.task(&id).is_some_and(|n| n.file.is_ripple());
            for t in plan.touches(&id) {
                if t.role == Role::Reads || in_ripple {
                    assert_eq!(
                        why::check(t.why.as_deref(), t.role, &t.node),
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
    fn in_the_likes_plan_what_is_read_is_waited_for_and_what_is_written_into_a_new_file_is_in_order()
     {
        let plan = likes(false, ["todo"; 5]).plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        // the file has no leaf: 1.2 and 1.3 wait for what they read, and the second is after the first (two creations in one new file)
        assert_eq!(needs_of(&plan, &c, "1.1"), vec![]);
        assert_eq!(
            needs_of(&plan, &c, "1.2"),
            pairs(&[("1.1", NeedKind::Ghost)])
        );
        assert_eq!(
            needs_of(&plan, &c, "1.3"),
            pairs(&[("1.1", NeedKind::Ghost), ("1.2", NeedKind::Order)])
        );
        assert_eq!(
            needs_of(&plan, &c, "2.1"),
            pairs(&[("1.2", NeedKind::Ghost)])
        );
        assert_eq!(
            needs_of(&plan, &c, "2.2"),
            pairs(&[("1.3", NeedKind::Ghost)])
        );
        // the ripple of 2.1 adds to a function that is there: nothing more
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
            "each creation in a file adds to it, ghost or not; the ripple's adds is a touch of its own"
        );
    }

    #[test]
    fn with_a_creation_leaf_1_2_and_1_3_wait_for_it_2_1_needs_1_2_and_2_2_needs_1_3() {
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
        assert!(c.tree().unmade().is_empty(), "the file has its leaf now");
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
        // and between them, three writes into one new file: each after the one before
        let o = |number: &str| needs_kind(&plan, &c, number, NeedKind::Order);
        assert_eq!(o("4"), vec!["1", "2", "3"]);
        assert_eq!(o("5"), vec!["1", "2", "3", "4"]);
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
    fn with_no_leaf_for_the_file_the_functions_wait_for_the_folders_leaf_and_the_file_is_unmade() {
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
            c.tree().unmade().len(),
            1,
            "the file is implied: TK5 gives it a leaf"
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
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Order)]));
        assert_eq!(
            c.tree().unmade().len(),
            1,
            "two leaves write into one new file"
        );
    }

    // ---- order inside a unit

    /// A plan of one unit: the touches of its leaves, one leaf each.
    fn unit_of(touches: Vec<Vec<T>>) -> Rows {
        let mut r = Rows::new();
        let top = r.top("One unit");
        for t in touches {
            r.leaf(&top, "todo", &t);
        }
        r
    }

    #[test]
    fn two_leaves_on_post_the_later_needs_the_earlier() {
        let plan = unit_of(vec![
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
        assert_eq!(needs_of(&plan, &c, "1"), vec![]);
        assert_eq!(
            needs_of(&plan, &c, "2"),
            pairs(&[("1", NeedKind::Order)]),
            "two adds to one node: the later after the earlier"
        );
        assert_eq!(
            needs_of(&plan, &c, "3"),
            pairs(&[("1", NeedKind::Order), ("2", NeedKind::Order)])
        );
        assert_eq!(
            (shown(&plan, &c, "1"), shown(&plan, &c, "2")),
            (Shown::Ready, Shown::Waiting)
        );
    }

    #[test]
    fn a_leaf_on_a_function_and_a_later_leaf_on_its_file_the_same() {
        let plan = unit_of(vec![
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
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Order)]));
        // and the other way round: the file first, then the function in it
        let plan = unit_of(vec![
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
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Order)]));
    }

    #[test]
    fn two_functions_of_one_file_have_no_order_and_neither_does_an_adds_on_the_file_and_a_function_in_it()
     {
        let plan = unit_of(vec![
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
        assert_eq!(
            c.needs(),
            &[],
            "two weak marks never meet, and an adds on a file takes nothing from the functions in it"
        );
    }

    #[test]
    fn two_leaves_of_different_units_on_one_node_have_no_need_that_is_a_flag() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let u1 = r.unit(&top, "likes");
        let u2 = r.unit(&top, "rename");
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
            (shown(&plan, &c, "1.1"), shown(&plan, &c, "2.1")),
            (Shown::Ready, Shown::Ready)
        );
    }

    #[test]
    fn a_creation_in_a_file_that_exists_is_an_implied_adds_kept_and_an_order_like_two_writes_on_one_node()
     {
        let plan = unit_of(vec![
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
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Order)]));
        assert_eq!(
            needs_of(&plan, &c, "3"),
            vec![],
            "an adds on a file does not meet a function in it"
        );
        assert_eq!(needs_of(&plan, &c, "4"), vec![]);
    }

    #[test]
    fn a_method_adds_to_its_class_and_to_its_file() {
        let plan = unit_of(vec![vec![T::creates(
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

    // ---- typed needs, and loops

    #[test]
    fn a_typed_need_is_a_need_and_is_met_when_the_leaf_is_in_review() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let u1 = r.unit(&top, "likes");
        let u2 = r.unit(&top, "rename");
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
        let u1 = r2.unit(&top, "likes");
        let u2 = r2.unit(&top, "rename");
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
        assert!(
            !loops[0].fix.contains("one leaf"),
            "a loop that is not of removals keeps the general fix: {}",
            loops[0].fix
        );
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

    // ---- removing

    /// The four lines of `model/01` §3: the caller, the function, the file, the folder. `order` is the order the plan gives them in.
    fn four_lines(order: [usize; 4]) -> Rows {
        let mut r = Rows::new();
        let top = r.top("Drop the old counter");
        let lines: [Vec<T>; 4] = [
            // the caller's leaf is a `changes` and nothing else: it names the removed function in its text, and that is all that ties them
            vec![T::changes(
                "blog/api/posts.py::create_post",
                "stop calling the old counter",
            )],
            vec![T::removes(
                "blog/legacy/counts.py::old_count",
                "nothing calls it any more",
            )],
            vec![T::removes("blog/legacy/counts.py", "the file is empty now")],
            vec![T::removes("blog/legacy", "the folder is empty now")],
        ];
        let mut lines: Vec<Option<Vec<T>>> = lines.into_iter().map(Some).collect();
        for i in order {
            r.leaf(&top, "todo", &lines[i].take().expect("each once"));
        }
        r
    }

    /// The order the needs allow, by Kahn's: the leaves with nothing left to wait for, in the order of the plan.
    fn sequence(plan: &Plan, c: &Computed) -> Vec<String> {
        let mut left: Vec<TaskId> = plan.leaf_ids();
        let mut out = Vec::new();
        while !left.is_empty() {
            let at = left
                .iter()
                .position(|t| c.needs_of(t).all(|need| !left.contains(&need.on)))
                .expect("no loop");
            let t = left.remove(at);
            out.push(plan.touches(&t)[0].node.to_string());
        }
        out
    }

    #[test]
    fn the_four_lines_come_out_callers_function_file_folder_whatever_order_the_plan_had_the_last_three_in()
     {
        let code = ListCode::parse(
            "blog/legacy/counts.py::old_count | def old_count(): return 0\nblog/legacy/counts.py::new_count\nblog/api/posts.py::create_post | total = old_count()",
        );
        let want = vec![
            "blog/api/posts.py::create_post",
            "blog/legacy/counts.py::old_count",
            "blog/legacy/counts.py",
            "blog/legacy",
        ];
        // the caller first, then the other three in every order
        for order in [
            [0, 1, 2, 3],
            [0, 1, 3, 2],
            [0, 2, 1, 3],
            [0, 2, 3, 1],
            [0, 3, 1, 2],
            [0, 3, 2, 1],
        ] {
            let plan = four_lines(order).plan();
            let c = compute(&plan, &code);
            assert_eq!(
                c.refusals(),
                &[],
                "{order:?}: only the three removals moved"
            );
            assert_eq!(sequence(&plan, &c), want, "{order:?}");
            // the caller's leaf has no read, and is waited for by the removal of the function, and (TK3c) by the removals of the file and of the folder,
            // which hold the function: a need of its own kind each
            let caller = plan.leaf_ids()[0].clone();
            assert_eq!(
                plan.touches(&caller).len(),
                1,
                "{order:?}: a `changes` only"
            );
            let mut waits: Vec<String> = c
                .needs()
                .iter()
                .filter(|n| n.on == caller)
                .map(|n| {
                    assert_eq!(n.kind, NeedKind::Removal);
                    plan.touches(&n.holder)[0].node.to_string()
                })
                .collect();
            waits.sort();
            assert_eq!(
                waits,
                vec![
                    "blog/legacy",
                    "blog/legacy/counts.py",
                    "blog/legacy/counts.py::old_count"
                ],
                "{order:?}: the three removals wait for the caller"
            );
        }
    }

    /// A removal named by its callers, in a unit: the removal leaf, the leaves around it.
    fn removal_with(leaves: Vec<Vec<T>>, code: &str) -> (Plan, ListCode) {
        (unit_of(leaves).plan(), ListCode::parse(code))
    }

    #[test]
    fn a_removal_waits_for_a_leaf_whose_write_is_on_a_node_that_names_it() {
        let (plan, code) = removal_with(
            vec![
                vec![T::removes(
                    "blog/legacy/counts.py::old_count",
                    "nothing calls it",
                )],
                vec![T::changes(
                    "blog/api/posts.py::create_post",
                    "stop calling it",
                )],
                vec![T::changes("blog/feed.py::rank_posts", "rank by the newest")],
            ],
            "blog/legacy/counts.py::old_count | def old_count(): return 0\nblog/api/posts.py::create_post | n = old_count()\nblog/feed.py::rank_posts | sorted(posts)",
        );
        let c = compute(&plan, &code);
        // the plan has the removal first: it waits all the same, and the plan is refused with both numbers
        assert_eq!(needs_of(&plan, &c, "1"), pairs(&[("2", NeedKind::Removal)]));
        assert_eq!(
            needs_of(&plan, &c, "3"),
            vec![],
            "a node that does not name it is no wait"
        );
        assert_eq!(c.refusals().len(), 1, "{:?}", c.refusals());
        assert_eq!(c.refusals()[0].kind, RefusalKind::RemovedBefore);
        assert!(
            c.refusals()[0]
                .why
                .starts_with("2 changes `blog/api/posts.py::create_post`, which names")
                && c.refusals()[0].why.contains("which 1 removes before it"),
            "{}",
            c.refusals()[0].why
        );
        // the caller first: the same wait, and no refusal
        let (plan, code) = removal_with(
            vec![
                vec![T::changes(
                    "blog/api/posts.py::create_post",
                    "stop calling it",
                )],
                vec![T::removes(
                    "blog/legacy/counts.py::old_count",
                    "nothing calls it",
                )],
            ],
            "blog/legacy/counts.py::old_count | def old_count(): return 0\nblog/api/posts.py::create_post | n = old_count()",
        );
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Removal)]));
        assert_eq!(c.refusals(), &[]);
    }

    #[test]
    fn a_removal_does_not_wait_for_its_own_ripple_or_for_a_read_of_a_node_that_names_it() {
        let code = ListCode::parse(
            "blog/legacy/counts.py::old_count | def old_count(): return 0\nblog/api/posts.py::create_post | n = old_count()",
        );
        for mode in ["with", "after"] {
            let mut r = Rows::new();
            let top = r.top("Drop it");
            let leaf = r.leaf(
                &top,
                "todo",
                &[T::removes(
                    "blog/legacy/counts.py::old_count",
                    "nothing needs it any more",
                )],
            );
            r.ripple(
                &leaf,
                mode,
                "todo",
                &[T::changes(
                    "blog/api/posts.py::create_post",
                    "stop calling the old counter",
                )
                .tie("caller")],
            );
            let plan = r.plan();
            let c = compute(&plan, &code);
            let removal = plan.leaf_ids()[0].clone();
            assert_eq!(
                c.needs_of(&removal)
                    .filter(|n| n.kind == NeedKind::Removal)
                    .count(),
                0,
                "{mode}: a removal does not wait for its own ripple"
            );
            // an `after` ripple waits for its leaf, and that is refused by its own rule: no loop on top of it
            let loops = c
                .refusals()
                .iter()
                .filter(|x| x.kind == RefusalKind::Loop)
                .count();
            assert_eq!(loops, 0, "{mode}: {:?}", c.refusals());
        }
        // a read of a node that names it is not a write: no wait
        let (plan, code) = removal_with(
            vec![
                vec![T::removes(
                    "blog/legacy/counts.py::old_count",
                    "nothing calls it",
                )],
                vec![T::reads(
                    "blog/api/posts.py::create_post",
                    "the shape of the caller",
                )],
            ],
            "blog/legacy/counts.py::old_count | def old_count(): return 0\nblog/api/posts.py::create_post | n = old_count()",
        );
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "1"), vec![]);
    }

    #[test]
    fn a_node_of_the_same_name_adds_a_wait_and_that_is_accepted() {
        // `named_in` is by name: `blog/other.py::helper` has an `old_count` of its own, a variable, and the removal waits for the leaf that changes it
        let (plan, code) = removal_with(
            vec![
                vec![T::changes("blog/other.py::helper", "use the new total")],
                vec![T::removes(
                    "blog/legacy/counts.py::old_count",
                    "nothing calls it",
                )],
            ],
            "blog/legacy/counts.py::old_count | def old_count(): return 0\nblog/other.py::helper | old_count = 3",
        );
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Removal)]));
        assert_eq!(c.refusals(), &[]);
    }

    #[test]
    fn a_removal_waits_for_a_leaf_that_changes_a_class_or_a_file_holding_a_node_that_names_it_and_not_for_another_unit()
     {
        let (plan, code) = removal_with(
            vec![
                vec![T::changes(
                    "blog/api/posts.py",
                    "move the handlers to one style",
                )],
                vec![T::removes(
                    "blog/legacy/counts.py::old_count",
                    "nothing calls it",
                )],
            ],
            "blog/legacy/counts.py::old_count | def old_count(): return 0\nblog/api/posts.py::create_post | n = old_count()",
        );
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Removal)]));
        // a file with the function in it, changed as a whole by a leaf: not a caller of itself
        let (plan, code) = removal_with(
            vec![
                vec![T::changes("blog/legacy/counts.py", "tidy the file")],
                vec![T::removes(
                    "blog/legacy/counts.py::old_count",
                    "nothing calls it",
                )],
            ],
            "blog/legacy/counts.py::old_count | def old_count(): return 0",
        );
        let c = compute(&plan, &code);
        // the order of `pair` for a change of the file and a removal inside it, and no second need from this rule
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Order)]));
        // a caller in another unit: no wait (that is a flag, TK14)
        let mut r = Rows::new();
        let top = r.top("Two units");
        let one = r.unit(&top, "drop it");
        let two = r.unit(&top, "keep calling it");
        r.leaf(
            &one,
            "todo",
            &[T::removes(
                "blog/legacy/counts.py::old_count",
                "nothing calls it",
            )],
        );
        r.leaf(
            &two,
            "todo",
            &[T::changes(
                "blog/api/posts.py::create_post",
                "call it twice",
            )],
        );
        let plan = r.plan();
        let code = ListCode::parse(
            "blog/legacy/counts.py::old_count | def old_count(): return 0\nblog/api/posts.py::create_post | n = old_count()",
        );
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
    }

    #[test]
    fn a_removal_waits_for_every_leaf_of_its_unit_that_reads_or_changes_the_node() {
        let code = ListCode::parse(
            "blog/legacy/counts.py::old_count\nblog/feed.py::rank_posts\nblog/api/posts.py::create_post",
        );
        let plan = unit_of(vec![
            vec![T::changes(
                "blog/legacy/counts.py::old_count",
                "count only the posts that are shown",
            )],
            vec![T::reads(
                "blog/legacy/counts.py::old_count",
                "the shape of what it returns",
            )],
            vec![T::removes(
                "blog/legacy/counts.py::old_count",
                "nothing needs it after the two above",
            )],
            vec![T::changes(
                "blog/feed.py::rank_posts",
                "rank by likes, the newest first",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(
            needs_of(&plan, &c, "3"),
            pairs(&[("1", NeedKind::Removal), ("2", NeedKind::Removal)])
        );
        assert_eq!(c.refusals(), &[]);
        assert_eq!(c.warnings(), &[]);
        assert_eq!(
            needs_of(&plan, &c, "4"),
            vec![],
            "an unrelated leaf is not held"
        );
    }

    #[test]
    fn a_leaf_that_changes_what_an_earlier_leaf_removes_is_refused_with_both_numbers() {
        let code =
            ListCode::parse("blog/legacy/counts.py::old_count\nblog/legacy/counts.py::hello");
        let plan = unit_of(vec![
            vec![T::changes(
                "blog/legacy/counts.py::other",
                "keep the thing that is not removed",
            )],
            vec![T::removes(
                "blog/legacy/counts.py::hello",
                "it said hello, and nothing else",
            )],
            vec![T::changes(
                "blog/legacy/counts.py::hello",
                "say hello in the language of the user",
            )],
            vec![T::reads(
                "blog/legacy/counts.py::hello",
                "how it greets, to copy the greeting",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        let got: Vec<&str> = c
            .refusals()
            .iter()
            .filter(|x| x.kind == RefusalKind::RemovedBefore)
            .map(|x| x.why.as_str())
            .collect();
        assert_eq!(
            got,
            vec![
                "3 changes `blog/legacy/counts.py::hello`, which 2 removes before it",
                "4 reads `blog/legacy/counts.py::hello`, which 2 removes before it",
            ]
        );
        assert!(
            c.refusals()[0].fix.contains("vnoc task move 3 --before 2")
                && c.refusals()[0].fix.contains("vnoc task move 2 --after 3"),
            "both moves: {}",
            c.refusals()[0].fix
        );
        assert_eq!(c.refusals()[0].tasks, vec![n(&plan, "3"), n(&plan, "2")]);
        // check_order is the same list
        assert_eq!(check_order(&plan, &code).len(), 2);
    }

    #[test]
    fn a_leaf_that_changes_a_function_in_a_file_a_later_leaf_removes_is_a_warning_naming_both() {
        let code = ListCode::parse("blog/legacy/counts.py::old_count");
        let plan = unit_of(vec![
            vec![T::changes(
                "blog/legacy/counts.py::old_count",
                "count only the posts that are shown",
            )],
            vec![T::reads(
                "blog/legacy/counts.py::old_count",
                "the shape of what it returns",
            )],
            vec![T::removes(
                "blog/legacy/counts.py",
                "the whole file goes with the feature",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(
            c.refusals(),
            &[],
            "before the removal: a warning, not a refusal"
        );
        assert_eq!(
            c.warnings().len(),
            1,
            "a read before the removal is the usual order and is not warned about"
        );
        assert_eq!(c.warnings()[0].tasks, vec![n(&plan, "1"), n(&plan, "3")]);
        assert!(
            c.warnings()[0].why.starts_with("1 changes `blog/legacy/counts.py::old_count`, inside `blog/legacy/counts.py`, which 3 removes after it"),
            "{}",
            c.warnings()[0].why
        );
        // the removal is last
        assert_eq!(
            needs_of(&plan, &c, "3"),
            pairs(&[("1", NeedKind::Removal), ("2", NeedKind::Removal)])
        );
        // after it, the same leaf is a refusal
        let plan = unit_of(vec![
            vec![T::removes(
                "blog/legacy/counts.py",
                "the whole file goes with the feature",
            )],
            vec![T::changes(
                "blog/legacy/counts.py::old_count",
                "count only the posts that are shown",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(c.refusals().len(), 1);
        assert_eq!(c.refusals()[0].kind, RefusalKind::RemovedBefore);
        assert!(
            c.refusals()[0]
                .why
                .contains("inside `blog/legacy/counts.py`")
                && c.refusals()[0].why.contains("removes before it")
        );
    }

    #[test]
    fn anything_under_a_folder_and_a_removal_of_the_folder_are_in_order_the_removal_last() {
        let code = ListCode::parse("blog/legacy/counts.py::old_count\nblog/legacy/more.py::g");
        let plan = unit_of(vec![
            vec![T::removes("blog/legacy", "the old counters are all gone")],
            vec![T::reads(
                "blog/legacy/more.py::g",
                "what it returns, to move it first",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(
            needs_of(&plan, &c, "1"),
            pairs(&[("2", NeedKind::Removal)]),
            "the removal waits, though the plan had it first"
        );
        assert_eq!(
            c.refusals().len(),
            1,
            "and the plan's order is refused, with both numbers"
        );
        assert!(c.refusals()[0].why.starts_with("2 reads"));
    }

    #[test]
    fn the_ripple_of_a_removal_must_be_with() {
        let code = ListCode::parse(
            "blog/legacy/counts.py::old_count\nblog/api/posts.py::create_post | n = old_count()",
        );
        let build = |mode: &str| {
            let mut r = Rows::new();
            let top = r.top("Drop it");
            let leaf = r.leaf(
                &top,
                "todo",
                &[T::removes(
                    "blog/legacy/counts.py::old_count",
                    "nothing needs it any more",
                )],
            );
            r.ripple(
                &leaf,
                mode,
                "todo",
                &[T::changes(
                    "blog/api/posts.py::create_post",
                    "stop calling the old counter",
                )
                .tie("caller")],
            );
            r.plan()
        };
        let plan = build("after");
        let c = compute(&plan, &code);
        assert_eq!(c.refusals().len(), 1);
        assert_eq!(c.refusals()[0].kind, RefusalKind::RemovalRipple);
        assert!(
            c.refusals()[0].why.contains("`after`"),
            "{}",
            c.refusals()[0].why
        );
        assert_eq!(check_order(&plan, &code).len(), 1);
        let plan = build("with");
        assert_eq!(compute(&plan, &code).refusals(), &[]);
    }

    // ---- removing a file or a folder: it waits for the callers of what is in it

    /// The code of `blog/text.py` and its caller, and of a folder `blog/legacy` with two files, and the callers of both.
    const TEXT: &str = "blog/text.py::clean_text | def clean_text(s): return strip_marks(s)\n\
         blog/text.py::strip_marks | def strip_marks(s): return s\n\
         blog/api/posts.py::create_post | body = clean_text(body)\n\
         blog/feed.py::rank_posts | sorted(posts)";

    #[test]
    fn a_file_that_is_removed_waits_for_the_leaf_that_changes_a_caller_of_what_is_in_it() {
        let (plan, code) = removal_with(
            vec![
                vec![T::changes(
                    "blog/api/posts.py::create_post",
                    "stop calling clean_text",
                )],
                vec![T::removes(
                    "blog/text.py",
                    "nothing cleans the text here now",
                )],
            ],
            TEXT,
        );
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Removal)]));
        assert_eq!(c.refusals(), &[], "the caller first: no refusal");
        assert_eq!(c.needs()[0].nodes, vec![a("blog/text.py")]);
        // the file removed first: the same wait, and the plan is refused with both numbers and both moves
        let (plan, code) = removal_with(
            vec![
                vec![T::removes(
                    "blog/text.py",
                    "nothing cleans the text here now",
                )],
                vec![T::changes(
                    "blog/api/posts.py::create_post",
                    "stop calling clean_text",
                )],
            ],
            TEXT,
        );
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "1"), pairs(&[("2", NeedKind::Removal)]));
        assert_eq!(c.refusals().len(), 1, "{:?}", c.refusals());
        let r = &c.refusals()[0];
        assert_eq!(r.kind, RefusalKind::RemovedBefore);
        assert_eq!(r.tasks, vec![n(&plan, "2"), n(&plan, "1")]);
        assert_eq!(
            r.why,
            "2 changes `blog/api/posts.py::create_post`, which names `blog/text.py::clean_text`, in `blog/text.py`, which 1 removes before it"
        );
        assert!(
            r.fix
                .contains("the caller before the removal (`vnoc task move 2 --before 1`)"),
            "{}",
            r.fix
        );
        assert!(
            r.fix
                .contains("the removal after the caller (`vnoc task move 1 --after 2`)"),
            "{}",
            r.fix
        );
        // a leaf whose node does not name what is in the file is no caller
        let (plan, code) = removal_with(
            vec![
                vec![T::changes("blog/feed.py::rank_posts", "rank by the newest")],
                vec![T::removes(
                    "blog/text.py",
                    "nothing cleans the text here now",
                )],
            ],
            TEXT,
        );
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
        assert_eq!(c.refusals(), &[]);
    }

    #[test]
    fn a_folder_that_is_removed_waits_for_the_callers_of_every_file_in_it() {
        let code_text = "blog/legacy/counts.py::old_count | def old_count(): return 0\n\
             blog/legacy/more.py::more | def more(): return old_count() + 1\n\
             blog/legacy/more.py::other | def other(): return 2\n\
             blog/api/posts.py::create_post | n = old_count()\n\
             blog/feed.py::build_feed | m = other()\n\
             blog/feed.py::rank_posts | sorted(posts)";
        let (plan, code) = removal_with(
            vec![
                vec![T::changes("blog/api/posts.py", "stop counting")],
                vec![T::changes("blog/feed.py::build_feed", "stop using other")],
                vec![T::changes("blog/feed.py::rank_posts", "rank by the newest")],
                vec![T::removes("blog/legacy", "the old counters are all gone")],
            ],
            code_text,
        );
        let c = compute(&plan, &code);
        assert_eq!(
            needs_of(&plan, &c, "4"),
            pairs(&[("1", NeedKind::Removal), ("2", NeedKind::Removal)]),
            "a leaf on the file that holds a caller, and one on the caller itself; not the one that names nothing"
        );
        assert_eq!(c.refusals(), &[]);
        // the folder removed first: both callers placed after it are refused, each with both moves
        let (plan, code) = removal_with(
            vec![
                vec![T::removes("blog/legacy", "the old counters are all gone")],
                vec![T::changes(
                    "blog/api/posts.py::create_post",
                    "stop counting",
                )],
                vec![T::changes("blog/feed.py::build_feed", "stop using other")],
            ],
            code_text,
        );
        let c = compute(&plan, &code);
        assert_eq!(c.refusals().len(), 2, "{:?}", c.refusals());
        assert!(c.refusals()[0].why.contains("which names `blog/legacy/counts.py::old_count`, in `blog/legacy`, which 1 removes before it"));
        assert!(
            c.refusals()[1]
                .why
                .contains("which names `blog/legacy/more.py::other`, in `blog/legacy`")
        );
        assert!(
            c.refusals()[1].fix.contains("vnoc task move 3 --before 1")
                && c.refusals()[1].fix.contains("vnoc task move 1 --after 3")
        );
    }

    #[test]
    fn a_removed_file_that_nothing_names_and_a_node_in_it_that_names_another_in_it_make_no_wait() {
        // `clean_text` is named in `create_post`, and `strip_marks` in `clean_text`, which goes with the file: only the first is a caller. Here the first
        // is not in the plan, and the second is not a caller at all
        let (plan, code) = removal_with(
            vec![
                vec![T::changes("blog/feed.py::rank_posts", "rank by the newest")],
                vec![T::removes(
                    "blog/text.py",
                    "nothing cleans the text here now",
                )],
            ],
            TEXT,
        );
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
        assert_eq!(c.refusals(), &[]);
        assert_eq!(c.warnings(), &[]);
        // a file that nothing names at all
        let (plan, code) = removal_with(
            vec![
                vec![T::changes("blog/api/posts.py::create_post", "call it")],
                vec![T::removes("blog/lonely.py", "it is not used")],
            ],
            "blog/lonely.py::alone | def alone(): return strip_marks(1)\n\
             blog/lonely.py::strip_marks | def strip_marks(x): return x\n\
             blog/api/posts.py::create_post | body = 1",
        );
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
        assert_eq!(c.refusals(), &[]);
        // a file with no function or class in it, or one no driver reads: nothing to name
        let (plan, code) = removal_with(
            vec![
                vec![T::changes("blog/api/posts.py::create_post", "call it")],
                vec![T::removes("blog/notes.md", "it is old")],
            ],
            "blog/notes.md\nblog/api/posts.py::create_post | body = notes",
        );
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
    }

    #[test]
    fn two_removals_whose_nodes_name_each_other_are_a_loop_with_its_fix_and_no_other_refusal() {
        // the functions: `f` calls `g` and `g` calls `f`
        let functions = "blog/a.py::f | def f(): return g()\nblog/b.py::g | def g(): return f()";
        // the files: the same, one level up
        let files = "blog/a.py::f | def f(): return g()\nblog/b.py::g | def g(): return f()";
        for (first, second, code) in [
            ("blog/a.py::f", "blog/b.py::g", functions),
            ("blog/a.py", "blog/b.py", files),
        ] {
            let (plan, code) = removal_with(
                vec![
                    vec![T::removes(first, "gone with the feature")],
                    vec![T::removes(second, "gone with the feature")],
                ],
                code,
            );
            let c = compute(&plan, &code);
            assert_eq!(c.refusals().len(), 1, "{first}: {:?}", c.refusals());
            let r = &c.refusals()[0];
            assert_eq!(r.kind, RefusalKind::Loop, "{first}");
            assert_eq!(r.why, "a loop of needs: 1 → 2 → 1");
            assert!(
                r.fix.contains("one leaf") && r.fix.contains("the other's ripple (`with`)"),
                "{}",
                r.fix
            );
            // the fix, the first way: both removals in one leaf
            let (plan, code) = removal_with(
                vec![vec![
                    T::removes(first, "gone with the feature"),
                    T::removes(second, "gone with the feature"),
                ]],
                if first.ends_with("::f") {
                    functions
                } else {
                    files
                },
            );
            let c = compute(&plan, &code);
            assert_eq!(c.needs(), &[], "{first}: one leaf");
            assert_eq!(c.refusals(), &[], "{first}: one leaf");
            // the second way: one in the other's ripple, `with`
            let mut rows = Rows::new();
            let top = rows.top("Drop both");
            let leaf = rows.leaf(&top, "todo", &[T::removes(first, "gone with the feature")]);
            rows.ripple(
                &leaf,
                "with",
                "todo",
                &[T::removes(second, "gone with it").tie("caller")],
            );
            let plan = rows.plan();
            let code = ListCode::parse(if first.ends_with("::f") {
                functions
            } else {
                files
            });
            let c = compute(&plan, &code);
            assert_eq!(c.refusals(), &[], "{first}: a `with` ripple");
        }
        // three removals in a ring are the same loop
        let (plan, code) = removal_with(
            vec![
                vec![T::removes("blog/a.py::f", "gone")],
                vec![T::removes("blog/b.py::g", "gone")],
                vec![T::removes("blog/c.py::h", "gone")],
            ],
            "blog/a.py::f | def f(): return g()\nblog/b.py::g | def g(): return h()\nblog/c.py::h | def h(): return f()",
        );
        let c = compute(&plan, &code);
        assert_eq!(c.refusals().len(), 1, "{:?}", c.refusals());
        assert_eq!(c.refusals()[0].kind, RefusalKind::Loop);
        assert!(c.refusals()[0].fix.contains("one leaf"));
    }

    // ---- which names are searched: the top-level ones; a method is left to the check

    /// Miniblog's code, as the tests of TK3d need it: the files of the fixture, and a node's text cut from them.
    const MEMORY_PY: &str = include_str!("../../tests/fixtures/miniblog/blog/store/memory.py");
    const APP_PY: &str = include_str!("../../tests/fixtures/miniblog/blog/api/app.py");
    const API_POSTS_PY: &str = include_str!("../../tests/fixtures/miniblog/blog/api/posts.py");
    const STORE_POSTS_PY: &str = include_str!("../../tests/fixtures/miniblog/blog/store/posts.py");
    const POST_PY: &str = include_str!("../../tests/fixtures/miniblog/blog/models/post.py");
    const API_TS: &str = include_str!("../../tests/fixtures/miniblog/web/api.ts");

    /// The text of the def whose first line starts with `header`: down to the last line that is indented deeper than it (and a closing `}` at its
    /// own indent), as the driver's range does.
    fn def_text(file: &str, header: &str) -> String {
        let indent = |l: &str| l.len() - l.trim_start().len();
        let lines: Vec<&str> = file.lines().collect();
        let first = lines
            .iter()
            .position(|l| l.trim_start().starts_with(header))
            .unwrap_or_else(|| panic!("no `{header}` in the file"));
        let at = indent(lines[first]);
        let mut last = first;
        for (i, l) in lines.iter().enumerate().skip(first + 1) {
            if l.trim().is_empty() {
                continue;
            }
            if indent(l) > at || (indent(l) == at && l.trim_start().starts_with('}')) {
                last = i;
            } else {
                break;
            }
        }
        lines[first..=last].join("\n")
    }

    /// A `Code` of a list of addresses, each with the text it has in the fixture: more than one line, which `ListCode::parse` cannot hold.
    struct Real {
        list: ListCode,
        texts: BTreeMap<Address, String>,
    }

    impl Real {
        fn new(nodes: &[(&str, String)]) -> Real {
            let addresses: Vec<&str> = nodes.iter().map(|(a, _)| *a).collect();
            Real {
                list: ListCode::parse(&addresses.join("\n")),
                texts: nodes
                    .iter()
                    .map(|(a, t)| (super::tests::a(a), t.clone()))
                    .collect(),
            }
        }
    }

    impl Code for Real {
        fn find(
            &self,
            address: &Address,
            id: Option<&vnoc_domain::NodeId>,
        ) -> super::super::code::Found {
            self.list.find(address, id)
        }
        fn text(&self, address: &Address) -> Option<String> {
            self.texts.get(address).cloned()
        }
        fn named_in(&self, name: &str) -> Vec<Address> {
            let Some(re) = super::super::code::whole_word(name) else {
                return Vec::new();
            };
            self.texts
                .iter()
                .filter(|(_, t)| re.is_match(t))
                .map(|(a, _)| a.clone())
                .collect()
        }
        fn nodes_in(&self, address: &Address) -> Vec<Address> {
            self.list.nodes_in(address)
        }
        fn nodes_named(&self, name: &str) -> Vec<Address> {
            self.list.nodes_named(name)
        }
    }

    /// The nodes of Miniblog that the names `MemoryStore`, `get` and `__init__` are in, each with its text.
    fn miniblog_names() -> Real {
        Real::new(&[
            (
                "blog/store/memory.py::MemoryStore",
                def_text(MEMORY_PY, "class MemoryStore"),
            ),
            (
                "blog/store/memory.py::MemoryStore.__init__",
                def_text(MEMORY_PY, "def __init__"),
            ),
            (
                "blog/store/memory.py::MemoryStore.put",
                def_text(MEMORY_PY, "def put"),
            ),
            (
                "blog/store/memory.py::MemoryStore.get",
                def_text(MEMORY_PY, "def get"),
            ),
            (
                "blog/store/memory.py::MemoryStore.all",
                def_text(MEMORY_PY, "def all"),
            ),
            (
                "blog/store/memory.py::MemoryStore.next_id",
                def_text(MEMORY_PY, "def next_id"),
            ),
            (
                "blog/api/app.py::create_app",
                def_text(APP_PY, "def create_app"),
            ),
            (
                "blog/api/posts.py::update_post",
                def_text(API_POSTS_PY, "def update_post"),
            ),
            (
                "blog/store/posts.py::get_post",
                def_text(STORE_POSTS_PY, "def get_post"),
            ),
            ("blog/models/post.py::Post", def_text(POST_PY, "class Post")),
            (
                "blog/models/post.py::Post.__init__",
                def_text(POST_PY, "def __init__"),
            ),
            (
                "web/api.ts::PostQuery",
                def_text(API_TS, "export class PostQuery"),
            ),
            ("web/api.ts::PostQuery.word", def_text(API_TS, "get word")),
            ("web/api.ts::PostQuery.word#2", def_text(API_TS, "set word")),
        ])
    }

    #[test]
    fn the_names_the_tests_rest_on_are_in_the_nodes_the_fixture_has_them_in() {
        let code = miniblog_names();
        let names = |name: &str| -> Vec<String> {
            code.named_in(name).iter().map(Address::to_string).collect()
        };
        assert!(names("MemoryStore").contains(&"blog/api/app.py::create_app".to_string()));
        // the words a method would be searched by, and where they are: `get` is in the callers' nodes and in a getter, `__init__` in `Post`
        let get = names("get");
        for n in [
            "blog/api/posts.py::update_post",
            "blog/store/posts.py::get_post",
            "web/api.ts::PostQuery.word",
            "blog/store/memory.py::MemoryStore.get",
        ] {
            assert!(get.contains(&n.to_string()), "{n} in {get:?}");
        }
        assert!(names("__init__").contains(&"blog/models/post.py::Post.__init__".to_string()));
    }

    #[test]
    fn a_removed_file_waits_for_the_callers_of_its_top_level_names_and_not_of_its_methods() {
        let code = miniblog_names();
        let plan = unit_of(vec![
            vec![T::changes(
                "blog/api/app.py::create_app",
                "no memory store by default",
            )],
            vec![T::changes(
                "blog/api/posts.py::update_post",
                "keep the old title when none",
            )],
            vec![T::changes("blog/models/post.py::Post", "a post has a slug")],
            vec![T::changes(
                "web/api.ts::PostQuery",
                "the word is lower-cased",
            )],
            vec![T::removes(
                "blog/store/memory.py",
                "the store is a database now",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        // `update_post` has `data.get`, `Post` has `super().__init__`, `PostQuery` has `get word()`: methods of `MemoryStore` by their bare names, not uses
        assert_eq!(needs_of(&plan, &c, "5"), pairs(&[("1", NeedKind::Removal)]));
        assert_eq!(c.refusals(), &[]);
        // the removal first: only the caller of `MemoryStore` is refused, with both moves
        let plan = unit_of(vec![
            vec![T::removes(
                "blog/store/memory.py",
                "the store is a database now",
            )],
            vec![T::changes(
                "blog/api/posts.py::update_post",
                "keep the old title when none",
            )],
            vec![T::changes(
                "blog/api/app.py::create_app",
                "no memory store by default",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "1"), pairs(&[("3", NeedKind::Removal)]));
        assert_eq!(c.refusals().len(), 1, "{:?}", c.refusals());
        assert_eq!(
            c.refusals()[0].why,
            "3 changes `blog/api/app.py::create_app`, which names `blog/store/memory.py::MemoryStore`, in `blog/store/memory.py`, which 1 removes before it"
        );
        assert!(
            c.refusals()[0].fix.contains("vnoc task move 3 --before 1")
                && c.refusals()[0].fix.contains("vnoc task move 1 --after 3")
        );
        // the folder that holds the file: the names at the top of every file in it
        let plan = unit_of(vec![
            vec![T::changes(
                "blog/api/posts.py::update_post",
                "keep the old title when none",
            )],
            vec![T::changes(
                "blog/api/app.py::create_app",
                "no memory store by default",
            )],
            vec![T::removes("blog/store", "the stores are a database now")],
        ])
        .plan();
        let c = compute(&plan, &code);
        // `update_post` calls `get_post`, a function at the top of `blog/store/posts.py`: a caller of the folder as well
        assert_eq!(
            needs_of(&plan, &c, "3"),
            pairs(&[("1", NeedKind::Removal), ("2", NeedKind::Removal)])
        );
        assert_eq!(c.refusals(), &[]);
    }

    #[test]
    fn a_removed_method_gives_no_caller_wait_and_no_caller_refusal_and_a_removed_class_is_searched_by_its_own_name()
     {
        let code = miniblog_names();
        // the method, removed first: its bare name is in `get_post` and `update_post`, and neither is a caller
        let plan = unit_of(vec![
            vec![T::removes(
                "blog/store/memory.py::MemoryStore.get",
                "records are read by the index",
            )],
            vec![T::changes(
                "blog/store/posts.py::get_post",
                "read by the index",
            )],
            vec![T::changes(
                "blog/api/posts.py::update_post",
                "keep the old title when none",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
        assert_eq!(c.refusals(), &[]);
        // a getter is a method too, and so is a nested function
        let plan = unit_of(vec![
            vec![T::removes(
                "web/api.ts::PostQuery.word",
                "the word is a field now",
            )],
            vec![T::changes(
                "blog/api/posts.py::update_post",
                "keep the old title when none",
            )],
        ])
        .plan();
        assert_eq!(compute(&plan, &code).needs(), &[]);
        let code = ListCode::parse(
            "blog/a.py::outer | def outer(): return inner()\nblog/a.py::outer.<locals>.inner | def inner(): return 1\nblog/b.py::g | inner()",
        );
        let plan = unit_of(vec![
            vec![T::removes("blog/a.py::outer.<locals>.inner", "inlined")],
            vec![T::changes("blog/b.py::g", "no call")],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!((c.needs(), c.refusals()), (&[][..], &[][..]));
        // the class alone: by its own name, and not by the names of its methods
        let code = miniblog_names();
        let plan = unit_of(vec![
            vec![T::changes(
                "blog/api/app.py::create_app",
                "no memory store by default",
            )],
            vec![T::changes(
                "blog/api/posts.py::update_post",
                "keep the old title when none",
            )],
            vec![T::removes(
                "blog/store/memory.py::MemoryStore",
                "the store is a database now",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "3"), pairs(&[("1", NeedKind::Removal)]));
    }

    #[test]
    fn a_reads_on_a_removed_method_still_makes_the_removal_wait_and_a_change_of_it_after_the_removal_is_refused_with_both_moves()
     {
        let code = miniblog_names();
        let get = "blog/store/memory.py::MemoryStore.get";
        let plan = unit_of(vec![
            vec![T::reads(get, "how it answers for an id that is not there")],
            vec![T::removes(get, "records are read by the index")],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(needs_of(&plan, &c, "2"), pairs(&[("1", NeedKind::Removal)]));
        assert_eq!(c.refusals(), &[]);
        // a leaf that changes the removed node itself, placed after its removal
        let plan = unit_of(vec![
            vec![T::removes(get, "records are read by the index")],
            vec![T::changes(get, "return a copy")],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(c.refusals().len(), 1, "{:?}", c.refusals());
        let r = &c.refusals()[0];
        assert_eq!(r.kind, RefusalKind::RemovedBefore);
        assert_eq!(
            r.why,
            "2 changes `blog/store/memory.py::MemoryStore.get`, which 1 removes before it"
        );
        assert!(
            r.fix
                .contains("the caller before the removal (`vnoc task move 2 --before 1`)")
                && r.fix
                    .contains("the removal after the caller (`vnoc task move 1 --after 2`)"),
            "{}",
            r.fix
        );
    }

    #[test]
    fn two_removals_of_one_node_in_a_unit_are_no_need_and_no_refusal() {
        let code = ListCode::parse("blog/legacy/counts.py::old_count");
        let plan = unit_of(vec![
            vec![T::removes(
                "blog/legacy/counts.py::old_count",
                "nothing needs it any more",
            )],
            vec![T::removes(
                "blog/legacy/counts.py::old_count",
                "the same, said again",
            )],
        ])
        .plan();
        let c = compute(&plan, &code);
        assert_eq!(c.needs(), &[]);
        assert_eq!(c.refusals(), &[]);
    }

    // ---- the whole plan

    #[test]
    fn a_draft_is_never_ready_and_never_waiting_and_three_leaves_waiting_on_it_are_not_ready() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let post = r.raw(
            Some(&top),
            None,
            "title = \"add post\"\nunit = true\nstate = \"draft\"\n",
            &[],
        );
        let comment = r.unit(&top, "add comment");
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
        let unit = plan.roots()[1].clone();
        (c.shown(&unit).unwrap(), c.counts(&unit), c.progress(&unit))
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
        let u1 = r.unit(&top, "add post");
        let u2 = r.unit(&top, "add comment");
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
    fn a_question_makes_no_ghost_and_no_order_and_a_finding_is_a_leaf_like_any() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        r.question(&top, "A1", "todo");
        let finding = r.raw(
            Some(&top),
            None,
            "title = \"is the feed slow\"\ntype = \"no-code\"\nstate = \"todo\"\ncloses = \"agent\"\n",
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
            "an agent closes a finding: it needs nobody"
        );
        // a need on a finding is met when it is passed, not when it is finished
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let finding = r.raw(
            Some(&top),
            None,
            "title = \"is the feed slow\"\ntype = \"no-code\"\nstate = \"review\"\ncloses = \"agent\"\n",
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
            post = r.raw(Some(&top), None, "title = \"add post\"\nunit = true\n", &[]);
        } else {
            post = r.raw(
                Some(&top),
                None,
                "title = \"add post\"\nunit = true\nstate = \"draft\"\n",
                &[],
            );
        }
        comment = r.raw(
            Some(&top),
            None,
            "title = \"add comment\"\nunit = true\n",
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
            vec![n(&plan, "1.3")],
            "1.3 and 1.2 write into one new file"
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
            2,
            "1.1 is ready, and so is 1.2; 1.3 follows 1.2 in the new file"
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
                .all(|n| matches!(n.kind, NeedKind::Ghost | NeedKind::Giver | NeedKind::Order))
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

    // ---- ripples

    #[test]
    fn a_with_ripple_is_worked_with_its_leaf_and_an_after_ripple_waits_for_it() {
        let code = miniblog();
        let build = |leaf_state: &str| {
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
            let with = r.leaf(
                &top,
                leaf_state,
                &[T::changes(
                    "blog/feed.py::rank_posts",
                    "rank by likes, the newest first",
                )],
            );
            let rip_with = r.ripple(
                &with,
                "with",
                leaf_state,
                &[T::changes("blog/likes.py::count_likes", "count in the same call").tie("user")],
            );
            let after = r.leaf(
                &top,
                leaf_state,
                &[T::changes(
                    "blog/text.py::clean_text",
                    "strip the markup before counting",
                )],
            );
            let rip_after = r.ripple(
                &after,
                "after",
                "todo",
                &[
                    T::changes("blog/api/posts.py::create_post", "pass the cleaned text on")
                        .tie("caller"),
                ],
            );
            (r.plan(), with, rip_with, after, rip_after)
        };
        let (plan, with, rip_with, after, rip_after) = build("todo");
        let c = compute(&plan, &code);
        // the ripple's node is a ghost's: its leaf waits for the giver, and the ripple shows its leaf's state
        assert!(
            c.needs_of(&with)
                .any(|n| plan.number(&n.on) == Some("1") && n.kind == NeedKind::Ghost),
            "the ripple changes a node that leaf 1 creates: its leaf waits"
        );
        assert!(
            c.needs_of(&with).all(|n| n.holder == with),
            "the needs of the ripple's touches are its leaf's"
        );
        assert_eq!(c.shown(&with), Some(Shown::Waiting));
        assert_eq!(
            c.shown(&rip_with),
            Some(Shown::Waiting),
            "a `with` ripple has its leaf's state"
        );
        assert_eq!(c.needs_of(&rip_with).count(), 0, "and no need of its own");
        // the after ripple is its own: it waits for its leaf
        assert_eq!(c.shown(&after), Some(Shown::Ready));
        assert_eq!(c.shown(&rip_after), Some(Shown::Waiting));
        assert_eq!(
            c.needs_of(&rip_after)
                .map(|n| (n.on.clone(), n.kind))
                .collect::<Vec<_>>(),
            vec![(after.clone(), NeedKind::After)]
        );
        assert_eq!(c.waited_for_by(&after), vec![rip_after.clone()]);
        // the leaf in review: the after ripple is ready
        let (plan, _, _, _, rip_after) = build("review");
        let c = compute(&plan, &code);
        assert_eq!(c.shown(&rip_after), Some(Shown::Ready));
        // ripples are not leaves of the work: the unit's counts are its leaves'
        let top = plan.roots()[0].clone();
        assert_eq!(c.counts(&top).leaves(), 3);
    }

    // ---- units

    #[test]
    fn a_task_above_units_is_never_ready_and_a_leaf_that_writes_under_no_unit_is_one_problem() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let unit = r.unit(&top, "add post");
        let inside = r.leaf(
            &unit,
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
        assert!(!c.is_ready(&top), "above units: nothing to take");
        assert!(c.is_ready(&unit), "a unit with a ready leaf");
        assert!(c.is_ready(&inside));
        assert!(
            !c.is_ready(&loose),
            "a leaf with no branch has nowhere to be worked"
        );
        let problems: Vec<&Refusal> = c
            .refusals()
            .iter()
            .filter(|x| x.kind == RefusalKind::NoUnit)
            .collect();
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].tasks, vec![loose.clone()]);
        assert_eq!(c.item(&top).unwrap().unit, None);
        assert_eq!(c.item(&inside).unwrap().unit, Some(unit.clone()));
        // the same plan with no mark anywhere: the top is the unit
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
        assert_eq!(c.item(&leaf).unwrap().unit, Some(top.clone()));
        assert!(c.is_ready(&top) && c.is_ready(&leaf));
    }

    #[test]
    fn a_need_across_two_units_is_a_need_and_no_order_is_made_between_them() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let u1 = r.unit(&top, "likes");
        let u2 = r.unit(&top, "feed");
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
            pairs(&[("2.1", NeedKind::Order)]),
            "inside the unit an order; across, only the need"
        );
        assert_eq!(c.waits_on(&plan, &u2).groups.len(), 1);
        assert_eq!(
            render(&plan, &c.waits_on(&plan, &u2)),
            "likes › 1.1 · 1 wait · 0 ready"
        );
    }

    // ---- due

    fn day(text: &str) -> Day {
        Day::parse(text).unwrap()
    }

    /// `Miniblog` › `Add likes` (a unit) › `1 Store likes` (a part) › a leaf and its ripple; the dates are set by the caller.
    fn dated() -> (Rows, TaskId, TaskId, TaskId, TaskId, TaskId) {
        let mut rows = Rows::new();
        let top = rows.top("Miniblog");
        let unit = rows.unit(&top, "Add likes");
        let part = rows.group(&unit, "Store likes");
        let leaf = rows.leaf(
            &part,
            "todo",
            &[T::changes(
                "blog/store/posts.py::save_post",
                "keep the likes of a post",
            )],
        );
        let ripple = rows.ripple(
            &leaf,
            "with",
            "todo",
            &[T::changes("blog/api/posts.py::create_post", "passes the likes").tie("caller")],
        );
        (rows, top, unit, part, leaf, ripple)
    }

    #[test]
    fn a_task_has_the_nearest_date_at_or_above_it_and_says_which_task_it_is_from() {
        let (mut rows, top, unit, part, leaf, ripple) = dated();
        rows.due(&unit, "2026-12-20");
        let plan = rows.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let today = day("2026-12-01");
        // nothing above the unit has a date
        assert_eq!(due(&plan, &c, &top, today), None);
        for id in [&unit, &part, &leaf, &ripple] {
            let d = due(&plan, &c, id, today).unwrap();
            assert_eq!((d.day, d.from.clone()), (day("2026-12-20"), unit.clone()));
            assert_eq!(d.mark, None, "eleven days away is neither soon nor late");
            assert_eq!(d.after, None);
        }
        // a date of its own wins, and a ripple has its leaf's
        let (mut rows, _, unit, _, leaf, ripple) = dated();
        rows.due(&unit, "2026-12-20");
        rows.due(&leaf, "2026-12-10");
        let plan = rows.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        let d = due(&plan, &c, &ripple, today).unwrap();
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
        let (mut rows, _, unit, part, leaf, _) = dated();
        rows.due(&unit, "2026-12-20");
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
            Some((unit.clone(), day("2026-12-20"))),
            "the nearest date above it"
        );
        // the part has no date of its own: it has the unit's, and is not after anything
        assert_eq!(due(&plan, &c, &part, today).unwrap().after, None);
        // the same day is not after
        let (mut rows, _, unit, _, leaf, _) = dated();
        rows.due(&unit, "2026-12-20");
        rows.due(&leaf, "2026-12-20");
        let plan = rows.plan();
        let code = miniblog();
        let c = compute(&plan, &code);
        assert_eq!(due(&plan, &c, &leaf, today).unwrap().after, None);
    }

    #[test]
    fn late_and_due_soon_are_against_the_day_that_is_given_and_a_done_task_is_neither() {
        let (mut rows, _, unit, _, leaf, _) = dated();
        rows.due(&unit, "2026-12-20");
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
        let (mut rows, _, unit, _, leaf, _) = dated();
        rows.due(&unit, "2026-12-20");
        rows.restate(&leaf, "done");
        // another leaf of the unit is still open, so the unit is not done with the first
        rows.leaf(
            &unit,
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
        // its unit is not done: it is late
        assert_eq!(
            due(&plan, &c, &unit, day("2026-12-21")).unwrap().mark,
            Some(DueMark::Late)
        );
    }
}
