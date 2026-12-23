//! What a session takes and leaves: `next` and `take` (`docs/29-tasks/loop/5-build/2-l1.md` commit 4, `model/00` §4), `note`, `finish` and `hand-back`
//! (commit 5).
//!
//! **Held and started are not the same.** A claim (`[claim]`) says a name holds a task, and reserves everything under it. A leaf is *started* when its
//! state is `doing`. Taking a parent writes one claim and starts one leaf; the other leaves stay `todo`.
//!
//! **No disk.** From what is read to one [`Taking`], [`Finishing`] or [`Leaving`]: what would be written, and what the answer is about. Nothing is
//! written here (the writes are [`super::act`]'s) and nothing is printed but a refusal's sentence. A command asks again **inside the store's lock**, on the
//! plan read there: that is what keeps two sessions from getting one leaf, and what a check that ran for minutes is held against.

use std::collections::BTreeMap;

use super::act::{stored_of, tree_of};
use super::beat;
use super::compute::{Computed, Shown};
use super::day;
use super::id::TaskId;
use super::log::{HandoffWhy, Log, Record};
use super::plan::Plan;
use super::plan_file::{Refusal, said};
use super::serve::numbered;
use super::task::Stored;
use super::told;
use super::who::{Reader, YOU};

/// The leaves this name has started: `doing`, under what it holds, in the order of the plan. **A command with no id means these.**
pub fn started(plan: &Plan, name: &str) -> Vec<TaskId> {
    plan.leaf_ids()
        .into_iter()
        .filter(|leaf| {
            plan.state(leaf) == Some(Stored::Doing)
                && plan.holder_of(leaf).is_some_and(|(_, c)| c.who == name)
        })
        .collect()
}

/// Whether a leaf was handed back as `waiting` and nobody has started it since: it comes after the others ([`Computed::next_order`]). Any other reason keeps
/// its place.
pub fn handed_back_waiting(log: &Log) -> bool {
    log.records
        .iter()
        .rev()
        .find_map(|r| match r {
            Record::Handoff(h) => Some(h.why == HandoffWhy::Waiting),
            Record::State(s) if s.to == Stored::Doing => Some(false),
            _ => None,
        })
        .unwrap_or(false)
}

/// Why a task may not be moved under `parent` (none: to the top), with what would work: the two ways a move can break who holds what. **Two claims on one
/// path** (`model/00` §8, S5), or **a started leaf out from under its claim** (S13), the task that moves or any leaf under it. Every other move is made: a
/// claim goes with its task, and what comes into a held task is reserved from then on. `under_its_name`: the words are said after the moved task's own name,
/// and it is *it* in them.
pub fn move_breaks(
    plan: &Plan,
    id: &TaskId,
    parent: Option<&TaskId>,
    under_its_name: bool,
    to: Reader,
) -> Option<(String, String)> {
    let name = |t: &TaskId| {
        if under_its_name && t == id {
            "it".to_string()
        } else {
            said(plan, t)
        }
    };
    let tree = tree_of(plan, id);
    let claim_on = |t: &TaskId| plan.task(t).and_then(|n| n.file.claim.as_ref());
    let above = parent.and_then(|p| plan.holder_of(p));
    if let Some((on, theirs)) = &above
        && let Some((mine, claim)) = tree.iter().find_map(|t| claim_on(t).map(|c| (t, c)))
    {
        return Some((
            format!(
                "{} holds {}, and it would go under {}, which {} holds: one claim on a path",
                to.name(&claim.who),
                name(mine),
                said(plan, on),
                to.name(&theirs.who)
            ),
            format!("{} finishes it or hands it back first", to.name(&claim.who)),
        ));
    }
    let under = parent.map_or_else(Vec::new, |p| plan.path_to(p));
    tree.iter()
        .filter(|leaf| plan.children(leaf).is_empty() && plan.state(leaf) == Some(Stored::Doing))
        .find_map(|leaf| {
            let (on, claim) = plan.holder_of(leaf)?;
            // a claim on the task that moves, or under it, goes with it
            (!tree.contains(&on) && !under.contains(&on)).then(|| {
                (
                    format!(
                        "{} is working on {}, and the move would take it out from under the claim on {}",
                        to.name(&claim.who),
                        name(leaf),
                        said(plan, &on)
                    ),
                    format!(
                        "{} finishes it or hands it back first, or {}",
                        to.name(&claim.who),
                        match to {
                            Reader::User => "you drop it",
                            Reader::Agent => "the user drops it",
                        }
                    ),
                )
            })
        })
}

