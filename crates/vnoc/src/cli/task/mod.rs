//! `vnoc task list | show | turn | outline` (`docs/29-tasks/agents/02-commands.md` §1, §3; `build/03` TK4), `path` (`loop/5-build/2-l1.md` commit 6) and `plan | add | edit | move | need | export | import`
//! (TK5, `plan.rs`), `approve | send-back | drop | delete | restore` (TK6, `you.rs`) and `next | take | note | finish | hand-back` (L1, `work.rs`):
//! parse, call `tasks/`, print.
//!
//! A thin handler: the files, the rules and the text of a task are `crates/vnoc/src/tasks/`. A read opens the store, starts the drivers (a ghost is told from
//! code by the index), computes, and prints; it never writes to the store. Exit codes: a request that cannot be met (an id that no task has, or several
//! start so, `--prompt` on a leaf) is `2` with every reason; the environment is `3`.

pub(super) mod hook;
pub mod notes;
pub(crate) mod plan;
mod read;
mod work;
pub(crate) mod you;

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Serialize;

use super::args::TaskCommand;
use super::nodes::{Hints, NodeError};
use super::out;
use super::project::{open_from, open_without_driver};
use super::style;
use super::{Failure, Global};
use crate::tasks::beat;
use crate::tasks::brief::{Ctx, Style, Tone};
use crate::tasks::code::IndexCode;
use crate::tasks::compute::{Computed, compute};
use crate::tasks::id::TaskId;
use crate::tasks::log::Log;
use crate::tasks::place::Place;
use crate::tasks::plan::{Plan, Problem, Typed};
use crate::tasks::store::Store;
use crate::tasks::told::ListNotes;
use crate::tasks::who::{self, Env, Reader};

pub async fn run(global: &Global, command: &TaskCommand) -> Result<(), Failure> {
    out::mark_errors();
    match command {
        TaskCommand::List(args) => read::list(global, args).await,
        TaskCommand::Show(args) => read::show(global, args).await,
        TaskCommand::Turn => read::turn(global).await,
        TaskCommand::Outline(args) => read::outline(global, args).await,
        TaskCommand::Path(args) => read::path(global, args).await,
        TaskCommand::Plan(args) => plan::plan(global, args).await,
        TaskCommand::Add(args) => plan::add(global, args).await,
        TaskCommand::Edit(args) => plan::edit(global, args).await,
        TaskCommand::Move(args) => plan::move_(global, args).await,
        TaskCommand::Need(args) => plan::need(global, args).await,
        TaskCommand::Export(args) => plan::export(global, args).await,
        TaskCommand::Import(args) => plan::import(global, args).await,
        TaskCommand::Next(args) => work::next(global, args).await,
        TaskCommand::Take(args) => work::take(global, args).await,
        TaskCommand::Note(args) => work::note(global, args).await,
        TaskCommand::Finish(args) => work::finish(global, args).await,
        TaskCommand::HandBack(args) => work::hand_back(global, args).await,
        TaskCommand::Approve(args) => you::approve(global, args).await,
        TaskCommand::SendBack(args) => you::send_back(global, args).await,
        TaskCommand::Answer(args) => you::answer(global, args).await,
        TaskCommand::Drop(args) => you::drop_(global, args).await,
        TaskCommand::Delete(args) => you::delete(global, args).await,
        TaskCommand::Restore(args) => you::restore(global, args).await,
        TaskCommand::Kinds(args) => you::kinds(global, args).await,
        // `cli::run` takes it before this: its exit is its own
        TaskCommand::Hook(args) => match hook::run(global, args).await {
            0 => Ok(()),
            _ => Err(Failure::Reported),
        },
    }
}

/// The colour of a brief on a terminal: none when it is not one (`style` decides).
pub struct Paint;

impl Style for Paint {
    fn paint(&self, tone: Tone, text: &str) -> String {
        match tone {
            Tone::Plain => text.to_string(),
            Tone::Dim => style::paint(style::dim(), text),
            Tone::Strong => style::paint(style::bold(), text),
            Tone::Bad => style::paint(style::bad(), text),
            Tone::Warn => style::paint(style::warn(), text),
        }
    }
}

/// What a command that reads the plan has in hand.
pub struct World<'w> {
    pub plan: &'w Plan,
    pub problems: &'w [Problem],
    pub computed: &'w Computed<'w>,
    pub ctx: Ctx<'w>,
    pub store: &'w Store,
    /// the name this command is by, as a write would find it: what `list --mine` is held by
    pub who: String,
    /// the root of the checkout the command was run in: where a check runs
    pub root: PathBuf,
}

