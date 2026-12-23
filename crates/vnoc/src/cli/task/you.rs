//! `approve`, `send-back`, `drop`, `delete`, `restore`, `answer` (`docs/29-tasks/agents/02-commands.md` §6; `build/03` TK6): parse, call `tasks/act.rs`, print.
//!
//! Yours, so each is by **you**: at a terminal, with `--as you`, or run by a known agent program (its tool asked you first: D22, logged `you, through
//! claude`). By a writer that is not known it is refused, naming `--as you`. Every reason is printed at once, exit `2`; nothing is written until there is
//! none. The check reads the plan and the code; the write reads the stored states again under the lock.

use serde::Serialize;

use super::{pick, print_json, with_world};
use crate::cli::args::{
    AnswerOf, AnswerWord, TaskAnswerArgs, TaskApproveArgs, TaskDeleteArgs, TaskDropArgs,
    TaskRestoreArgs, TaskSendBackArgs,
};
use crate::cli::project::open_without_driver;
use crate::cli::{Failure, Global, out};
use crate::tasks::act::{self, Answered, Done, Move, NotAnswered, Report, Verb, Who, YesNo};
use crate::tasks::brief::title_of;
use crate::tasks::id::TaskId;
use crate::tasks::kinds::Kinds;
use crate::tasks::place::Place;
use crate::tasks::plan::Plan;
use crate::tasks::plan_file::{Refusal, said};
use crate::tasks::serve::numbered;
use crate::tasks::store::{Store, StoreError, TrashEntry};
use crate::tasks::who::{self, Env, Reader};
use crate::tours::time;

// ------------------------------------------------------------------------------------------------------------------ the answers

#[derive(Serialize)]
struct Wrote<'a> {
    written: bool,
    rev: u64,
    by: &'a str,
    #[serde(flatten)]
    report: &'a Report,
    moves: &'a [Move],
    #[serde(skip_serializing_if = "Option::is_none")]
    trash: Option<&'a str>,
}

#[derive(Serialize)]
struct Refused<'a> {
    written: bool,
    refused: &'a [Refusal],
    /// what others changed, when the command says it
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    news: &'a [String],
}

/// Every reason as text, the way the command prints them: a count, then each reason with the command that would work. The screens say the same words.
pub(crate) fn refusal_text(refusals: &[Refusal]) -> String {
    let mut text = format!(
        "refused: {} reason{}. Nothing was written\n",
        refusals.len(),
        if refusals.len() == 1 { "" } else { "s" }
    );
    for (i, r) in refusals.iter().enumerate() {
        let at = r
            .task
            .as_deref()
            .map_or(String::new(), |t| format!("{t}: "));
        text.push_str(&format!("  {}. {at}{}\n", i + 1, r.why));
        for (n, line) in r.fix.lines().enumerate() {
            text.push_str(&format!(
                "{}{line}\n",
                if n == 0 { "       → " } else { "         " }
            ));
        }
    }
    text.trim_end().to_string()
}

/// Every reason, at once, on standard error; with `--json` as a value on standard output.
pub(super) fn print_refusals(
    global: &Global,
    command: &'static str,
    refusals: &[Refusal],
) -> Failure {
    print_refusals_told(global, command, refusals, &[])
}

/// [`print_refusals`] of a command that says what others changed: `--json` has it beside the reasons, and the text had it before them.
pub(super) fn print_refusals_told(
    global: &Global,
    command: &'static str,
    refusals: &[Refusal],
    news: &[String],
) -> Failure {
    if global.json {
        let _ = print_json(
            command,
            Refused {
                written: false,
                refused: refusals,
                news,
            },
        );
    } else {
        out::error(&refusal_text(refusals));
    }
    Failure::Reported
}

