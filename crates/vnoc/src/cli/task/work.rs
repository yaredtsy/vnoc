//! `vnoc task next | take` (`docs/29-tasks/loop/5-build/2-l1.md` commit 4) and `note | finish | hand-back` (commit 5): parse, ask `tasks/work.rs`, write
//! with `tasks/act.rs`, print.
//!
//! **The answer is made inside the store's lock**, from the plan read there, and written before the lock is let go: two sessions that ask at once get two
//! leaves. A session's first one takes its name, as every write does. The brief of the leaf that was started is made from the plan as it is after the write,
//! and the logs as they were before it: a handoff somebody left is still what a new session reads first.
//!
//! **A check runs with no lock held.** `finish` reads the plan, runs the checks, then takes the lock and reads it again: what changed meanwhile is held
//! against what was read, and a check that is wanted only now (a sibling was finished, so the parent closes) is run before the lock is asked for again.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{Paint, World, pick, print_json, with_world};
use crate::cli::args::{
    HandBackWhy, TaskFinishArgs, TaskHandBackArgs, TaskNextArgs, TaskNoteArgs, TaskTakeArgs,
};
use crate::cli::{Failure, Global, out};
use crate::tasks::act::{self, FinishNote, HandBack};
use crate::tasks::beat;
use crate::tasks::brief::{self, Brief, Ctx};
use crate::tasks::check_run::{self, Ran};
use crate::tasks::commits::{self, Say};
use crate::tasks::compute::{Computed, Shown, compute};
use crate::tasks::day;
use crate::tasks::ghost_tree::gone;
use crate::tasks::id::TaskId;
use crate::tasks::log::{FinishCheck, HandoffWhy, Log, Record, rounds};
use crate::tasks::news::{self, News};
use crate::tasks::plan::Plan;
use crate::tasks::plan_file::Refusal;
use crate::tasks::serve::numbered;
use crate::tasks::store::{Change, StoreError};
use crate::tasks::task::{Role, Stored};
use crate::tasks::told;
use crate::tasks::who::{self, By, Env, Reader};
use crate::tasks::work::{self, About, Answer, Asked, Finishing, Leaving, Left, Taking};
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

