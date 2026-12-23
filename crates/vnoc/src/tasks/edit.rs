//! The tasks by hand: `add`, `edit`, `move`, `need`, `export`, `import` (`docs/29-tasks/agents/02-commands.md` §1, `model/08` §5, `build/03` TK5).
//!
//! **Every change goes through the one check** ([`check`](super::plan_file::check) for a new task, [`check_changed`] for one that was there): the same
//! rules as a plan, whoever changes it and however. A change is a [`Checked`], and the command writes it the way `plan` writes a plan.
//!
//! `export` and `import` are the plan as one file, with the ids as keys: `import` is `plan` on an exported file, and gives the same `list`.

use std::collections::BTreeMap;

use serde::Serialize;
use toml_edit::{Array, ArrayOfTables, DocumentMut, InlineTable, Item, Table, value};

use super::address::Address;
use super::day::{Day, NOT_A_DAY};
use super::docs;
use super::id::TaskId;
use super::log::{Reword, TouchHow};
use super::plan::Plan;
use super::plan_file::{
    Checked, Ctx, Intent, Pending, PlanFile, PlanTask, Proposal, Refusal, Rewritten, check_changed,
    check_saying,
};
use super::task::{Children, CommitMark, Doc, Need, Reviewer, Role, Stored, TaskFile, Touch, Words};
use super::told::Notes;
use super::turn;
use super::when::{Name, Who, who};
use super::who::{By, Kind as ByKind, Reader};

// ------------------------------------------------------------------------------------------------------------------ what a task allows

/// What may be done to one task by hand, as the commands below would answer it (`build/05` TK24a): the screens draw a control exactly where its edit is allowed.
/// One function answers it for the commands and for the screens, so a control and the refusal of its command cannot disagree (`model/00`). No state of a task
/// takes an edit away: a done leaf's description is edited as `model/08` §3 says (the leaf is then opened again, which TK8 builds).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Allows {
    /// a child may be added under it, and a task may be moved under it
    pub add: bool,
    /// `edit --title`
    pub title: bool,
    /// `edit --description`: on any task
    pub description: bool,
    /// `edit --why --touch <node>`: it has a read, whose why is edited (a write has no why)
    pub why: bool,
    /// `edit --assigned`: on any task
    pub assigned: bool,
    /// `edit --no-code`: on any task
    pub no_code: bool,
    /// `edit --doc`: one of its documents, written, taken away, marked `always` or not: on any task
    pub documents: bool,
    /// `move`
    pub moves: bool,
}

/// Why `parent` cannot have a task under it, or `None` when it can: a task that writes is a leaf (`agents/02` §4: *a task with
/// children has none of `creates`, `changes`, `adds`, `removes`*).
pub fn cannot_take_children(plan: &Plan, parent: &TaskId) -> Option<Refusal> {
    let node = plan.task(parent)?;
    let label = plan.label(parent);
    if node.file.has_write() {
        Some(Refusal::new(
            Some(&label),
            "is a leaf: it writes a node, and only a task that writes nothing has tasks under it",
            "add the task under the part this leaf is in",
        ))
    } else {
        None
    }
}

/// Whether the task is under what a name holds: the claim on it, or above it. The one function of an agent's `edit --node`, `--title` and `--description`.
fn held_by(plan: &Plan, id: &TaskId, name: &str) -> bool {
    plan.holder_of(id)
        .is_some_and(|(_, claim)| claim.who == name)
}

/// Why an agent may not propose on a task it does not hold, and what would work. A writer that is not known holds nothing: it is told how to say
/// that it is you.
fn not_held(by: &By, what: &str) -> (String, &'static str) {
    if by.kind == ByKind::Unknown {
        (
            format!(
                "{what} is {} or its holder's, and this command cannot tell who runs it: no terminal, no agent program's variables, no `--as`",
                Reader::Agent.users()
            ),
            "run it again with `--as you`",
        )
    } else {
        (
            format!(
                "is not under a task {} holds: an agent proposes {what} only for a task under what it holds",
                by.name
            ),
            "for another task, ask the user",
        )
    }
}

/// Whether what `by` says of an approved task is a proposal that waits for your yes: the one place that asks the setting, for `renamed` and
/// `replanned` (`model/05` §2; TK12's table changes both). `show` makes it at once.
fn proposes(by: &By, name: Name) -> bool {
    !by.is_you() && matches!(who(name), Who::Confirm | Who::You)
}

/// Whether a touch has a why that `edit --why --touch <node>` may change: a read's. What a leaf does to its node is its `description` (`model/01` §3).
pub fn has_a_why(touch: &Touch) -> bool {
    touch.role == Role::Reads
}

/// What the commands below allow on `id` now.
pub fn allows(plan: &Plan, id: &TaskId) -> Allows {
    let Some(node) = plan.task(id) else {
        return Allows {
            add: false,
            title: false,
            description: false,
            why: false,
            assigned: false,
            no_code: false,
            documents: false,
            moves: false,
        };
    };
    Allows {
        add: cannot_take_children(plan, id).is_none(),
        title: true,
        description: true,
        why: node.file.touches.iter().any(has_a_why),
        assigned: true,
        no_code: true,
        documents: true,
        moves: true,
    }
}

/// A task to add.
#[derive(Debug, Clone, Default)]
pub struct AddSpec {
    pub title: String,
    /// the id of the task it hangs on
    pub under: Option<TaskId>,
    pub write: Option<(Role, String)>,
    pub node_kind: Option<String>,
    /// one line: what the task does. Required with no `under` (a top has nothing above it to give one)
    pub description: Option<String>,
    pub check: Option<String>,
    pub kind: Option<String>,
    pub plan: Option<String>,
    /// an idea about nodes (a draft's scope): `New Task Here…` on a node (`screens/02` §8)
    pub about: Vec<(String, Option<String>)>,
}

