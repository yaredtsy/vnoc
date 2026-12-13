//! Your verbs on a plan: `approve`, `send-back`, `drop`, `delete` (`docs/29-tasks/agents/02-commands.md` §6, `model/01` §2, `build/03` TK6).
//!
//! **The state machine, with no disk.** One function for each verb: `(plan, computed, who, verb) → Result<Done, Vec<Refusal>>`. A [`Done`] is what would be
//! written: the state changes, each with its why; the `sent-back` line; the unit that goes to the trash; and the report the command prints. Nothing is
//! written here: [`Done::write`] puts it on a store's [`Change`], under the lock, after reading the stored states again.
//!
//! **The arrows are data.** [`ARROWS`] is the table of `model/01` §2, from → to, by whom, with which verb, for the verbs of this step; every state change
//! [`act`] makes is one row of it, so a change that is not an arrow cannot be written (`model/00` §8, S7). The test of this step walks the same table.
//!
//! **Who a command is by** is TK5's (`here.rs`): [`Who`] is what a `By` comes to for a verb that is only yours. You, or you *through* a known agent
//! program (its tool asked you first, D22), may. A writer that is not known is refused, naming `--as you`; a named agent is refused.

use std::collections::HashSet;

use serde::Serialize;

use super::brief::title_of;
use super::compute::{Computed, NeedKind};
use super::ghost_tree::Presence;
use super::here::{By, Env, Kind as ByKind};
use super::id::TaskId;
use super::log::{EntryId, Head, Log, Record, SentBack};
use super::plan::Plan;
use super::plan_file::{Pending, Refusal, append, said};
use super::store::{Change, StoreError, TrashEntry};
use super::task::{Role, Stored};

// ------------------------------------------------------------------------------------------------------------------ who

/// Who runs a verb of yours (`storage/02` §6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    /// you, at a terminal or with `--as you`; `through` is the agent program it was run in (D22): `you, through claude`
    You { through: Option<String> },
    /// a named agent
    Agent(String),
    /// no flag, no variable, no terminal
    Unknown,
}

impl Who {
    /// What a record's `by` says.
    pub fn text(&self) -> String {
        match self {
            Who::You { through: None } => "you".to_string(),
            Who::You {
                through: Some(program),
            } => format!("you, through {program}"),
            Who::Agent(name) => name.clone(),
            Who::Unknown => "unknown".to_string(),
        }
    }
}

/// What a `By` is, for a verb that is only yours. A command run by a known agent program with no name given (`--as`, `VNOC_AGENT`) is **yours, through
/// that program**: it is not on the agent's allow list (D22), so the tool asked you first, and your click is the yes (`agents/02` §2, `storage/02` §6's
/// last row). A name given is an agent's, and an agent does not approve.
pub fn who(by: &By, env: &Env) -> Who {
    match by.kind {
        ByKind::You => Who::You {
            through: by.through.clone(),
        },
        ByKind::Agent
            if env.as_flag.is_none() && env.vnoc_agent.is_none() && env.program.is_some() =>
        {
            Who::You {
                through: env.program.clone(),
            }
        }
        ByKind::Agent => Who::Agent(by.name.clone()),
        ByKind::Unknown => Who::Unknown,
    }
}

fn only_you(who: &Who, verb: &str) -> Result<(), Vec<Refusal>> {
    match who {
        Who::You { .. } => Ok(()),
        Who::Unknown => Err(vec![Refusal::new(
            None,
            format!(
                "`{verb}` is yours, and this command cannot tell who runs it: no terminal, no agent program's variables, no `--as`"
            ),
            "run it again with `--as you`",
        )]),
        Who::Agent(name) => Err(vec![Refusal::new(
            None,
            format!(
                "`{verb}` is yours: {name} is an agent, and an agent proposes (`vnoc task plan`) and does not decide"
            ),
            "what waits for you: `vnoc task turn`",
        )]),
    }
}

// ------------------------------------------------------------------------------------------------------------------ the arrows

/// The verbs of this step that change a stored state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerbName {
    Approve,
    SendBack,
    Drop,
    Delete,
}

impl VerbName {
    pub fn as_str(self) -> &'static str {
        match self {
            VerbName::Approve => "approve",
            VerbName::SendBack => "send-back",
            VerbName::Drop => "drop",
            VerbName::Delete => "delete",
        }
    }
}

/// Who an arrow is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    You,
}

/// One way a stored state may change (`model/01` §2): from, to, by whom, with which verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arrow {
    pub from: Stored,
    pub to: Stored,
    pub by: Actor,
    pub verb: VerbName,
}

const fn arrow(from: Stored, to: Stored, verb: VerbName) -> Arrow {
    Arrow {
        from,
        to,
        by: Actor::You,
        verb,
    }
}

/// The arrows of this step, as data. `proposed → proposed` is *sent back*. `done → dropped` is an arrow too (`model/01` §2: *anything not landed*): nothing
/// has landed yet, so a done leaf named to `drop` goes, and its nodes are listed as what stays. A parent's drop keeps the leaves under it that are done
/// (`agents/02` §6's answer: *1 done kept*). `delete` is not a state change: it moves a unit to the trash.
pub const ARROWS: &[Arrow] = &[
    arrow(Stored::Proposed, Stored::Todo, VerbName::Approve),
    arrow(Stored::Proposed, Stored::Proposed, VerbName::SendBack),
    arrow(Stored::Draft, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Proposed, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Todo, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Doing, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Review, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Done, Stored::Dropped, VerbName::Drop),
];

/// The arrow a verb has from a state, if it has one.
pub fn arrow_of(from: Stored, verb: VerbName) -> Option<&'static Arrow> {
    ARROWS.iter().find(|a| a.from == from && a.verb == verb)
}

/// Why a verb has no arrow from a state, and what would work. The text of the refusal the test table walks.
pub fn no_arrow(verb: VerbName, from: Stored, label: &str, id: &TaskId) -> (String, String) {
    use Stored::*;
    match (verb, from) {
        (VerbName::Approve, Draft) => (
            format!("{label} is a draft: it has no plan to approve yet"),
            format!("split it first: `vnoc task plan --under {id} --file <file>`"),
        ),
        (VerbName::Approve, Todo | Doing | Review | Done) => (
            format!("{label} is {from}, not proposed: only a proposed plan is approved"),
            format!("see it: `vnoc task show {id}`"),
        ),
        (VerbName::Approve, Dropped) => (
            format!("{label} is dropped, not proposed"),
            "plan it again: `vnoc task plan --file <file>`".to_string(),
        ),
        (VerbName::SendBack, Draft) => (
            format!("{label} is a draft: there is no plan to send back"),
            format!("split it: `vnoc task plan --under {id} --file <file>`"),
        ),
        (VerbName::SendBack, Todo) => (
            format!(
                "{label} is approved (todo), not proposed: a plan is sent back before it is approved"
            ),
            format!(
                "change it: `vnoc task edit {id}`; or call it off: `vnoc task drop {id} \"<why>\"`"
            ),
        ),
        (VerbName::SendBack, Doing) => (
            format!("{label} is being worked on (doing): it is not a proposal"),
            format!("call it off: `vnoc task drop {id} \"<why>\"`"),
        ),
        (VerbName::SendBack, Review) => (
            format!(
                "{label} is in review: sending a finished leaf back comes with the review verbs, which are not built yet"
            ),
            format!("call it off: `vnoc task drop {id} \"<why>\"`"),
        ),
        (VerbName::SendBack, Done) => (
            format!("{label} is done: it was finished and passed"),
            "to take its code out: plan a removal, or use git".to_string(),
        ),
        (VerbName::SendBack, Dropped) => (
            format!("{label} is dropped: there is nothing to send back"),
            "plan it again: `vnoc task plan --file <file>`".to_string(),
        ),
        (VerbName::Drop, Dropped) => (
            format!("{label} is dropped already"),
            "see it: `vnoc task list --all --state dropped`".to_string(),
        ),
        (VerbName::Delete, Doing | Review | Done) => (
            format!("{label} is {from}: a unit with work started or finished is not deleted"),
            format!("drop it instead: `vnoc task drop {id} \"<why>\"`"),
        ),
        _ => (
            format!("{label} is {from}: `{}` does not change it", verb.as_str()),
            format!("see it: `vnoc task show {id}`"),
        ),
    }
}

