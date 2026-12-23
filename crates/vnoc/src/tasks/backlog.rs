//! The Backlog, ready to draw (`docs/29-tasks/screens/02-the-screens-plan.md` §5.5, `build/05` TK34b): what to do next. The board is about leaves; **the backlog is about tasks**, and about what is
//! not a task yet. Every section, row, rank and word is made here (P1): the page draws what it is given, and a drag sends `move`.
//!
//! **One ranked list for each top task**: the task above the tasks (the project's), or the task the page is focused on when that is above tasks too (a release or an area has its own backlog). The rows
//! of a list are the tasks directly under its top task, in the order they stand among their siblings (`storage/02` §2): that order *is* the priority, and nothing else is stored.
//!
//! - **above the line**: **in work** (a plan that is approved and not finished) and **proposed** (a plan that waits for your yes). A planned idea is one of these: the line is *planned or not*.
//! - **the line**, and **below it**: **next**, the ideas: a draft directly under the top task, with its kind, *not planned*, the nodes it is about (`~`) and **Plan it ▶**'s line.
//! - **dropped**, with its why, and **done**, a plan whose leaves are all done: both folded. The mockup of `screens/02` has no place for what is finished; it is put last.
//!
//! A draft part inside a task is never an idea: it stays in its task's plan. A task under a task is no row here at all.

use std::collections::BTreeMap;

use serde::Serialize;

use super::brief;
use super::compute::{Computed, Shown};
use super::day::Day;
use super::frame::{Frame, focus_of, frame, no_store_frame};
use super::id::TaskId;
use super::list::{self, ListAsk, ListRow, gather, plural};
use super::log::{Log, Record};
use super::order::is_idea;
use super::plan::{Plan, Problem};
use super::sections::{NodeRef, node_ref};
use super::serve::Draw;
use super::task::{Role, Stored};

pub use super::overview::OverviewAsk as BacklogAsk;

/// What the Backlog says where there is nothing to rank: no task with tasks under it to put an idea under, and nothing under any.
pub const NOTHING_IN_THE_BACKLOG: &str = "nothing to plan yet: add an idea";
/// What a list with no top task says in place of *+ Add an idea…*.
pub const NO_TOP_TASK: &str =
    "an idea is a draft under a task that has tasks under it, and this plan has none";
/// What a focus with nothing under it says: an idea is a draft child of a task.
pub const NO_BACKLOG_HERE: &str =
    "the Backlog is of a task with tasks under it: a leaf has no ideas under it";

// ------------------------------------------------------------------------------------------------------------------ what is answered

/// One row of a section: the task as the List draws it, and what the Backlog adds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BacklogRow {
    #[serde(flatten)]
    pub row: ListRow,
    /// an idea: its place among the ideas, from 1; none for the others
    pub rank: Option<usize>,
    /// a draft directly under the top task: it may be dragged
    pub idea: bool,
    /// `not planned` for an idea, else how big the plan is: `3 leaves`
    pub words: String,
    /// the nodes it is about (`~`), for an idea
    pub about: Vec<NodeRef>,
    /// the line that hands an idea to an agent to plan, to copy; none for what is planned
    pub plan_it: Option<String>,
    /// a dropped task: why it was dropped
    pub why: Option<String>,
}

/// A section of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Section {
    /// `in_work` · `proposed` · `next` · `dropped` · `done`
    pub key: &'static str,
    /// `IN WORK` · `PROPOSED` · `NEXT` · `DROPPED` · `DONE`
    pub title: &'static str,
    /// what it says beside the title: `2 tasks · 7 leaves`, `a plan: your yes`, `drag to rank`
    pub note: Option<String>,
    pub count: usize,
    /// the line is drawn over this section: it is the first below it
    pub line_above: bool,
    /// drawn folded: what is finished or dropped
    pub folded: bool,
    pub rows: Vec<BacklogRow>,
    /// what to say when there is no row
    pub empty: Option<String>,
}

/// The top task a list is of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Owner {
    pub id: String,
    pub title: String,
    /// the project's own task, which has no number
    pub project: bool,
}

