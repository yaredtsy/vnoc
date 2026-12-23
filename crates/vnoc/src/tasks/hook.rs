//! What an agent's program is told at fixed moments: `vnoc task hook <event>` (`docs/29-tasks/loop/3-agent/3-hooks.md`; `loop/5-build/2-l1.md`
//! commit 8). The events are Claude Code's, and each sends its JSON on standard input.
//!
//! It reads the store and what it is handed: no environment, no clock, no standard input of its own (`cli/task/hook.rs` reads those). No event
//! changes a state or a claim. An error is a sentence for standard error, and never the exit `2`: that one is the reminder's, and stops the agent.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;
use toml_edit::DocumentMut;

use super::act::tree_of;
use super::beat;
use super::day;
use super::id::TaskId;
use super::log::{Log, Record};
use super::news::{self, News};
use super::plan::Plan;
use super::serve::numbered;
use super::sessions;
use super::store::{FORMAT, Store, StoreError};
use super::task::Stored;
use super::who::{self, Env, YOU, wrote};
use super::work;

/// The most a hook prints: what Claude Code keeps of a hook's text is 10,000 characters, and the last one is the end of the line.
pub const MOST: usize = 9_999;

/// How many tasks that others hold are listed before they are counted.
const OTHERS: usize = 10;

/// The moments V-NOC is asked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    SessionStart,
    Prompt,
    Edited,
    Stop,
    PreCompact,
}

/// What an event's JSON says, of what is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    /// `session_id`
    pub session: String,
    /// `cwd`: the folder the session runs in
    pub cwd: PathBuf,
    /// `session-start` with the source `clear`
    pub cleared: bool,
    /// `stop`, when the agent is going on because of a hook already
    pub stop_active: bool,
}

/// The event's JSON. An `Err` is what is wrong with it, in one line.
pub fn input(event: Event, text: &str) -> Result<Input, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("the event is not JSON: {e}"))?;
    let missing = |key: &str| format!("the event has no `{key}`");
    let word = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| missing(key))
    };
    let cleared = event == Event::SessionStart && word("source")? == "clear";
    let stop_active = event == Event::Stop
        && value
            .get("stop_hook_active")
            .and_then(Value::as_bool)
            .ok_or_else(|| missing("stop_hook_active"))?;
    Ok(Input {
        session: word("session_id")?.to_string(),
        cwd: PathBuf::from(word("cwd")?),
        cleared,
        stop_active,
    })
}

/// What the hook is handed besides the event.
#[derive(Debug, Clone)]
pub struct Given {
    /// who runs it: `--as`, `VNOC_AGENT` and the program. Its session is the event's, and is set here
    pub env: Env,
    /// the program's process (`CLAUDE_PID`)
    pub process: Option<u32>,
    /// seconds since 1970
    pub now: i64,
}

/// How much of [`MOST`] a session's start keeps for its own text, however long the news is.
const KEPT_FOR_START: usize = 2_000;

/// What to print, and the exit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    /// what others changed, printed first and a blank line after it. Empty: nothing was
    pub news: String,
    /// for standard output, without its last end of line. Empty: nothing at all is printed
    pub out: String,
    /// for standard error: the reminder, which Claude Code reads there when the exit is `2`
    pub err: String,
    pub exit: i32,
    /// the leaf whose brief is to be printed in place of `out`, which says the leaf in one line for when no brief can be made
    pub brief: Option<TaskId>,
}

impl Said {
    fn text(lines: Vec<String>) -> Said {
        Said {
            out: lines.join("\n"),
            ..Said::default()
        }
    }
}