/// Why nothing was written: every reason, or the store's; or a check that has to run first.
enum Stop {
    Refused(Vec<Refusal>),
    Store(StoreError),
    /// the tasks whose check has not run, each with the command
    Unchecked(Vec<(TaskId, String)>),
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
    /// what others changed: said first
    #[serde(skip_serializing_if = "Vec::is_empty")]
    news: Vec<String>,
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
        let news = news_of(global, world, &env, as_name)?;
        let id = id
            .map(|id| pick(global, command, world.plan, id))
            .transpose()?;
        let was = match write(world, &env, id.as_ref(), over) {
            Ok(was) => was,
            Err(Stop::Refused(refusals)) => return Err(refused(global, world, command, &news, &refusals)),
            Err(Stop::Store(e)) => return Err(Failure::Environment(e.to_string())),
            Err(Stop::Unchecked(_)) => unreachable!("`next` and `take` run no check"),
        };
        // the plan as it is now
        let after = world.store.read();
        let computed = compute(&after.plan, world.ctx.code);
        let mut said = said(world, &was, &after.plan, &computed, id.as_ref(), as_name);
        said.news = news.lines.clone();
        let nothing_started = match (&was.taking.answer, over) {
            (Answer::Start { .. } | Answer::Idle { .. }, _) => false,
            // `take` that claims, or takes over, did what it was asked
            (_, Some(_)) => !was.taking.claim,
            (_, None) => true,
        };
        if global.json {
            let _ = news.keep(world.store.dir());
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
        // what this command wrote, and what it holds now, is not told again; a file that cannot be written stops nothing
        let _ = news.keep_after(world.store, &after.plan, &was.by.name);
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
        let logs = logs_of(change, &plan);
        let beats = beat::all(world.store.dir());
        let asked = Asked {
            plan: &plan,
            computed: &computed,
            name: &by.name,
            program: by.program(),
            logs: &logs,
            beats: &beats,
            now: world.ctx.now,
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

/// What others changed (`tasks/news.rs`), made from the store before the command's own write. As text it is printed here, before anything else, also
/// when the command is then refused; with `--json` it is in the answer, and counts as told when that is printed. With nothing to say the file is left
/// as it is until the command has worked. A file that cannot be written never stops the command.
fn news_of(global: &Global, world: &World, env: &Env, as_name: Option<&str>) -> Result<News, Failure> {
    let news = news::look(world.store, world.plan, &by_of(world, env).name, as_name);
    if !global.json && !news.lines.is_empty() {
        out::text(&format!("{}\n\n", news.lines.join("\n")))?;
        let _ = news.keep(world.store.dir());
    }
    Ok(news)
}

/// The reasons of a command that says what others changed.
fn refused(global: &Global, world: &World, command: &'static str, news: &News, refusals: &[Refusal]) -> Failure {
    // a command that is refused writes nothing but what it has said
    if global.json && !news.lines.is_empty() {
        let _ = news.keep(world.store.dir());
    }
    super::you::print_refusals_told(global, command, refusals, &news.lines)
}

/// The words, and the brief when there is one to print. `as_name`: `--as`, when the command had it: a line it offers runs under the same name.
fn said(
    world: &World,
    was: &Was,
    plan: &Plan,
    computed: &Computed,
    under: Option<&TaskId>,
    as_name: Option<&str>,
) -> Said {
    let taking = &was.taking;
    let name = was.by.name.as_str();
    let to = Reader::of(name);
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
                now: world.ctx.now,
                reader: to,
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
            .map(|from| format!(", taken over from {}", to.name(from)));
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
                lines.push(format!("it is assigned to {}", to.name(&a.value)));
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
                    let (by, at) = started_by(was, leaf, from, world.ctx.now);
                    lines.push(format!(
                        "{} started {}{at} and did not finish it: look at what is written before you write",
                        to.name(&by),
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
                // the two lines as they run: `finish` says what changed, `hand-back` why and where the next one goes on
                let finish = flags(&[("--changed", Some("…"))], as_name);
                let back = format!(
                    " --why stopped{}",
                    flags(&[("--next", Some("…"))], as_name)
                );
                match started.as_slice() {
                    [one] => lines.push(format!(
                        "{} is started. Is it done? yes: `vnoc task finish{finish}` · no: `vnoc task hand-back{back}`, or go on with it.",
                        label(one)
                    )),
                    several => {
                        let with = |verb: &str, rest: &str| {
                            several
                                .iter()
                                .map(|l| format!("`vnoc task {verb} {l}{rest}`"))
                                .collect::<Vec<_>>()
                                .join(" or ")
                        };
                        lines.push(format!(
                            "{} are started. Are they done? yes: {} · no: {}, or go on with them.",
                            both(several.iter().map(label)),
                            with("finish", &finish),
                            with("hand-back", &back)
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
                lines.push(format!("to let it go: `{}`", work::let_go_line(held)));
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
                    format!("`{}`", work::let_go_line(held))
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
        news: Vec::new(),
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
    waits_for(&was.plan, &computed, leaf, Reader::of(&was.by.name))
}

fn waits_for(plan: &Plan, computed: &Computed, leaf: &TaskId, to: Reader) -> Vec<String> {
    let mut on: Vec<&TaskId> = Vec::new();
    for need in computed.unmet(leaf) {
        if !on.contains(&&need.on) {
            on.push(&need.on);
        }
    }
    let mut waits: Vec<String> = on
        .into_iter()
        .map(|t| {
            // what is gone says how it stands, as the brief's WAITS FOR does, and nobody has it
            if let Some(gone) = gone(plan, t) {
                return format!("{} ({}, nobody has it)", numbered(plan, t), gone.word());
            }
            let who = plan
                .holder_of(t)
                .map_or("nobody has it".to_string(), |(_, c)| {
                    format!("{} has it", to.name(&c.who))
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
    let to = Reader::of(name);
    leaves
        .iter()
        .map(|leaf| {
            let holder = plan.holder_of(leaf).filter(|(_, c)| c.who != name);
            let assigned = told::assigned(plan, leaf)
                .map(|a| a.value)
                .filter(|a| a != name && Some(a.as_str()) != was.by.program());
            let why = match (computed.shown(leaf), holder) {
                (Some(Shown::Doing), Some((_, claim))) => {
                    format!("is started: {} has it", to.name(&claim.who))
                }
                (_, Some((on, claim))) if on == *leaf => format!("is {}'s", to.name(&claim.who)),
                (_, Some((on, claim))) => {
                    format!("is reserved: {} holds {}", to.name(&claim.who), numbered(plan, &on))
                }
                (Some(Shown::Proposed), _) => is_proposed(to),
                (Some(Shown::Draft), _) => "is a draft: it is not split yet".to_string(),
                (Some(Shown::Doing), _) => "is started".to_string(),
                (Some(Shown::Review), _) => "is in review".to_string(),
                (Some(Shown::Waiting), _) => {
                    format!("waits for {}", waits_for(plan, &computed, leaf, to).join(", "))
                }
                _ => match &assigned {
                    // whoever it is assigned to, it is answered, not started
                    _ if plan.task(leaf).is_some_and(|n| n.file.options.is_some()) => {
                        let whose = match (&assigned, told::assigned(plan, leaf)) {
                            (Some(other), _) => to.name(other),
                            // to this name, or its program
                            (None, Some(_)) => "you",
                            (None, None) => to.user(),
                        };
                        format!("is a question for {whose}")
                    }
                    Some(a) => format!("is assigned to {}", to.name(a)),
                    None => "is not given".to_string(),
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

/// A proposed task under what was asked for: whose yes it waits for.
fn is_proposed(to: Reader) -> String {
    format!("is proposed: it waits for {} yes", to.users())
}

/// Who started a leaf, and how long ago: its last `todo → doing`. With no such record, the holder it is taken from.
fn started_by(was: &Was, leaf: &TaskId, from: &str, now: i64) -> (String, String) {
    was.logs
        .get(leaf)
        .and_then(|log| {
            log.records.iter().rev().find_map(|r| match r {
                Record::State(s) if s.to == Stored::Doing => {
                    Some((s.head.by.clone(), format!(" {}", day::ago(&s.head.at, now))))
                }
                _ => None,
            })
        })
        .unwrap_or_else(|| (from.to_string(), String::new()))
}

// ------------------------------------------------------------------------------------------------------------------ leaving

/// Every task's log, as it is under the lock.
fn logs_of(change: &Change, plan: &Plan) -> BTreeMap<TaskId, Log> {
    plan.depth_first()
        .into_iter()
        .map(|t| {
            let log = change.log(&t);
            (t, log)
        })
        .collect()
}

/// A verb that leaves: there is a store, or there is nothing to leave.
async fn on_store(
    global: &Global,
    f: impl FnOnce(&World) -> Result<(), Failure>,
) -> Result<(), Failure> {
    match with_world(global, f).await? {
        Some(()) => Ok(()),
        None => Err(Failure::Usage(
            "there is no store of tasks here yet: `vnoc task plan` makes one".to_string(),
        )),
    }
}

fn by_of(world: &World, env: &Env) -> By {
    who::by(env, &world.store.read_names(), &world.plan.holders())
}

fn asked<'a>(
    plan: &'a Plan,
    computed: &'a Computed<'a>,
    by: &'a By,
    logs: &'a BTreeMap<TaskId, Log>,
    beats: &'a BTreeMap<TaskId, i64>,
    now: i64,
) -> Asked<'a> {
    Asked {
        plan,
        computed,
        name: &by.name,
        program: by.program(),
        logs,
        beats,
        now,
    }
}

fn stopped(global: &Global, command: &'static str, stop: Stop) -> Failure {
    match stop {
        Stop::Refused(refusals) => super::you::print_refusals(global, command, &refusals),
        Stop::Store(e) => Failure::Environment(e.to_string()),
        Stop::Unchecked(_) => Failure::Environment("a check did not run".to_string()),
    }
}

/// A flag's words; nothing but spaces says nothing.
fn words(text: &Option<String>) -> Option<String> {
    text.as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
}

/// A text as a shell takes it back, in a line that a refusal offers.
pub(super) fn quoted(text: &str) -> String {
    let text = text.replace(['\r', '\n'], " ");
    if text.contains(['"', '$', '`', '\\', '!']) {
        format!("'{}'", text.replace('\'', "'\\''"))
    } else {
        format!("\"{text}\"")
    }
}

/// ` --flag "text"` for each that was given, and ` --as name` when the command had it: a line a refusal offers runs under the same name.
pub(super) fn flags(given: &[(&str, Option<&str>)], as_name: Option<&str>) -> String {
    let mut out: String = given
        .iter()
        .filter_map(|(flag, value)| value.map(|v| format!(" {flag} {}", quoted(v))))
        .collect();
    if let Some(name) = as_name {
        out.push_str(&format!(" --as {name}"));
    }
    out
}

fn printed<T: Serialize>(
    global: &Global,
    command: &str,
    body: &T,
    lines: &[String],
) -> Result<(), Failure> {
    if global.json {
        print_json(command, body)
    } else {
        out::text(&indented(lines))
    }
}

/// The lines of an answer, each one space in.
fn indented(lines: &[String]) -> String {
    lines.iter().map(|l| format!(" {l}\n")).collect()
}

/// `1.1.1 + Like`: a task with the mark of what its leaf writes.
fn marked(plan: &Plan, task: &TaskId) -> String {
    let title = brief::title_of(plan, task);
    let mark = brief::leaf_role(plan, task).map_or(String::new(), |g| format!("{g} "));
    match plan.number(task) {
        Some(n) => format!("{n} {mark}{title}"),
        None => format!("{mark}{title}"),
    }
}

// ------------------------------------------------------------------------------------------------------------------ note

#[derive(Serialize)]
struct Noted {
    answer: &'static str,
    written: bool,
    by: String,
    task: TaskId,
}

pub async fn note(global: &Global, args: &TaskNoteArgs) -> Result<(), Failure> {
    const COMMAND: &str = "task note";
    let env = Env::from_process(args.as_name.as_deref());
    on_store(global, |world| {
        let on = args
            .on
            .as_deref()
            .map(|id| pick(global, COMMAND, world.plan, id))
            .transpose()?;
        let Some(text) = words(&Some(args.text.clone())) else {
            return Err(stopped(
                global,
                COMMAND,
                Stop::Refused(vec![Refusal::new(
                    None,
                    "a note has words",
                    "say what happened, in a line",
                )]),
            ));
        };
        let line = |id: &TaskId| {
            format!(
                "vnoc task note {} --on {id}{}",
                quoted(&text),
                flags(
                    &[
                        ("--ran", args.ran.as_deref()),
                        ("--got", args.got.as_deref())
                    ],
                    args.as_name.as_deref()
                )
            )
        };
        let now = time::now();
        let mut store = world.store.clone();
        let (task, by) = store
            .write::<(TaskId, By), Stop>(|change| {
                let plan = change.plan();
                let names = change.names_text();
                let by = who::by(&env, &names, &plan.holders());
                let computed = compute(&plan, world.ctx.code);
                let task = match &on {
                    Some(id) if plan.task(id).is_some() => id.clone(),
                    Some(id) => {
                        return Err(Stop::Refused(vec![Refusal::new(
                            None,
                            format!("there is no task {id}"),
                            "see `vnoc task list --all`",
                        )]));
                    }
                    None => work::in_hand(&plan, &computed, &by.name, args.as_name.as_deref(), &line)
                        .map_err(Stop::Refused)?,
                };
                if let Some(names) = who::take_name(&by, &names) {
                    change.put_names(&names);
                }
                act::note(
                    change,
                    &task,
                    &text,
                    words(&args.ran).as_deref(),
                    words(&args.got).as_deref(),
                    &by.text(),
                    &now,
                );
                Ok((task, by))
            })
            .map(|(done, _)| done)
            .map_err(|stop| stopped(global, COMMAND, stop))?;
        let plan = world.store.read().plan;
        let said = Noted {
            answer: "noted",
            written: true,
            by: by.text(),
            task: task.clone(),
        };
        printed(
            global,
            COMMAND,
            &said,
            &[format!("noted on {}", marked(&plan, &task))],
        )
    })
    .await
}

// ------------------------------------------------------------------------------------------------------------------ finish

/// The checks that have run, each with the command it was.
type Checked = BTreeMap<TaskId, (String, Ran)>;

/// The checks `finishing` wants that have not run as they are written now: each leaf's, then each parent's.
fn unchecked(plan: &Plan, finishing: &Finishing, checked: &Checked) -> Vec<(TaskId, String)> {
    finishing
        .leaves
        .iter()
        .chain(&finishing.parents)
        .filter_map(|task| {
            let command = told::check(plan, task)?.value;
            (checked.get(task).map(|(ran, _)| ran) != Some(&command))
                .then(|| (task.clone(), command))
        })
        .collect()
}

/// The result of a task's check, when it has one.
fn result_of(plan: &Plan, checked: &Checked, task: &TaskId) -> Option<FinishCheck> {
    let command = told::check(plan, task)?.value;
    checked
        .get(task)
        .filter(|(ran, _)| *ran == command)
        .map(|(_, ran)| FinishCheck {
            command,
            exit: ran.exit,
            tail: ran.tail.clone(),
        })
}

/// What a `finish` wrote, and what it was made from.
struct Closed {
    by: By,
    finishing: Finishing,
    /// each finished leaf that had a need not met, or a node nowhere, as it was before the write
    waited: Vec<(TaskId, Vec<String>)>,
}

#[derive(Serialize)]
struct CheckSaid {
    command: String,
    exit: i32,
    said: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    tail: String,
}

#[derive(Serialize)]
struct ClosedTask {
    task: TaskId,
    number: Option<String>,
    round: u32,
    /// a leaf: whether it was started
    #[serde(skip_serializing_if = "Option::is_none")]
    started: Option<bool>,
    /// a leaf assigned to somebody else than who finished it
    #[serde(skip_serializing_if = "Option::is_none")]
    assigned: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    check: Option<CheckSaid>,
}

#[derive(Serialize)]
struct Waited {
    task: TaskId,
    said: Vec<String>,
}

#[derive(Serialize)]
struct NextSaid {
    /// the leaf `next` would give, when it would give one
    #[serde(skip_serializing_if = "Option::is_none")]
    task: Option<TaskId>,
    said: String,
}

#[derive(Serialize)]
struct FinishSaid {
    /// `finished` · `nothing`
    answer: &'static str,
    written: bool,
    by: String,
    finished: Vec<ClosedTask>,
    closed: Vec<ClosedTask>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    left: Vec<Open>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    waited: Vec<Waited>,
    commit: Vec<Say>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    review: Vec<TaskId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    held: Option<TaskId>,
    next: NextSaid,
    /// what others changed: said first
    #[serde(skip_serializing_if = "Vec::is_empty")]
    news: Vec<String>,
}

pub async fn finish(global: &Global, args: &TaskFinishArgs) -> Result<(), Failure> {
    const COMMAND: &str = "task finish";
    let env = Env::from_process(args.as_name.as_deref());
    let note = FinishNote {
        changed: words(&args.changed),
        left_out: words(&args.left_out),
        unexpected: words(&args.unexpected),
        nothing: words(&args.nothing),
    };
    on_store(global, |world| {
        let news = news_of(global, world, &env, args.as_name.as_deref())?;
        let id = args
            .id
            .as_deref()
            .map(|id| pick(global, COMMAND, world.plan, id))
            .transpose()?;
        let by = by_of(world, &env);
        let line = |id: &TaskId| {
            // a line with neither would be refused: the one for what changed is left to be written
            let changed = note
                .changed
                .as_deref()
                .or(note.nothing.is_none().then_some("…"));
            format!(
                "vnoc task finish {id}{}",
                flags(
                    &[
                        ("--changed", changed),
                        ("--left-out", note.left_out.as_deref()),
                        ("--unexpected", note.unexpected.as_deref()),
                        ("--nothing", note.nothing.as_deref()),
                    ],
                    args.as_name.as_deref()
                )
            )
        };
        let beats = beat::all(world.store.dir());
        let asked_now = asked(world.plan, world.computed, &by, world.ctx.logs, &beats, world.ctx.now);
        let about = match &id {
            Some(id) => Ok(About::Named(id.clone())),
            None => work::in_hand(world.plan, world.computed, &by.name, args.as_name.as_deref(), &line).map(About::InHand),
        };
        let decided = about.and_then(|about| work::finish(&asked_now, &about).map(|f| (about, f)));

        // every reason at once
        let mut refusals = decided.as_ref().err().cloned().unwrap_or_default();
        let task = decided.as_ref().ok().map(|(about, _)| about.task().to_string());
        if note.nothing.is_some()
            && (note.changed.is_some() || note.left_out.is_some() || note.unexpected.is_some())
        {
            refusals.push(Refusal::new(
                task.as_deref(),
                "`--nothing` says nothing changed: it goes with no `--changed`, `--left-out` or `--unexpected`",
                "leave one of the two out",
            ));
        }
        let closes_only = decided.as_ref().is_ok_and(|(_, f)| f.leaves.is_empty());
        if note.nothing.is_none() && note.changed.is_none() && !closes_only {
            refusals.push(Refusal::new(
                task.as_deref(),
                "say what changed, or why nothing did",
                "add `--changed \"…\"`, or `--nothing \"<why>\"`",
            ));
        }
        let (about, first) = match decided {
            Ok(decided) if refusals.is_empty() => decided,
            _ => return Err(refused(global, world, COMMAND, &news, &refusals)),
        };

        let written = !first.leaves.is_empty() || !first.parents.is_empty();
        let closed = if written {
            let mut checked = Checked::new();
            let mut wanted = unchecked(world.plan, &first, &checked);
            let limit = world.plan.settings.check_timeout();
            let closed = loop {
                for (task, command) in wanted.drain(..) {
                    let ran = check_run::run(&command, &world.root, limit);
                    checked.insert(task, (command, ran));
                }
                match write_finish(world, &env, &about, &first.started, &note, &checked) {
                    Ok(closed) => break closed,
                    Err(Stop::Unchecked(more)) => wanted = more,
                    Err(Stop::Refused(refusals)) => {
                        return Err(refused(global, world, COMMAND, &news, &refusals));
                    }
                    Err(stop) => return Err(stopped(global, COMMAND, stop)),
                }
            };
            Some((closed, checked))
        } else {
            None
        };

        let after = world.store.read();
        let computed = compute(&after.plan, world.ctx.code);
        let (by, finishing, waited, checked) = match closed {
            Some((closed, checked)) => (closed.by, closed.finishing, closed.waited, checked),
            None => (by, first, Vec::new(), Checked::new()),
        };
        let plan = &after.plan;
        let logs: BTreeMap<TaskId, Log> = plan
            .depth_first()
            .into_iter()
            .map(|t| {
                let log = world.store.read_log(&t);
                (t, log)
            })
            .collect();
        let (mut said, text) = finish_said(&by, plan, &computed, &logs, &finishing, waited, &checked, written, world.ctx.now);
        said.news = news.lines.clone();
        if global.json {
            let _ = news.keep(world.store.dir());
            print_json(COMMAND, &said)?;
        } else {
            out::text(&text)?;
        }
        let _ = news.keep_after(world.store, plan, &by.name);
        if !written {
            return Err(Failure::NotStarted);
        }
        Ok(())
    })
    .await
}

/// The plan read again under the lock, the decision made again, and written.
fn write_finish(
    world: &World,
    env: &Env,
    about: &About,
    started: &[TaskId],
    note: &FinishNote,
    checked: &Checked,
) -> Result<Closed, Stop> {
    let mut store = world.store.clone();
    let now = time::now();
    let (closed, _rev) = store.write::<Closed, Stop>(|change| {
        let plan = change.plan();
        let names = change.names_text();
        let by = who::by(env, &names, &plan.holders());
        let computed = compute(&plan, world.ctx.code);
        let logs = logs_of(change, &plan);
        let beats = beat::all(world.store.dir());
        let asked = asked(&plan, &computed, &by, &logs, &beats, world.ctx.now);
        let finishing = work::finish(&asked, about).map_err(Stop::Refused)?;
        // what was started when the checks began is still started, by this name
        if let Some(gone) = started.iter().find(|l| !finishing.started.contains(l)) {
            return Err(Stop::Refused(asked.gone(gone)));
        }
        let wanted = unchecked(&plan, &finishing, checked);
        if !wanted.is_empty() {
            return Err(Stop::Unchecked(wanted));
        }
        let waited = finishing
            .leaves
            .iter()
            .map(|leaf| {
                (
                    leaf.clone(),
                    waited_for(&plan, &computed, leaf, &finishing.leaves),
                )
            })
            .filter(|(_, said)| !said.is_empty())
            .collect();
        if let Some(text) = who::take_name(&by, &names) {
            change.put_names(&text);
        }
        for task in finishing.leaves.iter().chain(&finishing.parents) {
            let check = result_of(&plan, checked, task);
            act::close(change, &plan, task, note, check.as_ref(), &by.text(), &now)?;
        }
        // nothing left to finish under the task named: what was said is kept, as a note on it
        if finishing.leaves.is_empty() {
            let said: Vec<String> = [
                ("", &note.changed),
                ("nothing changed: ", &note.nothing),
                ("left out: ", &note.left_out),
                ("unexpected: ", &note.unexpected),
            ]
            .iter()
            .filter_map(|(what, text)| text.as_ref().map(|t| format!("{what}{t}")))
            .collect();
            if !said.is_empty() {
                act::note(
                    change,
                    about.task(),
                    &said.join(" · "),
                    None,
                    None,
                    &by.text(),
                    &now,
                );
            }
        }
        Ok(Closed {
            by,
            finishing,
            waited,
        })
    })?;
    Ok(closed)
}

/// What a leaf that is finished was still waiting for, each said: a need that is not met does not block.
fn waited_for(plan: &Plan, computed: &Computed, leaf: &TaskId, finished: &[TaskId]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for need in computed.unmet(leaf) {
        if finished.contains(&need.on) {
            continue;
        }
        let on = plan
            .number(&need.on)
            .map_or_else(|| brief::title_of(plan, &need.on), str::to_string);
        let nodes: Vec<String> = need.nodes.iter().map(brief::short_name).collect();
        let gone = gone(plan, &need.on).map(|g| g.word());
        let line = if let Some(word) = gone {
            if nodes.is_empty() {
                format!("needs {on}, which is {word}")
            } else {
                format!("reads {}, which {on} was to create, and is {word}", nodes.join(", "))
            }
        } else if nodes.is_empty() {
            format!("needs {on}, which is not finished")
        } else {
            let reads = plan
                .touches(leaf)
                .iter()
                .any(|t| t.role == Role::Reads && need.nodes.contains(&t.node));
            format!(
                "{} {}, which {on} has not finished",
                if reads { "reads" } else { "needs" },
                nodes.join(", ")
            )
        };
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    if let Some(item) = computed.item(leaf) {
        lines.extend(
            item.unresolved
                .iter()
                .map(|a| format!("reads {a}, which is nowhere")),
        );
    }
    lines
}

#[allow(clippy::too_many_arguments)]
fn finish_said(
    by: &By,
    plan: &Plan,
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    finishing: &Finishing,
    waited: Vec<(TaskId, Vec<String>)>,
    checked: &Checked,
    written: bool,
    now: i64,
) -> (FinishSaid, String) {
    let name = by.name.as_str();
    let to = Reader::of(name);
    let mut lines: Vec<String> = Vec::new();
    let closed_task = |task: &TaskId, started: Option<bool>| ClosedTask {
        task: task.clone(),
        number: plan.number(task).map(str::to_string),
        round: logs.get(task).map_or(1, |l| rounds(&l.records)),
        started,
        assigned: plan
            .children(task)
            .is_empty()
            .then(|| told::assigned(plan, task))
            .flatten()
            .map(|a| a.value)
            .filter(|a| a != name && Some(a.as_str()) != by.program()),
        check: result_of(plan, checked, task).map(|c| CheckSaid {
            said: check_run::said(c.exit, &c.tail),
            tail: if c.exit == 0 { String::new() } else { c.tail },
            command: c.command,
            exit: c.exit,
        }),
    };
    // a check's word on the line of its task, and the end of what it printed under it when it failed
    let check_words =
        |lines: &mut Vec<String>, mut head: String, task: &ClosedTask, after: &str| {
            if let Some(check) = &task.check {
                head.push_str(&format!(" · {}", check.said));
            }
            head.push_str(after);
            lines.push(head);
            if let Some(check) = &task.check {
                lines.extend(check.tail.lines().map(|l| format!("  | {l}")));
            }
        };

    let finished: Vec<ClosedTask> = finishing
        .leaves
        .iter()
        .map(|leaf| closed_task(leaf, Some(finishing.started.contains(leaf))))
        .collect();
    for leaf in &finished {
        let head = format!(
            "finished {} (round {})",
            marked(plan, &leaf.task),
            leaf.round
        );
        let never = if leaf.started == Some(false) {
            " · never started"
        } else {
            ""
        };
        check_words(&mut lines, head, leaf, never);
    }
    for leaf in &finished {
        if let Some(assigned) = &leaf.assigned {
            let who = if finished.len() == 1 {
                "it".to_string()
            } else {
                numbered(plan, &leaf.task)
            };
            lines.push(format!("{who} is assigned to {}", to.name(assigned)));
        }
    }
    let closed: Vec<ClosedTask> = finishing
        .parents
        .iter()
        .map(|parent| closed_task(parent, None))
        .collect();
    for parent in &closed {
        check_words(
            &mut lines,
            format!("{} is done", numbered(plan, &parent.task)),
            parent,
            "",
        );
    }
    if !written {
        lines.push("nothing was finished, and nothing was written".to_string());
    }
    let waited: Vec<Waited> = waited
        .into_iter()
        .map(|(task, said)| Waited { task, said })
        .collect();
    for w in &waited {
        let who = if finishing.leaves.len() == 1 {
            "it".to_string()
        } else {
            numbered(plan, &w.task)
        };
        lines.extend(w.said.iter().map(|s| format!("{who} {s}")));
    }
    let left: Vec<Open> = finishing
        .left
        .iter()
        .map(|(leaf, why)| Open {
            task: leaf.clone(),
            number: plan.number(leaf).map(str::to_string),
            why: match why {
                Left::Draft => "is a draft: it is not split yet".to_string(),
                Left::Proposed => is_proposed(to),
                Left::Question => "is a question: it is answered, not finished".to_string(),
                Left::SaidBy(who) => {
                    format!("writes no code, and is done when {} says so", to.name(who))
                }
            },
        })
        .collect();
    if !left.is_empty() {
        lines.push("not finished:".to_string());
        lines.extend(named(plan, &left));
    }

    let commit = if written {
        commits::say(plan, computed, &finishing.leaves, &finishing.parents)
    } else {
        Vec::new()
    };
    let mut first = true;
    let mut text = String::new();
    for say in &commit {
        lines.push(say.line(plan, first));
        if let Say::Now { message, .. } = say {
            first = false;
            // copied whole into the commit: not one space of the answer's is in it
            text.push_str(&indented(&lines));
            text.push_str(&format!("\n{message}\n\n"));
            lines.clear();
        }
    }
    let review: Vec<TaskId> = finishing
        .leaves
        .iter()
        .chain(&finishing.parents)
        .filter(|t| told::reviewed_here(plan, t))
        .cloned()
        .collect();
    for task in &review {
        let ask = match to {
            Reader::User => "look at it, and say so here",
            Reader::Agent => "say so to them",
        };
        lines.push(format!(
            "{} asks for {} review: {ask}",
            numbered(plan, task),
            to.users()
        ));
    }

    let held = plan.held_by(name).into_iter().next();
    let next = next_said(by, plan, computed, logs, now);
    let mut tail = next.said.clone();
    if let Some(held) = &held {
        let (done, all) = computed.progress(held);
        let open = all - done;
        if open > 0 && !plan.children(held).is_empty() {
            let count = format!(
                "{}: {open} {} left",
                numbered(plan, held),
                if open == 1 { "leaf" } else { "leaves" }
            );
            match &next.task {
                Some(_) => lines.push(count),
                None => tail = format!("{count} · {tail}"),
            }
        }
    }
    lines.push(tail);
    text.push_str(&indented(&lines));

    let said = FinishSaid {
        answer: if written { "finished" } else { "nothing" },
        written,
        by: by.text(),
        finished,
        closed,
        left,
        waited,
        commit,
        review,
        held,
        next,
        news: Vec::new(),
    };
    (said, text)
}

/// What `next` would answer now, in one line. Nothing is written.
fn next_said(by: &By, plan: &Plan, computed: &Computed, logs: &BTreeMap<TaskId, Log>, now: i64) -> NextSaid {
    // a refusal of this `next` is not printed, so no beat is read for it
    let beats = BTreeMap::new();
    let asked = asked(plan, computed, by, logs, &beats, now);
    let said = |said: String| NextSaid { task: None, said };
    let Ok(taking) = work::next(&asked, None) else {
        return said("next: `vnoc task next`".to_string());
    };
    match taking.answer {
        Answer::Start { leaf } => NextSaid {
            said: format!("next: `vnoc task next`   {} is ready", marked(plan, &leaf)),
            task: Some(leaf),
        },
        Answer::Started { leaves } => said(format!(
            "still started: {}",
            both(leaves.iter().map(|l| marked(plan, l)))
        )),
        Answer::Nothing { open } if open.is_empty() => {
            said("nothing is ready: no leaf is open".to_string())
        }
        Answer::Nothing { .. } => said(format!(
            "nothing is ready for {}: `vnoc task next` says why",
            by.name
        )),
        Answer::NothingLeft { .. } => match &taking.held {
            Some(held) => said(format!(
                "nothing is left under {}: `vnoc task next` says what to do",
                numbered(plan, held)
            )),
            None => said("nothing is ready: no leaf is open".to_string()),
        },
        Answer::Held { .. } | Answer::Idle { .. } => {
            said("`vnoc task next` says what they wait for".to_string())
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ hand-back

#[derive(Serialize)]
struct HandedBack {
    answer: &'static str,
    written: bool,
    by: String,
    why: HandoffWhy,
    /// the leaves that are `todo` again, or a draft
    leaves: Vec<TaskId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    note_on: Option<TaskId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    released: Option<TaskId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    held: Option<TaskId>,
}

fn why_of(why: HandBackWhy) -> (HandoffWhy, &'static str) {
    match why {
        HandBackWhy::OutOfContext => (HandoffWhy::OutOfContext, "out-of-context"),
        HandBackWhy::OutOfTime => (HandoffWhy::OutOfTime, "out-of-time"),
        HandBackWhy::Stopped => (HandoffWhy::Stopped, "stopped"),
        HandBackWhy::Waiting => (HandoffWhy::Waiting, "waiting"),
        HandBackWhy::TooBig => (HandoffWhy::TooBig, "too-big"),
    }
}

pub async fn hand_back(global: &Global, args: &TaskHandBackArgs) -> Result<(), Failure> {
    const COMMAND: &str = "task hand-back";
    let env = Env::from_process(args.as_name.as_deref());
    on_store(global, |world| {
        let id = args
            .id
            .as_deref()
            .map(|id| pick(global, COMMAND, world.plan, id))
            .transpose()?;
        let next = words(&args.next);
        let (tried, watch_out) = (words(&args.tried), words(&args.watch_out));
        let (why, why_word) = why_of(args.why.unwrap_or(HandBackWhy::Stopped));
        let after_id = |next: Option<&str>| {
            flags(
                &[("--next", next), ("--tried", tried.as_deref()), ("--watch-out", watch_out.as_deref())],
                args.as_name.as_deref(),
            )
        };
        let line = |id: &TaskId| {
            // a line with no `--next` would be refused, but for `waiting`
            let next = next.as_deref().or((why != HandoffWhy::Waiting).then_some("…"));
            format!("vnoc task hand-back {id} --why {why_word}{}", after_id(next))
        };
        let now = time::now();
        let mut store = world.store.clone();
        let (leaving, by) = store
            .write::<(Leaving, By), Stop>(|change| {
                let plan = change.plan();
                let names = change.names_text();
                let by = who::by(&env, &names, &plan.holders());
                let computed = compute(&plan, world.ctx.code);
                let logs = logs_of(change, &plan);
                let beats = beat::all(world.store.dir());
                let asked = asked(&plan, &computed, &by, &logs, &beats, world.ctx.now);
                let about = match &id {
                    Some(id) => Ok(About::Named(id.clone())),
                    None => work::in_hand(&plan, &computed, &by.name, args.as_name.as_deref(), &line).map(About::InHand),
                };
                let decided = about.and_then(|about| work::hand_back(&asked, &about, why));
                // every reason at once
                let mut refusals = decided.as_ref().err().cloned().unwrap_or_default();
                if args.why.is_none() {
                    refusals.push(Refusal::new(
                        None,
                        "say why it is handed back",
                        "add `--why out-of-context`, `out-of-time`, `stopped`, `waiting` or `too-big`",
                    ));
                }
                if next.is_none() && args.why != Some(HandBackWhy::Waiting) {
                    refusals.push(Refusal::new(
                        None,
                        "say where the next one goes on",
                        "add `--next \"…\"`",
                    ));
                }
                let leaving = match decided {
                    Ok(leaving) if refusals.is_empty() => leaving,
                    _ => return Err(Stop::Refused(refusals)),
                };
                if let Some(text) = who::take_name(&by, &names) {
                    change.put_names(&text);
                }
                let note = HandBack {
                    why,
                    next: next.clone(),
                    tried: tried.clone(),
                    watch_out: watch_out.clone(),
                };
                act::leave(change, &plan, &leaving, &note, &by.text(), &now)?;
                Ok((leaving, by))
            })
            .map(|(done, _)| done)
            .map_err(|stop| stopped(global, COMMAND, stop))?;

        let plan = world.store.read().plan;
        let mut lines: Vec<String> = Vec::new();
        for leaf in &leaving.leaves {
            let now_is = if why == HandoffWhy::TooBig {
                "a draft again, with its write as its scope"
            } else {
                "todo again"
            };
            lines.push(format!("handed back {} ({why_word}): {now_is}", marked(&plan, leaf)));
            if why == HandoffWhy::TooBig {
                lines.push(format!("split it: `vnoc task plan --under {leaf} --file <file>`"));
            }
        }
        if let Some(task) = &leaving.note_on {
            lines.push(format!("the note is on {}: no leaf of it was started", numbered(&plan, task)));
        }
        if let Some(task) = &leaving.release {
            lines.push(format!("you hold {} no more", numbered(&plan, task)));
        }
        if let Some(held) = &leaving.still {
            match why {
                HandoffWhy::Waiting | HandoffWhy::TooBig => {
                    lines.push(format!("you still hold {} · `vnoc task next`", numbered(&plan, held)));
                }
                _ => lines.push(format!(
                    "{} is still reserved for {}. To let it go: `vnoc task hand-back {held} --why {why_word}{}`",
                    numbered(&plan, held),
                    by.name,
                    after_id(next.as_deref())
                )),
            }
        }
        let said = HandedBack {
            answer: "handed-back",
            written: true,
            by: by.text(),
            why,
            leaves: leaving.leaves,
            note_on: leaving.note_on,
            released: leaving.release,
            held: leaving.still,
        };
        printed(global, COMMAND, &said, &lines)
    })
    .await
}