/// One task, by hand: a plan file of one task (so every rule is the rules of a plan).
pub fn add(ctx: &Ctx, spec: &AddSpec) -> Checked {
    // the kind of a new node is said of the node `--creates` names, and of no other
    if spec.node_kind.is_some() && !matches!(spec.write, Some((Role::Creates, _))) {
        return refused(
            None,
            "`--node-kind` says what a new node is, and there is no `--creates`",
            "add `--creates <node>`, or leave `--node-kind` out",
        );
    }
    if let Some(under) = &spec.under
        && let Some(refusal) = cannot_take_children(ctx.plan, under)
    {
        return Checked {
            refusals: vec![refusal],
            ..Checked::default()
        };
    }
    let task = PlanTask {
        key: "new".to_string(),
        under: spec.under.as_ref().map(ToString::to_string),
        title: spec.title.clone(),
        kind: spec.kind.clone(),
        check: spec.check.clone(),
        plan: spec.plan.clone(),
        write: spec.write.clone(),
        node_kind: spec.node_kind.clone(),
        description: spec.description.clone(),
        about: spec.about.clone(),
        ..PlanTask::default()
    };
    let mut checked = check_saying(
        &PlanFile { tasks: vec![task] },
        &Ctx {
            intent: Intent::New,
            ..clone_ctx(ctx)
        },
        false,
    );
    // a task made by hand says so in its first line
    for new in &mut checked.new {
        new.key = None;
    }
    checked
}

fn clone_ctx<'a>(ctx: &Ctx<'a>) -> Ctx<'a> {
    Ctx {
        plan: ctx.plan,
        code: ctx.code,
        notes: ctx.notes,
        by: ctx.by,
        intent: ctx.intent.clone(),
        taken: ctx.taken.clone(),
        bare: ctx.bare,
        now: ctx.now.clone(),
        old_plan: ctx.old_plan.clone(),
    }
}

/// What `edit --doc` does to one document of a task (`model/07` §4.4): a file of its folder, with any name.
#[derive(Debug, Clone, Default)]
pub struct DocEdit {
    /// the file's name
    pub name: String,
    /// `--file`: the whole new text; an empty one is a document with no words, and it is kept
    pub text: Option<String>,
    /// `--remove`: the file is taken away, and its line with it
    pub remove: bool,
    /// `--always` (`true`) or `--always false`: whether it reaches everything under the task
    pub always: Option<bool>,
    /// `--at <n>`: its place among the task's own documents (`1` is first, the others move down); a file with no line gets one (`build/06` DOC1)
    pub at: Option<usize>,
}

/// What `edit` changes.
#[derive(Debug, Clone, Default)]
pub struct EditSpec {
    pub title: Option<String>,
    /// one line: what the task does, on any task; an empty one takes it away (the task then has the one above it)
    pub description: Option<String>,
    /// one of its documents: `--doc <name> [--file <from>] [--always [true|false]] [--at <n>] [--remove]`
    pub doc: Option<DocEdit>,
    pub check: Option<String>,
    pub kind: Option<String>,
    pub labels: Vec<(String, String)>,
    /// `assigned`: `you`, an agent's name, or `none` to take the line off (the task then has the one above it)
    pub assigned: Option<String>,
    /// `no-code`: `true` or `false`; `false` under a task that is `no-code` says this one writes
    pub no_code: Option<bool>,
    /// `review`: `true`, `false` (under a task that says `true`, this one is not reviewed) or `none` to take the line off (`model/00` §4)
    pub review: Option<String>,
    /// `branch`: the name of the branch this work is meant for, or `none` to take the line off (`model/00` §4)
    pub branch: Option<String>,
    /// the stages of its review: `command:<run>` · `agent:<agent>[:<model>]` · `you`; `none` for no review
    pub reviewers: Vec<String>,
    /// the why of the read named by `touch` (a write has none)
    pub why: Option<String>,
    pub touch: Option<String>,
    /// the new address of a node that is not built yet
    pub node: Option<String>,
    /// `due`: a day `YYYY-MM-DD`, or `none` to take it off (`storage/02` §2). A date is yours: an agent's is refused
    pub due: Option<String>,
}

/// The leaves with a write at `id` or under it that `no-code = true` on `id` would reach: no task between a leaf and `id` says `no-code` itself.
fn writes_under(plan: &Plan, id: &TaskId) -> Vec<TaskId> {
    plan.leaf_ids()
        .into_iter()
        .filter(|leaf| plan.task(leaf).is_some_and(|n| n.file.has_write()))
        .filter(|leaf| {
            let path = plan.path_to(leaf);
            let Some(at) = path.iter().position(|t| t == id) else {
                return false;
            };
            path[at + 1..]
                .iter()
                .all(|t| plan.task(t).is_some_and(|n| n.file.no_code.is_none()))
        })
        .collect()
}

fn reviewer(text: &str) -> Result<Reviewer, String> {
    let mut parts = text.splitn(3, ':');
    match parts.next().unwrap_or("") {
        "you" => Ok(Reviewer {
            by: super::task::ReviewBy::You,
            run: None,
            agent: None,
            model: None,
        }),
        "command" => match parts.next() {
            Some(run) if !run.trim().is_empty() => Ok(Reviewer {
                by: super::task::ReviewBy::Command,
                run: Some(format!(
                    "{run}{}",
                    parts.next().map_or(String::new(), |r| format!(":{r}"))
                )),
                agent: None,
                model: None,
            }),
            _ => Err("a `command` stage says what to run: `command:pytest -q`".to_string()),
        },
        "agent" => Ok(Reviewer {
            by: super::task::ReviewBy::Agent,
            run: None,
            agent: parts.next().filter(|a| !a.is_empty()).map(str::to_string),
            model: parts.next().map(str::to_string),
        }),
        other => Err(format!(
            "`{other}` is not a stage: `you`, `command:<run>` or `agent:<agent>:<model>`"
        )),
    }
}