/// A task as its answer names it: its key, or its words, and its id.
fn name(plan: &Plan, id: &TaskId) -> String {
    let key = plan.task(id).and_then(|n| n.file.key.clone());
    format!("{} ({id})", key.unwrap_or_else(|| title_of(plan, id)))
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The answer as text: what happened, and what to do next.
pub(crate) fn answer_text(plan: &Plan, done: &Done, trash: Option<&TrashEntry>, to: Reader) -> String {
    let mut out = String::new();
    match &done.report {
        Report::Approve {
            task,
            todo,
            left_out,
            drafts,
        } => {
            out.push_str(&format!(
                "approved: {} · {} todo",
                name(plan, task),
                plural(todo.len(), "task is", "tasks are"),
            ));
            if !left_out.is_empty() {
                out.push_str(&format!(" · {} left out", left_out.len()));
            }
            out.push('\n');
            for l in left_out {
                let under = act::tree_of(plan, l).len();
                out.push_str(&format!(
                    "  left out and dropped: {}{}\n",
                    said(plan, l),
                    if under > 1 {
                        format!(", with {} under it", under - 1)
                    } else {
                        String::new()
                    }
                ));
            }
            for d in drafts {
                out.push_str(&format!(
                    "  still a draft: {}: it is split when work on it is about to start\n",
                    said(plan, d)
                ));
            }
            out.push_str(&format!("  see it: vnoc task list {task}\n"));
        }
        Report::SendBack {
            task, line, again, ..
        } => {
            let or_delete = match to {
                Reader::User => "Or you delete it",
                Reader::Agent => "Or the user deletes it",
            };
            out.push_str(&format!(
                "sent back: {} · it stays proposed\n  \"{line}\"\n  It is the first thing in the brief of {task} (`vnoc task show {task}`). The agent sends the plan again:\n    {again}\n  {or_delete}: vnoc task delete {task}\n",
                name(plan, task)
            ));
        }
        Report::Drop {
            task,
            open_dropped,
            done_kept,
            done_dropped,
            waiting,
            stays,
            let_go,
            ..
        } => {
            // a done leaf that was named goes; under a parent, what is done stays
            let went = if *done_dropped > 0 {
                "1 done task dropped".to_string()
            } else {
                format!(
                    "{} dropped",
                    plural(*open_dropped, "open task", "open tasks")
                )
            };
            out.push_str(&format!(
                "dropped: {} · {went}, {done_kept} done kept.",
                name(plan, task),
            ));
            waiting_text(&mut out, waiting);
            if !waiting.is_empty() {
                out.push_str(
                    "    their touches of what it creates are gone: `vnoc task list --all`\n",
                );
            }
            if stays.is_empty() {
                out.push_str("  Nothing its leaves wrote is in the code.\n");
            } else {
                out.push_str("  in the code, written by its leaves:\n");
                let width = stays
                    .iter()
                    .map(|s| s.node.chars().count())
                    .max()
                    .unwrap_or(0);
                for s in stays {
                    let was = match s.was {
                        crate::tasks::task::Stored::Done => "done".to_string(),
                        other => format!("was {other}"),
                    };
                    out.push_str(&format!(
                        "    {:<width$}  {:<5}  {was}\n",
                        s.node,
                        s.number.as_deref().unwrap_or("·"),
                    ));
                }
                out.push_str(
                    "  V-NOC changes no code. To take it out: plan a removal, or use git.\n",
                );
            }
            out.push_str(&let_go_text(plan, let_go, to));
        }
        Report::Delete {
            task,
            tasks,
            waiting,
            let_go,
        } => {
            let entry = trash.map_or(String::new(), |t| t.entry.clone());
            out.push_str(&format!(
                "deleted: {} · {} in the trash: {entry}.",
                name(plan, task),
                plural(tasks.len(), "task is", "tasks are"),
            ));
            waiting_text(&mut out, waiting);
            out.push_str(&format!("  to put it back: vnoc task restore {entry}\n"));
            out.push_str(&let_go_text(plan, let_go, to));
        }
    }
    out
}

/// The end of the first line of `drop` and `delete`: who waits for what went, a line for each, or that nobody did.
fn waiting_text(out: &mut String, waiting: &[act::Waiting]) {
    if waiting.is_empty() {
        out.push_str(" Nobody was waiting on it.\n");
        return;
    }
    out.push_str(" Waiting on it:\n");
    for w in waiting {
        let number = w.number.as_deref().unwrap_or("·");
        out.push_str(&format!(
            "    {number}  {}  {}{}\n",
            w.task,
            w.because,
            if w.nodes.is_empty() {
                String::new()
            } else {
                format!(": {}", w.nodes.join(", "))
            }
        ));
    }
}

/// *claude-A held 2 add comment: let go*, one line for each claim that went.
fn let_go_text(plan: &Plan, let_go: &[act::LetGo], to: Reader) -> String {
    let_go
        .iter()
        .map(|claim| {
            format!(
                "  {} held {}: let go\n",
                to.name(&claim.who),
                numbered(plan, &claim.task)
            )
        })
        .collect()
}

// ------------------------------------------------------------------------------------------------------------------ the common walk

/// Reads the plan and the code, asks `act` and writes what it says, or prints every reason why not.
async fn run(
    global: &Global,
    command: &'static str,
    as_name: Option<&str>,
    verb_of: impl FnOnce(&super::World) -> Result<Verb, Failure>,
) -> Result<(), Failure> {
    let env = Env::from_process(as_name);
    let walked = with_world(global, |world| {
        let names = world.store.read_names();
        let by = who::by(&env, &names, &world.plan.holders());
        let who = act::who(&by, &env);
        let verb = verb_of(world)?;
        let done = match act::act(world.plan, world.computed, &who, &verb) {
            Ok(done) => done,
            Err(refusals) => return Err(print_refusals(global, command, &refusals)),
        };
        let mut store = world.store.clone();
        let now = time::now();
        let written =
            store.write::<Option<TrashEntry>, StoreError>(|change| done.write(change, &now));
        let (trash, rev) = match written {
            Ok(ok) => ok,
            Err(StoreError::Refused(why)) => {
                return Err(print_refusals(
                    global,
                    command,
                    &[Refusal::new(
                        None,
                        why,
                        "look again: `vnoc task list --all`",
                    )],
                ));
            }
            Err(e @ StoreError::NoSuchTask(_)) => {
                return Err(print_refusals(
                    global,
                    command,
                    &[Refusal::new(
                        None,
                        e.to_string(),
                        "look again: `vnoc task list --all`",
                    )],
                ));
            }
            Err(e) => return Err(Failure::Environment(e.to_string())),
        };
        if global.json {
            print_json(
                command,
                Wrote {
                    written: true,
                    rev,
                    by: &done.by,
                    report: &done.report,
                    moves: &done.moves,
                    trash: trash.as_ref().map(|t| t.entry.as_str()),
                },
            )
        } else {
            out::text(&answer_text(world.plan, &done, trash.as_ref(), Reader::of(&by.name)))
        }
    })
    .await?;
    match walked {
        Some(()) => Ok(()),
        None => Err(Failure::Usage(
            "there is no store of tasks here yet: `vnoc task plan` makes one".to_string(),
        )),
    }
}

pub async fn approve(global: &Global, args: &TaskApproveArgs) -> Result<(), Failure> {
    run(global, "task approve", args.as_name.as_deref(), |world| {
        let id = pick(global, "task approve", world.plan, &args.id)?;
        let without = args
            .without
            .iter()
            .map(|w| pick(global, "task approve", world.plan, w))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Verb::Approve { id, without })
    })
    .await
}

