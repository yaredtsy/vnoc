//! Your verbs on a plan: `approve`, `send-back`, `drop`, `delete`, `answer` ([`answer`]: your yes or no to an agent's proposal) (`docs/29-tasks/agents/02-commands.md` §6, `model/01` §2, `build/03` TK6); the two acts of
//! `next` and `take`, **claiming** and **starting** (`loop/5-build/2-l1.md` commit 4), with what one of those commands writes ([`take_up`]); and what
//! `note`, `finish` ([`close`]) and `hand-back` ([`leave`]) write (commit 5).
//!
//! **The state machine, with no disk.** One function for each verb: `(plan, computed, who, verb) → Result<Done, Vec<Refusal>>`. A [`Done`] is what would be
//! written: the state changes, each with its why; the `sent-back` line; the task that goes to the trash; and the report the command prints. Nothing is
//! written here: [`Done::write`] puts it on a store's [`Change`], under the lock, after reading the stored states again.
//!
//! **The arrows are data.** [`ARROWS`] is the table of `model/01` §2, from → to, by whom, with which verb, for the verbs that are built; every state change
//! made here is one row of it, so a change that is not an arrow cannot be written (`model/00` §8, S7). The test of this step walks the same table.
//!
//! **Who a command is by** is TK5's (`who.rs`): [`Who`] is what a `By` comes to for a verb that is only yours. You, or you *through* a known agent
//! program (its tool asked you first, D22), may. A writer that is not known is refused, naming `--as you`; a named agent is refused.

use std::collections::HashSet;

use serde::Serialize;

use super::code::Code;
use super::compute::{Computed, NeedKind};
use super::edit;
use super::ghost_tree::Presence;
use super::id::TaskId;
use super::log::{
    ClaimRecord, EntryId, Finish, FinishCheck, Handoff, HandoffWhy, Head, Log, Note, Q, Record,
    Release, ReleaseHow, SentBack, TouchHow, rounds,
};
use super::plan::Plan;
use super::plan_file::{Checked, Ctx, Intent, Pending, Refusal, append, said};
use super::store::{Change, Store, StoreError, TrashEntry};
use super::task::{Claim, Role, Stored};
use super::turn;
use super::who::{self, By, Env, Kind as ByKind, Reader};
use super::work::{Answer, Leaving, Taking};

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
                "`{verb}` is {}, and this command cannot tell who runs it: no terminal, no agent program's variables, no `--as`",
                Reader::Agent.users()
            ),
            "run it again with `--as you`",
        )]),
        Who::Agent(name) => Err(vec![Refusal::new(
            None,
            format!(
                "`{verb}` is {}: {name} is an agent, and an agent proposes (`vnoc task plan`) and does not decide",
                Reader::Agent.users()
            ),
            format!("what waits for {}: `vnoc task turn`", Reader::Agent.user()),
        )]),
    }
}

// ------------------------------------------------------------------------------------------------------------------ the arrows

/// The verbs that change a stored state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerbName {
    Approve,
    SendBack,
    Drop,
    Delete,
    /// `take`, and `next`: a leaf is started
    Take,
    /// `finish`: a leaf is done, started or (under `finish <parent>`, or by its id) never started
    Finish,
    /// `hand-back`: a started leaf is to be done again
    HandBack,
    /// `hand-back --why too-big`: it is a draft again
    TooBig,
}

impl VerbName {
    pub fn as_str(self) -> &'static str {
        match self {
            VerbName::Approve => "approve",
            VerbName::SendBack => "send-back",
            VerbName::Drop => "drop",
            VerbName::Delete => "delete",
            VerbName::Take => "take",
            VerbName::Finish => "finish",
            VerbName::HandBack | VerbName::TooBig => "hand-back",
        }
    }
}

/// Who an arrow is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    You,
    /// who holds the leaf, or a task above it (`model/00` §8, S13)
    Holder,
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

/// The arrows that are built, as data. The holder's are one leaf's: started, finished, handed back. `proposed → proposed` is *sent back*. `done → dropped` is an arrow too (`model/01` §2: *anything not landed*): nothing
/// has landed yet, so a done leaf named to `drop` goes, and its nodes are listed as what stays. A parent's drop keeps the leaves under it that are done
/// (`agents/02` §6's answer: *1 done kept*). `delete` is not a state change: it moves a task to the trash.
pub const ARROWS: &[Arrow] = &[
    arrow(Stored::Proposed, Stored::Todo, VerbName::Approve),
    arrow(Stored::Proposed, Stored::Proposed, VerbName::SendBack),
    arrow(Stored::Draft, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Proposed, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Todo, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Doing, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Review, Stored::Dropped, VerbName::Drop),
    arrow(Stored::Done, Stored::Dropped, VerbName::Drop),
    holders(Stored::Todo, Stored::Doing, VerbName::Take),
    holders(Stored::Doing, Stored::Done, VerbName::Finish),
    holders(Stored::Todo, Stored::Done, VerbName::Finish),
    holders(Stored::Doing, Stored::Todo, VerbName::HandBack),
    holders(Stored::Doing, Stored::Draft, VerbName::TooBig),
];

const fn holders(from: Stored, to: Stored, verb: VerbName) -> Arrow {
    Arrow {
        from,
        to,
        by: Actor::Holder,
        verb,
    }
}

/// The arrow a verb has from a state, if it has one.
pub fn arrow_of(from: Stored, verb: VerbName) -> Option<&'static Arrow> {
    ARROWS.iter().find(|a| a.from == from && a.verb == verb)
}

