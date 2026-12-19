//! `plan`, `add`, `edit`, `move`, `need`, `export`, `import` (`docs/29-tasks/agents/02-commands.md` §1 and §4; `build/03` TK5): parse, call `tasks/`, print.
//!
//! Every one of them is a [`Checked`](crate::tasks::plan_file::Checked): the change that would be written, every reason why not, and the answer. Nothing is
//! written until there is no reason; a refusal lists them all and exits `2`. The store is made by the first write, and by nothing else: `--dry-run` and a
//! refusal make no folder.

use std::collections::BTreeMap;
use std::io::Read;

use serde::Serialize;

use super::{pick, print_json};
use crate::cli::args::{
    TaskAddArgs, TaskEditArgs, TaskExportArgs, TaskImportArgs, TaskMoveArgs, TaskNeedArgs,
    TaskPlanArgs,
};
use crate::cli::project::open_from;
use crate::cli::{Failure, Global, out};
use crate::tasks::address::Address;
use crate::tasks::code::IndexCode;
use crate::tasks::edit::{self, AddSpec, EditSpec, MoveTo};
use crate::tasks::here::{self, Env};
use crate::tasks::id::TaskId;
use crate::tasks::place::Place;
use crate::tasks::plan::{Plan, fold};
use crate::tasks::plan_file::answer::Answer;
use crate::tasks::plan_file::{self, Checked, Ctx, Intent, Refusal};
use crate::tasks::store::{Store, StoreError};
use crate::tasks::task::Role;
use crate::tours::time;

// ------------------------------------------------------------------------------------------------------------------ the common walk

/// What a verb says it is making: how its answer begins.
#[derive(Clone, Copy)]
enum Verb {
    Plan,
    Add,
    Edit,
    Move,
    Need,
}

impl Verb {
    fn name(self) -> &'static str {
        match self {
            Verb::Plan => "task plan",
            Verb::Add => "task add",
            Verb::Edit => "task edit",
            Verb::Move => "task move",
            Verb::Need => "task need",
        }
    }
}

#[derive(Serialize)]
struct Written<'a> {
    written: bool,
    dry_run: bool,
    rev: Option<u64>,
    /// the same plan, sent twice: the unit that is there
    already: Option<&'a crate::tasks::plan_file::answer::Already>,
    /// the tasks that were written, in the order of the plan
    answer: &'a Answer,
    by: String,
    /// the tasks that were changed and were there before
    changed: Vec<String>,
}

#[derive(Serialize)]
struct Refused<'a> {
    written: bool,
    refused: &'a [Refusal],
}

fn read_text(file: &str) -> Result<String, Failure> {
    if file == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| Failure::Usage(format!("could not read standard input: {e}")))?;
        Ok(text)
    } else {
        std::fs::read_to_string(file)
            .map(|t| t.replace("\r\n", "\n"))
            .map_err(|e| Failure::Usage(format!("could not read {file}: {e}")))
    }
}