/// The answer to one event. A project with no store, and a session id that is no file's name, say nothing and write nothing.
pub fn answer(event: Event, input: &Input, store: &mut Store, given: &Given) -> Result<Said, String> {
    let id = input.session.as_str();
    if !sessions::is_id(id) || !store.exists() {
        return Ok(Said::default());
    }
    let said = |e: StoreError| e.to_string();
    if let Some(found) = store.format().map_err(said)?
        && found > FORMAT
    {
        return Err(StoreError::Newer { found }.to_string());
    }
    let names = store.read_names();
    if names.parse::<DocumentMut>().is_err() {
        return Err("names.toml of the store of tasks cannot be read".to_string());
    }
    let mut env = given.env.clone();
    env.session = Some(id.to_string());
    env.program.get_or_insert_with(|| "claude".to_string());
    let switches = store.settings().hooks();
    match event {
        Event::SessionStart => {
            started_session(input, store, given, &env)?;
            if !switches.session_start {
                return Ok(Said::default());
            }
            let asked = Asked::read(store, &env);
            let news = told(&asked, &env)?.text(MOST - KEPT_FOR_START);
            let room = MOST - taken_by(&news);
            Ok(Said {
                news,
                ..session_start(&asked, given.now, room)
            })
        }
        Event::Prompt => {
            if !switches.prompt {
                return Ok(Said::default());
            }
            let news = told(&Asked::read(store, &env), &env)?;
            Ok(Said {
                news: news.text(MOST),
                ..Said::default()
            })
        }
        Event::Edited => {
            if switches.edited {
                let asked = Asked::read(store, &env);
                for task in asked.held() {
                    beat::touch(store.dir(), &task, given.now)
                        .map_err(|e| format!("the beat was not written: {e}"))?;
                }
            }
            Ok(Said::default())
        }
        Event::Stop => {
            if input.stop_active || !switches.stop_reminds {
                return Ok(Said::default());
            }
            stop(&Asked::read(store, &env), id, given)
        }
        Event::PreCompact => {
            if !switches.pre_compact {
                return Ok(Said::default());
            }
            Ok(pre_compact(&Asked::read(store, &env)))
        }
    }
}

/// What the name is told now, kept before it is said: what could not be kept would be said at every prompt.
fn told(asked: &Asked, env: &Env) -> Result<News, String> {
    let news = news::look(asked.store, &asked.plan, &asked.name, env.as_flag.as_deref());
    news.keep(asked.store.dir())
        .map_err(|e| format!("what was told was not written: {e}"))?;
    Ok(news)
}

/// The characters a text takes of what a hook prints, with the blank line after it.
pub fn taken_by(news: &str) -> usize {
    if news.is_empty() {
        0
    } else {
        news.chars().count() + 2
    }
}

