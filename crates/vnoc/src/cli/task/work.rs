//! `vnoc task next | take` (`docs/29-tasks/loop/5-build/2-l1.md` commit 4): parse, ask `tasks/work.rs`, write with `tasks/act.rs`, print.
//!
//! **The answer is made inside the store's lock**, from the plan read there, and written before the lock is let go: two sessions that ask at once get two
//! leaves. A session's first one takes its name, as every write does. The brief of the leaf that was started is made from the plan as it is after the write,
//! and the logs as they were before it: a handoff somebody left is still what a new session reads first.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{Paint, World, pick, print_json, with_world};
use crate::cli::args::{TaskNextArgs, TaskTakeArgs};
use crate::cli::{Failure, Global, out};
use crate::tasks::act;
use crate::tasks::brief::{self, Brief, Ctx};
use crate::tasks::compute::{Computed, Shown, compute};
use crate::tasks::id::TaskId;
use crate::tasks::log::{Log, Record};
use crate::tasks::plan::Plan;
use crate::tasks::plan_file::Refusal;
use crate::tasks::serve::{numbered, time_of};
use crate::tasks::store::StoreError;
use crate::tasks::task::Stored;
use crate::tasks::told;
use crate::tasks::who::{self, By, Env, YOU};
use crate::tasks::work::{self, Answer, Asked, Taking};
use crate::tours::time;

/// How many of the leaves that cannot start are named: the rest are counted.
const NAMED: usize = 10;

pub async fn next(global: &Global, args: &TaskNextArgs) -> Result<(), Failure> {
    run(
        global,
        "task next",
        args.as_name.as_deref(),
        args.id.as_deref(),
        None,
    )
    .await
}

pub async fn take(global: &Global, args: &TaskTakeArgs) -> Result<(), Failure> {
    run(
        global,
        "task take",
        args.as_name.as_deref(),
        Some(&args.id),
        Some(args.over),
    )
    .await
}

/// Why nothing was written: every reason, or the store's.
enum Stop {
    Refused(Vec<Refusal>),
    Store(StoreError),
}

impl From<StoreError> for Stop {
    fn from(e: StoreError) -> Stop {
        Stop::Store(e)
    }
}

/// What the answer was made from, as it was under the lock, before the write.
struct Was {
    taking: Taking,
    by: By,
    plan: Plan,
    logs: BTreeMap<TaskId, Log>,
}

/// A leaf that is still open, and why it is not given.
#[derive(Serialize)]
struct Open {
    task: TaskId,
    number: Option<String>,
    why: String,
}

#[derive(Serialize)]
struct Said {
    /// `start` · `started` · `idle` · `held` · `nothing-left` · `nothing`
    answer: &'static str,
    /// whether a claim or a leaf's state was written
    written: bool,
    by: String,
    /// the task this name holds now
    #[serde(skip_serializing_if = "Option::is_none")]
    held: Option<TaskId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    taken_over_from: Option<String>,
    /// the leaf started, or the ones started already
    leaves: Vec<TaskId>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    open: Vec<Open>,
    #[serde(skip_serializing_if = "Option::is_none")]
    brief: Option<Brief>,
    /// the words said before the brief
    #[serde(skip)]
    words: String,
}