/// Every reason, at once, on standard error; with `--json` as a value on standard output.
fn print_refusals(global: &Global, verb: Verb, refusals: &[Refusal]) -> Failure {
    if global.json {
        let _ = print_json(
            verb.name(),
            Refused {
                written: false,
                refused: refusals,
            },
        );
    } else {
        let mut text = format!(
            "{}: {} reason{}. Nothing was written\n",
            match verb {
                Verb::Plan => "the plan is refused",
                _ => "refused",
            },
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
        out::error(text.trim_end());
    }
    Failure::Reported
}

/// Where the checked change begins: the code, the plan, the notes, and who it is by.
struct World {
    opened: crate::cli::project::Opened,
    store: Store,
    place: Place,
}

async fn open_world(global: &Global) -> Result<World, Failure> {
    let opened = open_from(global).await?;
    let place = Place::find(&opened.project).map_err(|e| Failure::Environment(e.to_string()))?;
    let store = Store::open(place.clone());
    Ok(World {
        opened,
        store,
        place,
    })
}

/// Runs one verb: reads, checks, and writes when there is no reason not to.
async fn run(
    global: &Global,
    verb: Verb,
    as_name: Option<&str>,
    dry_run: bool,
    intent_of: impl FnOnce(&Plan) -> Result<Intent, Failure>,
    make: impl FnOnce(&Ctx, &Plan) -> Result<Checked, Failure>,
) -> Result<(), Failure> {
    let world = open_world(global).await?;
    let exists = world.store.exists();
    let loaded = exists.then(|| world.store.read());
    let empty = fold(Vec::new());
    let plan: &Plan = loaded.as_ref().map_or(&empty, |l| &l.plan);
    if let Some(l) = &loaded
        && l.format.is_some_and(|f| f > crate::tasks::store::FORMAT)
        && !dry_run
    {
        return Err(Failure::Environment(
            StoreError::Newer {
                found: l.format.unwrap_or(0),
            }
            .to_string(),
        ));
    }
    let intent = intent_of(plan)?;
    let names = world.store.read_names();
    let env = Env::from_process(as_name);
    let by = here::by(&env, &names);
    let notes_and_code = {
        let index = world
            .opened
            .index
            .read()
            .map_err(|_| Failure::Environment("the index is poisoned".to_string()))?;
        let code = IndexCode::new(&world.opened.project, &index);
        let tree = index.tree(&world.opened.project.name(), world.opened.project.prefix());
        let notes = super::notes::load(&world.opened.project, &tree, plan, &world.store);
        let mut taken: std::collections::HashSet<TaskId> = plan.depth_first().into_iter().collect();
        if exists {
            for entry in world.store.trashed() {
                taken.extend(entry.tasks);
            }
        }
        let old_plan = match &intent {
            Intent::Under { draft, .. } => world.store.read_plan(draft),
            _ => None,
        };
        let ctx = Ctx {
            plan,
            code: &code,
            notes: Some(&notes),
            by: &by,
            intent,
            taken,
            bare: world.place.is_bare(),
            now: time::now(),
            old_plan,
        };
        make(&ctx, plan)?
    };
    let checked = notes_and_code;
    if checked.is_refused() {
        return Err(print_refusals(global, verb, &checked.refusals));
    }
    if let Some(already) = &checked.already {
        return said_already(global, verb, already);
    }
    let nothing_to_write =
        checked.new.is_empty() && checked.rewritten.is_empty() && checked.trash.is_none();
    if dry_run || nothing_to_write {
        let mut answer = checked.answer.clone();
        answer.dry_run = dry_run;
        return print_answer(
            global,
            verb,
            &checked,
            &answer,
            false,
            None,
            &by.text(),
            plan,
        );
    }
    let mut store = world.store.clone();
    if !exists {
        store
            .init()
            .map_err(|e| Failure::Environment(e.to_string()))?;
    }
    let now = time::now();
    let written = store.write::<String, StoreError>(|change| {
        let by = here::by(&env, &change.names_text());
        if let Some(text) = here::take_name(&by, &change.names_text()) {
            change.put_names(&text);
        }
        checked.write(change, &by.text(), &now)?;
        Ok(by.text())
    });
    let (by_text, rev) = match written {
        Ok(ok) => ok,
        Err(e) => return Err(Failure::Environment(e.to_string())),
    };
    let after = store.read();
    print_answer(
        global,
        verb,
        &checked,
        &checked.answer,
        true,
        Some(rev),
        &by_text,
        &after.plan,
    )
}

fn said_already(
    global: &Global,
    verb: Verb,
    already: &crate::tasks::plan_file::answer::Already,
) -> Result<(), Failure> {
    if global.json {
        #[derive(Serialize)]
        struct Said<'a> {
            already: &'a str,
            tasks: usize,
            written: bool,
        }
        return print_json(
            verb.name(),
            Said {
                already: &already.id,
                tasks: already.tasks,
                written: false,
            },
        );
    }
    out::text(&format!(
        "already proposed: {} ({}), the same {} tasks. Nothing written.\n  it waits for your approval: vnoc task turn\n  to change it:  vnoc task plan --replace {} --file <file>\n  to see it:     vnoc task show {}\n",
        already.title, already.id, already.tasks, already.id, already.id
    ))
}