/// Who asks, and what was read.
pub struct Asked<'a> {
    pub plan: &'a Plan,
    pub computed: &'a Computed<'a>,
    /// the name the claim is under: `claude-A`, `you`
    pub name: &'a str,
    /// the agent program (`claude`): a task may be assigned to it
    pub program: Option<&'a str>,
    /// the tasks' logs: which leaf was handed back as waiting, and when a holder last moved. A task whose log is not here has an empty one
    pub logs: &'a BTreeMap<TaskId, Log>,
    /// when each held task was last touched ([`beat::all`]): part of when a holder last moved
    pub beats: &'a BTreeMap<TaskId, i64>,
    /// the time now, in seconds since 1970, given: a refusal says how long ago a holder moved
    pub now: i64,
}

/// The answer of one `next` or `take`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// this leaf is started now
    Start { leaf: TaskId },
    /// one is started already (or two): no other is, by this command
    Started { leaves: Vec<TaskId> },
    /// `take` of the task held, with nothing started: nothing is written; `next` would start this leaf
    Idle { leaf: TaskId },
    /// held, and nothing under it can start: the leaves still open
    Held { open: Vec<TaskId> },
    /// held, and nothing under it is open any more: `done`, when some leaf of it is done
    NothingLeft { done: bool },
    /// nothing is held and nothing is ready for this name: the leaves still open where it was looked for
    Nothing { open: Vec<TaskId> },
}

/// What one command does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taking {
    /// the task this name holds after it; none when it holds nothing
    pub held: Option<TaskId>,
    /// whether the claim on `held` is written by this command
    pub claim: bool,
    /// the name the claim is taken from (`take --over`)
    pub over: Option<String>,
    pub answer: Answer,
}

impl Taking {
    fn held(held: &TaskId, answer: Answer) -> Taking {
        Taking {
            held: Some(held.clone()),
            claim: false,
            over: None,
            answer,
        }
    }

    fn claiming(task: &TaskId, answer: Answer) -> Taking {
        Taking {
            claim: true,
            ..Taking::held(task, answer)
        }
    }
}

/// `next [<id>]`: the started leaf is asked about; else the next leaf under what is held; else a leaf nobody holds, claimed and started.
pub fn next(asked: &Asked, under: Option<&TaskId>) -> Result<Taking, Vec<Refusal>> {
    let plan = asked.plan;
    if let Some(id) = under
        && plan.task(id).is_none()
    {
        return Err(missing(id));
    }
    let mine = plan.held_by(asked.name).into_iter().next();
    let Some(mine) = mine else {
        let scope: Vec<TaskId> = match under {
            Some(id) => tree_of(plan, id),
            None => plan.depth_first(),
        };
        return Ok(match asked.first(&scope, None) {
            Some(leaf) => Taking::claiming(&leaf, Answer::Start { leaf: leaf.clone() }),
            None => Taking {
                held: None,
                claim: false,
                over: None,
                answer: Answer::Nothing {
                    open: asked.open(&scope),
                },
            },
        });
    };
    let started = started(plan, asked.name);
    if !started.is_empty() {
        return Ok(Taking::held(&mine, Answer::Started { leaves: started }));
    }
    if let Some(id) = under
        && !plan.path_to(id).contains(&mine)
    {
        return Err(asked.one_claim(&mine, id));
    }
    let scope = under.unwrap_or(&mine);
    Ok(match asked.first(&tree_of(plan, scope), Some(&mine)) {
        Some(leaf) => Taking::held(&mine, Answer::Start { leaf }),
        None => Taking::held(&mine, asked.left(scope)),
    })
}

