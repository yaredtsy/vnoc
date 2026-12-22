//! The commit points (`docs/29-tasks/model/04-drift-and-as-built.md` §6): the tasks that have `commit`, and what to say of them when something closes.
//!
//! **No commit is made here, and git is not asked.** The agent commits; this says when, and with what message. A plan with no `commit` says nothing.
//! *Each commit takes what is not committed yet*, so a point whose done leaves all lie under lower points has nothing left to take.

use serde::Serialize;

use super::brief;
use super::compute::{Computed, Shown};
use super::id::TaskId;
use super::plan::Plan;
use super::serve::numbered;
use super::told;

/// One thing said of the commit points.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "say", rename_all = "kebab-case")]
pub enum Say {
    /// this point closed: commit with this message
    Now { task: TaskId, message: String },
    /// this point closed, and the points under it took all of it
    Nothing { task: TaskId, message: String },
    /// the next point that will close, and the last leaf it waits for
    NotYet {
        task: TaskId,
        #[serde(skip_serializing_if = "Option::is_none")]
        after: Option<TaskId>,
    },
    /// no point holds what was finished: it stays uncommitted
    NoPoint { task: TaskId },
}

impl Say {
    /// The line of an answer; `first`: no `commit now` was said before it.
    pub fn line(&self, plan: &Plan, first: bool) -> String {
        match self {
            Say::Now { message, .. } if first => format!("commit now: `{message}`"),
            Say::Now { message, .. } => format!("then commit: `{message}`"),
            Say::Nothing { task, .. } => {
                format!(
                    "nothing to commit for {}: the commit points under it took all of it",
                    numbered(plan, task)
                )
            }
            Say::NotYet { task, after } => {
                let after = after.as_ref().map_or(String::new(), |a| {
                    format!(
                        " (after {})",
                        plan.number(a)
                            .map_or_else(|| brief::title_of(plan, a), str::to_string)
                    )
                });
                format!(
                    "not committed: the next commit point is {}{after}",
                    numbered(plan, task)
                )
            }
            Say::NoPoint { task } => {
                format!(
                    "not committed: no commit point holds {}",
                    numbered(plan, task)
                )
            }
        }
    }
}

