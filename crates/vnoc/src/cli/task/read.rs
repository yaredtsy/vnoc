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
use crate::tasks::log::Log;
use crate::tasks::serve::{NO_TASKS, log_words, time_of};
use crate::tasks::told::{self, Source};
use crate::tasks::turn::{self, Kind, Row};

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
            (None, false) => w.plan.level(None),
        };
        let want = args
            .state
            .as_deref()
            .map(|s| s.replace('-', " ").to_lowercase());
        // the task held, and its started leaves
        let mut mine = w.plan.held_by(&w.who);
        mine.extend(crate::tasks::work::started(w.plan, &w.who));
        let tasks: Vec<ListRow> = ids
            .iter()
            .filter(|t| !args.mine || mine.contains(t))
            .map(|t| row_of(w, t))
            .filter(|r| want.as_ref().is_none_or(|s| r.shown == *s))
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

fn row_of(w: &World, id: &TaskId) -> ListRow {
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
            _ if w.plan.parent(id).is_none() => "▣".to_string(),
            _ => "◇".to_string(),
        },
        kind: node.and_then(|n| n.file.kind.clone()),
        shown: brief::shown_of(w.computed, w.plan, id).to_string(),
        done,
        leaves,
        held_by: w.computed.holder(w.plan, id).map(str::to_string),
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
        if args.docs {
            return show_docs(global, w, &id);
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

/// `show --docs`: every document that reaches the task, each with where it is from. A file the brief would cut at forty lines is here whole; a `path`, a `url`, a pointed-at
/// file and a page for people (`.html`) are named.
fn show_docs(global: &Global, w: &World, id: &TaskId) -> Result<(), Failure> {
    #[derive(Serialize)]
    struct DocOut {
        /// its place among the task's own documents, from 1 (what `edit --doc <name> --at <n>` takes); none for one from above
        n: Option<usize>,
        name: String,
        /// `file` · `path` · `url`
        kind: &'static str,
        /// the file's name, a path, or a page
        at: String,
        why: Option<String>,
        always: bool,
        from: Option<brief::DescriptionFrom>,
        /// a page for people (`.html`): named, and its text is never printed
        page: bool,
        /// the whole text of a file that is the task's own or is marked `always`; none for a page
        text: Option<String>,
        missing: bool,
    }
    #[derive(Serialize)]
    struct Docs {
        id: String,
        documents: Vec<DocOut>,
        unknown: Vec<String>,
    }
    let told = told::told(w.plan, id, w.ctx.notes);
    let mut own = 0;
    let documents: Vec<DocOut> = told
        .docs
        .iter()
        .map(|d| DocOut {
            n: match &d.source {
                Source::Task { task, .. } if task == id => {
                    own += 1;
                    Some(own)
                }
                _ => None,
            },
            name: d.called(),
            kind: match (&d.file, &d.path) {
                (Some(_), _) => "file",
                (None, Some(_)) => "path",
                _ => "url",
            },
            at: d
                .file
                .clone()
                .or_else(|| d.path.clone())
                .or_else(|| d.url.clone())
                .unwrap_or_default(),
            why: d.why.clone(),
            always: d.always,
            from: match &d.source {
                Source::Task { task, .. } if task != id => Some(brief::from_of(w.plan, task)),
                _ => None,
            },
            page: d.page,
            text: d.text.clone(),
            missing: d.missing,
        })
        .collect();
    if global.json {
        return print_json(
            "task show",
            Docs {
                id: id.to_string(),
                documents,
                unknown: told.unknown_docs.clone(),
            },
        );
    }
    let mut text = String::new();
    for d in &documents {
        let from = match &d.from {
            Some(from) => format!(" (from {})", from.at()),
            None => " (this task)".to_string(),
        };
        let why = d
            .why
            .as_deref()
            .map_or(String::new(), |w| format!(" · {w}"));
        text.push_str(&format!(
            "{}\n",
            paint(
                Tone::Dim,
                &format!(
                    "{}{} {}{from}{why}",
                    d.n.map_or(String::new(), |n| format!("{n}. ")),
                    d.name,
                    if d.always { "· always" } else { "" }
                )
                .replace("  ", " ")
            )
        ));
        match (&d.text, d.missing) {
            (Some(body), _) if !body.trim().is_empty() => {
                text.push_str(&format!("{}\n\n", body.trim_end()))
            }
            (Some(_), _) => text.push_str("(empty)\n\n"),
            (None, true) => text.push_str("(not in the task's folder)\n\n"),
            (None, false) if d.page => text.push_str(&format!("{}: {}; it is never printed\n\n", d.at, brief::PAGE_WORDS)),
            (None, false) => text.push_str(&format!("{}: named, and not printed\n\n", d.at)),
        }
    }
    for name in &told.unknown_docs {
        text.push_str(&format!(
            "docs = \"{name}\": no task above has a document of that name\n"
        ));
    }
    if text.is_empty() {
        text = format!(
            "{id} has no documents: a `.md` file in its folder is one (`vnoc task edit {id} --doc spec.md --file <from>`)\n"
        );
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
        skills: Vec<(String, String)>,
    }
    let rules: Vec<RuleOut> = told
        .code_rules
        .iter()
        .map(|r| RuleOut {
            from: because(&r.source),
            title: r.title.clone(),
            text: r.text.clone(),
        })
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
    if rules.is_empty() && skills.is_empty() {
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
    for (name, from) in &skills {
        text.push_str(&format!("skill {name}   {}\n", paint(Tone::Dim, from)));
    }
    out::text(&text)
}

fn show_prompt(global: &Global, w: &World, id: &TaskId) -> Result<(), Failure> {
    if w.plan.children(id).is_empty() {
        return Err(crate::cli::task::refused(
            global,
            "task show",
            NodeError::new(
                "not_a_parent",
                format!(
                    "{id} has no tasks under it: `--prompt` is for a task with leaves under it. `vnoc task show {id}` is its brief"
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
                // a failed check is V-NOC's word, not somebody's
                match r.row.kind {
                    Kind::Review | Kind::Proposal => what.push(q.clone()),
                    _ => what.push(format!("\"{q}\"")),
                }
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