/// `take <id> [--over]`: the task is claimed, and one leaf of it is started.
pub fn take(asked: &Asked, id: &TaskId, over: bool) -> Result<Taking, Vec<Refusal>> {
    let plan = asked.plan;
    if plan.task(id).is_none() {
        return Err(missing(id));
    }
    let mine = plan.held_by(asked.name).into_iter().next();
    // the claim on it or above it, by another name
    let above = plan
        .holder_of(id)
        .filter(|(_, claim)| claim.who != asked.name);
    if let Some((on, claim)) = above {
        if !(over && on == *id) {
            return Err(asked.held_by_another(id, &on, &claim.who));
        }
        if let Some(mine) = &mine {
            return Err(asked.one_claim(mine, id));
        }
        return Ok(asked.take_over(id, &claim.who));
    }
    // a claim under it, by another name: one claim on a path (S5)
    for under in tree_of(plan, id).into_iter().skip(1) {
        if let Some(claim) = plan.task(&under).and_then(|n| n.file.claim.as_ref())
            && claim.who != asked.name
        {
            return Err(asked.held_by_another(id, &under, &claim.who));
        }
    }
    if let Some(mine) = mine {
        if mine == *id {
            return Ok(asked.again(&mine));
        }
        if !plan.path_to(id).contains(&mine) {
            return Err(asked.one_claim(&mine, id));
        }
        return asked.take_under(&mine, id);
    }
    asked.can_be_taken(id)?;
    if plan.children(id).is_empty() {
        return Ok(Taking::claiming(id, Answer::Start { leaf: id.clone() }));
    }
    let tree = tree_of(plan, id);
    // the claim is not written yet: what is under `id` is free
    Ok(match asked.first(&tree, None) {
        Some(leaf) => Taking::claiming(id, Answer::Start { leaf }),
        None => Taking::claiming(
            id,
            Answer::Held {
                open: asked.open(&tree),
            },
        ),
    })
}

/// A question with options: it is answered, never started and never finished (`model/00` §6), whoever it is assigned to.
fn is_question(plan: &Plan, leaf: &TaskId) -> bool {
    plan.task(leaf).is_some_and(|n| n.file.options.is_some())
}

/// The leaves among these that are still open.
fn open_of(plan: &Plan, computed: &Computed, among: &[TaskId]) -> Vec<TaskId> {
    among
        .iter()
        .filter(|t| plan.children(t).is_empty())
        .filter(|t| {
            !matches!(
                computed.shown(t),
                Some(Shown::Done | Shown::Dropped) | None
            )
        })
        .cloned()
        .collect()
}

/// What is left under a task that is held: the open leaves, or nothing.
fn left_under(plan: &Plan, computed: &Computed, scope: &TaskId) -> Answer {
    let mut open = open_of(plan, computed, &tree_of(plan, scope));
    // a held task whose last leaf went is a task with no subtasks and no write: there is nothing under it, not one draft
    if computed.shown(scope) == Some(Shown::Draft) {
        open.retain(|t| t != scope);
    }
    if open.is_empty() {
        Answer::NothingLeft {
            done: computed.counts(scope).done > 0,
        }
    } else {
        Answer::Held { open }
    }
}