// ------------------------------------------------------------------------------------------------------------------ what a verb is

/// A verb of yours, with what it is given.
#[derive(Debug, Clone)]
pub enum Verb {
    /// a proposed unit, or branch, or leaf; `without`: the tasks left out, and what is under them
    Approve {
        id: TaskId,
        without: Vec<TaskId>,
    },
    /// `on`: the record that was refused ([`proposal_of`])
    SendBack {
        id: TaskId,
        line: String,
        on: EntryId,
    },
    Drop {
        id: TaskId,
        why: String,
    },
    Delete {
        id: TaskId,
    },
}

/// The record a proposal is: the latest that made the task or gave it its state `proposed` (`model/05` §5: *`on` names what was refused: a finish, a
/// proposal, a plan*). With none, the first record.
pub fn proposal_of(log: &Log) -> EntryId {
    log.records
        .iter()
        .rev()
        .find_map(|r| match r {
            Record::Made(m) => Some(m.head.id),
            Record::State(s) if s.to == Stored::Proposed => Some(s.head.id),
            _ => None,
        })
        .or_else(|| log.records.first().and_then(|r| r.head().map(|h| h.id)))
        .unwrap_or_else(|| EntryId::entry(1).expect("1 is an entry"))
}

/// One state that changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Move {
    pub id: TaskId,
    pub from: Stored,
    pub to: Stored,
    pub why: String,
}

/// A task that waits for what is dropped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Waiting {
    pub task: TaskId,
    pub number: Option<String>,
    /// what it is: *reads what this creates*
    pub because: String,
    pub on: TaskId,
    pub nodes: Vec<String>,
}

/// A node of the code that a leaf of the dropped tasks wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Stays {
    pub node: String,
    pub task: TaskId,
    pub number: Option<String>,
    /// the leaf's stored state before the drop: `done`, `doing`, …
    pub was: Stored,
}

/// What a verb says it did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "verb", rename_all = "kebab-case")]
pub enum Report {
    Approve {
        task: TaskId,
        /// every task that became `todo`, the target first
        todo: Vec<TaskId>,
        /// the tasks left out with `--without` (the roots), and what was under them: dropped
        left_out: Vec<TaskId>,
        /// what is still a draft under it: not approved, there is nothing to approve
        drafts: Vec<TaskId>,
    },
    SendBack {
        task: TaskId,
        on: EntryId,
        line: String,
        /// the command that sends the plan again
        again: String,
    },
    Drop {
        task: TaskId,
        /// the leaves that were open and are dropped (a leaf alone is 1)
        open_dropped: usize,
        /// the leaves that were done under it, and stay
        done_kept: usize,
        /// a done leaf that was named, and went (`model/01` §2)
        done_dropped: usize,
        /// the tasks that are dropped, the target first
        dropped: Vec<TaskId>,
        waiting: Vec<Waiting>,
        stays: Vec<Stays>,
    },
    Delete {
        task: TaskId,
        /// the tasks that went to the trash, the unit first
        tasks: Vec<TaskId>,
    },
}

/// What a verb would write, and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Done {
    pub verb: VerbName,
    pub by: String,
    /// state changes, in the order they are written
    pub moves: Vec<Move>,
    /// the `sent-back` line: the task, the record refused, the text
    pub sent_back: Option<(TaskId, EntryId, String)>,
    /// the unit that goes to the trash, and what is under it
    pub trash: Option<TaskId>,
    pub report: Report,
}

// ------------------------------------------------------------------------------------------------------------------ the states, as stored

/// A task's stored state, as it is written, and not as the plan adds its children up: a ripple's own, a parent's own, a leaf's (a leaf with no write is
/// a draft, whatever it says).
pub fn stored_of(plan: &Plan, id: &TaskId) -> Stored {
    let Some(node) = plan.task(id) else {
        return Stored::Proposed;
    };
    if node.file.is_ripple() {
        return node.file.state.unwrap_or_else(|| {
            plan.parent(id)
                .and_then(|leaf| plan.state(leaf))
                .unwrap_or(Stored::Proposed)
        });
    }
    if !plan.children(id).is_empty() {
        return node.file.state.unwrap_or(Stored::Todo);
    }
    plan.state(id).unwrap_or(Stored::Proposed)
}

/// The task, and everything under it: its subtasks (each with what is under it), then its ripples. The task first.
pub fn tree_of(plan: &Plan, id: &TaskId) -> Vec<TaskId> {
    fn walk(plan: &Plan, id: &TaskId, out: &mut Vec<TaskId>) {
        out.push(id.clone());
        for c in plan.children(id) {
            walk(plan, c, out);
        }
        out.extend(plan.ripples(id).iter().cloned());
    }
    let mut out = Vec::new();
    walk(plan, id, &mut out);
    out
}

fn is_ripple(plan: &Plan, id: &TaskId) -> bool {
    plan.task(id).is_some_and(|n| n.file.is_ripple())
}

fn is_leaf(plan: &Plan, id: &TaskId) -> bool {
    !is_ripple(plan, id) && plan.children(id).is_empty()
}

/// A task as a sentence names it: its key, or its title, and its id: `Add likes (k1a0)`.
fn named(plan: &Plan, id: &TaskId) -> String {
    let key = plan.task(id).and_then(|n| n.file.key.clone());
    format!("{} ({id})", key.unwrap_or_else(|| title_of(plan, id)))
}

fn one(r: Refusal) -> Vec<Refusal> {
    vec![r]
}

fn refuse(id: &TaskId, plan: &Plan, why: String, fix: String) -> Vec<Refusal> {
    one(Refusal::new(Some(&said(plan, id)), why, fix))
}

fn missing(id: &TaskId) -> Vec<Refusal> {
    one(Refusal::new(
        Some(id.as_str()),
        format!("there is no task {id}"),
        "see `vnoc task list --all`",
    ))
}

// ------------------------------------------------------------------------------------------------------------------ the verbs

/// A verb of yours: what it would write, or every reason why not.
pub fn act(plan: &Plan, computed: &Computed, who: &Who, verb: &Verb) -> Result<Done, Vec<Refusal>> {
    let by = who.text();
    match verb {
        Verb::Approve { id, without } => {
            only_you(who, "approve")?;
            approve(plan, computed, &by, id, without)
        }
        Verb::SendBack { id, line, on } => {
            only_you(who, "send-back")?;
            send_back(plan, &by, id, line, *on)
        }
        Verb::Drop { id, why } => {
            only_you(who, "drop")?;
            drop_task(plan, computed, &by, id, why)
        }
        Verb::Delete { id } => {
            only_you(who, "delete")?;
            delete(plan, &by, id)
        }
    }
}