/// Edits one task. What an agent may change of a leaf of the task it holds is only `--node` as a proposal: the caller sends that to
/// [`rename_proposal`].
pub fn edit(ctx: &Ctx, id: &TaskId, spec: &EditSpec) -> Checked {
    let Some(node) = ctx.plan.task(id) else {
        return refused(
            None,
            format!("there is no task {id}"),
            "see `vnoc task list --all`",
        );
    };
    let mut file = node.file.clone();
    let mut texts: Vec<(String, Option<String>)> = Vec::new();
    let mut refusals: Vec<Refusal> = Vec::new();
    let label = ctx.plan.label(id);
    let mut records: Vec<Pending> = Vec::new();
    // an agent's new words for what you approved: under what it holds only, and then what the setting says. A task that is still proposed or a draft
    // is edited at once, held or not: nothing approved changes there
    let at = ctx.plan.state(id);
    let agents_words = !ctx.by.is_you()
        && (spec.title.is_some() || spec.description.is_some())
        && !matches!(at, Some(Stored::Proposed | Stored::Draft));
    if agents_words {
        if !held_by(ctx.plan, id, &ctx.by.name) {
            let (why, fix) = not_held(ctx.by, "new words");
            refusals.push(Refusal::new(Some(&label), why, fix));
        } else if at == Some(Stored::Dropped) {
            refusals.push(Refusal::new(
                Some(&label),
                "is dropped: there is nothing to propose on it",
                format!("see it: `vnoc task show {id}`"),
            ));
        }
    }
    let proposing = agents_words && proposes(ctx.by, Name::Replanned);
    if let Some(title) = &spec.title {
        // the plan is edited, the history never is: the log says what the title was
        if *title != file.title && !proposing {
            records.push(Pending::Note(reworded("title", &file.title, title)));
        }
        file.title = title.clone();
    }
    if let Some(text) = &spec.description {
        let text = text.trim();
        let new = (!text.is_empty()).then(|| text.to_string());
        if new != file.description && !proposing {
            records.push(Pending::Note(reworded(
                "description",
                file.description.as_deref().unwrap_or(""),
                text,
            )));
        }
        file.description = new;
    }
    if let Some(doc) = &spec.doc {
        edit_doc(
            ctx,
            id,
            &label,
            &mut file,
            doc,
            &mut texts,
            &mut records,
            &mut refusals,
        );
    }
    if let Some(check_) = &spec.check {
        file.check = (!check_.trim().is_empty()).then(|| check_.clone());
    }
    if let Some(kind) = &spec.kind {
        file.kind = (!kind.trim().is_empty()).then(|| kind.clone());
    }
    if let Some(due) = &spec.due {
        if !ctx.by.is_you() {
            let to = Reader::of(&ctx.by.name);
            refusals.push(Refusal::new(
                Some(&label),
                format!("a date is {}: an agent does not change when a task is due", to.users()),
                format!("`vnoc task edit {id} --due {due}` by {}", to.user()),
            ));
        } else {
            let wanted = match due.trim() {
                "none" => Ok(None),
                text => match Day::parse(text) {
                    Some(_) => Ok(Some(text.to_string())),
                    None => Err(Refusal::new(
                        Some(&label),
                        format!("`--due {due}` {NOT_A_DAY}"),
                        format!(
                            "`vnoc task edit {id} --due 2026-12-20`, or `--due none` to take the date off"
                        ),
                    )),
                },
            };
            match wanted {
                Ok(new) => {
                    if new != file.due {
                        records.push(Pending::Note(format!(
                            "due was {}, now {}",
                            file.due.as_deref().unwrap_or("none"),
                            new.as_deref().unwrap_or("none")
                        )));
                        file.due = new;
                    }
                }
                Err(refusal) => refusals.push(refusal),
            }
        }
    }
    for (k, v) in &spec.labels {
        let mut words = file.labels.0.clone();
        words.retain(|(n, _)| n != k);
        if !v.is_empty() {
            words.push((k.clone(), v.clone()));
        }
        file.labels = Words(words);
    }
    if let Some(who) = &spec.assigned {
        let who = who.trim();
        let new = match who {
            "none" => Ok(None),
            "" => Err(()),
            who => Ok(Some(who.to_string())),
        };
        match new {
            Ok(new) => {
                if new != file.assigned {
                    records.push(Pending::Note(format!(
                        "assigned was {}, now {}",
                        file.assigned.as_deref().unwrap_or("none"),
                        new.as_deref().unwrap_or("none")
                    )));
                    file.assigned = new;
                }
            }
            Err(()) => refusals.push(Refusal::new(
                Some(&label),
                "`--assigned` says who does the task",
                format!(
                    "`vnoc task edit {id} --assigned you`, or an agent's name, or `--assigned none` to take the line off"
                ),
            )),
        }
    }
    if let Some(on) = spec.no_code {
        if on && ctx.plan.state(id) == Some(Stored::Draft) && ctx.plan.children(id).is_empty() {
            // a draft is turned into a task by `plan --under`, which is the act that moves it out of `draft` (`model/01` §2)
            refusals.push(Refusal::new(
                Some(&label),
                "is a draft: `--no-code true` does not turn a draft into a task",
                format!(
                    "`vnoc task plan --under {id} --file <file>`, with `no-code = true` on the task of the file that is {id}"
                ),
            ));
        }
        if on {
            // a write under it (its own, or a leaf's below) is refused: nothing under a `no-code` task writes code
            let writing = writes_under(ctx.plan, id);
            if !writing.is_empty() {
                // a leaf's own write is not *under* it
                let has = if writing.as_slice() == std::slice::from_ref(id) {
                    "that writes code".to_string()
                } else {
                    format!(
                        "that has {} under it",
                        writing
                            .iter()
                            .map(|w| format!("a write ({})", ctx.plan.label(w)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                };
                refusals.push(Refusal::new(
                    Some(&label),
                    format!(
                        "`--no-code true` on a task {has}: nothing under a `no-code` task writes code"
                    ),
                    "take the write out first (`vnoc task drop`), or leave `no-code` off",
                ));
            }
        }
        if Some(on) != file.no_code {
            records.push(Pending::Note(format!(
                "no-code was {}, now {on}",
                file.no_code
                    .map_or("not written".to_string(), |v| v.to_string())
            )));
            file.no_code = Some(on);
        }
    }
    if let Some(word) = &spec.review {
        let new = match word.trim() {
            "true" => Ok(Some(true)),
            "false" => Ok(Some(false)),
            "none" => Ok(None),
            _ => Err(()),
        };
        match new {
            Ok(new) => {
                if new != file.review {
                    records.push(Pending::Note(format!(
                        "review was {}, now {}",
                        file.review.map_or("not written".to_string(), |v| v.to_string()),
                        new.map_or("none".to_string(), |v| v.to_string())
                    )));
                    file.review = new;
                }
            }
            Err(()) => refusals.push(Refusal::new(
                Some(&label),
                format!("`--review {word}` is not `true`, `false` or `none`"),
                format!(
                    "`vnoc task edit {id} --review true`: reviewed when it closes; `--review false`: not, under a task that is; `--review none` takes the line off"
                ),
            )),
        }
    }
    if let Some(name) = &spec.branch {
        let name = name.trim();
        let new = match name {
            "none" => Ok(None),
            "" => Err(()),
            name => Ok(Some(name.to_string())),
        };
        match new {
            Ok(new) => {
                if new != file.branch {
                    records.push(Pending::Note(format!(
                        "branch was {}, now {}",
                        file.branch.as_deref().unwrap_or("none"),
                        new.as_deref().unwrap_or("none")
                    )));
                    file.branch = new;
                }
            }
            Err(()) => refusals.push(Refusal::new(
                Some(&label),
                "`--branch` names the branch this work is meant for",
                format!(
                    "`vnoc task edit {id} --branch fix-stock-leak`, or `--branch none` to take the line off"
                ),
            )),
        }
    }
    if !spec.reviewers.is_empty() {
        if spec.reviewers == ["none"] {
            file.reviewers = Some(Vec::new());
        } else {
            let mut stages = Vec::new();
            for r in &spec.reviewers {
                match reviewer(r) {
                    Ok(stage) => stages.push(stage),
                    Err(why) => refusals.push(Refusal::new(Some(&label), why, "`--reviewer you` · `--reviewer command:pytest` · `--reviewer agent:claude:opus` · `--reviewer none`")),
                }
            }
            file.reviewers = Some(stages);
        }
    }
    if let Some(touch) = &spec.touch
        && spec.why.is_none()
    {
        let typed = Address::parse(touch).map_or_else(|_| touch.clone(), |a| a.typed());
        refusals.push(Refusal::new(
            Some(&label),
            format!("`--touch {touch}` names the read whose why `--why` changes: with no `--why` nothing is done with it"),
            format!("`vnoc task edit {id} --why \"…\" --touch {typed}`"),
        ));
    }
    if let Some(why) = &spec.why {
        let target = match &spec.touch {
            Some(n) => match Address::parse(n) {
                Ok(a) => file.touches.iter().position(|t| t.node == a),
                Err(e) => {
                    refusals.push(Refusal::new(
                        Some(&label),
                        format!("`--touch {n}`: {e}"),
                        "an address is `path::name`",
                    ));
                    None
                }
            },
            None => {
                refusals.push(Refusal::new(
                    Some(&label),
                    "`--why` says why one read is needed: it needs `--touch <node>`",
                    format!("`vnoc task edit {id} --why \"…\" --touch <node>`"),
                ));
                None
            }
        };
        match target {
            Some(i) if has_a_why(&file.touches[i]) => {
                file.touches[i].why = Some(why.clone());
                records.push(Pending::Touch(
                    TouchHow::Changed,
                    Box::new(file.touches[i].clone()),
                ));
            }
            Some(i) => {
                let touch = &file.touches[i];
                refusals.push(Refusal::new(
                    Some(&label),
                    format!(
                        "`{} {}` is not a read: only a read has a why to edit",
                        touch.role.as_str(),
                        touch.node
                    ),
                    format!("`vnoc task show {id}` lists its touches"),
                ));
            }
            None if spec.touch.is_some() => refusals.push(Refusal::new(
                Some(&label),
                format!(
                    "the task has no touch on `{}`",
                    spec.touch.as_deref().unwrap_or("")
                ),
                format!("`vnoc task show {id}` lists its touches"),
            )),
            None => {}
        }
    }
    if let Some(new) = &spec.node {
        refusals.push(Refusal::new(
            Some(&label),
            format!("`--node {new}` is a rename: it is made by `rename`, not here"),
            "`vnoc task edit <leaf> --node <new address>`",
        ));
    }
    if !refusals.is_empty() {
        return Checked {
            refusals,
            ..Checked::default()
        };
    }
    let mut proposed = Vec::new();
    if proposing {
        // the words are checked as if they were made, so that a yes is not refused for them
        let as_made = check_changed(
            ctx,
            vec![Rewritten {
                id: id.clone(),
                file: file.clone(),
                texts: Vec::new(),
                records: Vec::new(),
            }],
        );
        if as_made.is_refused() {
            return as_made;
        }
        let reword = |was: &str, now: &str| {
            (was != now).then(|| Reword {
                was: was.to_string(),
                now: now.to_string(),
            })
        };
        let proposal = Proposal {
            name: "replanned".to_string(),
            title: reword(&node.file.title, &file.title),
            description: reword(
                node.file.description.as_deref().unwrap_or(""),
                file.description.as_deref().unwrap_or(""),
            ),
            ..Proposal::default()
        };
        // nothing of the words changes in the file
        file.title = node.file.title.clone();
        file.description = node.file.description.clone();
        proposed = turn::words(
            None,
            None,
            proposal.title.as_ref(),
            proposal.description.as_ref(),
        );
        if !proposed.is_empty() {
            records.push(Pending::Proposal(Box::new(proposal)));
        }
    }
    let nothing_else = texts.is_empty()
        && records.iter().all(|r| matches!(r, Pending::Proposal(_)))
        && file == node.file;
    let mut checked = check_changed(
        ctx,
        vec![Rewritten {
            id: id.clone(),
            file,
            texts,
            records,
        }],
    );
    checked.answer.dry_run = false;
    // only a proposal: no leaf is told anything new
    if nothing_else && !proposed.is_empty() {
        checked.answer.told.clear();
    }
    checked.answer.proposed = proposed;
    if agents_words {
        checked.answer.made = made_at_once(spec);
        // the same words as it has: nothing to make and nothing to propose
        if nothing_else && checked.answer.proposed.is_empty() && !checked.is_refused() {
            checked.rewritten.clear();
        }
    }
    checked
}

/// `edit --node` renames a planned node and does nothing else: with another flag of `edit` beside it the command is refused and those flags are named,
/// with a command for each half. `name` is what `--node` alone would do, and `rest` what the other flags alone would do, each with the line that runs it:
/// a half that would be refused gives its reasons here, and its line is not offered.
pub fn node_is_alone(
    label: &str,
    others: &[String],
    name: (&str, Checked),
    rest: (&str, Checked),
) -> Checked {
    let named: Vec<String> = others.iter().map(|flag| format!("`--{flag}`")).collect();
    let said = match named.as_slice() {
        [one] => format!("{one} does not go with it"),
        [first @ .., last] => format!("{} and {last} do not go with it", first.join(", ")),
        [] => return name.1,
    };
    let fix = match (name.1.is_refused(), rest.1.is_refused()) {
        (false, false) => format!(
            "one command for the name, and one for the rest:\n`{}`\n`{}`",
            name.0, rest.0
        ),
        (false, true) => format!(
            "the name alone: `{}`; then the rest, once what is below is mended",
            name.0
        ),
        (true, false) => format!(
            "the rest alone: `{}`; then the name, once what is below is mended",
            rest.0
        ),
        (true, true) => {
            "mend what is below, then give the name in one command and the rest in another"
                .to_string()
        }
    };
    let mut refusals = vec![Refusal::new(
        Some(label),
        format!("`--node` renames a planned node and does nothing else: {said}"),
        fix,
    )];
    for refusal in name.1.refusals.into_iter().chain(rest.1.refusals) {
        if !refusals.contains(&refusal) {
            refusals.push(refusal);
        }
    }
    Checked {
        refusals,
        ..Checked::default()
    }
}

/// The flags of an `edit` beside `--title` and `--description`: an agent's are made at once, and the answer says which.
fn made_at_once(spec: &EditSpec) -> Vec<String> {
    [
        ("--doc", spec.doc.is_some()),
        ("--check", spec.check.is_some()),
        ("--kind", spec.kind.is_some()),
        ("--label", !spec.labels.is_empty()),
        ("--assigned", spec.assigned.is_some()),
        ("--no-code", spec.no_code.is_some()),
        ("--review", spec.review.is_some()),
        ("--branch", spec.branch.is_some()),
        ("--reviewer", !spec.reviewers.is_empty()),
        ("--why", spec.why.is_some()),
    ]
    .into_iter()
    .filter(|(_, given)| *given)
    .map(|(flag, _)| flag.to_string())
    .collect()
}

/// `edit --doc <name> [--file <from>] [--always [true|false]] [--at <n>] [--remove]` on one task: writes the file whole, takes it away, sets the mark that makes it reach everything under
/// the task, or gives it a place among the task's own documents. The line a file needs (`always`, a `name`, a `why`, a place that is not the one it has with no line; a name that is not `.md` or `.html`)
/// is in the task's `task.toml`; a file with nothing to say about it has none (`docs::lines_for`).
///
/// Anyone writes any document, an agent too, one that reaches everything under the task included, and puts it where it likes: nothing is refused for a line (D21), as for `--assigned`.
#[allow(clippy::too_many_arguments)]
fn edit_doc(
    ctx: &Ctx,
    id: &TaskId,
    label: &str,
    file: &mut TaskFile,
    doc: &DocEdit,
    texts: &mut Vec<(String, Option<String>)>,
    records: &mut Vec<Pending>,
    refusals: &mut Vec<Refusal>,
) {
    let name = doc.name.as_str();
    if let Err(why) = docs::check_name(name) {
        refusals.push(Refusal::new(
            Some(label),
            format!("`--doc {name}`: {why}"),
            format!("`vnoc task edit {id} --doc spec.md --file <from>`: a document is a file in the task's own folder"),
        ));
        return;
    }
    if doc.remove && (doc.text.is_some() || doc.always.is_some() || doc.at.is_some()) {
        refusals.push(Refusal::new(
            Some(label),
            format!("`--doc {name} --remove` takes the document away: it does not write it, mark it or place it"),
            format!("`vnoc task edit {id} --doc {name} --remove`, or `--file <from>` / `--always` / `--at <n>` to change it"),
        ));
        return;
    }
    if doc.text.is_none() && doc.always.is_none() && doc.at.is_none() && !doc.remove {
        refusals.push(Refusal::new(
            Some(label),
            format!("`--doc {name}` says which document, and not what to do with it"),
            format!("`--file <from>` writes it, `--always` marks it, `--always false` takes the mark off, `--at <n>` places it, `--remove` takes it away: `vnoc task edit {id} --doc {name} --file <from>`"),
        ));
        return;
    }
    if doc.at == Some(0) {
        refusals.push(Refusal::new(
            Some(label),
            format!("`--doc {name} --at 0`: the first document is 1"),
            format!("`vnoc task edit {id} --doc {name} --at 1` makes it the first; `vnoc task show {id} --docs` numbers them"),
        ));
        return;
    }
    // the line of the document: the one that names its file, else (a path or a url) the one that calls it `name`
    let line_at = |lines: &[Doc]| {
        lines
            .iter()
            .position(|d| d.file.as_deref() == Some(name))
            .or_else(|| {
                lines
                    .iter()
                    .position(|d| d.file.is_none() && d.name.as_deref() == Some(name))
            })
    };
    let was_always = line_at(&file.docs).is_some_and(|i| file.docs[i].always);
    let will_be_always = if doc.remove {
        false
    } else {
        doc.always.unwrap_or(was_always)
    };
    // the files of the folder that are documents, and the ones its lines name
    let named: Vec<String> = file.docs.iter().filter_map(|d| d.file.clone()).collect();
    let mut names: Vec<String> = ctx.notes.map_or_else(Vec::new, |n| {
        n.task_files(id)
            .into_iter()
            .map(|f| f.name)
            .filter(|f| docs::is_document(f) || named.contains(f))
            .collect()
    });
    for line_file in &named {
        if !names.contains(line_file) {
            names.push(line_file.clone());
        }
    }
    let there = names.iter().any(|n| n == name) || line_at(&file.docs).is_some();
    if doc.remove {
        if !there {
            refusals.push(Refusal::new(
                Some(label),
                format!("the task has no document called `{name}`"),
                format!("`vnoc task show {id} --docs` lists them"),
            ));
            return;
        }
        file.docs
            .retain(|d| d.file.as_deref() != Some(name) && d.name.as_deref() != Some(name));
        texts.push((name.to_string(), None));
        records.push(Pending::Note(format!("removed {name}")));
        return;
    }
    if doc.text.is_none() && !there {
        // a mark or a place for a file that is not written yet would name nothing
        refusals.push(Refusal::new(
            Some(label),
            format!("the task has no document called `{name}` to {}", if doc.at.is_some() { "place" } else { "mark" }),
            format!(
                "`vnoc task edit {id} --doc {name} --file <from>{}{}` writes it{}",
                if doc.always.is_some() { " --always" } else { "" },
                doc.at.map_or(String::new(), |n| format!(" --at {n}")),
                if doc.always.is_some() || doc.at.is_some() { " and says the rest" } else { "" }
            ),
        ));
        return;
    }
    if let Some(text) = &doc.text {
        texts.push((name.to_string(), Some(text.replace("\r\n", "\n"))));
        records.push(Pending::Note(format!("edited {name}")));
        if line_at(&file.docs).is_none() && !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
    }
    if let Some(always) = doc.always
        && always != was_always
    {
        records.push(Pending::Note(format!(
            "{name} is {}",
            if always {
                "always: it reaches everything under the task"
            } else {
                "no longer always"
            }
        )));
    }
    // the documents in the order they are listed, each a line or a file with none; the change is made on that list and the lines are made again from it, so that the order of the others is the one they had
    let mut order: Vec<Result<Doc, String>> = docs::arrange(&file.docs, &names)
        .into_iter()
        .map(|slot| match slot {
            docs::Slot::Line(i) => Ok(file.docs[i].clone()),
            docs::Slot::Bare(f) => Err(f),
        })
        .collect();
    let place = order.iter().position(|d| match d {
        Ok(line) => {
            line.file.as_deref() == Some(name)
                || (line.file.is_none() && line.name.as_deref() == Some(name))
        }
        Err(f) => f == name,
    });
    let Some(place) = place else { return };
    // the mark, which a file with no line gets a line for (a line says nothing else about it)
    if doc.always.is_some() {
        let mut line = match &order[place] {
            Ok(line) => line.clone(),
            Err(f) => Doc {
                file: Some(f.clone()),
                path: None,
                url: None,
                why: None,
                name: None,
                always: false,
            },
        };
        line.always = will_be_always;
        order[place] = Ok(line);
    }
    if let Some(n) = doc.at {
        if n > order.len() {
            refusals.push(Refusal::new(
                Some(label),
                format!("`--doc {name} --at {n}`: the task has {} documents of its own", order.len()),
                format!("`--at 1` to `--at {}`: `vnoc task show {id} --docs` numbers them", order.len()),
            ));
            return;
        }
        let moved = order.remove(place);
        order.insert(n - 1, moved);
        if n - 1 != place {
            records.push(Pending::Note(format!("{name} is document {n}")));
        }
    }
    file.docs = docs::lines_for(order);
}

fn refused(task: Option<&str>, why: impl Into<String>, fix: impl Into<String>) -> Checked {
    Checked {
        refusals: vec![Refusal::new(task, why, fix)],
        ..Checked::default()
    }
}

/// `edit <leaf> --node <new address>`: another name or place for a node that is planned and not built (`model/02` §1). **By you** it is made at once, and
/// every task that reads it from this leaf (`from`) gets the new address in the same write, with a `touch` record each and a line that its brief prints,
/// *since planned*. **By an agent** on a leaf its name holds, or one under a task its name holds ([`Plan::holder_of`](super::plan::Plan::holder_of)),
/// `renamed` is a proposal (`tasks::when::who`): nothing changes, and the proposal is kept as an `answer` in the state `proposed` on the leaf, for *Your
/// turn*. On a leaf of another task: refused.
pub fn rename(ctx: &Ctx, leaf: &TaskId, new: &str, why: Option<&str>) -> Checked {
    let plan = ctx.plan;
    let Some(node) = plan.task(leaf) else {
        return refused(
            None,
            format!("there is no task {leaf}"),
            "see `vnoc task list --all`",
        );
    };
    let label = plan.label(leaf);
    let new = match Address::parse(new) {
        Ok(a) => a,
        Err(e) => {
            return refused(
                Some(&label),
                format!("`--node {new}`: {e}"),
                "an address is `path::name`, or a path for a file or a folder",
            );
        }
    };
    let Some(w) = node
        .file
        .write()
        .cloned()
        .filter(|w| w.role == Role::Creates)
    else {
        return refused(
            Some(&label),
            "only the node a leaf creates can be renamed before it is built",
            "a leaf that changes a node that is there has nothing to rename: `vnoc task edit <leaf> --description …`",
        );
    };
    if ctx.code.find(&w.node, None).is_here() {
        return refused(
            Some(&label),
            format!(
                "`{}` is built: it is in the code, and its name is the code's",
                w.node
            ),
            "rename it in the code",
        );
    }
    if w.node == new {
        return refused(
            Some(&label),
            format!("`{new}` is already its address"),
            "give another one",
        );
    }
    let proposal = proposes(ctx.by, Name::Renamed);
    if !ctx.by.is_you() && !held_by(plan, leaf, &ctx.by.name) {
        let (why, fix) = not_held(ctx.by, "a new name");
        return refused(Some(&label), why, fix);
    }
    if proposal {
        let why = why
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .unwrap_or("renamed before it is built");
        let text = new.to_string();
        let mut checked = Checked {
            rewritten: vec![Rewritten {
                id: leaf.clone(),
                file: node.file.clone(),
                texts: Vec::new(),
                records: vec![Pending::Proposal(Box::new(Proposal {
                    name: "renamed".to_string(),
                    node: Some(w.node.clone()),
                    text: Some(text.clone()),
                    why: Some(why.to_string()),
                    ..Proposal::default()
                }))],
            }],
            ..Checked::default()
        };
        checked.answer.proposed = turn::words(Some(&w.node), Some(&text), None, None);
        return checked;
    }
    // made: the leaf, and every task that reads it from this leaf
    let mut changed: Vec<Rewritten> = Vec::new();
    let mut file = node.file.clone();
    for t in file.touches.iter_mut() {
        if t.role == Role::Creates && t.node == w.node {
            t.node = new.clone();
        }
    }
    let leaf_touch = file
        .touches
        .iter()
        .find(|t| t.role == Role::Creates)
        .cloned();
    changed.push(Rewritten {
        id: leaf.clone(),
        file,
        texts: Vec::new(),
        records: leaf_touch
            .map(|t| vec![Pending::Touch(TouchHow::Changed, Box::new(t))])
            .unwrap_or_default(),
    });
    for id in plan.depth_first() {
        if id == *leaf {
            continue;
        }
        let Some(n) = plan.task(&id) else { continue };
        let mut file = n.file.clone();
        let mut records = Vec::new();
        for t in file.touches.iter_mut() {
            if t.from.as_ref() == Some(leaf) && t.node == w.node {
                t.node = new.clone();
                records.push(Pending::Touch(TouchHow::Changed, Box::new(t.clone())));
            }
        }
        if !records.is_empty() {
            records.push(Pending::Note(format!(
                "since planned: `{}` is now `{new}`",
                w.node
            )));
            changed.push(Rewritten {
                id,
                file,
                texts: Vec::new(),
                records,
            });
        }
    }
    check_changed(ctx, changed)
}

/// Where `move` puts a task.
#[derive(Debug, Clone)]
pub enum MoveTo {
    Under(TaskId),
    Before(TaskId),
    After(TaskId),
}

/// `move <id> --under <id> | --before <id> | --after <id>`: one line of one file (`storage/02` §1): the parent, and a place among the siblings.
pub fn move_to(ctx: &Ctx, id: &TaskId, to: &MoveTo) -> Checked {
    let plan = ctx.plan;
    let Some(node) = plan.task(id) else {
        return refused(
            None,
            format!("there is no task {id}"),
            "see `vnoc task list --all`",
        );
    };
    let label = plan.label(id);
    let (parent, place) = match to {
        MoveTo::Under(p) => {
            if plan.task(p).is_none() {
                return refused(
                    Some(&label),
                    format!("there is no task {p}"),
                    "see `vnoc task list --all`",
                );
            }
            let last = plan
                .children(p)
                .iter()
                .filter(|c| *c != id)
                .filter_map(|c| plan.task(c).and_then(|n| n.file.place))
                .fold(0.0, f64::max);
            (Some(p.clone()), last + 1.0)
        }
        MoveTo::Before(s) | MoveTo::After(s) => {
            let Some(sib) = plan.task(s) else {
                return refused(
                    Some(&label),
                    format!("there is no task {s}"),
                    "see `vnoc task list --all`",
                );
            };
            let parent = sib.file.parent.clone();
            let siblings: Vec<TaskId> = match &parent {
                Some(p) => plan.children(p).to_vec(),
                None => plan.roots().to_vec(),
            };
            let places: Vec<(TaskId, f64)> = siblings
                .iter()
                .filter(|c| *c != id)
                .filter_map(|c| {
                    plan.task(c)
                        .and_then(|n| n.file.place)
                        .map(|p| (c.clone(), p))
                })
                .collect();
            let at = places.iter().position(|(c, _)| c == s).unwrap_or(0);
            let here = places.get(at).map_or(0.0, |(_, p)| *p);
            let place = if matches!(to, MoveTo::Before(_)) {
                match at.checked_sub(1).and_then(|i| places.get(i)) {
                    Some((_, prev)) => (prev + here) / 2.0,
                    None => here - 1.0,
                }
            } else {
                match places.get(at + 1) {
                    Some((_, next)) => (here + next) / 2.0,
                    None => here + 1.0,
                }
            };
            (parent, place)
        }
    };
    // a task cannot go under itself, or under what is under it
    if let Some(p) = &parent
        && plan.path_to(p).contains(id)
    {
        return refused(
            Some(&label),
            "a task cannot go under itself or under what hangs on it",
            "name a task outside it",
        );
    }
    if let Some(p) = &parent
        && let Some(refusal) = cannot_take_children(plan, p)
    {
        // under the name of the task it is about: the one that would take a child
        return refused(refusal.task.as_deref(), refusal.why, refusal.fix);
    }
    if parent != node.file.parent
        && let Some((why, fix)) = super::work::move_breaks(plan, id, parent.as_ref(), true, Reader::of(&ctx.by.name))
    {
        return refused(Some(&label), why, fix);
    }
    let mut file = node.file.clone();
    file.parent = parent;
    file.place = Some(place);
    check_changed(
        ctx,
        vec![Rewritten {
            id: id.clone(),
            file,
            texts: Vec::new(),
            records: vec![Pending::Note(moved_note(to))],
        }],
    )
}

/// How the note of a move begins: what a session is told reads it to say who moved a task (`news.rs`).
const MOVED: &str = "moved to ";

/// The note a move writes in the log of the task that was moved.
fn moved_note(to: &MoveTo) -> String {
    let place = match to {
        MoveTo::Under(p) => format!("under {p}"),
        MoveTo::Before(s) => format!("before {s}"),
        MoveTo::After(s) => format!("after {s}"),
    };
    format!("{MOVED}{place}")
}

/// The note of new words: what they were, and what they are.
pub fn reworded(what: &str, was: &str, now: &str) -> String {
    format!("{what} was \"{was}\", now \"{now}\"")
}

/// Whether a note is the one a move wrote.
pub fn is_moved_note(text: &str) -> bool {
    text.strip_prefix(MOVED).is_some_and(|place| {
        ["under ", "before ", "after "].iter().any(|w| place.starts_with(w))
    })
}

/// `need <id> --on <id> --why "…"`, or `--remove`: a need by hand, for what the code cannot say.
pub fn need(ctx: &Ctx, id: &TaskId, on: &TaskId, why: Option<&str>, remove: bool) -> Checked {
    let plan = ctx.plan;
    let Some(node) = plan.task(id) else {
        return refused(
            None,
            format!("there is no task {id}"),
            "see `vnoc task list --all`",
        );
    };
    let label = plan.label(id);
    // a need typed on a task that is nowhere is taken away: it is how the wait on a deleted task ends
    let typed_here = node.file.needs.iter().any(|n| n.task == *on);
    if plan.task(on).is_none() && !(remove && typed_here) {
        return refused(
            Some(&label),
            format!("there is no task {on}"),
            "see `vnoc task list --all`",
        );
    }
    let mut file = node.file.clone();
    let line = if remove {
        let before = file.needs.len();
        file.needs.retain(|n| n.task != *on);
        if file.needs.len() == before {
            return refused(
                Some(&label),
                format!("has no need on {on} that was typed by hand"),
                "a need that comes from a read is computed and cannot be removed: take the read out",
            );
        }
        format!("no longer waits for {on} (by hand)")
    } else {
        let why = why.map(str::trim).filter(|w| !w.is_empty());
        let Some(why) = why else {
            return refused(
                Some(&label),
                "a need by hand says why",
                "`--why \"legal has to say yes first\"`",
            );
        };
        if file.needs.iter().any(|n| n.task == *on) {
            return refused(
                Some(&label),
                format!("already waits for {on}"),
                "`--remove` takes it out",
            );
        }
        file.needs.push(Need {
            task: on.clone(),
            why: Some(why.to_string()),
            from: Some(ctx.by.name.clone()),
        });
        format!("waits for {on} (by hand): {why}")
    };
    check_changed(
        ctx,
        vec![Rewritten {
            id: id.clone(),
            file,
            texts: Vec::new(),
            records: vec![Pending::Note(line)],
        }],
    )
}

// ------------------------------------------------------------------------------------------------------------------ export

fn put_touch_node(t: &mut Table, touch: &Touch) {
    let key = match touch.role {
        Role::Creates => "creates",
        Role::Adds => "adds",
        Role::Removes => "removes",
        _ => "changes",
    };
    t[key] = value(touch.node.to_string());
    if touch.role == Role::Creates
        && let Some(kind) = &touch.kind
    {
        t["node-kind"] = value(kind.as_str());
    }
}

/// `children = "any"` or `children = { min = 2, max = 5 }`, as an exported plan file has it.
fn children_value(limit: Children) -> Item {
    match limit {
        Children::Any | Children::Between { min: None, max: None } => value("any"),
        Children::Between { min, max } => {
            let mut table = InlineTable::new();
            if let Some(min) = min {
                table.insert("min", i64::try_from(min).unwrap_or(i64::MAX).into());
            }
            if let Some(max) = max {
                table.insert("max", i64::try_from(max).unwrap_or(i64::MAX).into());
            }
            value(table)
        }
    }
}

fn ok_table(words: &Words) -> Item {
    let mut inline = InlineTable::new();
    for (k, v) in &words.0 {
        inline.insert(k, v.as_str().into());
    }
    value(inline)
}

/// The plan as one plan file: each task a `[[task]]` with its id as its key, in the order of the plan. `task`: one task, with what is under it; with none,
/// every top of the plan. The words of each task (`plan.md`) are its `plan`.
pub fn export(plan: &Plan, task: Option<&TaskId>, plans: &BTreeMap<TaskId, String>) -> String {
    let mut doc = DocumentMut::new();
    let mut tasks = ArrayOfTables::new();
    let ids: Vec<TaskId> = match task {
        Some(u) => {
            let mut out = Vec::new();
            fn walk(plan: &Plan, id: &TaskId, out: &mut Vec<TaskId>) {
                out.push(id.clone());
                for c in plan.children(id) {
                    walk(plan, c, out);
                }
            }
            walk(plan, u, &mut out);
            out
        }
        None => plan.depth_first(),
    };
    let first = ids.first().cloned();
    for id in &ids {
        let Some(node) = plan.task(id) else { continue };
        let f = &node.file;
        let mut t = Table::new();
        t["key"] = value(id.as_str());
        if Some(id) != first.as_ref()
            && let Some(p) = &f.parent
        {
            t["under"] = value(p.as_str());
        }
        if !f.title.is_empty() {
            t["title"] = value(f.title.as_str());
        }
        if let Some(d) = &f.description {
            t["description"] = value(d.as_str());
        }
        if let Some(d) = &f.due {
            t["due"] = value(d.as_str());
        }
        if let Some(k) = &f.kind {
            t["kind"] = value(k.as_str());
        }
        if let Some(c) = &f.check {
            t["check"] = value(c.as_str());
        }
        match &f.commit {
            Some(CommitMark::Auto) => t["commit"] = value(true),
            Some(CommitMark::Message(m)) => t["commit"] = value(m.as_str()),
            None => {}
        }
        if let Some(review) = f.review {
            t["review"] = value(review);
        }
        if let Some(branch) = &f.branch {
            t["branch"] = value(branch.as_str());
        }
        if let Some(limit) = f.children {
            t["children"] = children_value(limit);
        }
        if let Some(no_code) = f.no_code {
            t["no-code"] = value(no_code);
        }
        if let Some(who) = &f.assigned {
            t["assigned"] = value(who.as_str());
        }
        if let Some(o) = &f.options {
            let mut a = Array::new();
            for x in o {
                a.push(x.as_str());
            }
            t["options"] = value(a);
        }
        if let Some(text) = plans.get(id) {
            t["plan"] = value(text.as_str());
        }
        if !f.skills.is_empty() {
            let mut a = Array::new();
            for x in &f.skills {
                a.push(x.as_str());
            }
            t["skills"] = value(a);
        }
        if !f.ok.is_empty() {
            t["ok"] = ok_table(&f.ok);
        }
        if plan.children(id).is_empty()
            && let Some(w) = f.write()
        {
            put_touch_node(&mut t, w);
        }
        let reads: Vec<&Touch> = f.touches.iter().filter(|x| x.role == Role::Reads).collect();
        if !reads.is_empty() {
            let mut list = ArrayOfTables::new();
            for r in reads {
                let mut rt = Table::new();
                rt["node"] = value(r.node.to_string());
                if let Some(why) = &r.why {
                    rt["why"] = value(why.as_str());
                }
                if let Some(from) = &r.from
                    && plan.state(from) == Some(Stored::Draft)
                {
                    rt["from"] = value(from.as_str());
                }
                list.push(rt);
            }
            t["reads"] = Item::ArrayOfTables(list);
        }
        let abouts: Vec<&Touch> = f
            .touches
            .iter()
            .filter(|x| x.role == Role::About && plan.children(id).is_empty())
            .collect();
        if !abouts.is_empty() {
            let mut a = Array::new();
            for x in abouts {
                a.push(x.node.to_string());
            }
            t["about"] = value(a);
        }
        tasks.push(t);
    }
    doc["task"] = Item::ArrayOfTables(tasks);
    doc.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::code::ListCode;
    use crate::tasks::plan_file::parse;
    use crate::tasks::testplan::Rows;
    use crate::tasks::who::{By, Env, by};

    fn you() -> By {
        by(
            &Env {
                as_flag: Some("you".to_string()),
                ..Env::default()
            },
            "",
            &[],
        )
    }

    fn ctx<'a>(plan: &'a Plan, code: &'a ListCode, by: &'a By) -> Ctx<'a> {
        Ctx {
            plan,
            code,
            notes: None,
            by,
            intent: Intent::New,
            taken: plan.depth_first().into_iter().collect(),
            bare: false,
            now: "2026-12-12T10:00:00Z".to_string(),
            old_plan: None,
        }
    }

    #[test]
    fn a_task_by_hand_is_checked_like_a_plan_file_of_one_task() {
        let rows = Rows::new();
        let plan = rows.plan();
        let code = ListCode::parse("blog/feed.py::rank_posts | def rank_posts(): pass");
        let by = you();
        let ctx = ctx(&plan, &code, &by);
        // a `changes` on a node that is not there is refused, with `creates` named
        let spec = AddSpec {
            title: "x".to_string(),
            write: Some((Role::Changes, "blog/nothing.py::nothing".to_string())),
            description: Some("rank by the count of likes".to_string()),
            ..AddSpec::default()
        };
        let checked = add(&ctx, &spec);
        assert!(checked.is_refused());
        assert!(
            checked.refusals[0].why.contains("is not in the code"),
            "{:?}",
            checked.refusals
        );
        let _ = parse("[[task]]\nkey='a'\n");
    }
}