impl Asked<'_> {
    /// Whether `next` gives this name the leaf: it is free (or under the claim on `held`), nothing keeps it from starting, and it is assigned to nobody or
    /// to this name or its program. A leaf assigned to you (a no-code one too) is never given to an agent, and a question to nobody: it is answered.
    fn gives(&self, leaf: &TaskId, held: Option<&TaskId>) -> bool {
        let plan = self.plan;
        if !plan.children(leaf).is_empty() || is_question(plan, leaf) {
            return false;
        }
        let free = plan.holder_of(leaf).is_none_or(|(on, _)| held == Some(&on));
        let takeable = match self.computed.shown(leaf) {
            Some(Shown::Ready | Shown::Reserved) => true,
            // yours to do by hand
            Some(Shown::NeedsYou) => self.name == YOU,
            _ => false,
        };
        let for_me = told::assigned(plan, leaf)
            .is_none_or(|a| a.value == self.name || Some(a.value.as_str()) == self.program);
        free && takeable && for_me
    }

    /// The leaf `next` gives among these tasks: the first in the order of [`Computed::next_order`].
    fn first(&self, among: &[TaskId], held: Option<&TaskId>) -> Option<TaskId> {
        let mut leaves: Vec<TaskId> = among
            .iter()
            .filter(|t| self.gives(t, held))
            .cloned()
            .collect();
        self.computed.next_order(&mut leaves, |leaf| {
            self.logs.get(leaf).is_some_and(handed_back_waiting)
        });
        leaves.into_iter().next()
    }

    /// The leaves among these that are still open.
    fn open(&self, among: &[TaskId]) -> Vec<TaskId> {
        open_of(self.plan, self.computed, among)
    }

    /// Why nothing starts under a task that is held.
    fn left(&self, scope: &TaskId) -> Answer {
        left_under(self.plan, self.computed, scope)
    }

    /// Who reads what this name is told.
    fn reader(&self) -> Reader {
        Reader::of(self.name)
    }

    /// `take` of the task held: what `next` would say, and nothing is written.
    fn again(&self, mine: &TaskId) -> Taking {
        let started = started(self.plan, self.name);
        let answer = if !started.is_empty() {
            Answer::Started { leaves: started }
        } else {
            match self.first(&tree_of(self.plan, mine), Some(mine)) {
                Some(leaf) => Answer::Idle { leaf },
                None => self.left(mine),
            }
        };
        Taking::held(mine, answer)
    }

    /// `take` of a task under the one held: no second claim (S5). A leaf named is started, beside another if one is; a part under it gives one leaf only
    /// when none is started.
    fn take_under(&self, mine: &TaskId, id: &TaskId) -> Result<Taking, Vec<Refusal>> {
        let plan = self.plan;
        self.can_be_taken(id)?;
        let started = started(plan, self.name);
        let answer = if plan.children(id).is_empty() {
            if started.contains(id) {
                Answer::Started {
                    leaves: vec![id.clone()],
                }
            } else {
                Answer::Start { leaf: id.clone() }
            }
        } else if !started.is_empty() {
            Answer::Started { leaves: started }
        } else {
            match self.first(&tree_of(plan, id), Some(mine)) {
                Some(leaf) => Answer::Start { leaf },
                None => self.left(id),
            }
        };
        Ok(Taking::held(mine, answer))
    }

    /// `--over`: the claim on `id` moves here. What was started stays started, and is this name's; with nothing started it goes on as a take.
    fn take_over(&self, id: &TaskId, from: &str) -> Taking {
        let plan = self.plan;
        let tree = tree_of(plan, id);
        let started: Vec<TaskId> = tree
            .iter()
            .filter(|t| plan.children(t).is_empty() && plan.state(t) == Some(Stored::Doing))
            .cloned()
            .collect();
        let answer = if !started.is_empty() {
            Answer::Started { leaves: started }
        } else {
            match self.first(&tree, Some(id)) {
                Some(leaf) => Answer::Start { leaf },
                None => self.left(id),
            }
        };
        Taking {
            over: Some(from.to_string()),
            ..Taking::claiming(id, answer)
        }
    }

    /// Whether `take` may name it: what is proposed, a draft, finished or dropped is not taken, and a question is answered, never started. A leaf that
    /// waits may be taken by name, and so may one assigned to somebody else, to you too (`model/00` §2: *nothing is refused*): the answer says it.
    fn can_be_taken(&self, id: &TaskId) -> Result<(), Vec<Refusal>> {
        let plan = self.plan;
        let leaf = plan.children(id).is_empty();
        let state = match self.computed.shown(id) {
            Some(Shown::Dropped) => Stored::Dropped,
            _ => stored_of(plan, id),
        };
        let see = format!("see it: `vnoc task show {id}`");
        let (why, fix) = match state {
            Stored::Proposed => (
                "is proposed: it is not approved yet".to_string(),
                format!(
                    "it waits for {} yes: `vnoc task approve {id}`",
                    self.reader().users()
                ),
            ),
            Stored::Draft => (
                "is a draft: it has no write yet".to_string(),
                format!("split it first: `vnoc task plan --under {id} --file <file>`"),
            ),
            Stored::Dropped => (
                "is dropped".to_string(),
                "plan it again: `vnoc task plan --file <file>`".to_string(),
            ),
            Stored::Done | Stored::Review if leaf => (
                format!("is {state}: there is nothing to start"),
                see.clone(),
            ),
            _ if !leaf && self.open(&tree_of(plan, id)).is_empty() => {
                ("has nothing open under it".to_string(), see.clone())
            }
            _ if leaf && is_question(plan, id) => (
                "is a question: it is answered, never started".to_string(),
                self.read_question(id),
            ),
            _ => return Ok(()),
        };
        Err(one(id, plan, why, fix))
    }

    /// Where a question is read; an agent asks the user.
    fn read_question(&self, id: &TaskId) -> String {
        match self.reader() {
            Reader::User => format!("see it: `vnoc task show {id}`"),
            Reader::Agent => format!("ask the user: `vnoc task show {id}` has it"),
        }
    }

    /// Another name has it: who, when it last moved, and the line that takes it over. `on` is the task the claim is on.
    fn held_by_another(&self, id: &TaskId, on: &TaskId, who: &str) -> Vec<Refusal> {
        let plan = self.plan;
        // the refusal is on `id`: it is not named again
        let (held, part) = if on == id {
            ("it".to_string(), "")
        } else if plan.path_to(id).contains(on) {
            (said(plan, on), ", and it is part of that claim")
        } else {
            (said(plan, on), ", which is part of it")
        };
        let moved = beat::last_moved(plan, self.logs, self.beats, on, who)
            .map_or(String::new(), |at| format!(", last moved {}", day::ago(&at, self.now)));
        let what = format!("{} holds {held}{part}{moved}", self.reader().name(who));
        one(
            id,
            plan,
            what,
            format!("take it over: `vnoc task take {on} --over`"),
        )
    }

    /// One claim for a name.
    fn one_claim(&self, mine: &TaskId, id: &TaskId) -> Vec<Refusal> {
        let plan = self.plan;
        let left = self.open(&tree_of(plan, mine));
        let of = if left.is_empty() {
            "nothing left open".to_string()
        } else {
            format!(
                "{} left: {}",
                left.len(),
                left.iter()
                    .map(|l| plan.label(l))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        one(
            id,
            plan,
            format!(
                "{} holds {} ({of}), and a name holds one task",
                self.name,
                said(plan, mine)
            ),
            format!("finish it, or hand it back first: `{}`", let_go_line(mine)),
        )
    }
}

// ------------------------------------------------------------------------------------------------------------------ leaving

/// **What a command with no id is about**: the leaf this name has started. The one function of `note`, `finish` and `hand-back`. `line` is the command
/// with that task named, as it can be run: what a refusal offers when several are started.
///
/// With none started, the words that were typed are of a leaf that is not there any more, so no line has them: while a leaf is left under what is held it
/// is `next` that says what to do, and with none left the part is closed, or let go. `as_name`: `--as`, when the command had it.
pub fn in_hand(
    plan: &Plan,
    computed: &Computed,
    name: &str,
    as_name: Option<&str>,
    line: &dyn Fn(&TaskId) -> String,
) -> Result<TaskId, Vec<Refusal>> {
    let with_name = as_name.map_or_else(String::new, |n| format!(" --as {n}"));
    let started = started(plan, name);
    let (why, fix) = match started.as_slice() {
        [one] => return Ok(one.clone()),
        [] => match plan.held_by(name).first() {
            Some(held) => match left_under(plan, computed, held) {
                Answer::NothingLeft { done } => (
                    format!(
                        "nothing is started, and nothing is left, under {}",
                        numbered(plan, held)
                    ),
                    if done {
                        format!("`vnoc task finish {held}{with_name}`")
                    } else {
                        format!("`{}{with_name}`", let_go_line(held))
                    },
                ),
                _ => (
                    format!("nothing is started under {}", numbered(plan, held)),
                    format!("`vnoc task next{with_name}`"),
                ),
            },
            None => (
                format!("nothing is started: {name} holds nothing"),
                format!("`vnoc task next{with_name}` first"),
            ),
        },
        several => (
            format!(
                "{} leaves are started, {}: say which",
                several.len(),
                several
                    .iter()
                    .map(|l| numbered(plan, l))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            several
                .iter()
                .map(|l| format!("`{}`", line(l)))
                .collect::<Vec<_>>()
                .join("\n"),
        ),
    };
    Err(vec![Refusal::new(None, why, fix)])
}

/// The task a `finish` or a `hand-back` is about: the leaf in hand ([`in_hand`]), or the one named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum About {
    InHand(TaskId),
    Named(TaskId),
}

impl About {
    pub fn task(&self) -> &TaskId {
        match self {
            About::InHand(id) | About::Named(id) => id,
        }
    }
}

/// Why a leaf under a finished parent is left open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Left {
    Draft,
    Proposed,
    /// a question is answered, never finished (`model/00` §6)
    Question,
    /// a task with no code is done when whoever it is assigned to says so (`model/00` §2)
    SaidBy(String),
}

