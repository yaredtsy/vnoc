//! What every view of the Tasks page says about where it stands, before its own parts (`docs/29-tasks/screens/02-the-screens-plan.md` §5, *the focus*; `build/05` TK34a, TK34b): the
//! project's name, the focus and the way back to the top, the words to say when there are no tasks, what is wrong in the files, the legend and the day. The Overview and the List
//! carry the same fields in their own answers; the Order and the Backlog carry them as this one, flattened into their answer, so that the page's head is drawn from the same keys
//! whichever view shows (`shared/tasks.ts`, `TasksFrame`).

use serde::Serialize;

use super::brief;
use super::compute::{Computed, Shown};
use super::day::Day;
use super::id::TaskId;
use super::list::{Crumb, PlanHint, crumbs_of, plan_hint, plural};
use super::overview::OverviewAsk;
use super::plan::{Plan, Problem};
use super::serve::{Legend, NO_TASKS, legend};

/// The fields of a view that are not its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Frame {
    /// whether there is a store at all
    pub store: bool,
    pub rev: u64,
    /// the top task's title, else the folder the project is in
    pub project: String,
    /// the top task has more tasks under it than its limit, or one where the limit asks for more: a dim count after the project's name. The top has no row of its own at the top, so the head says it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_children: Option<super::serve::ChildCount>,
    /// with no store, or no task: the words to say instead of the view
    pub message: Option<String>,
    pub plan_hint: Option<PlanHint>,
    /// the top task (the project's), when the plan has just one; none when it has none or several
    pub top: Option<String>,
    pub focus: Option<String>,
    /// the focus the page asked for is not in the plan any more: this is the project
    pub focus_gone: Option<String>,
    pub crumbs: Vec<Crumb>,
    pub problems: Vec<String>,
    pub problems_line: Option<String>,
    pub legend: Legend,
    /// the day *late* and *due soon* were computed against
    pub today: String,
}

/// The frame of a project with no store.
pub fn no_store_frame(ask: &OverviewAsk, today: Day, folder: &str) -> Frame {
    Frame {
        store: false,
        rev: 0,
        project: folder.to_string(),
        project_children: None,
        message: Some(NO_TASKS.to_string()),
        plan_hint: Some(plan_hint()),
        top: None,
        focus: None,
        focus_gone: ask.focus.as_ref().map(ToString::to_string),
        crumbs: Vec::new(),
        problems: Vec::new(),
        problems_line: None,
        legend: legend(),
        today: today.to_string(),
    }
}

/// The task the page is focused on, when it is in the plan and not dropped; and the focus the page asked for that is not (it was deleted).
pub fn focus_of(
    plan: &Plan,
    computed: &Computed,
    ask: &OverviewAsk,
) -> (Option<TaskId>, Option<String>) {
    let focus = ask
        .focus
        .as_ref()
        .filter(|f| plan.task(f).is_some() && computed.shown(f) != Some(Shown::Dropped))
        .cloned();
    let gone = ask
        .focus
        .as_ref()
        .filter(|f| Some(*f) != focus.as_ref())
        .map(ToString::to_string);
    (focus, gone)
}

/// The frame of a project with a store. `empty`: the plan has no task under the focus, so the page says so in the project's words. The project's name is the
/// top task's title; a plan with none leaves it to the caller, who knows the folder.
#[allow(clippy::too_many_arguments)]
pub fn frame(
    plan: &Plan,
    problems: &[Problem],
    rev: u64,
    focus: Option<&TaskId>,
    focus_gone: Option<String>,
    today: Day,
    empty: bool,
) -> Frame {
    let top = plan.top().cloned();
    Frame {
        store: true,
        rev,
        project: top
            .as_ref()
            .map(|t| brief::title_of(plan, t))
            .unwrap_or_default(),
        project_children: top.as_ref().and_then(|t| super::serve::child_count(plan, t)),
        message: (empty && focus.is_none()).then(|| NO_TASKS.to_string()),
        plan_hint: (empty && focus.is_none()).then(plan_hint),
        top: top.as_ref().map(ToString::to_string),
        focus: focus.map(ToString::to_string),
        focus_gone,
        crumbs: focus.map_or_else(Vec::new, |f| crumbs_of(plan, f)),
        problems: problems.iter().map(ToString::to_string).collect(),
        problems_line: (!problems.is_empty()).then(|| {
            format!(
                "{} in the files",
                plural(problems.len(), "problem", "problems")
            )
        }),
        legend: legend(),
        today: today.to_string(),
    }
}