/// Why a verb has no arrow from a state, and what would work: said after the task's name. The text of the refusal the test table walks.
pub fn no_arrow(verb: VerbName, from: Stored, id: &TaskId) -> (String, String) {
    use Stored::*;
    match (verb, from) {
        (VerbName::Approve, Draft) => (
            "is a draft: it has no plan to approve yet".to_string(),
            format!("split it first: `vnoc task plan --under {id} --file <file>`"),
        ),
        (VerbName::Approve, Todo | Doing | Review | Done) => (
            format!("is {from}, not proposed: only a proposed plan is approved"),
            format!("see it: `vnoc task show {id}`"),
        ),
        (VerbName::Approve, Dropped) => (
            "is dropped, not proposed".to_string(),
            "plan it again: `vnoc task plan --file <file>`".to_string(),
        ),
        (VerbName::SendBack, Draft) => (
            "is a draft: there is no plan to send back".to_string(),
            format!("split it: `vnoc task plan --under {id} --file <file>`"),
        ),
        (VerbName::SendBack, Todo) => (
            "is approved (todo), not proposed: a plan is sent back before it is approved".to_string(),
            format!(
                "change it: `vnoc task edit {id}`; or call it off: `vnoc task drop {id} \"<why>\"`"
            ),
        ),
        (VerbName::SendBack, Doing) => (
            "is being worked on (doing): it is not a proposal".to_string(),
            format!("call it off: `vnoc task drop {id} \"<why>\"`"),
        ),
        (VerbName::SendBack, Review) => (
            "is in review: sending a finished leaf back comes with the review verbs, which are not built yet".to_string(),
            format!("call it off: `vnoc task drop {id} \"<why>\"`"),
        ),
        (VerbName::SendBack, Done) => (
            "is done: it was finished and passed".to_string(),
            "to take its code out: plan a removal, or use git".to_string(),
        ),
        (VerbName::SendBack, Dropped) => (
            "is dropped: there is nothing to send back".to_string(),
            "plan it again: `vnoc task plan --file <file>`".to_string(),
        ),
        (VerbName::Drop, Dropped) => (
            "is dropped already".to_string(),
            "see it: `vnoc task list --all --state dropped`".to_string(),
        ),
        (VerbName::Delete, Doing | Review | Done) => (
            format!("is {from}: a task with work started or finished is not deleted"),
            format!("drop it instead: `vnoc task drop {id} \"<why>\"`"),
        ),
        _ => (
            format!("is {from}: `{}` does not change it", verb.as_str()),
            format!("see it: `vnoc task show {id}`"),
        ),
    }
}

// ------------------------------------------------------------------------------------------------------------------ what a verb is