/// What one `finish` closes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finishing {
    /// the leaves it makes `done`, in the order of the plan
    pub leaves: Vec<TaskId>,
    /// of them, the ones that were started
    pub started: Vec<TaskId>,
    /// the parents that close with them, the lowest first
    pub parents: Vec<TaskId>,
    /// the leaves under the parent named that stay open
    pub left: Vec<(TaskId, Left)>,
}

/// `finish`: the leaf in hand, or what was named. A leaf: it, started or not, when this name holds it. A parent: every leaf left under it. With either,
/// every parent whose last open leaf that is.
pub fn finish(asked: &Asked, about: &About) -> Result<Finishing, Vec<Refusal>> {
    let plan = asked.plan;
    let started = started(plan, asked.name);
    let id = about.task();
    match about {
        About::InHand(leaf) => {
            if !started.contains(leaf) {
                return Err(asked.gone(leaf));
            }
        }
        About::Named(id) => asked.may_finish(id)?,
    }
    let mut leaves: Vec<TaskId> = Vec::new();
    let mut left: Vec<(TaskId, Left)> = Vec::new();
    let named_parent = !plan.children(id).is_empty();
    if named_parent {
        for leaf in tree_of(plan, id) {
            if !plan.children(&leaf).is_empty() || asked.closed(&leaf) {
                continue;
            }
            let why = match plan.state(&leaf) {
                Some(Stored::Draft) => Some(Left::Draft),
                Some(Stored::Proposed) => Some(Left::Proposed),
                _ => asked.not_theirs(&leaf, &started, false),
            };
            match why {
                Some(why) => left.push((leaf, why)),
                None => leaves.push(leaf),
            }
        }
        let done = tree_of(plan, id).iter().any(|t| {
            plan.children(t).is_empty()
                && matches!(asked.computed.shown(t), Some(Shown::Done | Shown::Review))
        });
        if leaves.is_empty() && left.is_empty() && !done {
            return Err(one(
                id,
                plan,
                "nothing under it is done: there is nothing to finish".to_string(),
                format!("`{}`", let_go_line(id)),
            ));
        }
    } else {
        if let Some(why) = asked.not_theirs(id, &started, true) {
            let (why, fix) = match why {
                Left::Question => (
                    "is a question: it is answered, not finished".to_string(),
                    asked.read_question(id),
                ),
                Left::SaidBy(who) => (
                    format!(
                        "writes no code, and is done when {} says so",
                        asked.reader().name(&who)
                    ),
                    match who.as_str() {
                        YOU => "ask the user".to_string(),
                        _ => format!("see it: `vnoc task show {id}`"),
                    },
                ),
                Left::Draft | Left::Proposed => unreachable!("said of a state, not of whose it is"),
            };
            return Err(one(id, plan, why, fix));
        }
        leaves.push(id.clone());
    }
    let parents = asked.closing(&leaves, named_parent.then_some(id));
    Ok(Finishing {
        started: leaves
            .iter()
            .filter(|l| started.contains(l))
            .cloned()
            .collect(),
        leaves,
        parents,
        left,
    })
}

