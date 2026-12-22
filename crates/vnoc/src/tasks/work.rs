//! What a session takes: `next` and `take` (`docs/29-tasks/loop/5-build/2-l1.md` commit 4, `model/00` §4).
//!
//! **Held and started are not the same.** A claim (`[claim]`) says a name holds a task, and reserves everything under it. A leaf is *started* when its
//! state is `doing`. Taking a parent writes one claim and starts one leaf; the other leaves stay `todo`.
//!
//! **No disk, no words.** From what is read to one [`Taking`]: what is claimed, and what the answer is. Nothing is written here (the two writes are
//! [`super::act::claim`] and [`super::act::start`]) and nothing is printed. The command asks again **inside the store's lock**, on the plan read there: that
//! is what keeps two sessions from getting one leaf.

use std::collections::BTreeMap;

use super::act::{stored_of, tree_of};
use super::compute::{Computed, Shown};
use super::id::TaskId;
use super::log::{HandoffWhy, Log, Record};
use super::plan::Plan;
use super::plan_file::{Refusal, said};
use super::serve::time_of;
use super::task::Stored;
use super::told;
use super::who::YOU;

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
/// claim goes with its task, and what comes into a held task is reserved from then on.
pub fn move_breaks(plan: &Plan, id: &TaskId, parent: Option<&TaskId>) -> Option<(String, String)> {
    let tree = tree_of(plan, id);
    let claim_on = |t: &TaskId| plan.task(t).and_then(|n| n.file.claim.as_ref());
    let above = parent.and_then(|p| plan.holder_of(p));
    if let Some((on, theirs)) = &above
        && let Some((mine, claim)) = tree.iter().find_map(|t| claim_on(t).map(|c| (t, c)))
    {
        return Some((
            format!(
                "{} holds {}, and it would go under {}, which {} holds: one claim on a path",
                claim.who,
                said(plan, mine),
                said(plan, on),
                theirs.who
            ),
            format!("{} finishes it or hands it back first", claim.who),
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
                        claim.who,
                        said(plan, leaf),
                        said(plan, &on)
                    ),
                    format!(
                        "{} finishes it or hands it back first, or you drop it",
                        claim.who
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

impl Asked<'_> {
    /// Whether `next` gives this name the leaf: it is free (or under the claim on `held`), nothing keeps it from starting, and it is assigned to nobody or
    /// to this name or its program. A leaf assigned to you (a no-code one too) is never an agent's.
    fn gives(&self, leaf: &TaskId, held: Option<&TaskId>) -> bool {
        let plan = self.plan;
        if !plan.children(leaf).is_empty() {
            return false;
        }
        let free = plan.holder_of(leaf).is_none_or(|(on, _)| held == Some(&on));
        let takeable = match self.computed.shown(leaf) {
            Some(Shown::Ready | Shown::Reserved) => true,
            // yours to do by hand; a question is answered, not started
            Some(Shown::NeedsYou) => {
                self.name == YOU && plan.task(leaf).is_some_and(|n| n.file.options.is_none())
            }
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
        among
            .iter()
            .filter(|t| self.plan.children(t).is_empty())
            .filter(|t| {
                !matches!(
                    self.computed.shown(t),
                    Some(Shown::Done | Shown::Dropped) | None
                )
            })
            .cloned()
            .collect()
    }

    /// Why nothing starts under a task that is held.
    fn left(&self, scope: &TaskId) -> Answer {
        let mut open = self.open(&tree_of(self.plan, scope));
        // a held task whose last leaf went is a task with no subtasks and no write: there is nothing under it, not one draft
        if self.computed.shown(scope) == Some(Shown::Draft) {
            open.retain(|t| t != scope);
        }
        if open.is_empty() {
            Answer::NothingLeft {
                done: self.computed.counts(scope).done > 0,
            }
        } else {
            Answer::Held { open }
        }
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

    /// Whether `take` may name it: what is proposed, a draft, finished or dropped is not taken, and an agent does not take what is yours. A leaf that
    /// waits may be taken by name, and so may one assigned to another program: the answer says it.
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
                format!("it waits for your yes: `vnoc task approve {id}`"),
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
            _ => {
                if leaf && self.name != YOU && told::is_yours(plan, id) {
                    (
                        "is assigned to you: it is never given to an agent".to_string(),
                        format!("it is done by hand: `vnoc task show {id}`"),
                    )
                } else {
                    return Ok(());
                }
            }
        };
        Err(one(id, plan, format!("{} {why}", said(plan, id)), fix))
    }

    /// When a holder last moved: the later of the claim's `since` and the last record it wrote on that task or under it.
    fn last_moved(&self, on: &TaskId, who: &str) -> Option<String> {
        let plan = self.plan;
        let since = plan
            .task(on)
            .and_then(|n| n.file.claim.as_ref())
            .and_then(|c| c.since.clone());
        let wrote = tree_of(plan, on)
            .iter()
            .filter_map(|t| self.logs.get(t))
            .flat_map(|log| &log.records)
            .filter_map(Record::head)
            // yours may be written through an agent program: `you, through claude`
            .filter(|h| h.by == who || (who == YOU && h.by.starts_with("you,")))
            .map(|h| h.at.clone())
            .max();
        since.into_iter().chain(wrote).max()
    }

    /// Another name has it: who, when it last moved, and the line that takes it over. `on` is the task the claim is on.
    fn held_by_another(&self, id: &TaskId, on: &TaskId, who: &str) -> Vec<Refusal> {
        let plan = self.plan;
        let part = if on == id {
            String::new()
        } else if plan.path_to(id).contains(on) {
            format!(", and {} is part of that claim", said(plan, id))
        } else {
            format!(", which is part of {}", said(plan, id))
        };
        let moved = self
            .last_moved(on, who)
            .map_or(String::new(), |at| format!(", last moved {}", time_of(&at)));
        let what = format!("{who} holds {}{part}{moved}", said(plan, on));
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
            format!("finish it, or hand it back first: `vnoc task hand-back {mine}`"),
        )
    }
}

fn one(id: &TaskId, plan: &Plan, why: String, fix: String) -> Vec<Refusal> {
    vec![Refusal::new(Some(&said(plan, id)), why, fix)]
}

fn missing(id: &TaskId) -> Vec<Refusal> {
    vec![Refusal::new(
        Some(id.as_str()),
        format!("there is no task {id}"),
        "see `vnoc task list --all`",
    )]
}