/// What to say when `leaves` were finished and `parents` closed with them. `plan` and `computed` are the plan **after**.
pub fn say(plan: &Plan, computed: &Computed, leaves: &[TaskId], parents: &[TaskId]) -> Vec<Say> {
    let has = |t: &TaskId| told::commit(plan, t).is_some();
    let closed: Vec<&TaskId> = leaves.iter().chain(parents).collect();
    // a plan is one piece of work under the project's task (`Plan::work_of`): with no point in it, or on a task above it, nothing is said of commits,
    // whatever the plans beside it have
    let marked = closed.iter().any(|t| {
        let work = plan.work_of(t);
        plan.path_to(t).iter().any(has)
            || plan
                .depth_first()
                .iter()
                .any(|u| plan.work_of(u) == work && has(u))
    });
    if !marked {
        return Vec::new();
    }
    let message =
        |t: &TaskId| told::commit(plan, t).map(|held| brief::commit_message(plan, t, &held.value));

    // the points that closed, the deepest first, then in the order they were given: a point is committed after those under it
    let mut points: Vec<&TaskId> = closed.iter().copied().filter(|t| has(t)).collect();
    points.sort_by_key(|t| std::cmp::Reverse(plan.path_to(t).len()));
    let mut out: Vec<Say> = Vec::new();
    for point in &points {
        let Some(message) = message(point) else {
            continue;
        };
        // whether a done leaf under it lies under no lower point: that one is still to be taken
        let left = plan.leaf_ids().iter().any(|leaf| {
            let path = plan.path_to(leaf);
            let Some(at) = path.iter().position(|t| t == *point) else {
                return false;
            };
            computed.shown(leaf) != Some(Shown::Dropped)
                && computed.shown(leaf).is_some()
                && !path[at + 1..].iter().any(has)
        });
        let task = (*point).clone();
        if left || plan.children(point).is_empty() {
            out.push(Say::Now { task, message });
        } else if !out.iter().any(|s| matches!(s, Say::Now { .. })) {
            out.push(Say::Nothing { task, message });
        }
    }
    if !out.is_empty() {
        return out;
    }

    // nothing closed that is a point: the next one above what was finished
    let done = |t: &TaskId| {
        matches!(
            computed.shown(t),
            Some(Shown::Done | Shown::Review | Shown::Dropped)
        )
    };
    for task in &closed {
        let above = plan
            .path_to(task)
            .into_iter()
            .rev()
            .skip(1)
            .find(|t| has(t) && !parents.contains(t));
        let said = match above {
            Some(point) => {
                let after = plan
                    .leaf_ids()
                    .into_iter()
                    .rfind(|l| plan.path_to(l).contains(&point) && !done(l));
                Say::NotYet { task: point, after }
            }
            None => Say::NoPoint {
                task: (*task).clone(),
            },
        };
        // one line for a point however many leaves lead to it, and one for what no point holds
        let again = match &said {
            Say::NoPoint { .. } => out.iter().any(|s| matches!(s, Say::NoPoint { .. })),
            _ => out.contains(&said),
        };
        if !again {
            out.push(said);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::compute::compute;
    use super::super::testplan::{Rows, T};
    use super::*;

    const NODE: &str = "blog/feed.py::rank_posts";

    fn leaf(r: &mut Rows, under: &TaskId, state: &str, extra: &str) -> TaskId {
        r.raw(
            Some(under),
            None,
            &format!("title = \"Leaf\"\nstate = \"{state}\"\n{extra}"),
            &[T::changes(NODE, "rank the newest first")],
        )
    }

    fn said(r: &Rows, leaves: &[&TaskId], parents: &[&TaskId]) -> Vec<String> {
        let plan = r.plan();
        let code = ListCode::parse(NODE);
        let computed = compute(&plan, &code);
        let owned = |t: &[&TaskId]| t.iter().map(|t| (*t).clone()).collect::<Vec<_>>();
        let mut first = true;
        say(&plan, &computed, &owned(leaves), &owned(parents))
            .iter()
            .map(|s| {
                let line = s.line(&plan, first);
                first &= !matches!(s, Say::Now { .. });
                line
            })
            .collect()
    }

    #[test]
    fn a_plan_with_no_commit_says_nothing() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let a = leaf(&mut r, &top, "done", "");
        assert!(said(&r, &[&a], &[]).is_empty());
    }

    #[test]
    fn not_yet_on_the_first_leaves_and_now_when_the_point_closes() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let store = r.raw(
            Some(&top),
            None,
            "title = \"Store\"\ncommit = \"likes: store them\"\n",
            &[],
        );
        let a = leaf(&mut r, &store, "done", "");
        leaf(&mut r, &store, "todo", "");
        assert_eq!(
            said(&r, &[&a], &[]),
            ["not committed: the next commit point is 1 Store (after 1.2)"]
        );
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let store = r.raw(
            Some(&top),
            None,
            "title = \"Store\"\ncommit = \"likes: store them\"\n",
            &[],
        );
        leaf(&mut r, &store, "done", "");
        let b = leaf(&mut r, &store, "done", "");
        assert_eq!(
            said(&r, &[&b], &[&store]),
            ["commit now: `likes: store them`"]
        );
    }

    #[test]
    fn a_point_under_a_point_is_committed_first_and_leaves_nothing_when_it_held_all() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let store = r.raw(Some(&top), None, "title = \"Store\"\ncommit = true\n", &[]);
        let a = leaf(&mut r, &store, "done", "commit = \"a\"\n");
        assert_eq!(said(&r, &[&a], &[&store]), ["commit now: `a`"]);
        // closed with no leaf of its own call: said, so that the answer is not silent about the mark
        assert_eq!(
            said(&r, &[], &[&store]),
            ["nothing to commit for 1 Store: the commit points under it took all of it"]
        );
        let b = leaf(&mut r, &store, "done", "");
        assert_eq!(
            said(&r, &[&a, &b], &[&store]),
            ["commit now: `a`", "then commit: `Store: Store`"]
        );
    }

    #[test]
    fn a_leaf_no_point_holds_is_said_to_stay_uncommitted() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let likes = r.raw(Some(&top), None, "title = \"Likes\"\n", &[]);
        let a = leaf(&mut r, &likes, "done", "");
        let store = r.raw(
            Some(&likes),
            None,
            "title = \"Store\"\ncommit = true\n",
            &[],
        );
        leaf(&mut r, &store, "todo", "");
        assert_eq!(
            said(&r, &[&a], &[]),
            ["not committed: no commit point holds 1.1 Leaf"]
        );
    }

    #[test]
    fn a_plan_beside_one_with_a_commit_says_nothing() {
        let mut r = Rows::new();
        let top = r.top("Miniblog");
        let likes = r.raw(Some(&top), None, "title = \"Likes\"\ncommit = true\n", &[]);
        leaf(&mut r, &likes, "todo", "");
        let rename = r.raw(Some(&top), None, "title = \"Rename\"\n", &[]);
        let a = leaf(&mut r, &rename, "done", "");
        assert!(said(&r, &[&a], &[]).is_empty());
        assert!(said(&r, &[&a], &[&rename]).is_empty());
    }
}