/// The session's file, and after a `clear` the name of the session that ran last in this process. Before anything is said.
fn started_session(input: &Input, store: &mut Store, given: &Given, env: &Env) -> Result<(), String> {
    let id = input.session.as_str();
    let dir = store.dir().to_path_buf();
    let mut session = sessions::read(&dir, id);
    session.process = given.process;
    session.started = given.now;
    sessions::write(&dir, id, &session).map_err(|e| format!("the session's file was not written: {e}"))?;
    sessions::prune(&dir, given.now);
    // a name that is given wins over all of this
    if !input.cleared || env.as_flag.is_some() || env.vnoc_agent.is_some() {
        return Ok(());
    }
    let Some(old) = given.process.and_then(|p| sessions::last_of(&dir, p, id)) else {
        return Ok(());
    };
    store
        .write::<(), StoreError>(|change| {
            if let Some(names) = who::move_name(&change.names_text(), &old, id) {
                change.put_names(&names);
            }
            Ok(())
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// The store as one event reads it, and the name of its session.
struct Asked<'s> {
    store: &'s Store,
    plan: Plan,
    /// the session's name. A session with no name yet gets the one its first write would take, which holds nothing
    name: String,
    /// `--as <name>`, for the commands printed
    as_flag: String,
}

impl<'s> Asked<'s> {
    fn read(store: &'s Store, env: &Env) -> Asked<'s> {
        let plan = store.read().plan;
        let by = who::by(env, &store.read_names(), &plan.holders());
        Asked {
            store,
            name: by.name,
            plan,
            as_flag: env
                .as_flag
                .as_ref()
                .map_or_else(String::new, |n| format!(" --as {n}")),
        }
    }

    /// The tasks this name's claims are on.
    fn held(&self) -> Vec<TaskId> {
        beat::claimed(&self.plan)
            .into_iter()
            .filter(|(_, who)| *who == self.name)
            .map(|(id, _)| id)
            .collect()
    }

    fn started(&self) -> Vec<TaskId> {
        work::started(&self.plan, &self.name)
    }

    fn label(&self, id: &TaskId) -> String {
        numbered(&self.plan, id)
    }

    fn show(&self, id: &TaskId) -> String {
        format!("`vnoc task show {id}`")
    }

    /// The leaves under `on` that its holder has started.
    fn started_under(&self, on: &TaskId) -> Vec<TaskId> {
        tree_of(&self.plan, on)
            .into_iter()
            .filter(|t| {
                self.plan.children(t).is_empty()
                    && self.plan.state(t) == Some(Stored::Doing)
                    && self.plan.holder_of(t).is_some_and(|(at, _)| at == *on)
            })
            .collect()
    }

    /// `2 add comment · 5 leaves, 2 done`: a leaf held says no count.
    fn counted(&self, id: &TaskId) -> String {
        if self.plan.children(id).is_empty() {
            return self.label(id);
        }
        let leaves: Vec<TaskId> = tree_of(&self.plan, id)
            .into_iter()
            .filter(|t| self.plan.children(t).is_empty())
            .filter(|t| {
                self.plan
                    .path_to(t)
                    .iter()
                    .all(|p| self.plan.state(p) != Some(Stored::Dropped))
            })
            .collect();
        let done = leaves
            .iter()
            .filter(|t| self.plan.state(t) == Some(Stored::Done))
            .count();
        let word = if leaves.len() == 1 { "leaf" } else { "leaves" };
        format!("{} · {} {word}, {done} done", self.label(id), leaves.len())
    }

    /// The line of a task somebody else holds, and when its holder last moved (nothing for yours: a task you hold is not one an agent lost).
    fn other(&self, on: &TaskId, who: &str, moved: Option<&str>, now: i64) -> String {
        let under = self.started_under(on);
        let started = match under.as_slice() {
            [] => "nothing is started".to_string(),
            [one] if one == on => "it is started".to_string(),
            [one] => format!("{} is started", self.label(one)),
            several => {
                let all: Vec<String> = several.iter().map(|t| self.label(t)).collect();
                format!("{} are started", all.join(" and "))
            }
        };
        if who == YOU {
            return format!("{} · held by the user · {started}", self.label(on));
        }
        let moved = moved.map_or_else(String::new, |at| format!(" · last moved {}", day::ago(at, now)));
        format!(
            "{} · {who} · {started}{moved} · `vnoc task take {on} --over{}` goes on with it",
            self.label(on),
            self.as_flag
        )
    }
}

/// The text of a session's start, in at most `room` characters.
fn session_start(asked: &Asked, now: i64, room: usize) -> Said {
    let next = format!("`vnoc task next{}`", asked.as_flag);
    let started = asked.started();
    let line = |leaf: &TaskId| format!("you have started {}: {}", asked.label(leaf), asked.show(leaf));
    match started.as_slice() {
        [one] => {
            return Said {
                out: line(one),
                brief: Some(one.clone()),
                ..Said::default()
            };
        }
        [] => {}
        several => return Said::text(fitted(several.iter().map(line).collect(), Vec::new(), room)),
    }
    let held = asked.held();
    if !held.is_empty() {
        let lines = held
            .iter()
            .map(|t| format!("you hold {} · nothing is started: {next}", asked.counted(t)))
            .collect();
        return Said::text(fitted(lines, Vec::new(), room));
    }

    let beats = beat::all(asked.store.dir());
    let mut others: Vec<(Option<String>, TaskId, String)> = beat::claimed(&asked.plan)
        .into_iter()
        .map(|(on, who)| {
            let logs: BTreeMap<TaskId, Log> = tree_of(&asked.plan, &on)
                .into_iter()
                .map(|t| {
                    let log = asked.store.read_log(&t);
                    (t, log)
                })
                .collect();
            let moved = beat::last_moved(&asked.plan, &logs, &beats, &on, &who);
            (moved, on, who)
        })
        .collect();
    // the ones that moved last first; the sort keeps the plan's order among equals
    others.sort_by(|a, b| b.0.cmp(&a.0));
    let mut lines = vec![format!("no task in hand: {next}")];
    lines.extend(
        others
            .iter()
            .take(OTHERS)
            .map(|(moved, on, who)| asked.other(on, who, moved.as_deref(), now)),
    );
    let mut tail = Vec::new();
    if others.len() > OTHERS {
        tail.push(format!(
            "and {} more held by others: `vnoc task list --all`",
            others.len() - OTHERS
        ));
    }
    tail.push("asked for something that has no task: add one first".to_string());
    Said::text(fitted(lines, tail, room))
}

fn stop(asked: &Asked, id: &str, given: &Given) -> Result<Said, String> {
    let dir = asked.store.dir();
    let mut session = sessions::read(dir, id);
    let leaves: Vec<TaskId> = asked
        .started()
        .into_iter()
        .filter(|t| !session.reminded.contains(t))
        .collect();
    if leaves.is_empty() {
        return Ok(Said::default());
    }
    // kept before it is said: a reminder that could not be kept would be said at every stop
    session.reminded.extend(leaves.iter().cloned());
    session.process = session.process.or(given.process);
    sessions::write(dir, id, &session).map_err(|e| format!("the session's file was not written: {e}"))?;
    let finish: Vec<String> = leaves
        .iter()
        .map(|t| {
            format!(
                "`vnoc task finish {t} --changed \"…\" --left-out \"…\" --unexpected \"…\"{}`",
                asked.as_flag
            )
        })
        .collect();
    let names: Vec<String> = leaves.iter().map(|t| asked.label(t)).collect();
    let (are, it) = if leaves.len() == 1 {
        ("is", "it")
    } else {
        ("are", "one")
    };
    let err = format!(
        "{} {are} still started. If {it} is done: {}. If you are still working, or waiting for the user, just stop.",
        names.join(" and "),
        finish.join(" or ")
    );
    Ok(Said {
        err,
        exit: 2,
        ..Said::default()
    })
}

/// A note of a log, on one line.
struct Written {
    at: String,
    on: TaskId,
    words: String,
}

fn pre_compact(asked: &Asked) -> Said {
    let (started, held) = (asked.started(), asked.held());
    if started.is_empty() && held.is_empty() {
        return Said::default();
    }
    let kept = |word: &str, t: &TaskId| format!("- {word}: {}, id {t}: {}", asked.label(t), asked.show(t));
    let mut lines = vec!["keep in the summary:".to_string()];
    lines.extend(started.iter().map(|t| kept("started", t)));
    lines.extend(
        held.iter()
            .filter(|t| !started.contains(t))
            .map(|t| kept("held", t)),
    );

    let one_line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut notes: Vec<Written> = Vec::new();
    for task in asked.plan.depth_first() {
        // the newest of a log is at its end: taken from there, so that notes of one second come newest first too
        for record in asked.store.read_log(&task).records.iter().rev() {
            let Record::Note(note) = record else { continue };
            if !wrote(&note.head.by, &asked.name) {
                continue;
            }
            let mut words = one_line(&note.text);
            if let Some(command) = &note.command {
                words.push_str(&format!(" · ran {}", one_line(command)));
            }
            if let Some(result) = &note.result {
                words.push_str(&format!(" · got {}", one_line(result)));
            }
            notes.push(Written {
                at: note.head.at.clone(),
                on: task.clone(),
                words,
            });
        }
    }
    notes.sort_by(|a, b| b.at.cmp(&a.at));
    if !notes.is_empty() {
        lines.push("- the notes this session wrote, the newest first:".to_string());
    }
    let length = |lines: &[String]| lines.iter().map(|l| l.chars().count() + 1).sum::<usize>();
    // room for the line that says how many are left
    let room = MOST.saturating_sub(80);
    let mut used = length(&lines);
    for (i, note) in notes.iter().enumerate() {
        let line = format!("  - {}: {}", asked.label(&note.on), note.words);
        used += line.chars().count() + 1;
        if used > room {
            let left = notes.len() - i;
            let word = if left == 1 { "note" } else { "notes" };
            lines.push(format!(
                "  {left} more {word}: `vnoc task show {} --log`",
                note.on
            ));
            break;
        }
        lines.push(line);
    }
    Said::text(lines)
}

/// The lines, then the tail, under `room`: lines go from the end of the first ones, and the tail is always there.
fn fitted(mut lines: Vec<String>, tail: Vec<String>, room: usize) -> Vec<String> {
    let length = |l: &[String]| l.iter().map(|l| l.chars().count() + 1).sum::<usize>();
    while lines.len() > 1 && length(&lines) + length(&tail) > room {
        lines.pop();
    }
    lines.extend(tail);
    lines
}