// ------------------------------------------------------------------------------------------------------------------ the answer

#[allow(clippy::too_many_arguments)]
fn print_answer(
    global: &Global,
    verb: Verb,
    checked: &Checked,
    answer: &Answer,
    written: bool,
    rev: Option<u64>,
    by: &str,
    plan: &Plan,
) -> Result<(), Failure> {
    if global.json {
        return print_json(
            verb.name(),
            Written {
                written,
                dry_run: answer.dry_run,
                rev,
                already: None,
                answer,
                by: by.to_string(),
                changed: checked.rewritten.iter().map(|r| r.id.to_string()).collect(),
            },
        );
    }
    out::text(&answer_text(checked, answer, written, plan))
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The answer as text, for a person and for an agent in a loop with a shell.
pub fn answer_text(checked: &Checked, answer: &Answer, written: bool, plan: &Plan) -> String {
    let mut out = String::new();
    let tasks = &answer.tasks;
    let state = tasks.first().map_or("", |t| t.state.as_str());
    let state = if state == "todo" || state == "proposed" || state == "draft" {
        state
    } else {
        "todo"
    };
    let head = match tasks.first() {
        Some(first) => {
            let verb = if answer.dry_run {
                "would plan"
            } else if written {
                "planned"
            } else {
                "nothing to write"
            };
            let what = if first.line.is_empty() {
                "a task"
            } else {
                first.line.as_str()
            };
            let waits = match state {
                "proposed" => "proposed: it waits for your approval (`vnoc task turn`)",
                "todo" => "approved as written: your plan is your approval",
                "draft" => "a draft: it is split when work on it is about to start",
                other => other,
            };
            format!(
                "{verb}: {what} ({}) · {} · {waits}\n",
                first.id,
                plural(tasks.len(), "task", "tasks")
            )
        }
        None => {
            let changed: Vec<String> = checked
                .rewritten
                .iter()
                .map(|r| plan.label(&r.id))
                .collect();
            if changed.is_empty() {
                "nothing to write\n".to_string()
            } else {
                format!(
                    "{}: {}\n",
                    if written { "changed" } else { "would change" },
                    changed.join(" · ")
                )
            }
        }
    };
    out.push_str(&head);
    for t in tasks {
        let number = t.number.clone().unwrap_or_else(|| "·".to_string());
        let mut line = format!("  {number:<6} {}  {}", t.id, t.line);
        if !t.ghosts.is_empty() {
            line.push_str("  ┄ ghost");
        }
        if t.appended {
            line.push_str(
                "   (added by V-NOC: give it a real line with `vnoc task edit <id> --description …`)",
            );
        }
        if t.state != state && !t.state.is_empty() {
            line.push_str(&format!("   [{}]", t.state));
        }
        out.push_str(line.trim_end());
        out.push('\n');
        for n in &t.needs {
            out.push_str(&format!(
                "           needs {} ({}){}\n",
                n.number.as_deref().unwrap_or("·"),
                n.on,
                if n.nodes.is_empty() {
                    String::new()
                } else {
                    format!(" for {}", n.nodes.join(", "))
                }
            ));
        }
        for s in &t.similar {
            out.push_str(&format!("           similar: {s}\n"));
        }
        if let Some(n) = &t.named_in {
            out.push_str(&format!(
                "           `{}` is named in {} other node{}; your ripple has {}: `vnoc grep {} --names`\n",
                n.node,
                n.others,
                if n.others == 1 { "" } else { "s" },
                n.ripple,
                if n.words.is_empty() {
                    crate::tasks::plan_file::short_name(&Address::parse(&n.node).unwrap_or_else(|_| Address::parse("x").expect("an address")))
                } else {
                    n.words.join(" ")
                }
            ));
        }
        for a in &t.answered {
            out.push_str(&format!("           answered {a}\n"));
        }
        for u in &t.untied {
            out.push_str(&format!("           untied, answered: {u}\n"));
        }
    }
    if !answer.widest.is_empty() {
        out.push_str("THE WIDEST RIPPLES\n");
        for w in &answer.widest {
            let groups: Vec<String> = w.groups.iter().map(|(g, n)| format!("{g} {n}")).collect();
            out.push_str(&format!(
                "  {:<6} {} · {} ({})  {}{}\n",
                w.number.as_deref().unwrap_or("·"),
                w.mode,
                w.count,
                groups.join(" · "),
                w.why,
                w.answered
                    .as_ref()
                    .map_or(String::new(), |a| format!("  [answered: {a}]"))
            ));
        }
    }
    if !answer.new_files.is_empty() {
        out.push_str("NEW FOLDERS AND FILES\n");
        for n in &answer.new_files {
            let by = match (&n.made_by, n.appended) {
                (Some(m), true) => format!("  ← {m}, added by V-NOC"),
                (Some(m), false) => format!("  ← {m}"),
                (None, _) => "  (implied: no leaf creates it)".to_string(),
            };
            let wait = if n.waiting.is_empty() {
                String::new()
            } else {
                format!("  · waited for by {}", n.waiting.join(", "))
            };
            out.push_str(&format!(
                "  {}┄ {}  {}{}{}\n",
                "  ".repeat(n.depth),
                n.address,
                n.line.as_deref().unwrap_or(""),
                by,
                wait
            ));
        }
    }
    for s in &answer.steps_without_commit {
        out.push_str(&format!("NO COMMIT POINT: {s}: the core never places one; its files are committed at the next commit point after it. Put one with `commit = \"…\"` if you want it\n"));
    }
    for w in &answer.waited_for {
        out.push_str(&format!("WAITED FOR: {w}\n"));
    }
    if !answer.told.is_empty() {
        out.push_str("WHAT EACH LEAF IS TOLD\n");
        for t in &answer.told {
            let mut parts: Vec<String> = Vec::new();
            if !t.rules.is_empty() {
                parts.push(format!("rules: {}", t.rules.join(" · ")));
            }
            if !t.skills.is_empty() {
                parts.push(format!("skills: {}", t.skills.join(" · ")));
            }
            out.push_str(&format!(
                "  {:<6} {}\n",
                t.number.as_deref().unwrap_or("·"),
                parts.join("  ")
            ));
            if t.over_the_limit {
                out.push_str(&format!("         {} lines of rules: more than a brief prints; past the limit each source is one line\n", t.lines));
            }
        }
    }
    for f in &answer.unnamed_folders {
        out.push_str(&format!("NO RULE NOTE: {f}\n"));
    }
    if !answer.difference.is_empty() {
        out.push_str("THE DIFFERENCE, NODE BY NODE\n");
        for d in &answer.difference {
            out.push_str(&format!(
                "  {:<5} {:<6} {}{}\n",
                d.mark,
                d.number.as_deref().unwrap_or("·"),
                d.node,
                d.note
                    .as_ref()
                    .map_or(String::new(), |n| format!("  ({n})"))
            ));
        }
    }
    for e in &answer.expected {
        out.push_str(&format!("EXPECTED: {e}\n"));
    }
    for s in &answer.scope {
        out.push_str(&format!("SCOPE: {s}\n"));
    }
    for n in &answer.notices {
        out.push_str(&format!("{n}\n"));
    }
    out
}

// ------------------------------------------------------------------------------------------------------------------ plan, import

fn id_of(
    plan: &Plan,
    global: &Global,
    command: &'static str,
    text: &str,
) -> Result<TaskId, Failure> {
    pick(global, command, plan, text)
}

fn as_unit(plan: &Plan, text: &str, global: &Global) -> Result<TaskId, Failure> {
    id_of(plan, global, "task plan", text)
}

pub async fn plan(global: &Global, args: &TaskPlanArgs) -> Result<(), Failure> {
    let text = read_text(&args.file)?;
    plan_text(
        global,
        &text,
        args.under.as_deref(),
        args.replace.clone(),
        args.dry_run,
        args.as_name.as_deref(),
    )
    .await
}

pub async fn import(global: &Global, args: &TaskImportArgs) -> Result<(), Failure> {
    let text = read_text(&args.file)?;
    plan_text(
        global,
        &text,
        None,
        None,
        args.dry_run,
        args.as_name.as_deref(),
    )
    .await
}

async fn plan_text(
    global: &Global,
    text: &str,
    under: Option<&str>,
    replace: Option<Option<String>>,
    dry_run: bool,
    as_name: Option<&str>,
) -> Result<(), Failure> {
    // a TOML syntax error stops here, with its line; any other reason of the form is kept, and the rules are asked all the same
    let (file, form) = match plan_file::parse_all(text) {
        Ok(read) => read,
        Err(refusals) => return Err(print_refusals(global, Verb::Plan, &refusals)),
    };
    run(
        global,
        Verb::Plan,
        as_name,
        dry_run,
        |plan| match (under, &replace) {
            (None, None) => Ok(Intent::New),
            (None, Some(Some(unit))) => Ok(Intent::Replace(as_unit(plan, unit, global)?)),
            (None, Some(None)) => Err(Failure::Usage(
                "`--replace` names the unit to swap: `vnoc task plan --replace <unit> --file <f>`; or `--under <id> --replace` to plan the part under a task again".to_string(),
            )),
            (Some(draft), None) => Ok(Intent::Under {
                draft: as_unit(plan, draft, global)?,
                replace: false,
            }),
            (Some(draft), Some(None)) => Ok(Intent::Under {
                draft: as_unit(plan, draft, global)?,
                replace: true,
            }),
            (Some(_), Some(Some(_))) => Err(Failure::Usage(
                "`--under <id> --replace` takes no value: it plans again the part under that task".to_string(),
            )),
        },
        |ctx, _| {
            let mut checked = plan_file::check(&file, ctx);
            if !form.is_empty() {
                let mut all = form.clone();
                all.append(&mut checked.refusals);
                checked.refusals = all;
            }
            Ok(checked)
        },
    )
    .await
}

// ------------------------------------------------------------------------------------------------------------------ add, edit, move, need

fn body(file: Option<&str>) -> Result<Option<String>, Failure> {
    file.map(read_text).transpose()
}

pub async fn add(global: &Global, args: &TaskAddArgs) -> Result<(), Failure> {
    let write = [
        (Role::Creates, &args.creates),
        (Role::Changes, &args.changes),
        (Role::Adds, &args.adds),
        (Role::Removes, &args.removes),
    ]
    .into_iter()
    .find_map(|(role, node)| node.as_ref().map(|n| (role, n.clone())));
    let plan_text = body(args.body_file.as_deref())?;
    run(
        global,
        Verb::Add,
        args.as_name.as_deref(),
        false,
        |_| Ok(Intent::New),
        |ctx, plan| {
            let under = args
                .under
                .as_deref()
                .map(|u| id_of(plan, global, "task add", u))
                .transpose()?;
            Ok(edit::add(
                ctx,
                &AddSpec {
                    title: args.title.clone(),
                    under,
                    write,
                    node_kind: args.node_kind.clone(),
                    description: args.description.clone(),
                    check: args.check.clone(),
                    kind: args.kind.clone(),
                    plan: plan_text,
                    unit: args.unit,
                    about: Vec::new(),
                },
            ))
        },
    )
    .await
}

pub async fn edit(global: &Global, args: &TaskEditArgs) -> Result<(), Failure> {
    let plan_text = body(args.body_file.as_deref())?;
    let rules_text = body(args.rules_file.as_deref())?;
    let labels: Vec<(String, String)> = args
        .labels
        .iter()
        .map(|l| match l.split_once('=') {
            Some((k, v)) => (k.trim().to_string(), v.trim().to_string()),
            None => (l.trim().to_string(), String::new()),
        })
        .collect();
    let run_set = (args.run_agent.is_some() || args.run_model.is_some())
        .then(|| (args.run_agent.clone(), args.run_model.clone()));
    let holds = {
        let project = crate::cli::project::open_without_driver(global)?;
        Place::find(&project)
            .ok()
            .and_then(|p| here::Here::read(&p).ok())
            .and_then(|h| h.unit)
    };
    run(
        global,
        Verb::Edit,
        args.as_name.as_deref(),
        false,
        |_| Ok(Intent::New),
        |ctx, plan| {
            let id = id_of(plan, global, "task edit", &args.id)?;
            if let Some(node) = &args.node {
                return Ok(edit::rename(
                    ctx,
                    &id,
                    node,
                    args.why.as_deref(),
                    holds.as_ref(),
                ));
            }
            Ok(edit::edit(
                ctx,
                &id,
                &EditSpec {
                    title: args.title.clone(),
                    description: args.description.clone(),
                    plan: plan_text,
                    rules: rules_text,
                    check: args.check.clone(),
                    kind: args.kind.clone(),
                    labels,
                    run: run_set,
                    reviewers: args.reviewer.clone(),
                    why: args.why.clone(),
                    touch: args.touch.clone(),
                    node: None,
                    due: args.due.clone(),
                },
            ))
        },
    )
    .await
}

pub async fn move_(global: &Global, args: &TaskMoveArgs) -> Result<(), Failure> {
    run(
        global,
        Verb::Move,
        args.as_name.as_deref(),
        false,
        |_| Ok(Intent::New),
        |ctx, plan| {
            let id = id_of(plan, global, "task move", &args.id)?;
            let to = match (&args.under, &args.before, &args.after) {
                (Some(u), None, None) => MoveTo::Under(id_of(plan, global, "task move", u)?),
                (None, Some(b), None) => MoveTo::Before(id_of(plan, global, "task move", b)?),
                (None, None, Some(a)) => MoveTo::After(id_of(plan, global, "task move", a)?),
                _ => {
                    return Err(Failure::Usage(
                        "say where: `--under <id>`, `--before <id>` or `--after <id>`".to_string(),
                    ));
                }
            };
            Ok(edit::move_to(ctx, &id, &to))
        },
    )
    .await
}

pub async fn need(global: &Global, args: &TaskNeedArgs) -> Result<(), Failure> {
    run(
        global,
        Verb::Need,
        args.as_name.as_deref(),
        false,
        |_| Ok(Intent::New),
        |ctx, plan| {
            let id = id_of(plan, global, "task need", &args.id)?;
            let on = id_of(plan, global, "task need", &args.on)?;
            Ok(edit::need(ctx, &id, &on, args.why.as_deref(), args.remove))
        },
    )
    .await
}

// ------------------------------------------------------------------------------------------------------------------ export

pub async fn export(global: &Global, args: &TaskExportArgs) -> Result<(), Failure> {
    let project = crate::cli::project::open_without_driver(global)?;
    let place = Place::find(&project).map_err(|e| Failure::Environment(e.to_string()))?;
    let store = Store::open(place);
    if !store.exists() {
        return Err(Failure::Usage(
            "there is no store of tasks here yet: `vnoc task plan` makes one".to_string(),
        ));
    }
    let loaded = store.read();
    let unit = args
        .unit
        .as_deref()
        .map(|u| id_of(&loaded.plan, global, "task export", u))
        .transpose()?;
    let plans: BTreeMap<TaskId, String> = loaded
        .plan
        .depth_first()
        .into_iter()
        .filter_map(|id| store.read_plan(&id).map(|t| (id, t)))
        .collect();
    out::raw(&edit::export(&loaded.plan, unit.as_ref(), &plans))
}