/// One ranked list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BacklogList {
    /// none: the plan has no task above its tasks, so the list is of its tasks alone
    pub owner: Option<Owner>,
    /// *+ Add an idea…* puts a draft under the owner: its id, which the page sends to `add`; none when there is no owner
    pub add_under: Option<String>,
    /// why there is no *+ Add an idea…*, when there is none
    pub add_refused: Option<String>,
    pub sections: Vec<Section>,
}

/// The head of the Backlog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BacklogHead {
    pub title: String,
    /// `2 in work · 1 proposed · 3 ideas`
    pub counts: String,
    pub ideas: usize,
}

/// The Backlog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BacklogView {
    #[serde(flatten)]
    pub frame: Frame,
    pub head: BacklogHead,
    pub lists: Vec<BacklogList>,
    /// what to say when there is no list
    pub empty: Option<String>,
}

/// The Backlog of a project with no store.
pub fn no_store(ask: &BacklogAsk, today: Day, folder: &str) -> BacklogView {
    BacklogView {
        frame: no_store_frame(ask, today, folder),
        head: BacklogHead {
            title: folder.to_string(),
            counts: String::new(),
            ideas: 0,
        },
        lists: Vec::new(),
        empty: None,
    }
}

/// The line that hands an idea to an agent to plan (`screens/02` §5.5): the core's words, copied as they are.
pub fn plan_it_line(id: &TaskId) -> String {
    format!("Plan task {id} as tasks: run `vnoc guide task`, then `vnoc task show {id}`")
}

// ------------------------------------------------------------------------------------------------------------------ making it

/// A task above tasks that holds a ranked list: it has tasks under it, and is no draft and not dropped. **Its stored state, not its rolled-up one**: a project whose only tasks are ideas
/// shows *draft* when its leaves are added up, and is still where the ideas go.
fn is_owner(plan: &Plan, computed: &Computed, id: &TaskId) -> bool {
    !plan.children(id).is_empty()
        && computed.shown(id) != Some(Shown::Dropped)
        && plan.state(id) != Some(Stored::Draft)
}

/// The top tasks whose lists a focus has: at the top the roots above tasks, focused the focus when it is above tasks too, below the tasks none.
pub(super) fn owners_of(plan: &Plan, computed: &Computed, focus: Option<&TaskId>) -> Vec<TaskId> {
    match focus {
        Some(f) if is_owner(plan, computed, f) => vec![f.clone()],
        Some(_) => Vec::new(),
        None => plan
            .roots()
            .iter()
            .filter(|r| is_owner(plan, computed, r))
            .cloned()
            .collect(),
    }
}

/// Which section a task directly under an owner stands in.
fn section_of(computed: &Computed, plan: &Plan, id: &TaskId) -> &'static str {
    match computed.shown(id) {
        Some(Shown::Dropped) => "dropped",
        _ if is_idea(plan, computed, id) => "next",
        Some(Shown::Proposed) => "proposed",
        _ => {
            let counts = computed.counts(id);
            if counts.leaves() > 0 && counts.done == counts.leaves() {
                "done"
            } else {
                "in_work"
            }
        }
    }
}

/// Why a task was dropped: the last record that dropped it.
fn why_dropped(log: &Log) -> Option<String> {
    log.records.iter().rev().find_map(|r| match r {
        Record::State(s) if s.to == Stored::Dropped => s.why.clone(),
        _ => None,
    })
}

