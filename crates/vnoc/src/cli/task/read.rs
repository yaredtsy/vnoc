//! `list`, `show`, `turn` and `outline`: what a person or an agent reads of the plan (`docs/29-tasks/agents/02-commands.md` §1; `build/03` TK4).
//!
//! Each answer is a value that serializes to the JSON shape and renders as text; nothing is formatted while it is computed. A read never writes to the
//! store, and makes no folder: with no store the answer is one line and the exit is `0`.

use serde::Serialize;
use serde_json::Value;

use super::{Paint, World, near_ids, pick, print_json, with_world};
use crate::cli::args::{TaskListArgs, TaskOutlineArgs, TaskPathArgs, TaskShowArgs};
use crate::cli::nodes::NodeError;
use crate::cli::tour::look::cut;
use crate::cli::{Failure, Global, out, style};
use crate::tasks::address::Address;
use crate::tasks::brief::{self, OutlineRow, Style, Tone};
use crate::tasks::day;
use crate::tasks::id::TaskId;
use crate::tasks::log::Log;
use crate::tasks::path::{self, Asked, At, Go, Route, Standing, Writer, state_words};
use crate::tasks::serve::{NO_TASKS, log_words};
use crate::tasks::told::{self, Source};
use crate::tasks::turn::{self, Kind, Row};
use crate::tasks::who::Reader;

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
    /// `quiet 40 min`, of the task held and its started leaf
    #[serde(skip_serializing_if = "Option::is_none")]
    quiet: Option<String>,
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
    let mut to = Reader::Agent;
    let shown = with_world(global, |w| {
        to = w.ctx.reader;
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
    out::text(&list_text(&listed, global.quiet, to))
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
        quiet: w.computed.quiet.get(id).cloned(),
    }
}