/// `restore` is the store's; it is yours.
pub fn restore(who: &Who) -> Result<(), Vec<Refusal>> {
    only_you(who, "restore")
}

fn approve(
    plan: &Plan,
    computed: &Computed,
    by: &str,
    id: &TaskId,
    without: &[TaskId],
) -> Result<Done, Vec<Refusal>> {
    if plan.task(id).is_none() {
        return Err(missing(id));
    }
    let label = said(plan, id);
    if is_ripple(plan, id) {
        let leaf = plan.parent(id).cloned();
        return Err(refuse(
            id,
            plan,
            format!("{label} is a ripple: it is approved with its leaf"),
            leaf.map_or("approve the leaf it hangs on".to_string(), |l| {
                format!("`vnoc task approve {l}`")
            }),
        ));
    }
    let state = stored_of(plan, id);
    if arrow_of(state, VerbName::Approve).is_none() {
        let (why, fix) = no_arrow(VerbName::Approve, state, &label, id);
        return Err(refuse(id, plan, why, fix));
    }
    // what is approved is **the top of what is proposed**: a unit, or a branch whose parent is not proposed (`agents/02` §6). A task in the middle of a
    // proposed plan is refused, naming that top
    if let Some(parent) = plan.parent(id)
        && stored_of(plan, parent) == Stored::Dropped
    {
        return Err(refuse(
            id,
            plan,
            format!(
                "{label} hangs under {}, which is dropped",
                said(plan, parent)
            ),
            "plan it again under a task that is not".to_string(),
        ));
    }
    // it climbs while what it hangs under is proposed and is part of a unit: a unit is a top, and so is a task under what is above units (the project's task
    // holds words and rules, `model/00` §4: it is never what is approved)
    let mut top = id.clone();
    while let Some(parent) = plan.parent(&top) {
        if stored_of(plan, parent) != Stored::Proposed || plan.unit_of(parent).is_none() {
            break;
        }
        top = parent.clone();
    }
    if top != *id {
        return Err(refuse(
            id,
            plan,
            format!(
                "{label} is in the middle of a proposed plan: a plan is approved from its top, {}, which is still proposed",
                said(plan, &top)
            ),
            format!(
                "approve {}: `vnoc task approve {top}`; to leave this part out, `vnoc task approve {top} --without {id}`",
                named(plan, &top)
            ),
        ));
    }
    let tree = tree_of(plan, id);
    let tree_set: HashSet<&TaskId> = tree.iter().collect();
    // what is left out, and what is under it
    let mut refusals = Vec::new();
    let mut left_out: Vec<TaskId> = Vec::new();
    for w in without {
        if plan.task(w).is_none() {
            refusals.extend(missing(w));
            continue;
        }
        if w == id || !tree_set.contains(w) {
            refusals.extend(refuse(
                w,
                plan,
                format!(
                    "{} is not under {label}: `--without` leaves out a part of what is approved",
                    said(plan, w)
                ),
                format!("name a task of `vnoc task list {id}`"),
            ));
            continue;
        }
        if is_ripple(plan, w) {
            refusals.extend(refuse(
                w,
                plan,
                format!("{} is a ripple: it goes with its leaf", said(plan, w)),
                "leave out the leaf it hangs on".to_string(),
            ));
            continue;
        }
        let at = stored_of(plan, w);
        if !matches!(at, Stored::Proposed | Stored::Draft) {
            refusals.extend(refuse(
                w,
                plan,
                format!(
                    "{} is {at}, not proposed: `--without` leaves out what is still a proposal",
                    said(plan, w)
                ),
                format!("call it off: `vnoc task drop {w} \"<why>\"`"),
            ));
            continue;
        }
        for t in tree_of(plan, w) {
            if !left_out.contains(&t) {
                left_out.push(t);
            }
        }
    }
    if !refusals.is_empty() {
        return Err(refusals);
    }
    let left_set: HashSet<&TaskId> = left_out.iter().collect();
    // what is left must not need what is left out
    for need in computed.needs() {
        if left_set.contains(&need.on)
            && tree_set.contains(&need.holder)
            && !left_set.contains(&need.holder)
        {
            let what = if need.nodes.is_empty() {
                need.why.clone().unwrap_or_else(|| "it".to_string())
            } else {
                need.nodes
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            refusals.extend(refuse(
                &need.holder,
                plan,
                format!(
                    "{} needs {} ({}), which `--without` leaves out",
                    said(plan, &need.holder),
                    said(plan, &need.on),
                    what
                ),
                format!(
                    "leave out {} too, or do not leave out {}",
                    plan.label(&need.holder),
                    plan.label(&need.on)
                ),
            ));
        }
    }
    if !refusals.is_empty() {
        return Err(refusals);
    }
    let unit = plan.unit_of(id).as_ref() == Some(id);
    let with = if unit {
        "approved with its unit"
    } else {
        "approved with its branch"
    };
    let mut moves = Vec::new();
    let mut todo = Vec::new();
    let mut drafts = Vec::new();
    for t in &tree {
        let at = stored_of(plan, t);
        if left_set.contains(t) {
            moves.push(Move {
                id: t.clone(),
                from: at,
                to: Stored::Dropped,
                why: format!("left out of the approval of {id}"),
            });
        } else if at == Stored::Proposed {
            moves.push(Move {
                id: t.clone(),
                from: at,
                to: Stored::Todo,
                why: if t == id { "approved" } else { with }.to_string(),
            });
            todo.push(t.clone());
        } else if at == Stored::Draft {
            drafts.push(t.clone());
        }
    }
    let left_roots: Vec<TaskId> = without
        .iter()
        .filter(|w| left_set.contains(*w))
        .cloned()
        .collect();
    Ok(Done {
        verb: VerbName::Approve,
        by: by.to_string(),
        moves,
        sent_back: None,
        trash: None,
        report: Report::Approve {
            task: id.clone(),
            todo,
            left_out: left_roots,
            drafts,
        },
    })
}

fn send_back(
    plan: &Plan,
    by: &str,
    id: &TaskId,
    line: &str,
    on: EntryId,
) -> Result<Done, Vec<Refusal>> {
    if plan.task(id).is_none() {
        return Err(missing(id));
    }
    let label = said(plan, id);
    let line = line.trim();
    if line.is_empty() {
        return Err(refuse(
            id,
            plan,
            "a no without words is the worst handoff: `send-back` needs a line".to_string(),
            format!("`vnoc task send-back {id} \"<what to change>\"`"),
        ));
    }
    if is_ripple(plan, id) {
        return Err(refuse(
            id,
            plan,
            format!("{label} is a ripple: it is sent back with its leaf"),
            "send back the leaf it hangs on".to_string(),
        ));
    }
    let state = stored_of(plan, id);
    if arrow_of(state, VerbName::SendBack).is_none() {
        let (why, fix) = no_arrow(VerbName::SendBack, state, &label, id);
        return Err(refuse(id, plan, why, fix));
    }
    let again = if plan.unit_of(id).as_ref() == Some(id) {
        format!("vnoc task plan --replace {id} --file <file>")
    } else {
        format!("vnoc task plan --under {id} --replace --file <file>")
    };
    Ok(Done {
        verb: VerbName::SendBack,
        by: by.to_string(),
        moves: Vec::new(),
        sent_back: Some((id.clone(), on, line.to_string())),
        trash: None,
        report: Report::SendBack {
            task: id.clone(),
            on,
            line: line.to_string(),
            again,
        },
    })
}

fn drop_task(
    plan: &Plan,
    computed: &Computed,
    by: &str,
    id: &TaskId,
    why: &str,
) -> Result<Done, Vec<Refusal>> {
    if plan.task(id).is_none() {
        return Err(missing(id));
    }
    let label = said(plan, id);
    let why = why.trim();
    if why.is_empty() {
        return Err(refuse(
            id,
            plan,
            "`drop` needs a line that says why: the plan keeps it".to_string(),
            format!("`vnoc task drop {id} \"<why>\"`"),
        ));
    }
    if is_ripple(plan, id) {
        return Err(refuse(
            id,
            plan,
            format!("{label} is a ripple: it goes with its leaf"),
            "drop the leaf it hangs on".to_string(),
        ));
    }
    let state = stored_of(plan, id);
    if is_leaf(plan, id) && arrow_of(state, VerbName::Drop).is_none() {
        let (why, fix) = no_arrow(VerbName::Drop, state, &label, id);
        return Err(refuse(id, plan, why, fix));
    }
    if state == Stored::Dropped {
        let (why, fix) = no_arrow(VerbName::Drop, state, &label, id);
        return Err(refuse(id, plan, why, fix));
    }
    let tree = tree_of(plan, id);
    // the leaves that are open go; the leaves that are done stay
    let leaves: Vec<&TaskId> = tree.iter().filter(|t| is_leaf(plan, t)).collect();
    // a done leaf goes only when it is the one named: under a parent, what is done stays
    let named_done = is_leaf(plan, id) && state == Stored::Done;
    let open: Vec<&TaskId> = leaves
        .iter()
        .copied()
        .filter(|t| {
            let at = stored_of(plan, t);
            arrow_of(at, VerbName::Drop).is_some() && (at != Stored::Done || *t == id)
        })
        .collect();
    let done: Vec<&TaskId> = leaves
        .iter()
        .copied()
        .filter(|t| stored_of(plan, t) == Stored::Done && *t != id)
        .collect();
    if open.is_empty() {
        return Err(refuse(
            id,
            plan,
            format!("nothing under {label} is open: what is done stays"),
            "to take its code out: plan a removal, or use git".to_string(),
        ));
    }
    let open_set: HashSet<&TaskId> = open.iter().copied().collect();
    let mut dropped: Vec<TaskId> = Vec::new();
    for t in &tree {
        let goes = if is_leaf(plan, t) {
            open_set.contains(t)
        } else if is_ripple(plan, t) {
            let leaf_goes = plan.parent(t).is_some_and(|l| open_set.contains(l));
            let at = stored_of(plan, t);
            leaf_goes && at != Stored::Dropped && (at != Stored::Done || named_done)
        } else {
            // a parent goes with the first leaf under it that goes; the target always goes
            t == id
                || tree_of(plan, t)
                    .iter()
                    .any(|u| is_leaf(plan, u) && open_set.contains(u))
        };
        if goes && stored_of(plan, t) != Stored::Dropped {
            dropped.push(t.clone());
        }
    }
    let moves: Vec<Move> = dropped
        .iter()
        .map(|t| Move {
            id: t.clone(),
            from: stored_of(plan, t),
            to: Stored::Dropped,
            why: if t == id {
                why.to_string()
            } else {
                format!("dropped with {id}: {why}")
            },
        })
        .collect();

    // who waits for what is dropped
    let dropped_set: HashSet<&TaskId> = dropped.iter().collect();
    let tree_set: HashSet<&TaskId> = tree.iter().collect();
    let mut waiting: Vec<Waiting> = Vec::new();
    for need in computed.needs() {
        if !dropped_set.contains(&need.on) || tree_set.contains(&need.holder) {
            continue;
        }
        if matches!(
            stored_of(plan, &need.holder),
            Stored::Done | Stored::Dropped
        ) {
            continue;
        }
        let because = match need.kind {
            NeedKind::Ghost | NeedKind::Giver => "reads what this creates",
            NeedKind::Typed => "has a need on it, by hand",
            NeedKind::Order => "comes after it on a node both write",
            NeedKind::Removal => "waits for what it removes",
            NeedKind::After => "is its after-ripple",
        }
        .to_string();
        let nodes: Vec<String> = need.nodes.iter().map(ToString::to_string).collect();
        if waiting
            .iter()
            .any(|w| w.task == need.holder && w.on == need.on && w.because == because)
        {
            continue;
        }
        waiting.push(Waiting {
            task: need.holder.clone(),
            number: plan.number(&need.holder).map(str::to_string),
            because,
            on: need.on.clone(),
            nodes,
        });
    }

    // what stays: with no git, a `creates` whose node is in the code, and the write of a leaf that was started (`model/06` E4)
    let mut stays: Vec<Stays> = Vec::new();
    for leaf in &leaves {
        let was = stored_of(plan, leaf);
        let started = matches!(was, Stored::Doing | Stored::Review | Stored::Done);
        for touch in plan.touches(leaf) {
            if !touch.role.is_write() || touch.found {
                continue;
            }
            let wrote = match touch.role {
                Role::Creates => matches!(
                    computed.tree().find(&touch.node, touch.id.as_ref()),
                    Presence::Here(_)
                ),
                _ => started,
            };
            if wrote {
                stays.push(Stays {
                    node: touch.node.to_string(),
                    task: (*leaf).clone(),
                    number: plan.number(leaf).map(str::to_string),
                    was,
                });
            }
        }
    }
    Ok(Done {
        verb: VerbName::Drop,
        by: by.to_string(),
        moves,
        sent_back: None,
        trash: None,
        report: Report::Drop {
            task: id.clone(),
            open_dropped: open.len() - usize::from(named_done),
            done_kept: done.len(),
            done_dropped: usize::from(named_done),
            dropped,
            waiting,
            stays,
        },
    })
}

fn delete(plan: &Plan, by: &str, id: &TaskId) -> Result<Done, Vec<Refusal>> {
    if plan.task(id).is_none() {
        return Err(missing(id));
    }
    let label = said(plan, id);
    if plan.unit_of(id).as_ref() != Some(id) {
        let unit = plan.unit_of(id);
        return Err(refuse(
            id,
            plan,
            format!("{label} is not a unit: `delete` takes a unit to the trash"),
            match unit {
                Some(u) => format!(
                    "delete its unit, `vnoc task delete {u}`, or call it off: `vnoc task drop {id} \"<why>\"`"
                ),
                None => format!("call it off: `vnoc task drop {id} \"<why>\"`"),
            },
        ));
    }
    let tree = tree_of(plan, id);
    let started: Vec<String> = tree
        .iter()
        .filter(|t| {
            matches!(
                stored_of(plan, t),
                Stored::Doing | Stored::Review | Stored::Done
            )
        })
        .map(|t| format!("{} {}", plan.label(t), stored_of(plan, t)))
        .collect();
    if !started.is_empty() {
        let dropped = stored_of(plan, id) == Stored::Dropped;
        return Err(refuse(
            id,
            plan,
            format!(
                "{label} has work started or finished ({}): a unit like that is not deleted",
                started.join(", ")
            ),
            if dropped {
                "it is dropped already: what was done stays in the plan, as the record of it"
                    .to_string()
            } else {
                format!("drop it instead: `vnoc task drop {id} \"<why>\"`")
            },
        ));
    }
    Ok(Done {
        verb: VerbName::Delete,
        by: by.to_string(),
        moves: Vec::new(),
        sent_back: None,
        trash: Some(id.clone()),
        report: Report::Delete {
            task: id.clone(),
            tasks: tree,
        },
    })
}

// ------------------------------------------------------------------------------------------------------------------ writing it

impl Done {
    /// Puts it on a write, under the lock. What it was checked against is read again from the files: a task whose stored state is not the one the
    /// check saw is not written over (*run it again*), and nothing is written at all.
    pub fn write(&self, change: &mut Change, now: &str) -> Result<Option<TrashEntry>, StoreError> {
        let plan = change.plan();
        let changed = |id: &TaskId, was: Stored| -> Result<(), StoreError> {
            if plan.task(id).is_none() {
                return Err(StoreError::NoSuchTask(id.clone()));
            }
            let at = stored_of(&plan, id);
            if at != was {
                return Err(StoreError::Refused(format!(
                    "{} changed while the command was checked: it is {at}, it was {was}. Run it again",
                    said(&plan, id)
                )));
            }
            Ok(())
        };
        for m in &self.moves {
            changed(&m.id, m.from)?;
        }
        if let Some((id, _, _)) = &self.sent_back {
            changed(id, Stored::Proposed)?;
        }
        if let Some(unit) = &self.trash {
            for t in tree_of(&plan, unit) {
                if matches!(
                    stored_of(&plan, &t),
                    Stored::Doing | Stored::Review | Stored::Done
                ) {
                    return Err(StoreError::Refused(format!(
                        "{} is {} now: a unit with work started is not deleted. Drop it instead",
                        said(&plan, &t),
                        stored_of(&plan, &t)
                    )));
                }
            }
        }
        for m in &self.moves {
            let mut file = change
                .task(&m.id)
                .ok_or_else(|| StoreError::NoSuchTask(m.id.clone()))?;
            file.state = Some(m.to);
            change.put_task(&m.id, &file);
            append(
                change,
                &m.id,
                &self.by,
                now,
                &[Pending::State {
                    from: m.from,
                    to: m.to,
                    why: m.why.clone(),
                }],
            );
        }
        if let Some((id, on, text)) = &self.sent_back {
            let head = Head::new(change.next_entry(id), &self.by, now);
            change.append(
                id,
                Record::SentBack(SentBack {
                    head,
                    on: *on,
                    text: text.clone(),
                    instead: None,
                }),
            );
        }
        match &self.trash {
            Some(unit) => change.trash(unit).map(Some),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::address::Address;
    use super::super::code::ListCode;
    use super::super::compute::compute;
    use super::super::testplan::{Rows, T, n};
    use super::*;

    const STATES: [Stored; 7] = [
        Stored::Draft,
        Stored::Proposed,
        Stored::Todo,
        Stored::Doing,
        Stored::Review,
        Stored::Done,
        Stored::Dropped,
    ];

    fn code() -> ListCode {
        ListCode::parse(
            "blog/feed.py::rank_posts\nblog/feed.py::build_feed\nblog/models/user.py::User",
        )
    }

    fn you() -> Who {
        Who::You { through: None }
    }

    /// A project with a unit that has one leaf in `state` (a draft is a leaf with no write), and the leaf's id.
    fn one_leaf(state: Stored) -> (Plan, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let unit = r.unit(&top, "Feed");
        let leaf = if state == Stored::Draft {
            r.draft(&unit, "later")
        } else {
            r.leaf(
                &unit,
                state.as_str(),
                &[T::changes(
                    "blog/feed.py::rank_posts",
                    "rank the newest first",
                )],
            )
        };
        (r.plan(), leaf)
    }

    fn run(plan: &Plan, who: &Who, verb: &Verb) -> Result<Done, Vec<Refusal>> {
        let code = code();
        let computed = compute(plan, &code);
        act(plan, &computed, who, verb)
    }

    /// The text of every reason, one string.
    fn said(refusals: &[Refusal]) -> String {
        refusals
            .iter()
            .map(|r| format!("{} → {}", r.why, r.fix))
            .collect::<Vec<_>>()
            .join(" | ")
    }

    fn verb(name: VerbName, id: &TaskId, plan: &Plan) -> Verb {
        match name {
            VerbName::Approve => Verb::Approve {
                id: id.clone(),
                without: Vec::new(),
            },
            VerbName::SendBack => Verb::SendBack {
                id: id.clone(),
                line: "no".to_string(),
                on: EntryId::entry(1).unwrap(),
            },
            VerbName::Drop => Verb::Drop {
                id: id.clone(),
                why: "not wanted".to_string(),
            },
            VerbName::Delete => Verb::Delete {
                id: plan.unit_of(id).expect("a unit"),
            },
        }
    }

    /// The state of every stored state against every verb of the step: the new state, or the refusal's text. The same table as [`ARROWS`]: a change that is
    /// not an arrow is refused, and an arrow is a change that is made.
    #[test]
    fn every_stored_state_against_every_verb_is_an_arrow_or_a_refusal_with_its_text() {
        use Stored::*;
        // (verb, state) → the new state of the target, or the text of the refusal
        let table: &[(VerbName, Stored, Result<Stored, &str>)] = &[
            (
                VerbName::Approve,
                Draft,
                Err("is a draft: it has no plan to approve yet"),
            ),
            (VerbName::Approve, Proposed, Ok(Todo)),
            (VerbName::Approve, Todo, Err("is todo, not proposed")),
            (VerbName::Approve, Doing, Err("is doing, not proposed")),
            (VerbName::Approve, Review, Err("is review, not proposed")),
            (VerbName::Approve, Done, Err("is done, not proposed")),
            (VerbName::Approve, Dropped, Err("is dropped, not proposed")),
            (
                VerbName::SendBack,
                Draft,
                Err("is a draft: there is no plan to send back"),
            ),
            (VerbName::SendBack, Proposed, Ok(Proposed)),
            (
                VerbName::SendBack,
                Todo,
                Err("is approved (todo), not proposed"),
            ),
            (VerbName::SendBack, Doing, Err("is being worked on (doing)")),
            (
                VerbName::SendBack,
                Review,
                Err("is in review: sending a finished leaf back comes with the review verbs"),
            ),
            (
                VerbName::SendBack,
                Done,
                Err("is done: it was finished and passed"),
            ),
            (
                VerbName::SendBack,
                Dropped,
                Err("is dropped: there is nothing to send back"),
            ),
            (VerbName::Drop, Draft, Ok(Dropped)),
            (VerbName::Drop, Proposed, Ok(Dropped)),
            (VerbName::Drop, Todo, Ok(Dropped)),
            (VerbName::Drop, Doing, Ok(Dropped)),
            (VerbName::Drop, Review, Ok(Dropped)),
            (VerbName::Drop, Done, Ok(Dropped)),
            (VerbName::Drop, Dropped, Err("is dropped already")),
        ];
        for (name, state, expected) in table {
            let (plan, leaf) = one_leaf(*state);
            let got = run(&plan, &you(), &verb(*name, &leaf, &plan));
            match expected {
                Ok(to) => {
                    let done = got.unwrap_or_else(|e| panic!("{name:?} {state}: {}", said(&e)));
                    let changes: Vec<&Move> = done.moves.iter().filter(|m| m.id == leaf).collect();
                    match name {
                        VerbName::SendBack => {
                            assert!(done.moves.is_empty(), "sent back changes no state");
                            assert!(done.sent_back.is_some());
                        }
                        _ => assert_eq!(
                            changes.iter().map(|m| (m.from, m.to)).collect::<Vec<_>>(),
                            vec![(*state, *to)],
                            "{name:?} {state}"
                        ),
                    }
                    // an arrow that is made is a row of the table
                    let arrow = arrow_of(*state, *name)
                        .unwrap_or_else(|| panic!("{name:?} {state} → {to} is no arrow"));
                    assert_eq!((arrow.to, arrow.by), (*to, Actor::You));
                }
                Err(text) => {
                    let refusals = got.expect_err(&format!("{name:?} {state} must be refused"));
                    assert!(
                        said(&refusals).contains(text),
                        "{name:?} {state}: {}",
                        said(&refusals)
                    );
                    assert!(
                        arrow_of(*state, *name).is_none(),
                        "{name:?} {state} is refused and is an arrow"
                    );
                    // and every refusal names what would work
                    assert!(refusals.iter().all(|r| !r.fix.is_empty()));
                }
            }
        }
        // every arrow is in the table above
        for a in ARROWS {
            assert!(
                table
                    .iter()
                    .any(|(v, s, e)| *v == a.verb && *s == a.from && *e == Ok(a.to)),
                "{a:?} is not tested"
            );
        }
    }

    /// `delete` is no arrow: it takes a unit to the trash, and it is refused when anything in it is started or finished.
    #[test]
    fn delete_takes_a_unit_with_nothing_started_and_refuses_one_with_work() {
        for state in STATES {
            let (plan, leaf) = one_leaf(state);
            let unit = plan.unit_of(&leaf).unwrap();
            let got = run(&plan, &you(), &Verb::Delete { id: unit.clone() });
            match state {
                Stored::Doing | Stored::Review | Stored::Done => {
                    let e = got.expect_err("work is started");
                    assert!(
                        said(&e).contains("drop it instead"),
                        "{state}: {}",
                        said(&e)
                    );
                }
                _ => {
                    let done = got.unwrap_or_else(|e| panic!("{state}: {}", said(&e)));
                    assert_eq!(done.trash, Some(unit.clone()));
                    assert!(done.moves.is_empty());
                    let Report::Delete { tasks, .. } = &done.report else {
                        panic!()
                    };
                    assert_eq!(tasks, &tree_of(&plan, &unit));
                }
            }
        }
        // a leaf is no unit
        let (plan, leaf) = one_leaf(Stored::Todo);
        let e = run(&plan, &you(), &Verb::Delete { id: leaf }).expect_err("not a unit");
        assert!(said(&e).contains("is not a unit"), "{}", said(&e));
    }

    #[test]
    fn who_decides_what_a_verb_of_yours_may_do() {
        let (plan, leaf) = one_leaf(Stored::Proposed);
        for name in [VerbName::Approve, VerbName::SendBack, VerbName::Drop] {
            let v = verb(name, &leaf, &plan);
            // you, and you through a known program, may
            assert!(run(&plan, &you(), &v).is_ok(), "{name:?}");
            let through = Who::You {
                through: Some("claude".to_string()),
            };
            let done = run(&plan, &through, &v).unwrap();
            assert_eq!(done.by, "you, through claude");
            // a writer not known is refused, and told how
            let e = run(&plan, &Who::Unknown, &v).expect_err("unknown");
            assert!(
                said(&e).contains("run it again with `--as you`"),
                "{}",
                said(&e)
            );
            // a named agent is refused: it proposes
            let e = run(&plan, &Who::Agent("claude-D".to_string()), &v).expect_err("an agent");
            assert!(said(&e).contains("claude-D is an agent"), "{}", said(&e));
        }
        assert!(restore(&you()).is_ok());
        assert!(restore(&Who::Unknown).is_err());
    }

    #[test]
    fn who_is_you_through_a_known_program_only_when_no_name_was_given() {
        use super::super::here::{Env, by};
        let program = Env {
            program: Some("claude".to_string()),
            session: Some("s1".to_string()),
            ..Env::default()
        };
        // a known program, no name: yours, through it
        assert_eq!(
            who(&by(&program, ""), &program),
            Who::You {
                through: Some("claude".to_string())
            }
        );
        // `--as you` in it says the same
        let named_you = Env {
            as_flag: Some("you".to_string()),
            ..program.clone()
        };
        assert_eq!(
            who(&by(&named_you, ""), &named_you).text(),
            "you, through claude"
        );
        // a name given is an agent's, in the program too
        let named = Env {
            as_flag: Some("claude-D".to_string()),
            ..program.clone()
        };
        assert_eq!(
            who(&by(&named, ""), &named),
            Who::Agent("claude-D".to_string())
        );
        let var = Env {
            vnoc_agent: Some("claude-D".to_string()),
            ..program
        };
        assert_eq!(who(&by(&var, ""), &var), Who::Agent("claude-D".to_string()));
        // a terminal is you; nothing at all is not known
        let terminal = Env {
            terminal: true,
            ..Env::default()
        };
        assert_eq!(
            who(&by(&terminal, ""), &terminal),
            Who::You { through: None }
        );
        let none = Env::default();
        assert_eq!(who(&by(&none, ""), &none), Who::Unknown);
    }

    /// A unit with a step of two leaves, a branch of drafts, and a ripple on one leaf; all proposed.
    fn proposed_unit() -> (Plan, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let unit = r.raw(
            Some(&top),
            None,
            "title = \"Likes\"\nunit = true\nstate = \"proposed\"\n",
            &[],
        );
        let step = r.raw(
            Some(&unit),
            None,
            "title = \"Store\"\nstep = true\nstate = \"proposed\"\n",
            &[],
        );
        let first = r.leaf(
            &step,
            "proposed",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        r.ripple(
            &first,
            "with",
            "proposed",
            &[T::changes("blog/feed.py::build_feed", "show the count").tie("user")],
        );
        r.leaf(
            &step,
            "proposed",
            &[T::changes("blog/feed.py::rank_posts", "rank by likes").tie("user")],
        );
        r.draft(&unit, "Show them");
        (r.plan(), unit)
    }

    #[test]
    fn approve_makes_the_unit_and_everything_under_it_todo_and_one_state_record_each() {
        let (plan, unit) = proposed_unit();
        let done = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: unit.clone(),
                without: Vec::new(),
            },
        )
        .unwrap();
        // the unit, the step, its two leaves and the ripple: five; the draft is not one
        assert_eq!(done.moves.len(), 5, "{:?}", done.moves);
        assert!(
            done.moves
                .iter()
                .all(|m| m.from == Stored::Proposed && m.to == Stored::Todo)
        );
        assert_eq!(done.moves[0].id, unit);
        assert_eq!(done.moves[0].why, "approved");
        assert_eq!(done.moves[1].why, "approved with its unit");
        let Report::Approve {
            todo,
            drafts,
            left_out,
            ..
        } = &done.report
        else {
            panic!()
        };
        assert_eq!((todo.len(), drafts.len(), left_out.len()), (5, 1, 0));
    }

    #[test]
    fn approve_without_drops_those_first_and_names_the_need_of_what_is_left() {
        let (plan, unit) = proposed_unit();
        let code = code();
        let computed = compute(&plan, &code);
        // the second leaf changes `rank_posts`, which the first does not touch: it can be left out
        let second = n(&plan, "1.1.2");
        let done = act(
            &plan,
            &computed,
            &you(),
            &Verb::Approve {
                id: unit.clone(),
                without: vec![second.clone()],
            },
        )
        .unwrap();
        let dropped: Vec<&Move> = done
            .moves
            .iter()
            .filter(|m| m.to == Stored::Dropped)
            .collect();
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].id, second);
        assert!(dropped[0].why.starts_with("left out of the approval of "));
        assert_eq!(
            done.moves.iter().filter(|m| m.to == Stored::Todo).count(),
            4
        );
    }

    #[test]
    fn approve_without_is_refused_when_what_is_left_needs_what_is_left_out() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let unit = r.raw(
            Some(&top),
            None,
            "title = \"Likes\"\nunit = true\nstate = \"proposed\"\n",
            &[],
        );
        let maker = r.leaf(
            &unit,
            "proposed",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        let reader = r.leaf(
            &unit,
            "proposed",
            &[
                T::changes("blog/feed.py::rank_posts", "rank by likes"),
                T::reads("blog/likes.py::count_likes", "the number to rank by"),
            ],
        );
        let plan = r.plan();
        let e = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: unit.clone(),
                without: vec![maker.clone()],
            },
        )
        .expect_err("the reader needs the maker");
        let text = said(&e);
        assert!(
            text.contains("1.2")
                && text.contains("needs 1.1")
                && text.contains("blog/likes.py::count_likes")
                && text.contains("which `--without` leaves out"),
            "{text}"
        );
        // leaving both out is not refused
        let done = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: unit,
                without: vec![maker, reader],
            },
        )
        .unwrap();
        assert_eq!(
            done.moves
                .iter()
                .filter(|m| m.to == Stored::Dropped)
                .count(),
            2
        );
        // not under it, a ripple, and not proposed
        let (plan, unit) = proposed_unit();
        let ripple = n(&plan, "1.1.1↳");
        let e = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: unit.clone(),
                without: vec![ripple],
            },
        )
        .expect_err("ripple");
        assert!(said(&e).contains("is a ripple"), "{}", said(&e));
        let e = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: unit.clone(),
                without: vec![unit.clone()],
            },
        )
        .expect_err("itself");
        assert!(said(&e).contains("is not under"), "{}", said(&e));
    }

    #[test]
    fn a_branch_is_approved_after_what_it_hangs_under() {
        let (plan, _) = proposed_unit();
        // the step hangs under a unit that is still proposed
        let step = n(&plan, "1.1");
        let e = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: step,
                without: Vec::new(),
            },
        )
        .expect_err("approve the unit first");
        let text = said(&e);
        assert!(
            text.contains("in the middle of a proposed plan") && text.contains("approve Likes ("),
            "{text}"
        );
        // a leaf deep in it is refused with the same top, not its parent
        let leaf = n(&plan, "1.1.2");
        let unit = n(&plan, "1");
        let e = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: leaf,
                without: Vec::new(),
            },
        )
        .expect_err("a leaf in the middle of a proposed unit");
        let text = said(&e);
        assert!(
            text.contains(&format!("approve Likes ({unit})"))
                && text.contains(&format!("vnoc task approve {unit}")),
            "{text}"
        );
        // a ripple is approved with its leaf
        let ripple = n(&plan, "1.1.1↳");
        let e = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: ripple,
                without: Vec::new(),
            },
        )
        .expect_err("ripple");
        assert!(said(&e).contains("approved with its leaf"), "{}", said(&e));
    }

    /// The project's task is proposed (an agent's plan split it): it is above the units, and what is approved is the unit, or one task that hangs on it.
    #[test]
    fn a_unit_under_a_proposed_project_task_is_a_top_and_so_is_a_task_that_hangs_on_it_with_no_unit()
     {
        let mut r = Rows::new();
        let top = r.raw(
            None,
            None,
            "title = \"Miniblog\"\nstate = \"proposed\"\n",
            &[],
        );
        let unit = r.raw(
            Some(&top),
            None,
            "title = \"Likes\"\nunit = true\nstate = \"proposed\"\n",
            &[],
        );
        let inner = r.leaf(
            &unit,
            "proposed",
            &[T::changes("blog/feed.py::rank_posts", "rank by likes")],
        );
        // a plan of one task, made with `add`: it hangs on the project's task and is no part of a unit
        let one = r.leaf(
            &top,
            "proposed",
            &[T::changes("blog/feed.py::build_feed", "the page")],
        );
        let plan = r.plan();
        let approve = |id: &TaskId| {
            run(
                &plan,
                &you(),
                &Verb::Approve {
                    id: id.clone(),
                    without: Vec::new(),
                },
            )
        };
        let done = approve(&unit).expect("a unit is the top of what is proposed");
        let Report::Approve { todo, .. } = &done.report else {
            panic!()
        };
        assert!(todo.contains(&unit) && todo.contains(&inner), "{todo:?}");
        assert!(
            !todo.contains(&top),
            "the project's task is not approved with it"
        );
        let done = approve(&one).expect("a plan of one task is approved");
        let Report::Approve { todo, .. } = &done.report else {
            panic!()
        };
        assert_eq!(todo, &vec![one.clone()]);
        // a task in the middle of the unit is refused, naming the unit and not the project
        let e = approve(&inner).expect_err("in the middle");
        let said = said(&e);
        assert!(said.contains(&format!("approve Likes ({unit})")), "{said}");
        assert!(!said.contains("Miniblog"), "{said}");
    }

    #[test]
    fn send_back_without_a_line_is_refused_and_with_one_changes_no_state() {
        let (plan, unit) = proposed_unit();
        for line in ["", "   "] {
            let e = run(
                &plan,
                &you(),
                &Verb::SendBack {
                    id: unit.clone(),
                    line: line.to_string(),
                    on: EntryId::entry(1).unwrap(),
                },
            )
            .expect_err("a line is required");
            assert!(said(&e).contains("needs a line"), "{}", said(&e));
        }
        let done = run(
            &plan,
            &you(),
            &Verb::SendBack {
                id: unit.clone(),
                line: "  Split the feed change.  ".to_string(),
                on: EntryId::entry(1).unwrap(),
            },
        )
        .unwrap();
        assert!(done.moves.is_empty());
        assert_eq!(
            done.sent_back,
            Some((
                unit.clone(),
                EntryId::entry(1).unwrap(),
                "Split the feed change.".to_string()
            ))
        );
        let Report::SendBack { again, .. } = &done.report else {
            panic!()
        };
        assert!(again.starts_with("vnoc task plan --replace "), "{again}");
    }

    #[test]
    fn the_record_a_proposal_is_the_latest_one_that_made_it_or_proposed_it() {
        use super::super::log::read;
        let log = read(concat!(
            r#"{"type":"made","id":"e1","by":"claude-A","at":"2026-12-01T09:02:00Z","how":"plan"}"#,
            "\n",
            r#"{"type":"note","id":"e2","by":"claude-A","at":"2026-12-01T09:03:00Z","text":"x"}"#,
            "\n",
            r#"{"type":"state","id":"e3","by":"claude-A","at":"2026-12-01T09:04:00Z","from":"draft","to":"proposed","why":"split"}"#,
            "\n",
            r#"{"type":"note","id":"e4","by":"claude-A","at":"2026-12-01T09:05:00Z","text":"y"}"#,
            "\n",
        ));
        assert_eq!(proposal_of(&log), EntryId::entry(3).unwrap());
        assert_eq!(proposal_of(&Log::default()), EntryId::entry(1).unwrap());
    }

    /// Four leaves of a unit: 1.1 done (its `User` is in the code), 1.2 doing, 1.3 todo, and 1.4 creates what is in the code already.
    fn started_unit() -> (Plan, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let unit = r.unit(&top, "Follow");
        r.leaf(
            &unit,
            "done",
            &[T::creates(
                "blog/models/user.py::User",
                "a user and who they follow",
            )],
        );
        r.leaf(
            &unit,
            "doing",
            &[T::changes(
                "blog/feed.py::build_feed",
                "only the posts of who they follow",
            )],
        );
        r.leaf(
            &unit,
            "todo",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "rank the follows first",
            )],
        );
        r.leaf(
            &unit,
            "todo",
            &[T::creates("blog/follows.py::follow", "follow one user")],
        );
        (r.plan(), unit)
    }

    #[test]
    fn drop_drops_what_is_open_keeps_what_is_done_and_says_what_stays_in_the_code() {
        let (plan, unit) = started_unit();
        let done = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: unit.clone(),
                why: "no follows in the first version".to_string(),
            },
        )
        .unwrap();
        // the unit, 1.2, 1.3 and 1.4 are dropped; 1.1 is done and has no move
        let moved: Vec<TaskId> = done.moves.iter().map(|m| m.id.clone()).collect();
        assert_eq!(moved.len(), 4, "{:?}", done.moves);
        assert!(!moved.contains(&n(&plan, "1.1")));
        assert_eq!(done.moves[0].why, "no follows in the first version");
        let Report::Drop {
            open_dropped,
            done_kept,
            stays,
            waiting,
            ..
        } = &done.report
        else {
            panic!()
        };
        assert_eq!((*open_dropped, *done_kept), (3, 1));
        assert!(waiting.is_empty());
        // what stays: the `User` that 1.1 created (in the code), and `build_feed`, changed by a leaf that was started. Not `rank_posts` (not started),
        // not `follow` (a `creates` that is not in the code)
        let stay: Vec<(&str, Option<&str>, Stored)> = stays
            .iter()
            .map(|s| (s.node.as_str(), s.number.as_deref(), s.was))
            .collect();
        assert_eq!(
            stay,
            vec![
                ("blog/models/user.py::User", Some("1.1"), Stored::Done),
                ("blog/feed.py::build_feed", Some("1.2"), Stored::Doing),
            ]
        );
    }

    #[test]
    fn a_done_leaf_may_be_dropped_while_it_has_not_landed_and_its_node_is_what_stays() {
        let (plan, _) = started_unit();
        let leaf = n(&plan, "1.1");
        let done = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: leaf.clone(),
                why: "the follow field is not wanted after all".to_string(),
            },
        )
        .unwrap();
        assert_eq!(
            done.moves
                .iter()
                .map(|m| (m.id.clone(), m.from, m.to))
                .collect::<Vec<_>>(),
            vec![(leaf, Stored::Done, Stored::Dropped)]
        );
        let Report::Drop {
            open_dropped,
            done_kept,
            done_dropped,
            stays,
            ..
        } = &done.report
        else {
            panic!()
        };
        assert_eq!((*open_dropped, *done_kept, *done_dropped), (0, 0, 1));
        assert_eq!(
            stays
                .iter()
                .map(|s| (s.node.as_str(), s.number.as_deref(), s.was))
                .collect::<Vec<_>>(),
            vec![("blog/models/user.py::User", Some("1.1"), Stored::Done)]
        );
    }

    #[test]
    fn a_dropped_tasks_ghosts_are_gone_and_those_who_read_them_wait_for_nothing() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let likes = r.unit(&top, "Likes");
        let maker = r.leaf(
            &likes,
            "todo",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        let badges = r.unit(&top, "Badges");
        let reader = r.leaf(
            &badges,
            "todo",
            &[
                T::changes("blog/feed.py::rank_posts", "a badge for the likes"),
                T::reads("blog/likes.py::count_likes", "the number to show"),
            ],
        );
        let plan = r.plan();
        let code = code();
        let computed = compute(&plan, &code);
        let count = Address::parse("blog/likes.py::count_likes").unwrap();
        assert!(computed.tree().ghost(&count).is_some());
        let done = act(
            &plan,
            &computed,
            &you(),
            &Verb::Drop {
                id: likes.clone(),
                why: "likes are out".to_string(),
            },
        )
        .unwrap();
        // 2.1 reads what 1.1 creates: the answer says so
        let Report::Drop { waiting, .. } = &done.report else {
            panic!()
        };
        assert_eq!(waiting.len(), 1, "{waiting:?}");
        assert_eq!(waiting[0].task, reader);
        assert_eq!(waiting[0].number.as_deref(), Some("2.1"));
        assert_eq!(waiting[0].because, "reads what this creates");
        assert_eq!(waiting[0].on, maker);
        assert_eq!(
            waiting[0].nodes,
            vec!["blog/likes.py::count_likes".to_string()]
        );
        // the plan with the moves made: the ghost is gone, and the reader still waits, for what nobody will make
        let after = {
            let mut r = Rows::new();
            let top = r.top("Miniblog");
            let likes = r.unit(&top, "Likes");
            r.leaf(
                &likes,
                "dropped",
                &[T::creates(
                    "blog/likes.py::count_likes",
                    "how many likes a post has",
                )],
            );
            let badges = r.unit(&top, "Badges");
            r.leaf(
                &badges,
                "todo",
                &[
                    T::changes("blog/feed.py::rank_posts", "a badge for the likes"),
                    T::reads("blog/likes.py::count_likes", "the number to show"),
                ],
            );
            r.plan()
        };
        let computed = compute(&after, &code);
        assert_eq!(
            computed.tree().ghosts().count(),
            0,
            "no node and no implied file is left"
        );
        assert!(!computed.is_ready(&n(&after, "2.1")));
    }

    #[test]
    fn drop_of_a_ripple_a_task_with_no_line_and_a_unit_with_nothing_open_is_refused() {
        let (plan, unit) = proposed_unit();
        let ripple = n(&plan, "1.1.1↳");
        let e = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: ripple,
                why: "no".to_string(),
            },
        )
        .expect_err("ripple");
        assert!(said(&e).contains("goes with its leaf"), "{}", said(&e));
        let e = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: unit,
                why: " ".to_string(),
            },
        )
        .expect_err("why");
        assert!(said(&e).contains("says why"), "{}", said(&e));
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let unit = r.unit(&top, "Done");
        r.leaf(
            &unit,
            "done",
            &[T::changes("blog/feed.py::rank_posts", "rank")],
        );
        let plan = r.plan();
        let e = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: unit,
                why: "no".to_string(),
            },
        )
        .expect_err("nothing open");
        assert!(said(&e).contains("nothing under"), "{}", said(&e));
    }

    #[test]
    fn a_ripple_is_dropped_with_its_leaf_and_a_parent_only_when_something_under_it_goes() {
        let (plan, unit) = proposed_unit();
        let done = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: unit.clone(),
                why: "off".to_string(),
            },
        )
        .unwrap();
        // the unit, the step, two leaves, the ripple, and the draft: six
        assert_eq!(done.moves.len(), 6, "{:?}", done.moves);
        assert!(done.moves.iter().any(|m| m.id == n(&plan, "1.1.1↳")));
        assert!(done.moves.iter().all(|m| m.to == Stored::Dropped));
    }
}