/// `over`: none for `next`; for `take`, whether `--over` was given.
async fn run(
    global: &Global,
    command: &'static str,
    as_name: Option<&str>,
    id: Option<&str>,
    over: Option<bool>,
) -> Result<(), Failure> {
    let env = Env::from_process(as_name);
    let ran = with_world(global, |world| {
        let id = id
            .map(|id| pick(global, command, world.plan, id))
            .transpose()?;
        let was = match write(world, &env, id.as_ref(), over) {
            Ok(was) => was,
            Err(Stop::Refused(refusals)) => {
                return Err(super::you::print_refusals(global, command, &refusals));
            }
            Err(Stop::Store(e)) => return Err(Failure::Environment(e.to_string())),
        };
        // the plan as it is now
        let after = world.store.read();
        let computed = compute(&after.plan, world.ctx.code);
        let said = said(world, &was, &after.plan, &computed, id.as_ref());
        let nothing_started = match (&was.taking.answer, over) {
            (Answer::Start { .. } | Answer::Idle { .. }, _) => false,
            // `take` that claims, or takes over, did what it was asked
            (_, Some(_)) => !was.taking.claim,
            (_, None) => true,
        };
        if global.json {
            print_json(command, &said)?;
        } else {
            let mut text = said.words.clone();
            if let Some(brief) = &said.brief {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(&brief::print(brief, &Paint));
            }
            out::text(&text)?;
        }
        if nothing_started {
            return Err(Failure::NotStarted);
        }
        Ok(())
    })
    .await?;
    match ran {
        Some(()) => Ok(()),
        None => Err(Failure::Usage(
            "there is no store of tasks here yet: `vnoc task plan` makes one".to_string(),
        )),
    }
}

/// The answer and its write, under one lock.
fn write(world: &World, env: &Env, id: Option<&TaskId>, over: Option<bool>) -> Result<Was, Stop> {
    let mut store = world.store.clone();
    let now = time::now();
    let (was, _rev) = store.write::<Was, Stop>(|change| {
        let plan = change.plan();
        let names = change.names_text();
        let by = who::by(env, &names, &plan.holders());
        let computed = compute(&plan, world.ctx.code);
        let logs: BTreeMap<TaskId, Log> = plan
            .depth_first()
            .into_iter()
            .map(|t| {
                let log = change.log(&t);
                (t, log)
            })
            .collect();
        let asked = Asked {
            plan: &plan,
            computed: &computed,
            name: &by.name,
            program: by.program(),
            logs: &logs,
        };
        let taking = match (over, id) {
            (Some(over), Some(id)) => work::take(&asked, id, over),
            _ => work::next(&asked, id),
        }
        .map_err(Stop::Refused)?;
        if let Some(text) = who::take_name(&by, &names) {
            change.put_names(&text);
        }
        act::take_up(change, &plan, &taking, &by.name, &by.text(), &now)?;
        Ok(Was {
            taking,
            by,
            plan,
            logs,
        })
    })?;
    Ok(was)
}

