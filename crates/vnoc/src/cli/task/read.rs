//! `list`, `show`, `turn` and `outline`: what a person or an agent reads of the plan (`docs/29-tasks/agents/02-commands.md` §1; `build/03` TK4).
//!
//! Each answer is a value that serializes to the JSON shape and renders as text; nothing is formatted while it is computed. A read never writes to the
//! store, and makes no folder: with no store the answer is one line and the exit is `0`.

use serde::Serialize;
use serde_json::Value;

use super::{Paint, World, pick, print_json, with_world};
use crate::cli::args::{TaskListArgs, TaskOutlineArgs, TaskShowArgs};
use crate::cli::nodes::NodeError;
use crate::cli::{Failure, Global, out};
use crate::tasks::brief::{self, OutlineRow, Style, Tone};
use crate::tasks::id::TaskId;
use crate::tasks::log::{Log, Record};
use crate::tasks::told::{self, Source};
use crate::tasks::turn::{self, Row};

/// What every read says when there is no store: one line, and nothing is made.
const NO_TASKS: &str = "no tasks yet: `vnoc task plan --file …` or `vnoc task add`";

fn no_tasks(global: &Global, command: &'static str) -> Result<(), Failure> {
    if global.json {
        #[derive(Serialize)]
        struct Empty {
            store: bool,
            message: &'static str,
        }
        print_json(
            command,
            Empty {
                store: false,
                message: NO_TASKS,
            },
        )
    } else {
        out::text(&format!("{NO_TASKS}\n"))
    }
}

fn paint(tone: Tone, text: &str) -> String {
    Paint.paint(tone, text)
}