pub async fn send_back(global: &Global, args: &TaskSendBackArgs) -> Result<(), Failure> {
    run(global, "task send-back", args.as_name.as_deref(), |world| {
        let id = pick(global, "task send-back", world.plan, &args.id)?;
        let log = world.ctx.logs.get(&id).cloned().unwrap_or_default();
        Ok(Verb::SendBack {
            line: args.line.clone().unwrap_or_default(),
            on: act::proposal_of(&log),
            waiting: act::waiting_on(&log),
            id,
        })
    })
    .await
}

/// Your yes or no, as `--json` has it.
#[derive(Serialize)]
struct Told<'a> {
    written: bool,
    rev: u64,
    by: &'a str,
    task: &'a TaskId,
    /// `renamed` · `replanned`
    of: &'a str,
    yes: bool,
    words: &'a [String],
    proposed_by: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    why: Option<&'a str>,
}

pub async fn answer(global: &Global, args: &TaskAnswerArgs) -> Result<(), Failure> {
    const COMMAND: &str = "task answer";
    let env = Env::from_process(args.as_name.as_deref());
    let said_so = YesNo {
        yes: args.word == AnswerWord::Yes,
        why: args.why.clone(),
        of: args.of.map(|of| {
            match of {
                AnswerOf::Renamed => "renamed",
                AnswerOf::Replanned => "replanned",
            }
            .to_string()
        }),
    };
    let walked = with_world(global, |world| {
        let id = pick(global, COMMAND, world.plan, &args.id)?;
        let names = world.store.read_names();
        let by = who::by(&env, &names, &world.plan.holders());
        let who = act::who(&by, &env);
        let now = time::now();
        let (answered, rev) =
            match act::answer_now(world.store, world.ctx.code, &who, Reader::of(&by.name), &id, &said_so, &now) {
                Ok(ok) => ok,
                Err(NotAnswered::Refused(refusals)) => {
                    return Err(print_refusals(global, COMMAND, &refusals));
                }
                Err(NotAnswered::Store(StoreError::Refused(why))) => {
                    return Err(print_refusals(
                        global,
                        COMMAND,
                        &[Refusal::new(None, why, "look again: `vnoc task turn`")],
                    ));
                }
                Err(NotAnswered::Store(e)) => return Err(Failure::Environment(e.to_string())),
            };
        if global.json {
            print_json(
                COMMAND,
                Told {
                    written: true,
                    rev,
                    by: &who.text(),
                    task: &answered.task,
                    of: &answered.name,
                    yes: answered.yes,
                    words: &answered.words,
                    proposed_by: &answered.proposed_by,
                    why: answered.why.as_deref(),
                },
            )
        } else {
            out::text(&answered_text(world.plan, &answered))
        }
    })
    .await?;
    match walked {
        Some(()) => Ok(()),
        None => Err(Failure::Usage(
            "there is no store of tasks here yet: `vnoc task plan` makes one".to_string(),
        )),
    }
}