/// A verb of yours, with what it is given.
#[derive(Debug, Clone)]
pub enum Verb {
    /// a proposed task, or branch, or leaf; `without`: the tasks left out, and what is under them
    Approve {
        id: TaskId,
        without: Vec<TaskId>,
    },
    /// `on`: the record that was refused ([`proposal_of`]); `waiting`: what an agent proposed on the task and you have not answered ([`waiting_on`])
    SendBack {
        id: TaskId,
        line: String,
        on: EntryId,
        waiting: Vec<String>,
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

/// The proposals that wait on a task for your yes or no, by name: what [`answer`] can answer.
pub fn waiting_on(log: &Log) -> Vec<String> {
    turn::open_proposals(log)
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| ANSWERED.contains(name))
        .map(str::to_string)
        .collect()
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

/// A claim that `drop` or `delete` let go of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LetGo {
    pub task: TaskId,
    pub number: Option<String>,
    pub who: String,
}

/// The claims on a task and on every task under it, never one above it.
fn claims_under(plan: &Plan, id: &TaskId) -> Vec<LetGo> {
    tree_of(plan, id)
        .into_iter()
        .filter_map(|task| {
            let who = plan.task(&task)?.file.claim.as_ref()?.who.clone();
            Some(LetGo {
                number: plan.number(&task).map(str::to_string),
                task,
                who,
            })
        })
        .collect()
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
        /// who held it, or a task under it: let go
        #[serde(skip_serializing_if = "Vec::is_empty")]
        let_go: Vec<LetGo>,
    },
    Delete {
        task: TaskId,
        /// the tasks that went to the trash, the task first
        tasks: Vec<TaskId>,
        /// who waits for what went: said as `drop` says it
        #[serde(skip_serializing_if = "Vec::is_empty")]
        waiting: Vec<Waiting>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        let_go: Vec<LetGo>,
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
    /// the task that goes to the trash, and what is under it
    pub trash: Option<TaskId>,
    pub report: Report,
}

// ------------------------------------------------------------------------------------------------------------------ the states, as stored

/// A task's stored state, as it is written, and not as the plan adds its children up: a parent's own, a leaf's (a leaf with no write is
/// a draft, whatever it says).
pub fn stored_of(plan: &Plan, id: &TaskId) -> Stored {
    let Some(node) = plan.task(id) else {
        return Stored::Proposed;
    };
    if !plan.children(id).is_empty() {
        return node.file.state.unwrap_or(Stored::Todo);
    }
    plan.state(id).unwrap_or(Stored::Proposed)
}

/// The task, and everything under it: its subtasks, each with what is under it. The task first.
pub fn tree_of(plan: &Plan, id: &TaskId) -> Vec<TaskId> {
    fn walk(plan: &Plan, id: &TaskId, out: &mut Vec<TaskId>) {
        out.push(id.clone());
        for c in plan.children(id) {
            walk(plan, c, out);
        }
    }
    let mut out = Vec::new();
    walk(plan, id, &mut out);
    out
}

fn is_leaf(plan: &Plan, id: &TaskId) -> bool {
    plan.children(id).is_empty()
}

fn one(r: Refusal) -> Vec<Refusal> {
    vec![r]
}

fn refuse(id: &TaskId, plan: &Plan, why: String, fix: String) -> Vec<Refusal> {
    one(Refusal::new(Some(&said(plan, id)), why, fix))
}

fn missing(id: &TaskId) -> Vec<Refusal> {
    one(Refusal::new(
        None,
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
        Verb::SendBack {
            id,
            line,
            on,
            waiting,
        } => {
            only_you(who, "send-back")?;
            send_back(plan, &by, id, line, *on, waiting)
        }
        Verb::Drop { id, why } => {
            only_you(who, "drop")?;
            drop_task(plan, computed, &by, id, why)
        }
        Verb::Delete { id } => {
            only_you(who, "delete")?;
            delete(plan, computed, &by, id)
        }
    }
}

/// `restore` is the store's; it is yours.
pub fn restore(who: &Who) -> Result<(), Vec<Refusal>> {
    only_you(who, "restore")
}

/// `kinds --defaults` writes into the project's own settings; it is yours.
pub fn kinds_defaults(who: &Who) -> Result<(), Vec<Refusal>> {
    match who {
        Who::Agent(name) => Err(vec![Refusal::new(
            None,
            format!(
                "`kinds --defaults` is {}: {name} is an agent, and the kinds are the project's own settings (`.vnoc/vnoc.toml`)",
                Reader::Agent.users()
            ),
            "ask the user to run `vnoc task kinds --defaults`, or to write the kind into `.vnoc/vnoc.toml`",
        )]),
        _ => only_you(who, "kinds --defaults"),
    }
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
    let state = stored_of(plan, id);
    if arrow_of(state, VerbName::Approve).is_none() {
        let (why, fix) = no_arrow(VerbName::Approve, state, id);
        return Err(refuse(id, plan, why, fix));
    }
    // what is approved is **what is proposed under the task** (`model/00` §4: any task): the task itself, and everything under it that is still proposed
    if let Some(parent) = plan.parent(id)
        && stored_of(plan, parent) == Stored::Dropped
    {
        return Err(refuse(
            id,
            plan,
            format!("hangs under {}, which is dropped", said(plan, parent)),
            "plan it again under a task that is not".to_string(),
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
                format!("is not under {label}: `--without` leaves out a part of what is approved"),
                format!("name a task of `vnoc task list {id}`"),
            ));
            continue;
        }
        let at = stored_of(plan, w);
        if !matches!(at, Stored::Proposed | Stored::Draft) {
            refusals.extend(refuse(
                w,
                plan,
                format!("is {at}, not proposed: `--without` leaves out what is still a proposal"),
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
                    "needs {} ({}), which `--without` leaves out",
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
    let with = format!("approved with {}", super::brief::title_of(plan, id));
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
                why: if t == id {
                    "approved".to_string()
                } else {
                    with.clone()
                },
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
    waiting: &[String],
) -> Result<Done, Vec<Refusal>> {
    if plan.task(id).is_none() {
        return Err(missing(id));
    }
    let line = line.trim();
    if line.is_empty() {
        return Err(refuse(
            id,
            plan,
            "a no without words is the worst handoff: `send-back` needs a line".to_string(),
            format!("`vnoc task send-back {id} \"<what to change>\"`"),
        ));
    }
    let state = stored_of(plan, id);
    if arrow_of(state, VerbName::SendBack).is_none() {
        let (why, mut fix) = no_arrow(VerbName::SendBack, state, id);
        // what is meant by a no on an approved task with a proposal on it: the no of the proposal. A dropped task took its proposals with it
        if !waiting.is_empty() && state != Stored::Dropped {
            fix = waiting
                .iter()
                .map(|of| {
                    let of = if waiting.len() > 1 {
                        format!(" --of {of}")
                    } else {
                        String::new()
                    };
                    format!(
                        "say no to what was proposed: `vnoc task answer {id} no --why \"…\"{of}`"
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
        }
        return Err(refuse(id, plan, why, fix));
    }
    let again = format!("vnoc task plan --replace {id} --file <file>");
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
    let why = why.trim();
    if why.is_empty() {
        return Err(refuse(
            id,
            plan,
            "`drop` needs a line that says why: the plan keeps it".to_string(),
            format!("`vnoc task drop {id} \"<why>\"`"),
        ));
    }
    let state = stored_of(plan, id);
    if is_leaf(plan, id) && arrow_of(state, VerbName::Drop).is_none() {
        let (why, fix) = no_arrow(VerbName::Drop, state, id);
        return Err(refuse(id, plan, why, fix));
    }
    if state == Stored::Dropped {
        let (why, fix) = no_arrow(VerbName::Drop, state, id);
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
            "nothing under it is open: what is done stays".to_string(),
            "to take its code out: plan a removal, or use git".to_string(),
        ));
    }
    let open_set: HashSet<&TaskId> = open.iter().copied().collect();
    let mut dropped: Vec<TaskId> = Vec::new();
    for t in &tree {
        let goes = if is_leaf(plan, t) {
            open_set.contains(t)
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
    let waiting = waiting_for(plan, computed, &dropped_set, &tree_set);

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
            let_go: claims_under(plan, id),
        },
    })
}

/// Who waits for the tasks that go (`gone`, dropped or deleted), and are not in the tree that is taken out themselves. One line for each task, each thing
/// waited for and each way.
fn waiting_for(
    plan: &Plan,
    computed: &Computed,
    gone: &HashSet<&TaskId>,
    tree: &HashSet<&TaskId>,
) -> Vec<Waiting> {
    let mut waiting: Vec<Waiting> = Vec::new();
    for need in computed.needs() {
        if !gone.contains(&need.on) || tree.contains(&need.holder) {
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
    waiting
}

fn delete(plan: &Plan, computed: &Computed, by: &str, id: &TaskId) -> Result<Done, Vec<Refusal>> {
    if plan.task(id).is_none() {
        return Err(missing(id));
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
        // a task whose own work it is: its state is said, and it is not named again in a list
        let what = if is_leaf(plan, id) {
            format!(
                "is {}: a task with work started or finished is not deleted",
                stored_of(plan, id)
            )
        } else {
            format!(
                "has work started or finished ({}): a task like that is not deleted",
                started.join(", ")
            )
        };
        return Err(refuse(
            id,
            plan,
            what,
            if dropped {
                "it is dropped already: what was done stays in the plan, as the record of it"
                    .to_string()
            } else {
                format!("drop it instead: `vnoc task drop {id} \"<why>\"`")
            },
        ));
    }
    let tree_set: HashSet<&TaskId> = tree.iter().collect();
    let waiting = waiting_for(plan, computed, &tree_set, &tree_set);
    Ok(Done {
        verb: VerbName::Delete,
        by: by.to_string(),
        moves: Vec::new(),
        sent_back: None,
        trash: Some(id.clone()),
        report: Report::Delete {
            task: id.clone(),
            tasks: tree,
            waiting,
            let_go: claims_under(plan, id),
        },
    })
}

// ------------------------------------------------------------------------------------------------------------------ your answer

/// The proposals `answer` answers: the two names of an agent's proposal (`model/05` §2).
pub const ANSWERED: [&str; 2] = ["renamed", "replanned"];

/// The note beside a yes: who had proposed it.
fn yes_note(proposed_by: &str) -> String {
    format!("proposed by {proposed_by}, and you said yes")
}

/// Whether a record on the task's log is one that a yes to `proposal` writes beside its `answer`: the change it makes, and the note of who had proposed it.
pub fn written_by_a_yes(proposal: &super::log::Answer, record: &Record) -> bool {
    match record {
        Record::Note(n) => {
            n.text == yes_note(&proposal.head.by)
                || [("title", &proposal.title), ("description", &proposal.description)]
                    .into_iter()
                    .any(|(what, r)| r.as_ref().is_some_and(|r| n.text == edit::reworded(what, &r.was, &r.now)))
        }
        Record::Touch(t) => {
            t.how == TouchHow::Changed && proposal.text.as_deref() == Some(t.touch.node.to_string().as_str())
        }
        _ => false,
    }
}

/// Your yes or no, as typed.
#[derive(Debug, Clone, Default)]
pub struct YesNo {
    pub yes: bool,
    /// what a no says: required
    pub why: Option<String>,
    /// which proposal, when two wait on the task: `renamed` · `replanned`
    pub of: Option<String>,
}

/// What one answer writes.
#[derive(Debug, Clone)]
pub struct Answered {
    pub task: TaskId,
    /// `renamed` · `replanned`
    pub name: String,
    pub yes: bool,
    /// what was proposed, each word with what it was
    pub words: Vec<String>,
    pub proposed_by: String,
    /// the proposal's own record: a no is on it
    pub on: EntryId,
    pub why: Option<String>,
    /// what a yes makes: the edit or the rename, as your own. Empty on a no
    pub change: Checked,
}

impl Answered {
    /// The change, and on the task's log your answer: a yes is an `answer`, followed by who had proposed it; a no is a `sent-back` on the proposal.
    pub fn write(&self, change: &mut Change, by: &str, now: &str) -> Result<(), StoreError> {
        self.change.write(change, by, now)?;
        let records = if self.yes {
            vec![
                Pending::Accepted {
                    name: self.name.clone(),
                    why: self.why.clone(),
                },
                Pending::Note(yes_note(&self.proposed_by)),
            ]
        } else {
            vec![Pending::SentBack {
                on: self.on,
                text: self.why.clone().unwrap_or_default(),
            }]
        };
        append(change, &self.task, by, now, &records);
        Ok(())
    }
}

/// `answer <id> yes` · `answer <id> no --why "…"`: what it would write, or why not. `ctx` is **by you**: a yes makes the change as your own `edit`
/// does, after checking that the words are still the ones the proposal was written against, and that a node to rename is still not built.
pub fn answer(
    ctx: &Ctx,
    to: Reader,
    log: &Log,
    id: &TaskId,
    said_so: &YesNo,
) -> Result<Answered, Vec<Refusal>> {
    let plan = ctx.plan;
    let Some(node) = plan.task(id) else {
        return Err(missing(id));
    };
    let verb = if said_so.yes {
        "yes"
    } else {
        "no --why \"…\""
    };
    let line = |of: Option<&str>| {
        let of = of.map_or(String::new(), |n| format!(" --of {n}"));
        format!("`vnoc task answer {id} {verb}{of}`")
    };
    // a task that was dropped took its proposals with it
    let mut open: Vec<_> = if plan.state(id) == Some(Stored::Dropped) {
        Vec::new()
    } else {
        turn::open_proposals(log)
            .into_iter()
            .filter(|(name, _)| ANSWERED.contains(name))
            .collect()
    };
    if open.is_empty() {
        return Err(refuse(
            id,
            plan,
            format!("has no proposal that waits for {}", to.user()),
            "what does: `vnoc task turn`".to_string(),
        ));
    }
    if let Some(of) = said_so.of.as_deref() {
        let there: Vec<String> = open.iter().map(|(n, _)| line(Some(n))).collect();
        open.retain(|(name, _)| *name == of);
        if open.is_empty() {
            return Err(refuse(
                id,
                plan,
                format!("has no `{of}` proposal that waits for {}", to.user()),
                there.join("\n"),
            ));
        }
    }
    let [(name, proposal)] = open.as_slice() else {
        return Err(refuse(
            id,
            plan,
            "two proposals wait on it: say which one you answer".to_string(),
            open.iter()
                .map(|(n, a)| format!("{}: {}", line(Some(n)), turn::proposal_words(a).join(" · ")))
                .collect::<Vec<_>>()
                .join("\n"),
        ));
    };
    let why = said_so
        .why
        .as_deref()
        .map(str::trim)
        .filter(|w| !w.is_empty());
    if !said_so.yes && why.is_none() {
        return Err(refuse(
            id,
            plan,
            "a no says why".to_string(),
            line(said_so.of.as_deref()),
        ));
    }
    let change = if !said_so.yes {
        Checked::default()
    } else {
        let again = |what: &str, was: &str, is: &str| {
            refuse(
                id,
                plan,
                format!(
                    "the {what} was changed since this was proposed: it was \"{was}\", and it is \"{is}\" now"
                ),
                format!(
                    "`vnoc task answer {id} no --why \"…\"`, or change it yourself: `vnoc task edit {id}`"
                ),
            )
        };
        let made = if let Some(new) = &proposal.text {
            let then = match &proposal.q {
                Q::Situation { node, .. } => node.as_ref(),
                _ => None,
            };
            let is = node.file.write().map(|w| &w.node);
            if let (Some(then), Some(is)) = (then, is)
                && then != is
            {
                return Err(again("node", &then.to_string(), &is.to_string()));
            }
            edit::rename(ctx, id, new, None)
        } else {
            let title = node.file.title.as_str();
            let description = node.file.description.as_deref().unwrap_or("");
            if let Some(r) = &proposal.title
                && r.was != title
            {
                return Err(again("title", &r.was, title));
            }
            if let Some(r) = &proposal.description
                && r.was != description
            {
                return Err(again("description", &r.was, description));
            }
            edit::edit(
                ctx,
                id,
                &edit::EditSpec {
                    title: proposal.title.as_ref().map(|r| r.now.clone()),
                    description: proposal.description.as_ref().map(|r| r.now.clone()),
                    ..edit::EditSpec::default()
                },
            )
        };
        if made.is_refused() {
            return Err(made.refusals);
        }
        made
    };
    Ok(Answered {
        task: id.clone(),
        name: name.to_string(),
        yes: said_so.yes,
        words: turn::proposal_words(proposal),
        proposed_by: proposal.head.by.clone(),
        on: proposal.head.id,
        why: why.map(str::to_string),
        change,
    })
}

/// Why an answer was not written.
pub enum NotAnswered {
    Refused(Vec<Refusal>),
    Store(StoreError),
}

impl From<StoreError> for NotAnswered {
    fn from(e: StoreError) -> NotAnswered {
        NotAnswered::Store(e)
    }
}

/// [`answer`] and its write, under the store's lock: everything it is checked against is read there.
pub fn answer_now(
    store: &Store,
    code: &dyn Code,
    who: &Who,
    to: Reader,
    id: &TaskId,
    said_so: &YesNo,
    now: &str,
) -> Result<(Answered, u64), NotAnswered> {
    only_you(who, "answer").map_err(NotAnswered::Refused)?;
    let you = who::by(
        &Env {
            as_flag: Some(who::YOU.to_string()),
            ..Env::default()
        },
        "",
        &[],
    );
    let bare = store.place().is_bare();
    let mut writer = store.clone();
    writer.write::<Answered, NotAnswered>(|change| {
        let plan = change.plan();
        let ctx = Ctx {
            plan: &plan,
            code,
            notes: None,
            by: &you,
            intent: Intent::New,
            taken: HashSet::new(),
            bare,
            now: now.to_string(),
            old_plan: None,
        };
        let answered = answer(&ctx, to, &change.log(id), id, said_so).map_err(NotAnswered::Refused)?;
        answered.write(change, &who.text(), now)?;
        Ok(answered)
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
        if let Some(whole) = &self.trash {
            for t in tree_of(&plan, whole) {
                if matches!(
                    stored_of(&plan, &t),
                    Stored::Doing | Stored::Review | Stored::Done
                ) {
                    return Err(StoreError::Refused(format!(
                        "{} is {} now: a task with work started is not deleted. Drop it instead",
                        said(&plan, &t),
                        stored_of(&plan, &t)
                    )));
                }
            }
        }
        // the claims that go with it are the ones the check saw: a claim taken or let go since is not passed over in silence
        let (about, seen) = match &self.report {
            Report::Drop { task, let_go, .. } | Report::Delete { task, let_go, .. } => {
                (Some(task), let_go.as_slice())
            }
            Report::Approve { .. } | Report::SendBack { .. } => (None, &[][..]),
        };
        if let Some(task) = about
            && claims_under(&plan, task) != seen
        {
            return Err(StoreError::Refused(format!(
                "who holds {} changed while the command was checked. Run it again",
                said(&plan, task)
            )));
        }
        // let go first, then what becomes of the task
        for claim in seen {
            release(change, &claim.task, ReleaseHow::Stopped, &self.by, now)?;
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
            Some(whole) => change.trash(whole).map(Some),
            None => Ok(None),
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ claiming and starting

/// **Claiming**: `[claim]` and a `claim` record, on the task that was taken. No state changes.
fn claim(change: &mut Change, task: &TaskId, name: &str, by: &str, now: &str) -> Result<(), StoreError> {
    let mut file = change
        .task(task)
        .ok_or_else(|| StoreError::NoSuchTask(task.clone()))?;
    file.claim = Some(Claim {
        who: name.to_string(),
        via: None,
        since: Some(now.to_string()),
    });
    change.put_task(task, &file);
    let head = Head::new(change.next_entry(task), by, now);
    change.append(
        task,
        Record::Claim(ClaimRecord {
            head,
            who: name.to_string(),
        }),
    );
    Ok(())
}

/// The claim taken off a task, and why, in its log.
fn release(
    change: &mut Change,
    task: &TaskId,
    how: ReleaseHow,
    by: &str,
    now: &str,
) -> Result<(), StoreError> {
    let mut file = change
        .task(task)
        .ok_or_else(|| StoreError::NoSuchTask(task.clone()))?;
    file.claim = None;
    change.put_task(task, &file);
    let head = Head::new(change.next_entry(task), by, now);
    change.append(task, Record::Release(Release { head, how }));
    Ok(())
}

/// One leaf's state through one of the holder's arrows, with its record.
fn moved(
    change: &mut Change,
    leaf: &TaskId,
    from: Stored,
    verb: VerbName,
    why: &str,
    by: &str,
    now: &str,
) -> Result<(), StoreError> {
    let Some(arrow) = arrow_of(from, verb) else {
        return Err(StoreError::Refused(format!(
            "{leaf} is {from}: `{}` does not change it",
            verb.as_str()
        )));
    };
    let mut file = change
        .task(leaf)
        .ok_or_else(|| StoreError::NoSuchTask(leaf.clone()))?;
    file.state = Some(arrow.to);
    change.put_task(leaf, &file);
    append(
        change,
        leaf,
        by,
        now,
        &[Pending::State {
            from,
            to: arrow.to,
            why: why.to_string(),
        }],
    );
    Ok(())
}

/// **Starting**: one leaf, `todo → doing`, the one arrow of [`VerbName::Take`].
fn start(
    change: &mut Change,
    leaf: &TaskId,
    from: Stored,
    by: &str,
    now: &str,
) -> Result<(), StoreError> {
    moved(change, leaf, from, VerbName::Take, "started", by, now)
}

/// What one `next` or `take` writes, in one change: when the claim moves (`--over`), its release and a handoff with no words for the old holder; then the
/// claim; then the leaf that is started. `plan` is the plan the answer was made from, read under the same lock.
pub fn take_up(
    change: &mut Change,
    plan: &Plan,
    taking: &Taking,
    name: &str,
    by: &str,
    now: &str,
) -> Result<(), StoreError> {
    if let Some(task) = &taking.held {
        if let Some(from) = &taking.over {
            release(change, task, ReleaseHow::TakenOver, by, now)?;
            let head = Head::new(change.next_entry(task), from, now);
            change.append(
                task,
                Record::Handoff(Handoff {
                    head,
                    why: HandoffWhy::TakenOver,
                    next: None,
                    tried: None,
                    watch_out: None,
                }),
            );
        }
        if taking.claim {
            claim(change, task, name, by, now)?;
        }
    }
    if let Answer::Start { leaf } = &taking.answer
        && stored_of(plan, leaf) != Stored::Doing
    {
        start(change, leaf, stored_of(plan, leaf), by, now)?;
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------------------------ leaving

/// What `finish` was told of a leaf: what changed, or why nothing did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FinishNote {
    pub changed: Option<String>,
    pub left_out: Option<String>,
    pub unexpected: Option<String>,
    pub nothing: Option<String>,
}

/// Who writes the `finish` record of a parent: it closes because its last leaf did, and nobody said anything about it.
pub const VNOC: &str = "vnoc";

/// **Closing**, one function for a leaf and a parent: the `finish` record with the result of its check; a leaf is `done`; and the claim on it is let go.
/// A parent stores no state: its record, by `vnoc`, is all that says it closed. `plan` is the plan read under the same lock. No commit of git is asked
/// for or written.
pub fn close(
    change: &mut Change,
    plan: &Plan,
    task: &TaskId,
    note: &FinishNote,
    check: Option<&FinishCheck>,
    by: &str,
    now: &str,
) -> Result<(), StoreError> {
    let leaf = plan.children(task).is_empty();
    let records = change.log(task).records;
    // a round is closed by one `finish`: the next one is the next round, unless a `reopen` has opened it already
    let round = rounds(&records);
    let closed = records
        .iter()
        .any(|r| matches!(r, Record::Finish(f) if f.round == round));
    let note = if leaf {
        note.clone()
    } else {
        FinishNote::default()
    };
    let head = Head::new(change.next_entry(task), if leaf { by } else { VNOC }, now);
    change.append(
        task,
        Record::Finish(Finish {
            head,
            round: round + u32::from(closed),
            changed: note.changed,
            left_out: note.left_out,
            unexpected: note.unexpected,
            nothing: note.nothing,
            check: check.cloned(),
            commit: None,
        }),
    );
    if leaf {
        moved(
            change,
            task,
            stored_of(plan, task),
            VerbName::Finish,
            "finished",
            by,
            now,
        )?;
    }
    if change.task(task).is_some_and(|f| f.claim.is_some()) {
        release(change, task, ReleaseHow::Finish, by, now)?;
    }
    Ok(())
}

/// The words of a `hand-back`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandBack {
    pub why: HandoffWhy,
    pub next: Option<String>,
    pub tried: Option<String>,
    pub watch_out: Option<String>,
}

/// What one `hand-back` writes: the note on each leaf, which is `todo` again (or, too big, a draft); the note on the task itself when no leaf was
/// started; and the claim let go.
pub fn leave(
    change: &mut Change,
    plan: &Plan,
    leaving: &Leaving,
    words: &HandBack,
    by: &str,
    now: &str,
) -> Result<(), StoreError> {
    let note = |change: &mut Change, task: &TaskId| {
        let head = Head::new(change.next_entry(task), by, now);
        change.append(
            task,
            Record::Handoff(Handoff {
                head,
                why: words.why,
                next: words.next.clone(),
                tried: words.tried.clone(),
                watch_out: words.watch_out.clone(),
            }),
        );
    };
    for leaf in &leaving.leaves {
        note(change, leaf);
        let from = stored_of(plan, leaf);
        if words.why == HandoffWhy::TooBig {
            write_to_scope(change, leaf, by, now)?;
            moved(
                change,
                leaf,
                from,
                VerbName::TooBig,
                "handed back as too big",
                by,
                now,
            )?;
        } else {
            moved(
                change,
                leaf,
                from,
                VerbName::HandBack,
                "handed back",
                by,
                now,
            )?;
        }
    }
    if let Some(task) = &leaving.note_on {
        note(change, task);
    }
    if let Some(task) = &leaving.release {
        release(change, task, ReleaseHow::HandBack, by, now)?;
    }
    Ok(())
}

/// A leaf that was too big is a draft again (`model/08` §7): its write is its scope (`about`), and its reads go, as a draft has none. What the code
/// showed (`found`) stays.
fn write_to_scope(
    change: &mut Change,
    leaf: &TaskId,
    by: &str,
    now: &str,
) -> Result<(), StoreError> {
    let mut file = change
        .task(leaf)
        .ok_or_else(|| StoreError::NoSuchTask(leaf.clone()))?;
    let mut records: Vec<Pending> = Vec::new();
    let mut kept = Vec::new();
    for mut touch in std::mem::take(&mut file.touches) {
        if touch.found || touch.role == Role::About {
            kept.push(touch);
        } else if touch.role.is_write() {
            touch.role = Role::About;
            touch.from = None;
            records.push(Pending::Touch(TouchHow::Changed, Box::new(touch.clone())));
            kept.push(touch);
        } else {
            records.push(Pending::Touch(TouchHow::Removed, Box::new(touch)));
        }
    }
    file.touches = kept;
    change.put_task(leaf, &file);
    append(change, leaf, by, now, &records);
    Ok(())
}

/// `note`: one record on a task.
pub fn note(
    change: &mut Change,
    task: &TaskId,
    text: &str,
    command: Option<&str>,
    result: Option<&str>,
    by: &str,
    now: &str,
) {
    let head = Head::new(change.next_entry(task), by, now);
    change.append(
        task,
        Record::Note(Note {
            head,
            text: text.to_string(),
            command: command.map(str::to_string),
            result: result.map(str::to_string),
        }),
    );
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

    /// A project with a task that has one leaf in `state` (a draft is a leaf with no write), and the leaf's id.
    fn one_leaf(state: Stored) -> (Plan, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let whole = r.group(&top, "Feed");
        let leaf = if state == Stored::Draft {
            r.draft(&whole, "later")
        } else {
            r.leaf(
                &whole,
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
                waiting: Vec::new(),
            },
            VerbName::Drop => Verb::Drop {
                id: id.clone(),
                why: "not wanted".to_string(),
            },
            VerbName::Delete => Verb::Delete {
                id: plan.parent(id).cloned().expect("a parent"),
            },
            VerbName::Take | VerbName::Finish | VerbName::HandBack | VerbName::TooBig => {
                unreachable!("not a verb of yours")
            }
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
        // every arrow of yours is in the table above; the holder's is walked by `the_one_arrow_of_take_is_todo_to_doing`
        for a in ARROWS.iter().filter(|a| a.by == Actor::You) {
            assert!(
                table
                    .iter()
                    .any(|(v, s, e)| *v == a.verb && *s == a.from && *e == Ok(a.to)),
                "{a:?} is not tested"
            );
        }
    }

    #[test]
    fn the_one_arrow_of_take_is_todo_to_doing() {
        for state in STATES {
            let arrow = arrow_of(state, VerbName::Take);
            match state {
                Stored::Todo => assert_eq!(
                    arrow.map(|a| (a.to, a.by)),
                    Some((Stored::Doing, Actor::Holder))
                ),
                _ => assert!(arrow.is_none(), "{state} is started"),
            }
        }
    }

    /// The holder's arrows are these and no more (`model/01` §2): started, finished (also never started), handed back, a draft again.
    #[test]
    fn the_holders_arrows_are_to_start_to_finish_and_to_hand_back() {
        use Stored::*;
        let got: Vec<(Stored, Stored, VerbName)> = ARROWS
            .iter()
            .filter(|a| a.by == Actor::Holder)
            .map(|a| (a.from, a.to, a.verb))
            .collect();
        assert_eq!(
            got,
            [
                (Todo, Doing, VerbName::Take),
                (Doing, Done, VerbName::Finish),
                (Todo, Done, VerbName::Finish),
                (Doing, Todo, VerbName::HandBack),
                (Doing, Draft, VerbName::TooBig),
            ]
        );
    }

    /// `delete` is no arrow: it takes a task to the trash, with what is under it, and it is refused when anything in it is started or finished.
    #[test]
    fn delete_takes_a_task_with_nothing_started_and_refuses_one_with_work() {
        for state in STATES {
            let (plan, leaf) = one_leaf(state);
            let whole = plan.parent(&leaf).cloned().unwrap();
            let got = run(&plan, &you(), &Verb::Delete { id: whole.clone() });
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
                    assert_eq!(done.trash, Some(whole.clone()));
                    assert!(done.moves.is_empty());
                    let Report::Delete { tasks, .. } = &done.report else {
                        panic!()
                    };
                    assert_eq!(tasks, &tree_of(&plan, &whole));
                }
            }
        }
        // a leaf goes the same way: it is a task like any other
        let (plan, leaf) = one_leaf(Stored::Todo);
        let done =
            run(&plan, &you(), &Verb::Delete { id: leaf.clone() }).expect("a leaf is deleted");
        assert_eq!(done.trash, Some(leaf));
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
        use super::super::who::{Env, by};
        let program = Env {
            program: Some("claude".to_string()),
            session: Some("s1".to_string()),
            ..Env::default()
        };
        // a known program, no name: yours, through it
        assert_eq!(
            who(&by(&program, "", &[]), &program),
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
            who(&by(&named_you, "", &[]), &named_you).text(),
            "you, through claude"
        );
        // a name given is an agent's, in the program too
        let named = Env {
            as_flag: Some("claude-D".to_string()),
            ..program.clone()
        };
        assert_eq!(
            who(&by(&named, "", &[]), &named),
            Who::Agent("claude-D".to_string())
        );
        let var = Env {
            vnoc_agent: Some("claude-D".to_string()),
            ..program
        };
        assert_eq!(
            who(&by(&var, "", &[]), &var),
            Who::Agent("claude-D".to_string())
        );
        // a terminal is you; nothing at all is not known
        let terminal = Env {
            terminal: true,
            ..Env::default()
        };
        assert_eq!(
            who(&by(&terminal, "", &[]), &terminal),
            Who::You { through: None }
        );
        let none = Env::default();
        assert_eq!(who(&by(&none, "", &[]), &none), Who::Unknown);
    }

    /// A task with a step of three leaves and a branch of drafts; all proposed.
    fn proposed_unit() -> (Plan, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let whole = r.raw(
            Some(&top),
            None,
            "title = \"Likes\"\nstate = \"proposed\"\n",
            &[],
        );
        let step = r.raw(
            Some(&whole),
            None,
            "title = \"Store\"\nstate = \"proposed\"\n",
            &[],
        );
        r.leaf(
            &step,
            "proposed",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        r.leaf(
            &step,
            "proposed",
            &[T::changes("blog/feed.py::rank_posts", "rank by likes")],
        );
        r.leaf(
            &step,
            "proposed",
            &[T::changes("blog/feed.py::build_feed", "show the count")],
        );
        r.draft(&whole, "Show them");
        (r.plan(), whole)
    }

    #[test]
    fn approve_makes_the_unit_and_everything_under_it_todo_and_one_state_record_each() {
        let (plan, whole) = proposed_unit();
        let done = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: whole.clone(),
                without: Vec::new(),
            },
        )
        .unwrap();
        // the task, the step and its three leaves: five; the draft is not one
        assert_eq!(done.moves.len(), 5, "{:?}", done.moves);
        assert!(
            done.moves
                .iter()
                .all(|m| m.from == Stored::Proposed && m.to == Stored::Todo)
        );
        assert_eq!(done.moves[0].id, whole);
        assert_eq!(done.moves[0].why, "approved");
        assert!(
            done.moves[1].why == "approved with Likes",
            "{}",
            done.moves[1].why
        );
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
        let (plan, whole) = proposed_unit();
        let code = code();
        let computed = compute(&plan, &code);
        // the second leaf changes `rank_posts`, which the first does not touch: it can be left out
        let second = n(&plan, "1.1.2");
        let done = act(
            &plan,
            &computed,
            &you(),
            &Verb::Approve {
                id: whole.clone(),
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
        let whole = r.raw(
            Some(&top),
            None,
            "title = \"Likes\"\nstate = \"proposed\"\n",
            &[],
        );
        let maker = r.leaf(
            &whole,
            "proposed",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        let reader = r.leaf(
            &whole,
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
                id: whole.clone(),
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
                id: whole,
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
        // not under it, and not proposed
        let (plan, whole) = proposed_unit();
        let e = run(
            &plan,
            &you(),
            &Verb::Approve {
                id: whole.clone(),
                without: vec![whole.clone()],
            },
        )
        .expect_err("itself");
        assert!(said(&e).contains("is not under"), "{}", said(&e));
    }

    #[test]
    fn a_part_or_a_leaf_is_approved_alone_and_what_is_above_it_stays_proposed() {
        let (plan, whole) = proposed_unit();
        let approve = |id: &TaskId| {
            run(
                &plan,
                &you(),
                &Verb::Approve {
                    id: id.clone(),
                    without: Vec::new(),
                },
            )
            .expect("any task is approved: what is proposed under it")
        };
        // the part: itself and its three leaves
        let part = n(&plan, "1.1");
        let done = approve(&part);
        let moved: Vec<&TaskId> = done.moves.iter().map(|m| &m.id).collect();
        assert_eq!(moved.len(), 4, "{moved:?}");
        assert_eq!(moved[0], &part);
        assert!(!moved.contains(&&whole), "the unit above it stays proposed");
        assert_eq!(done.moves[0].why, "approved");
        // a leaf deep in it: itself alone
        let leaf = n(&plan, "1.1.2");
        let done = approve(&leaf);
        assert_eq!(
            done.moves.iter().map(|m| &m.id).collect::<Vec<_>>(),
            vec![&leaf]
        );
    }

    /// The project's task is proposed (an agent's plan split it): approving it approves what is proposed under it, and approving a task under it does not approve it.
    #[test]
    fn any_task_is_approved_with_what_is_proposed_under_it_the_project_too_and_never_what_is_above()
    {
        let mut r = Rows::new();
        let top = r.raw(
            None,
            None,
            "title = \"Miniblog\"\nstate = \"proposed\"\n",
            &[],
        );
        let whole = r.raw(
            Some(&top),
            None,
            "title = \"Likes\"\nstate = \"proposed\"\n",
            &[],
        );
        let inner = r.leaf(
            &whole,
            "proposed",
            &[T::changes("blog/feed.py::rank_posts", "rank by likes")],
        );
        // a plan of one task, made with `add`: it hangs on the project's task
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
        let Report::Approve { todo, .. } = &approve(&whole).expect("a plan").report.clone() else {
            panic!()
        };
        assert!(todo.contains(&whole) && todo.contains(&inner), "{todo:?}");
        assert!(
            !todo.contains(&top),
            "the project's task is not approved with it"
        );
        let Report::Approve { todo, .. } =
            &approve(&one).expect("a task of one leaf").report.clone()
        else {
            panic!()
        };
        assert_eq!(todo, &vec![one.clone()]);
        let Report::Approve { todo, .. } = &approve(&inner).expect("a leaf").report.clone() else {
            panic!()
        };
        assert_eq!(todo, &vec![inner.clone()]);
        // the top: everything proposed under it
        let Report::Approve { todo, .. } = &approve(&top).expect("the top").report.clone() else {
            panic!()
        };
        assert_eq!(todo.len(), 4, "{todo:?}");
    }

    #[test]
    fn send_back_without_a_line_is_refused_and_with_one_changes_no_state() {
        let (plan, whole) = proposed_unit();
        for line in ["", "   "] {
            let e = run(
                &plan,
                &you(),
                &Verb::SendBack {
                    id: whole.clone(),
                    line: line.to_string(),
                    on: EntryId::entry(1).unwrap(),
                    waiting: Vec::new(),
                },
            )
            .expect_err("a line is required");
            assert!(said(&e).contains("needs a line"), "{}", said(&e));
        }
        let done = run(
            &plan,
            &you(),
            &Verb::SendBack {
                id: whole.clone(),
                line: "  Split the feed change.  ".to_string(),
                on: EntryId::entry(1).unwrap(),
                waiting: Vec::new(),
            },
        )
        .unwrap();
        assert!(done.moves.is_empty());
        assert_eq!(
            done.sent_back,
            Some((
                whole.clone(),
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

    /// Four leaves of a task: 1.1 done (its `User` is in the code), 1.2 doing, 1.3 todo, and 1.4 creates what is in the code already.
    fn started_unit() -> (Plan, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let whole = r.group(&top, "Follow");
        r.leaf(
            &whole,
            "done",
            &[T::creates(
                "blog/models/user.py::User",
                "a user and who they follow",
            )],
        );
        r.leaf(
            &whole,
            "doing",
            &[T::changes(
                "blog/feed.py::build_feed",
                "only the posts of who they follow",
            )],
        );
        r.leaf(
            &whole,
            "todo",
            &[T::changes(
                "blog/feed.py::rank_posts",
                "rank the follows first",
            )],
        );
        r.leaf(
            &whole,
            "todo",
            &[T::creates("blog/follows.py::follow", "follow one user")],
        );
        (r.plan(), whole)
    }

    #[test]
    fn drop_drops_what_is_open_keeps_what_is_done_and_says_what_stays_in_the_code() {
        let (plan, whole) = started_unit();
        let done = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: whole.clone(),
                why: "no follows in the first version".to_string(),
            },
        )
        .unwrap();
        // the task, 1.2, 1.3 and 1.4 are dropped; 1.1 is done and has no move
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
        let likes = r.group(&top, "Likes");
        let maker = r.leaf(
            &likes,
            "todo",
            &[T::creates(
                "blog/likes.py::count_likes",
                "how many likes a post has",
            )],
        );
        let badges = r.group(&top, "Badges");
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
            let likes = r.group(&top, "Likes");
            r.leaf(
                &likes,
                "dropped",
                &[T::creates(
                    "blog/likes.py::count_likes",
                    "how many likes a post has",
                )],
            );
            let badges = r.group(&top, "Badges");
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
    fn drop_of_a_task_with_no_line_and_a_unit_with_nothing_open_is_refused() {
        let (plan, whole) = proposed_unit();
        let e = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: whole,
                why: " ".to_string(),
            },
        )
        .expect_err("why");
        assert!(said(&e).contains("says why"), "{}", said(&e));
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let whole = r.group(&top, "Done");
        r.leaf(
            &whole,
            "done",
            &[T::changes("blog/feed.py::rank_posts", "rank")],
        );
        let plan = r.plan();
        let e = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: whole,
                why: "no".to_string(),
            },
        )
        .expect_err("nothing open");
        assert!(said(&e).contains("nothing under"), "{}", said(&e));
    }

    #[test]
    fn a_unit_is_dropped_with_everything_open_under_it() {
        let (plan, whole) = proposed_unit();
        let done = run(
            &plan,
            &you(),
            &Verb::Drop {
                id: whole.clone(),
                why: "off".to_string(),
            },
        )
        .unwrap();
        // the task, the step, three leaves, and the draft: six
        assert_eq!(done.moves.len(), 6, "{:?}", done.moves);
        assert!(done.moves.iter().all(|m| m.to == Stored::Dropped));
    }
}