/// The words, and the brief when there is one to print.
fn said(
    world: &World,
    was: &Was,
    plan: &Plan,
    computed: &Computed,
    under: Option<&TaskId>,
) -> Said {
    let taking = &was.taking;
    let name = was.by.name.as_str();
    let label = |t: &TaskId| numbered(plan, t);
    let brief_of = |leaf: &TaskId| {
        brief::make(
            &Ctx {
                plan,
                computed,
                code: world.ctx.code,
                notes: world.ctx.notes,
                logs: &was.logs,
                today: world.ctx.today,
            },
            leaf,
        )
    };
    let mut lines: Vec<String> = Vec::new();
    let mut leaves: Vec<TaskId> = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    let mut brief = None;

    // the task held, when it is not the leaf the answer is about; and always when it is taken over
    if let Some(held) = &taking.held {
        let alone = match &taking.answer {
            Answer::Start { leaf } => leaf == held,
            Answer::Started { leaves } => leaves.as_slice() == [held.clone()],
            _ => false,
        };
        let from = taking
            .over
            .as_ref()
            .map(|from| format!(", taken over from {from}"));
        // asking about a started leaf, and saying that nothing is left, say that and no more: the sentence names the task
        let asking = from.is_none()
            && matches!(
                taking.answer,
                Answer::Started { .. } | Answer::NothingLeft { .. }
            );
        if !asking && (from.is_some() || !alone) {
            let (done, all) = computed.progress(held);
            let counts = if plan.children(held).is_empty() {
                String::new()
            } else {
                format!(
                    " · {all} {}, {done} done",
                    if all == 1 { "leaf" } else { "leaves" }
                )
            };
            lines.push(format!(
                "you hold {}{}{counts}",
                label(held),
                from.unwrap_or_default()
            ));
        }
    }

    let answer = match &taking.answer {
        Answer::Start { leaf } => {
            leaves.push(leaf.clone());
            // said, not refused: it was named, and it waits or is meant for another
            let waits: Vec<String> = was_waiting(world, was, leaf);
            if !waits.is_empty() {
                lines.push(format!(
                    "it was taken by name, and it waits for {}",
                    waits.join(", ")
                ));
            }
            if let Some(a) = told::assigned(plan, leaf)
                && a.value != name
                && Some(a.value.as_str()) != was.by.program()
            {
                lines.push(format!("it is assigned to {}", a.value));
            }
            let started = work::started(plan, name);
            if started.len() > 1 {
                lines.push(format!(
                    "{} leaves are started now: {}",
                    started.len(),
                    both(started.iter().map(label))
                ));
            }
            brief = brief_of(leaf);
            "start"
        }
        Answer::Started { leaves: started } => {
            leaves = started.clone();
            if let Some(from) = &taking.over {
                for leaf in started {
                    let (by, at) = started_by(was, leaf, from);
                    lines.push(format!(
                        "{by} started {}{at} and did not finish it: look at what is written before you write",
                        label(leaf)
                    ));
                }
                match started.as_slice() {
                    [one] => brief = brief_of(one),
                    several => lines.push(format!(
                        "which? {}",
                        several
                            .iter()
                            .map(|l| format!("`vnoc task show {l}`"))
                            .collect::<Vec<_>>()
                            .join(" · ")
                    )),
                }
            } else {
                match started.as_slice() {
                    [one] => lines.push(format!(
                        "{} is started. Is it done? yes: `vnoc task finish` · no: `vnoc task hand-back`, or go on with it.",
                        label(one)
                    )),
                    several => {
                        let with = |verb: &str| {
                            several
                                .iter()
                                .map(|l| format!("`vnoc task {verb} {l}`"))
                                .collect::<Vec<_>>()
                                .join(" or ")
                        };
                        lines.push(format!(
                            "{} are started. Are they done? yes: {} · no: {}, or go on with them.",
                            both(several.iter().map(label)),
                            with("finish"),
                            with("hand-back")
                        ));
                    }
                }
            }
            "started"
        }
        Answer::Idle { leaf } => {
            lines.push(format!(
                "nothing is started: `vnoc task next` starts {}",
                label(leaf)
            ));
            "idle"
        }
        Answer::Held { open: left } => {
            open = why_not(world, was, left);
            lines.push("nothing under it can start:".to_string());
            lines.extend(named(plan, &open));
            if let Some(held) = &taking.held {
                lines.push(format!("to let it go: `vnoc task hand-back {held}`"));
            }
            "held"
        }
        Answer::NothingLeft { done } => {
            if let Some(held) = &taking.held {
                let scope = under.unwrap_or(held);
                let what = if scope != held {
                    "`vnoc task next` goes on with the rest of what you hold".to_string()
                } else if *done {
                    format!("`vnoc task finish {held}`")
                } else {
                    format!("`vnoc task hand-back {held}`")
                };
                lines.push(format!("nothing is left under {}: {what}", label(scope)));
            }
            "nothing-left"
        }
        Answer::Nothing { open: left } => {
            open = why_not(world, was, left);
            if open.is_empty() {
                lines.push("nothing is ready: no leaf is open".to_string());
            } else {
                lines.push(format!("nothing is ready for {name}:"));
                lines.extend(named(plan, &open));
            }
            lines.push("see the plan: `vnoc task list --all`".to_string());
            "nothing"
        }
    };

    let words = lines.iter().map(|l| format!(" {l}\n")).collect();
    Said {
        answer,
        written: taking.claim || matches!(taking.answer, Answer::Start { .. }),
        by: was.by.text(),
        held: taking.held.clone(),
        taken_over_from: taking.over.clone(),
        leaves,
        open,
        brief,
        words,
    }
}

/// `2.3 a and 2.4 b`.
fn both(items: impl Iterator<Item = String>) -> String {
    let items: Vec<String> = items.collect();
    match items.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => items.join(""),
    }
}