/// The Backlog, under the focus the ask names, at `today`. `log_of` reads the log of a task: only the dropped ones are asked for, to say why.
#[allow(clippy::too_many_arguments)]
pub fn backlog(
    plan: &Plan,
    problems: &[Problem],
    computed: &Computed,
    log_of: &dyn Fn(&TaskId) -> Log,
    rev: u64,
    ask: &BacklogAsk,
    today: Day,
    now: i64,
) -> BacklogView {
    let logs: BTreeMap<TaskId, Log> = BTreeMap::new();
    let draw = Draw {
        plan,
        computed,
        logs: &logs,
    };
    let (focus, focus_gone) = focus_of(plan, computed, ask);

    // the tops of the lists: the roots above tasks, or the focus when it is above tasks too
    let owners = owners_of(plan, computed, focus.as_ref());
    // a plan whose roots are tasks has no task to put an idea under: its list is of the tasks alone
    let loose: Vec<TaskId> = match &focus {
        None if owners.is_empty() => draw.tops().0,
        _ => Vec::new(),
    };

    // every row's task, with what is under it: one pass
    let mut tasks: Vec<TaskId> = Vec::new();
    for owner in &owners {
        tasks.extend(plan.children(owner).iter().cloned());
    }
    tasks.extend(loose.iter().cloned());
    let list_ask = ListAsk {
        focus: None,
        search: String::new(),
        group: list::Group::Plan,
        sort: None,
        leaves_only: false,
        node: None,
    };
    let (maker, _) = gather(
        Draw {
            plan,
            computed,
            logs: &logs,
        },
        &list_ask,
        today,
        now,
        &tasks,
    );

    let row_of = |id: &TaskId, rank: Option<usize>| -> BacklogRow {
        let row = maker.row_at(id, 0, None);
        let idea = is_idea(plan, computed, id);
        let counts = computed.counts(id);
        let words = if idea {
            "not planned".to_string()
        } else if counts.leaves() > 0 {
            plural(counts.leaves(), "leaf", "leaves")
        } else {
            String::new()
        };
        BacklogRow {
            row,
            rank,
            idea,
            words,
            about: if idea {
                plan.touches(id)
                    .iter()
                    .filter(|t| t.role == Role::About)
                    .map(|t| node_ref(computed, &t.node, t.id.as_ref(), t.kind.as_ref()))
                    .collect()
            } else {
                Vec::new()
            },
            plan_it: idea.then(|| plan_it_line(id)),
            why: (computed.shown(id) == Some(Shown::Dropped)).then(|| {
                why_dropped(&log_of(id)).unwrap_or_else(|| "no why was given".to_string())
            }),
        }
    };

    let make_list = |owner: Option<&TaskId>, rows_of: Vec<TaskId>| -> BacklogList {
        let mut sections: BTreeMap<&'static str, Vec<BacklogRow>> = BTreeMap::new();
        let mut rank = 0;
        for id in &rows_of {
            let key = section_of(computed, plan, id);
            let rank = (key == "next").then(|| {
                rank += 1;
                rank
            });
            sections.entry(key).or_default().push(row_of(id, rank));
        }
        let mut out = Vec::new();
        for (key, title, folded, line_above) in [
            ("in_work", "IN WORK", false, false),
            ("proposed", "PROPOSED", false, false),
            ("next", "NEXT", false, true),
            ("dropped", "DROPPED", true, false),
            ("done", "DONE", true, false),
        ] {
            let rows = sections.remove(key).unwrap_or_default();
            // the line is always drawn, over NEXT; the folded sections are there only when they have rows
            if rows.is_empty() && key != "next" {
                continue;
            }
            let note = match key {
                "in_work" => {
                    let leaves: usize = rows.iter().map(|r| r.row.size.leaves).sum();
                    Some(format!(
                        "{} · {}",
                        plural(rows.len(), "task", "tasks"),
                        plural(leaves, "leaf", "leaves")
                    ))
                }
                "proposed" => Some("a plan: your yes".to_string()),
                "next" => Some("drag to rank".to_string()),
                _ => None,
            };
            out.push(Section {
                key,
                title,
                note,
                count: rows.len(),
                line_above,
                folded,
                empty: rows.is_empty().then(|| "no ideas: add one".to_string()),
                rows,
            });
        }
        BacklogList {
            owner: owner.map(|o| Owner {
                id: o.to_string(),
                title: brief::title_of(plan, o),
                project: plan.parent(o).is_none(),
            }),
            add_under: owner.map(ToString::to_string),
            add_refused: owner.is_none().then(|| NO_TOP_TASK.to_string()),
            sections: out,
        }
    };

    let mut lists: Vec<BacklogList> = owners
        .iter()
        .map(|o| make_list(Some(o), plan.children(o).to_vec()))
        .collect();
    if !loose.is_empty() {
        lists.push(make_list(None, loose));
    }

    let (mut in_work, mut proposed, mut ideas) = (0, 0, 0);
    for list in &lists {
        for section in &list.sections {
            match section.key {
                "in_work" => in_work += section.count,
                "proposed" => proposed += section.count,
                "next" => ideas += section.count,
                _ => {}
            }
        }
    }
    let counts = [
        (in_work, "in work"),
        (proposed, "proposed"),
        (ideas, if ideas == 1 { "idea" } else { "ideas" }),
    ]
    .iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, word)| format!("{n} {word}"))
    .collect::<Vec<_>>()
    .join(" · ");
    let title = match &focus {
        Some(f) => brief::title_of(plan, f),
        None => plan
            .top()
            .map(|t| brief::title_of(plan, t))
            .unwrap_or_default(),
    };
    let empty = if lists.is_empty() {
        Some(if focus.is_some() {
            NO_BACKLOG_HERE.to_string()
        } else {
            NOTHING_IN_THE_BACKLOG.to_string()
        })
    } else {
        None
    };
    BacklogView {
        frame: frame(
            plan,
            problems,
            rev,
            focus.as_ref(),
            focus_gone,
            today,
            lists.is_empty() && focus.is_none(),
        ),
        head: BacklogHead {
            title,
            counts,
            ideas,
        },
        lists,
        empty,
    }
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::compute::compute;
    use super::super::log;
    use super::super::testplan::{Rows, T};
    use super::*;

    fn today() -> Day {
        Day::parse("2026-12-14").unwrap()
    }

    fn view_of(rows: &Rows, focus: Option<&TaskId>, dropped_log: &str) -> BacklogView {
        let plan = rows.plan();
        let code = ListCode::parse("blog/models/post.py::Post");
        let computed = compute(&plan, &code);
        let text = dropped_log.to_string();
        let ask = BacklogAsk {
            focus: focus.cloned(),
        };
        backlog(
            &plan,
            &[],
            &computed,
            &|_| log::read(&text),
            1,
            &ask,
            today(),
            crate::tours::time::parse("2026-12-14T11:00:00Z").unwrap(),
        )
    }

    fn lines(view: &BacklogView, key: &str) -> Vec<String> {
        view.lists[0]
            .sections
            .iter()
            .find(|s| s.key == key)
            .map_or(Vec::new(), |s| {
                s.rows.iter().map(|r| r.row.row.line.clone()).collect()
            })
    }

    /// A project task above: a task in work, a task all done, a task nobody approved, three drafts (one marked `task`), and a draft part inside the task in work.
    fn rows() -> Rows {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let work = r.group(&top, "Add likes");
        let part = r.group(&work, "Store");
        r.leaf(&part, "doing", &[T::creates("a.py::x", "x")]);
        r.draft(&part, "paging, later");
        let done = r.group(&top, "Rename");
        r.leaf(&done, "done", &[T::creates("b.py::y", "y")]);
        let proposed = r.group(&top, "Follow users");
        r.leaf(&proposed, "proposed", &[T::creates("c.py::z", "z")]);
        r.draft(&top, "Comments can be edited");
        let about = r.raw(
            Some(&top),
            None,
            "title = \"Tags on a post\"\nstate = \"draft\"\n",
            &[],
        );
        r.also(
            &about,
            "[[touch]]\nrole = \"about\"\nnode = \"blog/models/tag.py\"\nwhy = \"tags\"",
        );
        r.draft(&top, "Move the store");
        r
    }

    #[test]
    fn plans_in_work_and_waiting_for_a_yes_are_above_the_line_and_every_draft_under_the_top_task_is_an_idea_in_its_order()
     {
        let view = view_of(&rows(), None, "");
        assert_eq!(lines(&view, "in_work"), ["Add likes"]);
        assert_eq!(lines(&view, "proposed"), ["Follow users"]);
        assert_eq!(lines(&view, "done"), ["Rename"]);
        assert_eq!(
            lines(&view, "next"),
            ["Comments can be edited", "Tags on a post", "Move the store"],
            "a draft is an idea whatever else the file says of it"
        );
        let keys: Vec<&str> = view.lists[0].sections.iter().map(|s| s.key).collect();
        assert_eq!(keys, ["in_work", "proposed", "next", "done"]);
        let next = &view.lists[0].sections[2];
        assert!(next.line_above && !view.lists[0].sections[0].line_above);
        assert_eq!(
            next.rows.iter().map(|r| r.rank).collect::<Vec<_>>(),
            [Some(1), Some(2), Some(3)]
        );
        // the draft part is in no section
        let all: Vec<String> = ["in_work", "proposed", "next", "dropped", "done"]
            .iter()
            .flat_map(|k| lines(&view, k))
            .collect();
        assert!(!all.contains(&"paging, later".to_string()));
        assert_eq!(view.head.counts, "1 in work · 1 proposed · 3 ideas");
        assert_eq!(
            view.lists[0].sections[0].note.as_deref(),
            Some("1 task · 2 leaves"),
            "the draft part is a leaf in the counts, as everywhere"
        );
        assert_eq!(next.note.as_deref(), Some("drag to rank"));
    }

    #[test]
    fn an_idea_says_what_it_is_about_and_carries_the_line_that_hands_it_to_an_agent() {
        let rows = rows();
        let view = view_of(&rows, None, "");
        let next = &view.lists[0].sections[2];
        let tags = &next.rows[1];
        assert_eq!(tags.words, "not planned");
        assert_eq!(tags.about[0].address, "blog/models/tag.py");
        let id = TaskId::parse(&tags.row.row.id).unwrap();
        assert_eq!(tags.plan_it.as_deref(), Some(plan_it_line(&id).as_str()),);
        assert!(tags.plan_it.as_ref().unwrap().starts_with(&format!(
            "Plan task {id} as tasks: run `vnoc guide task`, then"
        )));
        // what is planned has no such line and says how big it is
        let work = &view.lists[0].sections[0].rows[0];
        assert_eq!(work.plan_it, None);
        assert_eq!(work.words, "2 leaves");
        assert!(!work.idea);
    }

    #[test]
    fn a_dropped_task_has_the_why_of_the_record_that_dropped_it_and_a_plan_with_no_top_task_has_a_list_of_its_units()
     {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let gone = r.draft(&top, "Move the store");
        r.restate(&gone, "dropped");
        let whole = r.group(&top, "Add likes");
        r.leaf(&whole, "todo", &[T::creates("a.py::x", "x")]);
        let record = r#"{"type":"state","id":"e1","by":"you","at":"2026-12-10T10:00:00Z","from":"draft","to":"dropped","why":"SQLite is for later"}"#;
        let view = view_of(&r, None, &format!("{record}\n"));
        assert_eq!(lines(&view, "dropped"), ["Move the store"]);
        let dropped = &view.lists[0]
            .sections
            .iter()
            .find(|s| s.key == "dropped")
            .unwrap();
        assert_eq!(dropped.rows[0].why.as_deref(), Some("SQLite is for later"));
        assert!(dropped.folded);
        let none = view_of(&r, None, "");
        assert_eq!(
            none.lists[0]
                .sections
                .iter()
                .find(|s| s.key == "dropped")
                .unwrap()
                .rows[0]
                .why
                .as_deref(),
            Some("no why was given")
        );

        // the root has nothing under it: no task to put an idea under
        let mut solo = Rows::new();
        let whole = solo.top("Solo");
        solo.raw(None, None, "title = \"Solo\"\n", &[]);
        let _ = whole;
        let view = view_of(&solo, None, "");
        assert!(
            view.lists
                .iter()
                .all(|l| l.owner.is_none() && l.add_under.is_none())
        );
        assert_eq!(view.lists[0].add_refused.as_deref(), Some(NO_TOP_TASK));
    }

    #[test]
    fn a_task_with_tasks_under_it_has_the_list_of_its_own_and_a_leaf_has_none() {
        let rows = rows();
        let plan = rows.plan();
        let top = plan.roots()[0].clone();
        let work = plan.children(&top)[0].clone();
        // any task with tasks under it: its children are the list, its drafts the ideas
        let inside = view_of(&rows, Some(&work), "");
        assert_eq!(inside.lists.len(), 1);
        assert_eq!(inside.lists[0].owner.as_ref().unwrap().id, work.to_string());
        assert_eq!(lines(&inside, "in_work"), ["Store"]);
        // a leaf: no list
        let part = plan.children(&work)[0].clone();
        let leaf = plan.children(&part)[0].clone();
        let at_leaf = view_of(&rows, Some(&leaf), "");
        assert!(at_leaf.lists.is_empty());
        assert_eq!(at_leaf.empty.as_deref(), Some(NO_BACKLOG_HERE));
    }
}