/// What an answer did, as text: the button on a screen says the same.
pub(crate) fn answered_text(plan: &Plan, answered: &Answered) -> String {
    let task = &answered.task;
    let mut out = format!(
        "{}: {} · proposed by {}\n",
        if answered.yes {
            "accepted"
        } else {
            "refused what was proposed, nothing changed"
        },
        name(plan, task),
        answered.proposed_by
    );
    for words in &answered.words {
        out.push_str(&format!("  {words}\n"));
    }
    // a new name reaches every task that reads the node
    let also: Vec<String> = answered
        .change
        .rewritten
        .iter()
        .filter(|r| r.id != *task)
        .map(|r| said(plan, &r.id))
        .collect();
    if !also.is_empty() {
        out.push_str(&format!("  read the new name too: {}\n", also.join(" · ")));
    }
    out.push_str(&format!("  see it: vnoc task show {task}\n"));
    out
}

pub async fn drop_(global: &Global, args: &TaskDropArgs) -> Result<(), Failure> {
    run(global, "task drop", args.as_name.as_deref(), |world| {
        let id = pick(global, "task drop", world.plan, &args.id)?;
        Ok(Verb::Drop {
            id,
            why: args.why.clone().unwrap_or_default(),
        })
    })
    .await
}

pub async fn delete(global: &Global, args: &TaskDeleteArgs) -> Result<(), Failure> {
    run(global, "task delete", args.as_name.as_deref(), |world| {
        let id = pick(global, "task delete", world.plan, &args.id)?;
        Ok(Verb::Delete { id })
    })
    .await
}

pub async fn restore(global: &Global, args: &TaskRestoreArgs) -> Result<(), Failure> {
    let command = "task restore";
    let env = Env::from_process(args.as_name.as_deref());
    let project = open_without_driver(global)?;
    let place = Place::find(&project).map_err(|e| Failure::Environment(e.to_string()))?;
    let mut store = Store::open(place).in_project(project.git_root());
    if !store.exists() {
        return Err(Failure::Usage(
            "there is no store of tasks here yet: `vnoc task plan` makes one".to_string(),
        ));
    }
    let by = who::by(&env, &store.read_names(), &store.read().plan.holders());
    let who: Who = act::who(&by, &env);
    if let Err(refusals) = act::restore(&who) {
        return Err(print_refusals(global, command, &refusals));
    }
    let entry = args.entry.trim().trim_end_matches('/');
    match store.restore(entry) {
        Ok(ids) => {
            let after = store.read();
            if global.json {
                #[derive(Serialize)]
                struct Back<'a> {
                    written: bool,
                    entry: &'a str,
                    tasks: Vec<String>,
                    by: String,
                }
                print_json(
                    command,
                    Back {
                        written: true,
                        entry,
                        tasks: ids.iter().map(ToString::to_string).collect(),
                        by: who.text(),
                    },
                )
            } else {
                let first = ids
                    .first()
                    .map_or(String::new(), |id| name(&after.plan, id));
                out::text(&format!(
                    "restored: {first} · {} back from {entry}\n  see it: vnoc task list --all\n",
                    plural(ids.len(), "task is", "tasks are"),
                ))
            }
        }
        Err(e @ (StoreError::NotInTrash(_) | StoreError::Refused(_))) => {
            let entries: Vec<String> = store.trashed().into_iter().map(|t| t.entry).collect();
            let fix = if entries.is_empty() {
                "the trash is empty".to_string()
            } else {
                format!("in the trash: {}", entries.join(" · "))
            };
            Err(print_refusals(
                global,
                command,
                &[Refusal::new(Some(entry), e.to_string(), fix)],
            ))
        }
        Err(e) => Err(Failure::Environment(e.to_string())),
    }
}

// ------------------------------------------------------------------------------------------------------------------ kinds

/// One kind as `vnoc task kinds` says it.
#[derive(Serialize)]
struct KindRow {
    name: String,
    icon: String,
    description: Option<String>,
    instruction: Option<String>,
    /// the other lines of its table, one `key = value` each
    lines: Vec<String>,
    /// the file it is from
    file: &'static str,
}