/// The lines of the leaves that do not start.
fn named(plan: &Plan, open: &[Open]) -> Vec<String> {
    let mut lines: Vec<String> = open
        .iter()
        .take(NAMED)
        .map(|o| format!("  {} {}", numbered(plan, &o.task), o.why))
        .collect();
    if open.len() > NAMED {
        lines.push(format!("  and {} more", open.len() - NAMED));
    }
    lines
}

/// What a leaf waits for, each with who has it. From the plan as it was before the write: a leaf that is started waits for nothing.
fn was_waiting(world: &World, was: &Was, leaf: &TaskId) -> Vec<String> {
    let computed = compute(&was.plan, world.ctx.code);
    waits_for(&was.plan, &computed, leaf)
}

fn waits_for(plan: &Plan, computed: &Computed, leaf: &TaskId) -> Vec<String> {
    let mut on: Vec<&TaskId> = Vec::new();
    for need in computed.unmet(leaf) {
        if !on.contains(&&need.on) {
            on.push(&need.on);
        }
    }
    let mut waits: Vec<String> = on
        .into_iter()
        .map(|t| {
            let who = plan
                .holder_of(t)
                .map_or("nobody has it".to_string(), |(_, c)| {
                    format!("{} has it", c.who)
                });
            format!("{} ({who})", numbered(plan, t))
        })
        .collect();
    if let Some(item) = computed.item(leaf) {
        waits.extend(
            item.unresolved
                .iter()
                .map(|a| format!("{a}, which is nowhere")),
        );
    }
    waits
}

/// Each open leaf with why it is not given to this name.
fn why_not(world: &World, was: &Was, leaves: &[TaskId]) -> Vec<Open> {
    let plan = &was.plan;
    let computed = compute(plan, world.ctx.code);
    let name = was.by.name.as_str();
    leaves
        .iter()
        .map(|leaf| {
            let holder = plan.holder_of(leaf).filter(|(_, c)| c.who != name);
            let assigned = told::assigned(plan, leaf)
                .map(|a| a.value)
                .filter(|a| a != name && Some(a.as_str()) != was.by.program());
            let why = match (computed.shown(leaf), holder) {
                (Some(Shown::Doing), Some((_, claim))) => {
                    format!("is started: {} has it", claim.who)
                }
                (_, Some((on, claim))) if on == *leaf => format!("is {}'s", claim.who),
                (_, Some((on, claim))) => {
                    format!("is reserved: {} holds {}", claim.who, numbered(plan, &on))
                }
                (Some(Shown::Proposed), _) => "is proposed: it waits for your yes".to_string(),
                (Some(Shown::Draft), _) => "is a draft: it is not split yet".to_string(),
                (Some(Shown::Doing), _) => "is started".to_string(),
                (Some(Shown::Review), _) => "is in review".to_string(),
                (Some(Shown::Waiting), _) => {
                    format!("waits for {}", waits_for(plan, &computed, leaf).join(", "))
                }
                _ => match assigned {
                    Some(a) if a == YOU => "is assigned to you: it is done by hand".to_string(),
                    Some(a) => format!("is assigned to {a}"),
                    None => "is a question for you".to_string(),
                },
            };
            Open {
                task: leaf.clone(),
                number: plan.number(leaf).map(str::to_string),
                why,
            }
        })
        .collect()
}

/// Who started a leaf, and at what time: its last `todo → doing`. With no such record, the holder it is taken from.
fn started_by(was: &Was, leaf: &TaskId, from: &str) -> (String, String) {
    was.logs
        .get(leaf)
        .and_then(|log| {
            log.records.iter().rev().find_map(|r| match r {
                Record::State(s) if s.to == Stored::Doing => {
                    let at = time_of(&s.head.at);
                    let at = at.split_once(' ').map_or(at.as_str(), |(_, t)| t);
                    Some((s.head.by.clone(), format!(" at {at}")))
                }
                _ => None,
            })
        })
        .unwrap_or_else(|| (from.to_string(), String::new()))
}