/// Opens the store of the project, and runs `f` on what is read from it. `Ok(None)`: there is no store yet, and nothing was made (not the folder, not a file).
pub async fn with_world<T>(
    global: &Global,
    f: impl FnOnce(&World) -> Result<T, Failure>,
) -> Result<Option<T>, Failure> {
    let project = open_without_driver(global)?;
    let place = Place::find(&project).map_err(|e| Failure::Environment(e.to_string()))?;
    let store = Store::open(place).in_project(project.git_root());
    if !store.exists() {
        return Ok(None);
    }
    let loaded = store.read();
    if loaded
        .format
        .is_some_and(|f| f > crate::tasks::store::FORMAT)
    {
        // read only: a newer store is read, and not written
    }
    let opened = open_from(global).await?;
    let index = opened
        .index
        .read()
        .map_err(|_| Failure::Environment("the index is poisoned".to_string()))?;
    let code = IndexCode::new(&opened.project, &index);
    let mut computed = compute(&loaded.plan, &code);
    let now = crate::tasks::day::now();
    computed.quiet = beat::quiet(&loaded.plan, &|id| store.read_log(id), &beat::all(store.dir()), now);
    let tree = index.tree(&opened.project.name(), opened.project.prefix());
    // a read takes no name: nothing is written to `names.toml`
    let who = who::by(
        &Env::from_process(None),
        &store.read_names(),
        &loaded.plan.holders(),
    )
    .name;
    let notes: ListNotes = notes::load(&opened.project, &tree, &loaded.plan, &store);
    let logs: BTreeMap<TaskId, Log> = loaded
        .plan
        .depth_first()
        .into_iter()
        .map(|id| {
            let log = store.read_log(&id);
            (id, log)
        })
        .collect();
    let world = World {
        plan: &loaded.plan,
        problems: &loaded.problems,
        computed: &computed,
        ctx: Ctx {
            plan: &loaded.plan,
            computed: &computed,
            code: &code,
            notes: &notes,
            logs: &logs,
            today: crate::tasks::day::today(),
            now,
            reader: Reader::of(&who),
        },
        store: &store,
        who,
        root: project.git_root().to_path_buf(),
    };
    f(&world).map(Some)
}

/// What a command prints with `--json`: `schema` and `command` first, then the answer's own keys.
#[derive(Serialize)]
struct Answer<'a, T: Serialize> {
    schema: u32,
    command: &'a str,
    #[serde(flatten)]
    body: T,
}

fn print_json<T: Serialize>(command: &str, body: T) -> Result<(), Failure> {
    out::json(&Answer {
        schema: 1,
        command,
        body,
    })
}

/// A sentence (and a list under it) for a request that cannot be met: one value with `--json`, else standard error. Exit `2`.
fn refused(global: &Global, command: &'static str, error: NodeError) -> Failure {
    #[derive(Serialize)]
    struct Said {
        schema: u32,
        command: &'static str,
        error: serde_json::Value,
    }
    if global.json {
        let _ = out::json(&Said {
            schema: 1,
            command,
            error: error.json(),
        });
    } else {
        error.print();
    }
    Failure::Reported
}

/// The task the command line names ([`Plan::typed`]): the start of an id is enough when one task has it; several are listed; none says what is nearest. A task's number
/// is refused with its id. **Every command that takes an id takes it here.**
pub fn pick(
    global: &Global,
    command: &'static str,
    plan: &Plan,
    text: &str,
) -> Result<TaskId, Failure> {
    let text = text.trim();
    let title = |id: &TaskId| crate::tasks::brief::title_of(plan, id);
    let starts = match plan.typed(text) {
        Typed::Id(id) => return Ok(id),
        Typed::Number(id) => {
            return Err(refused(
                global,
                command,
                NodeError::new(
                    "number",
                    format!("{text} is a number, and numbers move: {} is `{id}`", title(&id)),
                ),
            ));
        }
        Typed::Starts(starts) => starts,
    };
    match starts.as_slice() {
        [one] => return Ok(one.clone()),
        [] => {}
        several => {
            let items: Vec<String> = several
                .iter()
                .map(|i| format!("{i}  {}", title(i)))
                .collect();
            return Err(refused(
                global,
                command,
                with_hints(
                    "ambiguous",
                    format!("\"{text}\" starts {} tasks", several.len()),
                    "name one of",
                    items,
                ),
            ));
        }
    }
    let items = near_ids(plan, text);
    let error = if items.is_empty() {
        NodeError::new("no_task", format!("no task {text}"))
    } else {
        with_hints("no_task", format!("no task {text}"), "did you mean", items)
    };
    Err(refused(global, command, error))
}

/// The tasks whose id is near `text`, each with its words: five at most.
fn near_ids(plan: &Plan, text: &str) -> Vec<String> {
    let ids = plan.depth_first();
    let mut near: Vec<(usize, &TaskId)> = ids
        .iter()
        .map(|i| (distance(i.as_str(), text), i))
        .filter(|(d, i)| *d <= 2 || shared_prefix(i.as_str(), text) >= 2)
        .collect();
    near.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    near.iter()
        .take(5)
        .map(|(_, i)| format!("{}  {}", i, crate::tasks::brief::title_of(plan, i)))
        .collect()
}

fn with_hints(why: &'static str, said: String, lead: &str, items: Vec<String>) -> NodeError {
    let mut error = NodeError::new(why, said);
    error.message = format!("{} · {}: {}", error.message, lead, items.join(" · "));
    error.hints = Some(Hints {
        lead: lead.to_string(),
        items,
        more: 0,
    });
    error
}

fn shared_prefix(a: &str, b: &str) -> usize {
    a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count()
}

/// Letters that differ, with one inserted or dropped letter counted once: enough to say *did you mean* of a four-letter id.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let keep = row[j + 1];
            row[j + 1] = (prev + usize::from(x != y)).min(row[j] + 1).min(keep + 1);
            prev = keep;
        }
    }
    row[b.len()]
}