#[derive(Serialize)]
struct KindsList {
    kinds: Vec<KindRow>,
    problems: Vec<String>,
}

#[derive(Serialize)]
struct KindsWritten<'a> {
    written: bool,
    /// the kinds that were put into the file
    kinds: &'a [String],
    file: &'static str,
    by: String,
}

/// The lines of a kind's table that are not its own, one `key = value` each: what `print` of its lines holds, without the blank lines and the comments.
fn line_words(def: &crate::tasks::kinds::KindDef) -> Vec<String> {
    def.lines
        .print()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// `vnoc task kinds`: the kinds in force, each with its icon, its lines and the file it is from. `--defaults` (yours) writes the six V-NOC starts a project with that
/// the file does not have. Opens no store and starts no driver.
pub async fn kinds(
    global: &Global,
    args: &crate::cli::args::TaskKindsArgs,
) -> Result<(), Failure> {
    let command = "task kinds";
    let project = open_without_driver(global)?;
    if args.defaults {
        let env = Env::from_process(args.as_name.as_deref());
        let store = Place::find(&project).ok().map(Store::open);
        let names = store.as_ref().map(Store::read_names).unwrap_or_default();
        let plan = store.as_ref().map(|s| s.read().plan);
        let holders = plan.as_ref().map(|p| p.holders()).unwrap_or_default();
        let by = who::by(&env, &names, &holders);
        let who: Who = act::who(&by, &env);
        if let Err(refusals) = act::kinds_defaults(&who) {
            return Err(print_refusals(global, command, &refusals));
        }
        let wrote = crate::tasks::kinds::write_defaults(project.git_root(), false).map_err(
            |why| {
                let fix = if std::fs::metadata(project.git_root().join(crate::tasks::kinds::FILE)).is_err() {
                    "this project has no .vnoc/ yet: `vnoc init` starts it, and writes the kinds"
                } else {
                    "see the file: it must be valid TOML"
                };
                print_refusals(global, command, &[Refusal::new(None, why, fix)])
            },
        )?;
        return if global.json {
            print_json(
                command,
                KindsWritten {
                    written: !wrote.is_empty(),
                    kinds: &wrote,
                    file: crate::tasks::kinds::FILE,
                    by: who.text(),
                },
            )
        } else if wrote.is_empty() {
            out::text(&format!(
                "nothing to write: {} has the six already\n",
                crate::tasks::kinds::FILE
            ))
        } else {
            out::text(&format!(
                "wrote {} to {}: {} to edit\n",
                wrote.join(" · "),
                crate::tasks::kinds::FILE,
                Reader::of(&by.name).users()
            ))
        };
    }
    let kinds = Kinds::read(project.git_root());
    let rows: Vec<KindRow> = kinds
        .all()
        .iter()
        .map(|k| KindRow {
            name: k.name.clone(),
            icon: k.icon().to_string(),
            description: k.description.clone(),
            instruction: k.instruction.clone(),
            lines: line_words(k),
            file: crate::tasks::kinds::FILE,
        })
        .collect();
    if global.json {
        return print_json(
            command,
            KindsList {
                kinds: rows,
                problems: kinds.problems.clone(),
            },
        );
    }
    if rows.is_empty() {
        let mut text = String::from(
            "no kinds: this project's .vnoc/vnoc.toml has none, so a `kind` is a word with a plain icon and brings nothing\n  to write the six V-NOC starts a project with: vnoc task kinds --defaults\n",
        );
        for problem in &kinds.problems {
            text.push_str(&format!("  {problem}\n"));
        }
        return out::text(&text);
    }
    let width = rows.iter().map(|r| r.name.chars().count()).max().unwrap_or(0);
    let icon_width = rows.iter().map(|r| r.icon.chars().count()).max().unwrap_or(0);
    let mut text = String::new();
    for r in &rows {
        text.push_str(&format!(
            "{:<width$}  {:<icon_width$}  {}  ({})\n",
            r.name,
            r.icon,
            r.description.as_deref().unwrap_or(""),
            r.file
        ));
        if let Some(instruction) = &r.instruction {
            text.push_str(&format!("{:<width$}  instruction: {instruction}\n", ""));
        }
        if !r.lines.is_empty() {
            text.push_str(&format!("{:<width$}  lines: {}\n", "", r.lines.join(" · ")));
        }
    }
    for problem in &kinds.problems {
        text.push_str(&format!("problem: {problem}\n"));
    }
    out::text(&text)
}