fn list_text(listed: &Listed, quiet: bool, to: Reader) -> String {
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
                    to.state(&t.shown).to_string(),
                ];
                if t.leaves > 0 {
                    row.push(format!("{} of {}", t.done, t.leaves));
                } else {
                    row.push(String::new());
                }
                if let Some(who) = &t.held_by {
                    row.push(to.name(who).to_string());
                }
                if let Some(words) = &t.quiet {
                    row.push(words.clone());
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
        if args.size {
            return if global.json {
                print_json("task show", brief::sizes(&brief))
            } else {
                out::text(&brief::print_sizes(&brief, &Paint))
            };
        }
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
                day::ago(&head.at, w.ctx.now),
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
    let mut now = 0;
    let mut to = Reader::Agent;
    let made = with_world(global, |w| {
        now = w.ctx.now;
        to = w.ctx.reader;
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
        return out::text(&format!("nothing waits for {}\n", to.user()));
    }
    out::text(&aligned_turn(&turn, now))
}

fn aligned_turn(turn: &Turn, now: i64) -> String {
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
                what.push(day::ago(since, now));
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

// ------------------------------------------------------------------------------------------------------------------ path

pub async fn path(global: &Global, args: &TaskPathArgs) -> Result<(), Failure> {
    const COMMAND: &str = "task path";
    let done = with_world(global, |w| {
        let from = pick(global, COMMAND, w.plan, &args.id)?;
        let route = match path::asked(w.plan, w.computed, w.ctx.code, &args.to) {
            Asked::Id => {
                let to = pick(global, COMMAND, w.plan, &args.to)?;
                path::to_task(w.plan, w.computed, &from, &to)
            }
            Asked::Node(node) => path::to_node(w.plan, w.computed, &from, &node),
            Asked::Neither(nodes) => return Err(neither(global, w, &args.to, &nodes)),
            Asked::Bad(why) => {
                return Err(super::refused(
                    global,
                    COMMAND,
                    NodeError::new("no_node", format!("`--to {}`: {why}", args.to)),
                ));
            }
        };
        if global.json {
            print_json(COMMAND, route)
        } else {
            out::text(&path_text(&route, style::terminal_width(), w.ctx.reader))
        }
    })
    .await?;
    match done {
        Some(()) => Ok(()),
        None => Err(super::refused(
            global,
            COMMAND,
            NodeError::new("no_task", format!("no task {}: {NO_TASKS}", args.id)),
        )),
    }
}

/// `--to` is neither a task nor a node: what is near it, the ids first.
fn neither(global: &Global, w: &World, text: &str, nodes: &[Address]) -> Failure {
    let mut items = near_ids(w.plan, text);
    items.extend(nodes.iter().take(5).map(Address::typed));
    let said = format!("no task {text} and no node {text}");
    let error = if items.is_empty() {
        NodeError::new("no_task", said)
    } else {
        super::with_hints("no_task", said, "did you mean", items)
    };
    super::refused(global, "task path", error)
}

/// Who holds it, as the line of a step says it: the name, or *nobody has it* for a leaf that somebody could.
fn holder_words(at: &At, to: Reader) -> Option<String> {
    let open = matches!(
        at.state,
        "ready" | "reserved" | "waiting" | "doing" | "needs you" | "review"
    );
    match &at.held_by {
        Some(name) => Some(to.name(name).to_string()),
        None => (open && at.leaves.is_none()).then(|| "nobody has it".to_string()),
    }
}

/// The path as lines: the arrow, the number, the mark and the words, the state and who holds it, the description, which is cut to the terminal's width (`width`;
/// none: a pipe, nothing is cut). Then what is true at the end.
fn path_text(route: &Route, width: Option<usize>, to: Reader) -> String {
    let rows: Vec<[String; 4]> = route
        .steps
        .iter()
        .map(|s| {
            let arrow = match (s.go, s.at.number.as_deref()) {
                (Go::Here | Go::Apart, _) => " ",
                (Go::Up, _) => "↑",
                (Go::Down, _) => "↓",
            };
            let mut state = Vec::new();
            if s.go == Go::Here {
                state.push("you are here".to_string());
            }
            if route.above_both.as_deref() == Some(s.at.id.as_str()) && route.steps.len() > 1 {
                state.push("the lowest task above both".to_string());
            }
            state.push(to.state(state_words(s.at.state)).to_string());
            if let (Some(done), Some(leaves)) = (s.at.done, s.at.leaves) {
                state.push(format!("{done} of {leaves}"));
            }
            state.extend(holder_words(&s.at, to));
            [
                format!("{arrow}  {}", s.at.number.as_deref().unwrap_or("")),
                format!("{} {}", s.at.mark, s.at.title),
                state.join(" · "),
                s.description.clone().unwrap_or_default(),
            ]
        })
        .collect();
    let widths: Vec<usize> = (0..3)
        .map(|c| rows.iter().map(|r| r[c].chars().count()).max().unwrap_or(0))
        .collect();
    let mut text = String::new();
    for (row, step) in rows.iter().zip(&route.steps) {
        if step.go == Go::Apart {
            text.push_str("no task is above both\n");
        }
        let mut line = String::new();
        for (c, cell) in row.iter().take(3).enumerate() {
            line.push_str(cell);
            line.push_str(&" ".repeat(widths[c] - cell.chars().count() + 2));
        }
        // the description is what gets cut, never what is before it
        let room = width.map_or(usize::MAX, |w| w.saturating_sub(line.chars().count()));
        let description = match room {
            0 | 1 => String::new(),
            room => cut(&row[3], room),
        };
        if description.is_empty() {
            text.push_str(line.trim_end());
        } else {
            text.push_str(&line);
            text.push_str(&paint(Tone::Dim, &description));
        }
        text.push('\n');
    }
    let said = end_lines(route, to);
    if !said.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        for line in said {
            text.push_str(&line);
            text.push('\n');
        }
    }
    text
}

/// `1.1.2 and 1.1.3`, `1.1, 1.2 and 1.3`: the tasks by number, or by id.
fn names(writers: &[Writer]) -> String {
    let names: Vec<&str> = writers
        .iter()
        .map(|w| w.at.number.as_deref().unwrap_or(&w.at.id))
        .collect();
    match names.as_slice() {
        [first @ .., last] if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => names.concat(),
    }
}

/// `waiting, nobody has it`.
fn state_and_holder(at: &At, to: Reader) -> String {
    let mut said = to.state(state_words(at.state)).to_string();
    match &at.held_by {
        Some(name) => said.push_str(&format!(", {} has it", to.name(name))),
        None if holder_words(at, to).is_some() => said.push_str(", nobody has it"),
        None => {}
    }
    said
}

/// What is true at the end of a path that was asked for a node: nothing for one asked for a task.
fn end_lines(route: &Route, to: Reader) -> Vec<String> {
    let end = &route.end;
    let (Some(node), Some(stands)) = (end.node.as_deref(), end.stands) else {
        return Vec::new();
    };
    let writers = end.writers.as_slice();
    // the first task is the one that makes or changes it
    let mine = matches!(writers, [one] if one.at.id == route.from);
    let waited: Vec<Writer> = writers.iter().filter(|w| w.waited_for).cloned().collect();
    let waits = if mine {
        String::new()
    } else if !waited.is_empty() {
        format!("You wait for {}.", names(&waited))
    } else if stands == Standing::Planned && !writers.is_empty() {
        "You do not wait for it.".to_string()
    } else {
        String::new()
    };
    let verb = |w: &Writer| match w.role {
        None => "is to give it",
        Some(_) if w.implies => "creates what is in it, and so makes it",
        Some("creates") => "creates it",
        Some("adds") => "adds to it",
        Some("removes") => "removes it",
        Some(_) => "changes it",
    };
    let one = |w: &Writer| {
        if mine {
            format!("You are the task that {}: {}.", verb(w), to.state(state_words(w.at.state)))
        } else {
            format!(
                "{} {}: {}. {waits}",
                names(std::slice::from_ref(w)),
                verb(w),
                state_and_holder(&w.at, to)
            )
            .trim_end()
            .to_string()
        }
    };
    let several = |what: &str| {
        let mut lines = vec![format!(
            "{} tasks {what} it, so no path is drawn:",
            writers.len()
        )];
        let rows: Vec<Vec<String>> = writers
            .iter()
            .map(|w| {
                vec![
                    format!("  {}", w.at.number.as_deref().unwrap_or(&w.at.id)),
                    format!("{} {}", w.at.mark, w.at.title),
                    state_and_holder(&w.at, to),
                ]
            })
            .collect();
        lines.extend(table(&rows));
        if !waits.is_empty() {
            lines.push(waits.clone());
        }
        lines
    };
    let what = if writers.iter().any(|w| w.implies) {
        "create what is in"
    } else if writers.iter().all(|w| w.role == Some("creates")) {
        "create"
    } else {
        "change"
    };
    match stands {
        Standing::Here => {
            let command = end.command.as_deref().unwrap_or("");
            let mut lines = vec![format!("{node} is here: `{command}`")];
            match writers {
                [] => lines.push("No task writes it.".to_string()),
                [_] => {}
                _ => lines.extend(several(what)),
            }
            lines
        }
        Standing::Planned => {
            let head = format!("{node} is planned, not in the code yet.");
            match writers {
                [] => vec![head],
                [w] => vec![format!("{head} {}", one(w))],
                _ => std::iter::once(head).chain(several(what)).collect(),
            }
        }
        Standing::Dropped => {
            let said = end.says.as_deref().unwrap_or("");
            let mut head = format!("{node} is not in the code V-NOC reads, and {said}.");
            if let Some(was) = end.was_to_give.as_ref().filter(|w| writers.is_empty() && w.waited_for) {
                head.push_str(&format!(" No path is drawn. You wait for {}.", names(std::slice::from_ref(was))));
            } else if writers.is_empty() {
                head.push_str(" No path is drawn.");
            }
            match writers {
                [] => vec![head],
                [w] => vec![head, one(w)],
                _ => std::iter::once(head).chain(several(what)).collect(),
            }
        }
        Standing::Finished => vec![format!(
            "{node}: {} finished it, and it is not in this checkout.",
            names(writers)
        )],
        Standing::Nowhere => match (writers, &end.inside) {
            ([], None) => vec![format!(
                "{node} is not in the code V-NOC reads, and nobody plans it."
            )],
            ([], Some(around)) => vec![format!(
                "{node} is not in the code V-NOC reads, and nobody plans it. It is inside {}, which {} {}.",
                around.node,
                names(&around.writers),
                match (
                    around.writers.len(),
                    around.writers.iter().any(|w| w.implies)
                ) {
                    (1, false) => "creates",
                    (_, false) => "create",
                    (1, true) => "makes",
                    (_, true) => "make",
                }
            )],
            ([w], _) => vec![format!(
                "{node} is not in the code V-NOC reads, and no task creates it. {}",
                one(w)
            )],
            _ => std::iter::once(format!(
                "{node} is not in the code V-NOC reads, and no task creates it."
            ))
            .chain(several(what))
            .collect(),
        },
    }
}

// ------------------------------------------------------------------------------------------------------------------ outline

#[derive(Serialize)]
struct Outlined {
    store: bool,
    rows: Vec<OutlineRow>,
}

pub async fn outline(global: &Global, args: &TaskOutlineArgs) -> Result<(), Failure> {
    let mut to = Reader::Agent;
    let made = with_world(global, |w| {
        to = w.ctx.reader;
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
    out::text(&brief::print_outline(&outlined.rows, &Paint, to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::path::{End, Step};

    #[test]
    fn a_line_of_a_path_that_is_too_long_loses_the_end_of_its_description_and_never_its_title() {
        let step = |id: &str, go: Go| Step {
            go,
            at: At {
                id: id.to_string(),
                number: Some("1.2".to_string()),
                mark: "+",
                title: "a title that is long by itself".to_string(),
                state: "waiting",
                done: None,
                leaves: None,
                held_by: None,
            },
            description: Some("a description that says far more than the line holds".to_string()),
        };
        let route = Route {
            from: "a001".to_string(),
            steps: vec![step("a001", Go::Here)],
            above_both: Some("a001".to_string()),
            end: End {
                task: Some("a001".to_string()),
                node: None,
                stands: None,
                says: None,
                writers: Vec::new(),
                was_to_give: None,
                inside: None,
                command: None,
            },
        };
        let whole = path_text(&route, None, Reader::User);
        assert!(whole.ends_with("than the line holds\n"), "{whole}");
        let before = whole.find("a description").unwrap();
        let before = whole[..before].chars().count();
        let cut = path_text(&route, Some(before + 10), Reader::User);
        assert!(cut.contains("a title that is long by itself"), "{cut}");
        assert!(cut.trim_end().ends_with('…'), "{cut}");
        assert_eq!(cut.trim_end().chars().count(), before + 10, "{cut}");
        // no room at all: the line stays whole but for the description
        let narrow = path_text(&route, Some(20), Reader::User);
        assert!(narrow.ends_with("nobody has it\n"), "{narrow}");
        assert!(
            narrow.contains("a title that is long by itself"),
            "{narrow}"
        );
    }
}
