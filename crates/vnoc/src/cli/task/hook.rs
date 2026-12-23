//! `vnoc task hook <event>` (`docs/29-tasks/loop/5-build/2-l1.md` commit 8): reads standard input, the environment and the clock, asks
//! `tasks/hook.rs`, and prints.
//!
//! **Standard output is what the agent reads.** Nothing else is written there: no warning, no problem of a file, no colour; with nothing to say, not
//! one byte. **A hook never fails the agent:** an error of its own is exit `1` and one line on standard error. Exit `2` is the reminder's alone.

use std::collections::BTreeMap;
use std::io::{IsTerminal, Read, Write};

use crate::cli::Global;
use crate::cli::args::{HookEvent, TaskHookArgs};
use crate::cli::project::{driver_paths, find_root, open};
use crate::project::Project;
use crate::tasks::brief::{self, Ctx};
use crate::tasks::code::IndexCode;
use crate::tasks::compute::compute;
use crate::tasks::day;
use crate::tasks::hook::{self, Event, Given, Input};
use crate::tasks::id::TaskId;
use crate::tasks::log::Log;
use crate::tasks::parts;
use crate::tasks::place::Place;
use crate::tasks::store::Store;
use crate::tasks::who::{Env, Reader};

/// Runs one event and gives the exit code. Nothing it meets gives `2`, a fault inside included.
pub async fn run(global: &Global, args: &TaskHookArgs) -> i32 {
    std::panic::set_hook(Box::new(|info| {
        let what = info.to_string().replace('\n', " ");
        let _ = writeln!(std::io::stderr(), "vnoc task hook: a fault inside vnoc: {what}");
        std::process::exit(1);
    }));
    match answered(global, args).await {
        Ok((out, err, code)) => {
            if !out.is_empty() {
                // an agent's program that stopped reading is no error
                let _ = writeln!(std::io::stdout(), "{out}");
            }
            if !err.is_empty() {
                let _ = writeln!(std::io::stderr(), "{err}");
            }
            code
        }
        Err(why) => failed(&why),
    }
}

/// The one line of an error, and its exit.
pub fn failed(why: &str) -> i32 {
    let why = why.split_whitespace().collect::<Vec<_>>().join(" ");
    let _ = writeln!(std::io::stderr(), "vnoc task hook: {why}");
    1
}

async fn answered(global: &Global, args: &TaskHookArgs) -> Result<(String, String, i32), String> {
    let event = match args.event {
        HookEvent::SessionStart => Event::SessionStart,
        HookEvent::Prompt => Event::Prompt,
        HookEvent::Edited => Event::Edited,
        HookEvent::Stop => Event::Stop,
        HookEvent::PreCompact => Event::PreCompact,
    };
    if std::io::stdin().is_terminal() {
        return Err("an agent's program runs this, with the event's JSON on standard input".to_string());
    }
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| format!("standard input could not be read: {e}"))?;
    let input = hook::input(event, &text)?;
    let nothing = (String::new(), String::new(), 0);
    // outside a project: a folder that is not there holds no store
    let root = find_root(&input.cwd, global.root.as_deref());
    let Ok(project) = Project::open(&root) else {
        return Ok(nothing);
    };
    let place = Place::find(&project).map_err(|e| e.to_string())?;
    let mut store = Store::open(place).in_project(project.git_root());
    let process = std::env::var("CLAUDE_PID").ok().and_then(|p| p.trim().parse().ok());
    let given = Given {
        env: Env::from_process(args.as_name.as_deref()),
        process,
        now: day::now(),
    };
    let said = hook::answer(event, &input, &mut store, &given)?;
    let out = match &said.brief {
        // what is held is in the store: with no index the line that names the leaf is said
        Some(leaf) => brief_of(global, &input, &store, leaf, hook::MOST - hook::taken_by(&said.news), given.now)
            .await
            .unwrap_or(said.out),
        None => said.out,
    };
    // what others changed comes first
    let out: Vec<&str> = [said.news.as_str(), out.trim_end()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    Ok((out.join("\n\n"), said.err, said.exit))
}

/// The brief of a leaf, cut to `room` characters, without colour. `None` when it cannot be made: no driver, or none that starts.
async fn brief_of(global: &Global, input: &Input, store: &Store, leaf: &TaskId, room: usize, now: i64) -> Option<String> {
    let drivers = driver_paths(
        &global.driver,
        std::env::var_os("VNOC_DRIVERS").as_deref(),
        std::env::var_os("VNOC_DRIVER").as_deref(),
        std::env::current_exe().ok().as_deref(),
    )
    .ok()?;
    let root = find_root(&input.cwd, global.root.as_deref());
    let opened = open(&root, &drivers).await.ok()?;
    let index = opened.index.read().ok()?;
    let loaded = store.read();
    let code = IndexCode::new(&opened.project, &index);
    let computed = compute(&loaded.plan, &code);
    let tree = index.tree(&opened.project.name(), opened.project.prefix());
    let notes = super::notes::load(&opened.project, &tree, &loaded.plan, store);
    let logs: BTreeMap<TaskId, Log> = loaded
        .plan
        .depth_first()
        .into_iter()
        .map(|id| {
            let log = store.read_log(&id);
            (id, log)
        })
        .collect();
    let ctx = Ctx {
        plan: &loaded.plan,
        computed: &computed,
        code: &code,
        notes: &notes,
        logs: &logs,
        today: day::today(),
        now,
        // whatever name the hook was run with, an agent's program reads it
        reader: Reader::Agent,
    };
    brief::make(&ctx, leaf).map(|brief| parts::cut(&brief, room))
}