/// Columns: each row's cells padded to the widest of their column, the last cell not padded.
fn table(rows: &[Vec<String>]) -> Vec<String> {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|c| {
            rows.iter()
                .filter_map(|r| r.get(c))
                .map(|s| s.chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    rows.iter()
        .map(|row| {
            let mut line = String::new();
            for (i, cell) in row.iter().enumerate() {
                line.push_str(cell);
                if i + 1 < row.len() {
                    line.push_str(&" ".repeat(widths[i] - cell.chars().count() + 2));
                }
            }
            line.trim_end().to_string()
        })
        .collect()
}

fn time_of(at: &str) -> String {
    // `2026-12-01T09:00:00Z` → `2026-12-01 09:00`
    at.get(..16).map_or(at.to_string(), |t| t.replace('T', " "))
}

// ------------------------------------------------------------------------------------------------------------------ list

#[derive(Serialize)]
struct ListRow {
    id: String,
    number: Option<String>,
    key: Option<String>,
    title: String,
    glyph: String,
    kind: Option<String>,
    shown: String,
    done: usize,
    leaves: usize,
    held_by: Option<String>,
}

#[derive(Serialize)]
struct Listed {
    store: bool,
    /// the task the rows are under, when one was named
    under: Option<String>,
    tasks: Vec<ListRow>,
    problems: Vec<String>,
}

pub async fn list(global: &Global, args: &TaskListArgs) -> Result<(), Failure> {
    let shown = with_world(global, |w| {
        let under = args
            .id
            .as_deref()
            .map(|id| pick(global, "task list", w.plan, id))
            .transpose()?;
        let ids: Vec<TaskId> = match (&under, args.all || args.mine) {
            (Some(id), _) => w.plan.children(id).to_vec(),
            (None, true) => w.plan.depth_first(),
            (None, false) => w
                .plan
                .depth_first()
                .into_iter()
                .filter(|t| w.computed.item(t).and_then(|i| i.unit.as_ref()) == Some(t))
                .collect(),
        };
        let want = args
            .state
            .as_deref()
            .map(|s| s.replace('-', " ").to_lowercase());
        let tasks: Vec<ListRow> = ids
            .iter()
            .map(|t| row_of(w, t))
            .filter(|r| want.as_ref().is_none_or(|s| r.shown == *s))
            .filter(|r| !args.mine || r.held_by.as_deref() == Some(w.who.as_str()))
            .collect();
        Ok(Listed {
            store: true,
            under: under.map(|u| u.to_string()),
            tasks,
            problems: w.problems.iter().map(ToString::to_string).collect(),
        })
    })
    .await?;
    let Some(listed) = shown else {
        return no_tasks(global, "task list");
    };
    if global.json {
        return print_json("task list", listed);
    }
    out::text(&list_text(&listed, global.quiet))
}

/// A ripple is a row under its leaf: `1.2.1↳ ripple · with · 0 of 4`. Its progress is the nodes done of the nodes it lists, and nothing is done yet: the
/// marks are read from the code (TK17).
fn ripple_row(w: &World, id: &TaskId) -> ListRow {
    let node = w.plan.task(id);
    let mode = match node.and_then(|n| n.file.mode) {
        Some(crate::tasks::task::Mode::After) => "after",
        _ => "with",
    };
    let nodes = node.map_or(0, |n| n.file.touches.len());
    ListRow {
        id: id.to_string(),
        number: w.plan.number(id).map(str::to_string),
        key: None,
        title: format!("ripple · {mode}"),
        glyph: "↳".to_string(),
        kind: None,
        shown: brief::shown_of(w.computed, w.plan, id).to_string(),
        done: 0,
        leaves: nodes,
        held_by: None,
    }
}

fn row_of(w: &World, id: &TaskId) -> ListRow {
    if w.plan.task(id).is_some_and(|n| n.file.is_ripple()) {
        return ripple_row(w, id);
    }
    let (done, leaves) = w.computed.progress(id);
    let node = w.plan.task(id);
    let leaf = w.plan.children(id).is_empty();
    ListRow {
        id: id.to_string(),
        number: w.plan.number(id).map(str::to_string),
        key: node.and_then(|n| n.file.key.clone()),
        title: brief::title_of(w.plan, id),
        glyph: match w
            .plan
            .touches(id)
            .iter()
            .find(|t| t.role.is_write() && !t.found)
        {
            Some(write) if leaf => match write.role {
                crate::tasks::task::Role::Creates => "+",
                crate::tasks::task::Role::Changes => "✎",
                crate::tasks::task::Role::Adds => "⊕",
                _ => "−",
            }
            .to_string(),
            _ if leaf => "◌".to_string(),
            _ if node.is_some_and(|n| n.file.unit) || w.plan.parent(id).is_none() => {
                "▣".to_string()
            }
            _ => "◇".to_string(),
        },
        kind: node.and_then(|n| n.file.kind.clone()),
        shown: brief::shown_of(w.computed, w.plan, id).to_string(),
        done,
        leaves,
        held_by: node
            .and_then(|n| n.file.claim.as_ref())
            .map(|c| c.who.clone()),
    }
}

fn list_text(listed: &Listed, quiet: bool) -> String {
    let mut out = String::new();
    if listed.tasks.is_empty() {
        let said = match &listed.under {
            Some(under) => format!("nothing under {under}"),
            None => "no task matches".to_string(),
        };
        out.push_str(&format!("{said}\n"));
    } else {
        let rows: Vec<Vec<String>> = listed
            .tasks
            .iter()
            .map(|t| {
                let mut row = vec![
                    t.id.clone(),
                    t.number
                        .clone()
                        .or_else(|| t.key.clone())
                        .unwrap_or_default(),
                    format!("{} {}", t.glyph, t.title),
                    t.shown.clone(),
                ];
                if t.leaves > 0 {
                    row.push(format!("{} of {}", t.done, t.leaves));
                } else {
                    row.push(String::new());
                }
                if let Some(who) = &t.held_by {
                    row.push(who.clone());
                }
                row
            })
            .collect();
        for line in table(&rows) {
            out.push_str(&line);
            out.push('\n');
        }
    }
    if !listed.problems.is_empty() {
        out.push_str(&format!(
            "{}\n",
            paint(
                Tone::Bad,
                &format!(
                    "{} in the files:",
                    if listed.problems.len() == 1 {
                        "1 problem".to_string()
                    } else {
                        format!("{} problems", listed.problems.len())
                    }
                )
            )
        ));
        for p in &listed.problems {
            out.push_str(&format!("  {p}\n"));
        }
    }
    let _ = quiet;
    out
}

// ------------------------------------------------------------------------------------------------------------------ show

pub async fn show(global: &Global, args: &TaskShowArgs) -> Result<(), Failure> {
    let done = with_world(global, |w| {
        let id = pick(global, "task show", w.plan, &args.id)?;
        if args.log {
            return show_log(global, w, &id);
        }
        if args.plan {
            return show_plan(global, w, &id);
        }
        if args.rules {
            return show_rules(global, w, &id);
        }
        if args.prompt {
            return show_prompt(global, w, &id);
        }
        let Some(brief) = brief::make(&w.ctx, &id) else {
            return Err(Failure::Usage(format!("no task {id}")));
        };
        if global.json {
            print_json("task show", brief)
        } else {
            out::text(&brief::print(&brief, &Paint))
        }
    })
    .await?;
    match done {
        Some(()) => Ok(()),
        None => Err(crate::cli::task::refused(
            global,
            "task show",
            NodeError::new("no_task", format!("no task {}: {NO_TASKS}", args.id)),
        )),
    }
}

fn show_plan(global: &Global, w: &World, id: &TaskId) -> Result<(), Failure> {
    #[derive(Serialize)]
    struct PlanText {
        id: String,
        plan: Option<String>,
        rules: Option<String>,
    }
    let plan = w.ctx.plans.get(id).cloned();
    let rules = w.store.read_rules(id);
    if global.json {
        return print_json(
            "task show",
            PlanText {
                id: id.to_string(),
                plan,
                rules,
            },
        );
    }
    let mut text = String::new();
    match &plan {
        Some(plan) => text.push_str(&format!("{}\n", plan.trim_end())),
        None => text.push_str(&format!(
            "{id} has no plan.md: its leaf is its why (vnoc task show {id})\n"
        )),
    }
    if let Some(rules) = &rules {
        text.push_str(&format!(
            "\n{}\n{}\n",
            paint(Tone::Dim, "its own rules.md"),
            rules.trim_end()
        ));
    }
    out::text(&text)
}

fn show_rules(global: &Global, w: &World, id: &TaskId) -> Result<(), Failure> {
    let told = told::told(w.plan, id, w.ctx.notes);
    let brief = brief::make(&w.ctx, id);
    let because = |source: &Source| -> String {
        match source {
            Source::Note(node) => format!("a note on {node}"),
            Source::Task { task, level } => format!(
                "{} ({})",
                brief::title_of(w.plan, task),
                match level {
                    told::Level::Project => "the project task",
                    told::Level::Above => "the task above",
                    told::Level::Own => "this task",
                }
            ),
        }
    };
    #[derive(Serialize)]
    struct RuleOut {
        from: String,
        title: Option<String>,
        text: String,
    }
    #[derive(Serialize)]
    struct Told {
        id: String,
        rules: Vec<RuleOut>,
        ripple: Vec<(String, String, String)>,
        skills: Vec<(String, String)>,
    }
    let rules: Vec<RuleOut> = told
        .code_rules
        .iter()
        .chain(&told.work_rules)
        .map(|r| RuleOut {
            from: because(&r.source),
            title: r.title.clone(),
            text: r.text.clone(),
        })
        .collect();
    let ripple: Vec<(String, String, String)> = told
        .ripple_rules
        .iter()
        .map(|r| (r.title.clone(), r.node.to_string(), r.reaches.to_string()))
        .collect();
    let skills: Vec<(String, String)> = told
        .skills
        .iter()
        .map(|s| (s.name.clone(), because(&s.source)))
        .collect();
    let _ = brief;
    if global.json {
        return print_json(
            "task show",
            Told {
                id: id.to_string(),
                rules,
                ripple,
                skills,
            },
        );
    }
    let mut text = format!(
        "{}\n",
        paint(
            Tone::Strong,
            &format!("rules told to {id}, each with where it is from")
        )
    );
    if rules.is_empty() && ripple.is_empty() && skills.is_empty() {
        text.push_str("none\n");
    }
    for rule in &rules {
        let title = rule
            .title
            .as_deref()
            .map(|t| format!(" \"{t}\""))
            .unwrap_or_default();
        text.push_str(&format!(
            "{}\n",
            paint(Tone::Dim, &format!("{}{title}", rule.from))
        ));
        for line in rule.text.lines() {
            text.push_str(format!("  {line}\n").trim_end());
            text.push('\n');
        }
    }
    for (title, on, reaches) in &ripple {
        text.push_str(&format!(
            "{}\n",
            paint(
                Tone::Dim,
                &format!("through its ripple, on {reaches}: \"{title}\" (a note on {on})")
            )
        ));
    }
    for (name, from) in &skills {
        text.push_str(&format!("skill {name}   {}\n", paint(Tone::Dim, from)));
    }
    out::text(&text)
}

fn show_prompt(global: &Global, w: &World, id: &TaskId) -> Result<(), Failure> {
    let is_step = w.plan.task(id).is_some_and(|n| n.file.step);
    if !is_step {
        return Err(crate::cli::task::refused(
            global,
            "task show",
            NodeError::new(
                "not_a_step",
                format!(
                    "{id} is not a step: `--prompt` is for a task marked `step = true` (its leaves are one sitting). `vnoc task show {id}` is its brief"
                ),
            ),
        ));
    }
    let text = brief::prompt(&w.ctx, id).unwrap_or_default();
    if global.json {
        #[derive(Serialize)]
        struct Prompt {
            id: String,
            prompt: String,
        }
        return print_json(
            "task show",
            Prompt {
                id: id.to_string(),
                prompt: text,
            },
        );
    }
    out::raw(&text)
}

fn show_log(global: &Global, w: &World, id: &TaskId) -> Result<(), Failure> {
    let log: Log = w.ctx.logs.get(id).cloned().unwrap_or_default();
    if global.json {
        #[derive(Serialize)]
        struct LogOut {
            id: String,
            log: Vec<Value>,
            problems: Vec<String>,
        }
        return print_json(
            "task show",
            LogOut {
                id: id.to_string(),
                log: log
                    .records
                    .iter()
                    .filter_map(|r| serde_json::to_value(r).ok())
                    .collect(),
                problems: log
                    .problems
                    .iter()
                    .map(|p| format!("line {}: {}", p.line, p.why))
                    .collect(),
            },
        );
    }
    let mut text = String::new();
    if log.records.is_empty() {
        text.push_str(&format!("{id} has no log\n"));
    }
    let rows: Vec<Vec<String>> = log
        .records
        .iter()
        .filter_map(|r| {
            let head = r.head()?;
            Some(vec![
                head.id.to_string(),
                time_of(&head.at),
                head.by.clone(),
                log_words(r),
            ])
        })
        .collect();
    for line in table(&rows) {
        text.push_str(&line);
        text.push('\n');
    }
    for p in &log.problems {
        text.push_str(&format!("line {} was not read: {}\n", p.line, p.why));
    }
    out::text(&text)
}

/// A record as one line: its type, and what it says.
fn log_words(record: &Record) -> String {
    let join = |parts: &[Option<String>]| -> String {
        parts
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" · ")
    };
    match record {
        Record::Made(r) => format!(
            "made · {}",
            serde_json::to_value(r.how).map_or(String::new(), |v| v
                .as_str()
                .unwrap_or_default()
                .to_string())
        ),
        Record::Note(r) => format!("note · {}", r.text),
        Record::State(r) => format!(
            "state · {} → {}{}",
            r.from,
            r.to,
            r.why
                .as_ref()
                .map(|w| format!(" · {w}"))
                .unwrap_or_default()
        ),
        Record::Claim(r) => format!(
            "claim · {}{}",
            r.who,
            r.branch
                .as_ref()
                .map(|b| format!(" on {b}"))
                .unwrap_or_default()
        ),
        Record::Release(r) => format!(
            "release · {}",
            serde_json::to_value(r.how).map_or(String::new(), |v| v
                .as_str()
                .unwrap_or_default()
                .to_string())
        ),
        Record::Ask(r) => format!("ask · {}", r.text),
        Record::Answer(r) => format!(
            "answer · {}",
            join(&[
                r.pick.map(|p| format!("option {p}")),
                r.option.clone(),
                r.text.clone(),
                r.why.clone()
            ])
        ),
        Record::Finish(r) => format!(
            "finish · round {}{}",
            r.round,
            r.changed
                .as_ref()
                .map(|c| format!(" · {c}"))
                .unwrap_or_default()
        ),
        Record::Handoff(r) => format!(
            "handoff · {}",
            join(&[r.next.as_ref().map(|n| format!("next: {n}"))])
        ),
        Record::SentBack(r) => format!("sent back · {}", r.text),
        Record::Touch(r) => format!(
            "touch · {} {}",
            serde_json::to_value(r.how).map_or(String::new(), |v| v
                .as_str()
                .unwrap_or_default()
                .to_string()),
            r.touch.node
        ),
        Record::Seen(r) => format!("seen · {}", r.node),
        Record::Passed(r) => format!("passed · {} nodes", r.nodes.len()),
        Record::Reopen(r) => format!("reopen · round {} · {}", r.round, r.why),
        Record::Recheck(r) => format!("recheck · exit {}", r.exit),
        Record::Read(r) => format!("read · up to {}", r.upto),
        Record::Other => String::new(),
    }
}

// ------------------------------------------------------------------------------------------------------------------ turn

#[derive(Serialize)]
struct Turn {
    store: bool,
    rows: Vec<TurnRow>,
}

#[derive(Serialize)]
struct TurnRow {
    #[serde(flatten)]
    row: Row,
    number: Option<String>,
    title: String,
}

pub async fn turn(global: &Global) -> Result<(), Failure> {
    let made = with_world(global, |w| {
        let rows = turn::your_turn(w.plan, w.computed, w.ctx.logs)
            .into_iter()
            .map(|row| TurnRow {
                number: w.plan.number(&row.task).map(str::to_string),
                title: brief::title_of(w.plan, &row.task),
                row,
            })
            .collect();
        Ok(Turn { store: true, rows })
    })
    .await?;
    let Some(turn) = made else {
        return no_tasks(global, "task turn");
    };
    if global.json {
        return print_json("task turn", turn);
    }
    if turn.rows.is_empty() {
        return out::text("nothing waits for you\n");
    }
    out::text(&aligned_turn(&turn))
}

fn aligned_turn(turn: &Turn) -> String {
    let rows: Vec<Vec<String>> = turn
        .rows
        .iter()
        .map(|r| {
            let mut what = Vec::new();
            if let Some(q) = &r.row.text {
                what.push(format!("\"{q}\""));
            }
            if !r.row.options.is_empty() {
                what.push(
                    r.row
                        .options
                        .iter()
                        .enumerate()
                        .map(|(i, o)| {
                            let n = i as u32 + 1;
                            if r.row.pick == Some(n) {
                                format!("{n} {o} (the agent's pick)")
                            } else {
                                format!("{n} {o}")
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" · "),
                );
            }
            if r.row.holds_up > 0 {
                what.push(format!("holds up {}", r.row.holds_up));
            }
            if let Some(since) = &r.row.since {
                what.push(format!("since {}", time_of(since)));
            }
            vec![
                r.row.kind.as_str().to_string(),
                r.row.task.to_string(),
                r.number.clone().unwrap_or_default(),
                r.title.clone(),
                what.join(" · "),
            ]
        })
        .collect();
    table(&rows).join("\n") + "\n"
}

// ------------------------------------------------------------------------------------------------------------------ outline

#[derive(Serialize)]
struct Outlined {
    store: bool,
    rows: Vec<OutlineRow>,
}

pub async fn outline(global: &Global, args: &TaskOutlineArgs) -> Result<(), Failure> {
    let made = with_world(global, |w| {
        let from = args
            .id
            .as_deref()
            .map(|id| pick(global, "task outline", w.plan, id))
            .transpose()?;
        Ok(Outlined {
            store: true,
            rows: brief::outline(&w.ctx, from.as_ref(), args.depth, args.nodes),
        })
    })
    .await?;
    let Some(outlined) = made else {
        return no_tasks(global, "task outline");
    };
    if global.json {
        return print_json("task outline", outlined);
    }
    out::text(&brief::print_outline(&outlined.rows, &Paint))
}