/// What one `hand-back` lets go of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leaving {
    /// the started leaves that are `todo` again, each with the note
    pub leaves: Vec<TaskId>,
    /// the task the note is on when no leaf was started
    pub note_on: Option<TaskId>,
    /// the claim that goes
    pub release: Option<TaskId>,
    /// the parent this name still holds
    pub still: Option<TaskId>,
}

/// `hand-back`: the leaf in hand, or what was named. The claim goes when it is on what was named; a claim above stays.
pub fn hand_back(asked: &Asked, about: &About, why: HandoffWhy) -> Result<Leaving, Vec<Refusal>> {
    let plan = asked.plan;
    let started = started(plan, asked.name);
    let id = about.task();
    if plan.task(id).is_none() {
        return Err(missing(id));
    }
    if let About::InHand(leaf) = about
        && !started.contains(leaf)
    {
        return Err(asked.gone(leaf));
    }
    let Some((on, claim)) = plan.holder_of(id) else {
        return Err(one(
            id,
            plan,
            "nobody holds it: there is nothing to hand back".to_string(),
            format!("see it: `vnoc task show {id}`"),
        ));
    };
    if claim.who != asked.name {
        return Err(asked.held_by_another(id, &on, &claim.who));
    }
    let leaf = plan.children(id).is_empty();
    // the leaf in hand goes by itself; a named task with the claim on it goes with all that is started under it
    let all = on == *id && (matches!(about, About::Named(_)) || leaf);
    let leaves: Vec<TaskId> = if all {
        let tree = tree_of(plan, id);
        started
            .iter()
            .filter(|l| tree.contains(l))
            .cloned()
            .collect()
    } else if started.contains(id) {
        vec![id.clone()]
    } else {
        return Err(one(
            id,
            plan,
            format!(
                "is part of what you hold, {}, and is not started",
                said(plan, &on)
            ),
            format!("let all of it go: `{}`", let_go_line(&on)),
        ));
    };
    if why == HandoffWhy::TooBig && !(leaf && leaves.len() == 1) {
        let fix = if leaves.is_empty() {
            format!("see it: `vnoc task show {id}`")
        } else {
            leaves
                .iter()
                .map(|l| format!("`vnoc task hand-back {l} --why too-big --next \"…\"`"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let what = if leaf {
            "was not started"
        } else {
            "has tasks under it"
        };
        return Err(one(
            id,
            plan,
            format!("{what}: only a leaf that was started is handed back as too big"),
            fix,
        ));
    }
    Ok(Leaving {
        note_on: leaves.is_empty().then(|| id.clone()),
        release: all.then(|| on.clone()),
        still: (!all).then(|| on.clone()),
        leaves,
    })
}

/// The line that lets a task go, as it can be run.
pub fn let_go_line(id: &TaskId) -> String {
    format!("vnoc task hand-back {id} --why stopped --next \"…\"")
}

impl Asked<'_> {
    /// Finished or dropped: not open any more.
    fn closed(&self, task: &TaskId) -> bool {
        matches!(
            self.computed.shown(task),
            Some(Shown::Done | Shown::Review | Shown::Dropped) | None
        )
    }

    /// Why a leaf is not this name's to call done, whoever holds it. A task assigned to you that writes code is finished by whoever holds it: nothing is
    /// refused (`model/00` §2). A leaf this name **started** (`started`) is its to finish, whoever it is assigned to; and you are never refused one you
    /// name (`named`), started or not.
    fn not_theirs(&self, leaf: &TaskId, started: &[TaskId], named: bool) -> Option<Left> {
        let plan = self.plan;
        if is_question(plan, leaf) {
            return Some(Left::Question);
        }
        if !told::is_no_code(plan, leaf) || started.contains(leaf) || (named && self.name == YOU) {
            return None;
        }
        told::assigned(plan, leaf)
            .map(|a| a.value)
            .filter(|a| a != self.name && Some(a.as_str()) != self.program)
            .map(Left::SaidBy)
    }

    /// Whether `finish` may name it: a task that is there, open, and held by this name.
    fn may_finish(&self, id: &TaskId) -> Result<(), Vec<Refusal>> {
        let plan = self.plan;
        if plan.task(id).is_none() {
            return Err(missing(id));
        }
        let leaf = plan.children(id).is_empty();
        let mine = plan.holder_of(id).is_some_and(|(_, c)| c.who == self.name);
        let state = match self.computed.shown(id) {
            Some(Shown::Dropped) => Stored::Dropped,
            _ => stored_of(plan, id),
        };
        let see = format!("see it: `vnoc task show {id}`");
        let refused = match state {
            Stored::Dropped => Some(("is dropped", see.clone())),
            Stored::Proposed => Some((
                "is proposed: it is not approved yet",
                format!(
                    "it waits for {} yes: `vnoc task approve {id}`",
                    self.reader().users()
                ),
            )),
            Stored::Done | Stored::Review if leaf => Some(("is finished already", see.clone())),
            // a held task whose last subtask went
            Stored::Draft
                if leaf && mine && plan.task(id).is_some_and(|n| n.file.claim.is_some()) =>
            {
                Some((
                    "has nothing under it, and no write",
                    format!("`{}`", let_go_line(id)),
                ))
            }
            Stored::Draft if leaf => Some((
                "is a draft: it has no write yet",
                format!("split it first: `vnoc task plan --under {id} --file <file>`"),
            )),
            _ => None,
        };
        if let Some((why, fix)) = refused {
            return Err(one(id, plan, why.to_string(), fix));
        }
        match plan.holder_of(id) {
            Some((_, claim)) if claim.who == self.name => Ok(()),
            Some((on, claim)) => Err(self.held_by_another(id, &on, &claim.who)),
            None if !leaf && self.open(&tree_of(plan, id)).is_empty() => Err(one(
                id,
                plan,
                "nobody holds it, and nothing under it is open".to_string(),
                see,
            )),
            None => Err(one(
                id,
                plan,
                "you do not hold it".to_string(),
                format!("take it first: `vnoc task take {id}`"),
            )),
        }
    }

    /// The parents that close when these leaves are done, the lowest first: each one above them, and the parent that was named with each one above it,
    /// that has no leaf open after. A parent that is a draft, proposed or dropped itself does not close.
    fn closing(&self, leaves: &[TaskId], named: Option<&TaskId>) -> Vec<TaskId> {
        let plan = self.plan;
        let order = plan.depth_first();
        let mut above: Vec<TaskId> = leaves
            .iter()
            .chain(named)
            .flat_map(|t| plan.path_to(t))
            .filter(|t| !plan.children(t).is_empty() && plan.state(t).is_none())
            .filter(|t| {
                let mut any = false;
                tree_of(plan, t)
                    .iter()
                    .filter(|l| plan.children(l).is_empty())
                    .all(|l| {
                        let finished = leaves.contains(l);
                        any |= finished
                            || matches!(self.computed.shown(l), Some(Shown::Done | Shown::Review));
                        finished || self.closed(l)
                    })
                    && any
            })
            .collect();
        above.sort_by_key(|t| {
            (
                std::cmp::Reverse(plan.path_to(t).len()),
                order.iter().position(|o| o == t),
            )
        });
        above.dedup();
        above
    }

    /// The leaf that was in hand, and is not: said with why, and nothing is written.
    pub fn gone(&self, leaf: &TaskId) -> Vec<Refusal> {
        let plan = self.plan;
        if plan.task(leaf).is_none() {
            return missing(leaf);
        }
        let why = match (self.computed.shown(leaf), plan.holder_of(leaf)) {
            (Some(Shown::Dropped), _) => "it was dropped".to_string(),
            (Some(Shown::Done | Shown::Review), _) => "it was finished".to_string(),
            (_, Some((_, claim))) if claim.who != self.name => {
                format!("{} holds it now", self.reader().name(&claim.who))
            }
            _ => "it was handed back".to_string(),
        };
        one(
            leaf,
            plan,
            format!("is not started by {} any more: {why}", self.name),
            format!("see it: `vnoc task show {leaf}`"),
        )
    }
}

fn one(id: &TaskId, plan: &Plan, why: String, fix: String) -> Vec<Refusal> {
    vec![Refusal::new(Some(&said(plan, id)), why, fix)]
}

fn missing(id: &TaskId) -> Vec<Refusal> {
    vec![Refusal::new(
        None,
        format!("there is no task {id}"),
        "see `vnoc task list --all`",
    )]
}
