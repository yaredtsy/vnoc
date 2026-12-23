//! The way from a task to another task, or to the task that writes a node: `vnoc task path <id> --to <id or address>` (`docs/29-tasks/loop/1-context/2-the-graph.md` §2,
//! `loop/5-build/2-l1.md` commit 6). Up to the lowest task above both, then down, and what is true at its end.
//!
//! Computed from the plan and the code, and nothing is written. No disk, and no words of the terminal: it gives a value, `cli/task/read.rs` prints it, and `--json` is
//! that value. Where a node stands is said by [`GhostTree::stands`](super::ghost_tree::GhostTree::stands), the function the brief's CONTEXT uses.

use std::collections::BTreeSet;

use serde::Serialize;

use super::address::{Address, AddressError};
use super::brief::{mark_of, shown_of, title_of};
use super::code::{Code, chain, infer_kind, inside};
use super::compute::Computed;
use super::ghost_tree::{Mark, Presence, Stands, dropped_words, marks};
use super::id::TaskId;
use super::plan::{Plan, Typed};
use super::task::{Role, Stored};
use super::who::Reader;

/// What `--to` names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// an id, or the start of one or of several: the way every command takes an id
    Id,
    Node(Address),
    /// neither a node nor the start of an id: the nodes that have that name
    Neither(Vec<Address>),
    /// it is written as an address and is none
    Bad(AddressError),
}

/// **`--to` is an id when a task has exactly that id; else an address, when it has `::`, `/` or `.`, or is a node; else the start of an id.** A node is one that is in
/// the code or planned (`blog` may be a folder and the start of an id).
pub fn asked(plan: &Plan, computed: &Computed, code: &dyn Code, text: &str) -> Asked {
    let text = text.trim();
    let typed = plan.typed(text);
    // a task's number is an id that is refused, whatever else it may be written as
    if matches!(typed, Typed::Id(_) | Typed::Number(_)) {
        return Asked::Id;
    }
    let written_as_one = text.contains("::") || text.contains(['/', '\\', '.']);
    let parsed = Address::parse(text);
    let is_node = parsed
        .as_ref()
        .is_ok_and(|a| !matches!(computed.tree().find(a, None), Presence::Nothing(_)));
    if written_as_one || is_node {
        return match parsed {
            Ok(address) => Asked::Node(address),
            Err(why) => Asked::Bad(why),
        };
    }
    if matches!(typed, Typed::Starts(ids) if !ids.is_empty()) {
        return Asked::Id;
    }
    let mut named = code.nodes_named(text);
    named.extend(
        computed
            .tree()
            .ghosts()
            .filter(|g| g.address.name.as_deref() == Some(text))
            .map(|g| g.address.clone()),
    );
    named.sort();
    named.dedup();
    Asked::Neither(named)
}

// ------------------------------------------------------------------------------------------------------------------ the value

/// How a step is reached from the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Go {
    /// the first: the task the path is from
    Here,
    Up,
    Down,
    /// the first of the other way up, when no task is above both
    Apart,
}

/// What is said of a task on a path, and of one that writes the node at its end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct At {
    pub id: String,
    /// its key when it has one, else its number; none for a top with no key
    pub number: Option<String>,
    /// `+ ✎ ⊕ −` for a leaf, `▣` for the top, `◇` for another parent, `◌` for a leaf with no write
    pub mark: &'static str,
    pub title: String,
    pub state: &'static str,
    /// leaves done, of the leaves: a parent only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leaves: Option<usize>,
    pub held_by: Option<String>,
}

/// One line of the path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step {
    pub go: Go,
    #[serde(flatten)]
    pub at: At,
    /// its own line: the one of a task above is not repeated on it
    pub description: Option<String>,
}

/// A task that makes or changes the node a path was asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Writer {
    #[serde(flatten)]
    pub at: At,
    /// what it does to the node, or to what is in it; none for the draft that is to give it
    pub role: Option<&'static str>,
    /// it creates something inside the node, and so the node itself: a file, a folder or a class that no task creates
    pub implies: bool,
    /// the first task of the path waits for it
    pub waited_for: bool,
}

/// What is true of the node at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    Here,
    Planned,
    /// the leaf that creates it is done, and the node is not in this checkout
    Finished,
    /// the leaf that was to create it is dropped, and no other plans it
    Dropped,
    Nowhere,
}

/// A planned node the asked one is inside, when nobody plans the asked one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Around {
    pub node: String,
    pub writers: Vec<Writer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct End {
    /// the task the path ends at, when one is drawn
    pub task: Option<String>,
    /// the node, when the path was asked for one
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stands: Option<Standing>,
    /// the words for where it stands, when they are said the same everywhere: of a node whose creator was dropped
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    /// the tasks that create the node, else the ones that change it: with one, the path goes to it; with several, no path is drawn
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub writers: Vec<Writer>,
    /// the dropped task the first one expects it from, when no other makes or changes it: a dropped task is at the end only when it is named by its id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was_to_give: Option<Writer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inside: Option<Around>,
    /// the command that reads the node, when it is here
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

/// The answer of `task path`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Route {
    pub from: String,
    /// up from the first task, then down; none when there is no task to end at
    pub steps: Vec<Step>,
    /// the lowest task above both ends; an end that is above the other is it
    pub above_both: Option<String>,
    pub end: End,
}

// ------------------------------------------------------------------------------------------------------------------ making it

fn at(plan: &Plan, computed: &Computed, id: &TaskId) -> At {
    let parent = !plan.children(id).is_empty();
    let (done, leaves) = computed.progress(id);
    At {
        id: id.to_string(),
        number: plan
            .task(id)
            .and_then(|n| n.file.key.clone())
            .or_else(|| plan.number(id).map(str::to_string)),
        mark: mark_of(plan, id),
        title: title_of(plan, id),
        state: shown_of(computed, plan, id),
        done: parent.then_some(done),
        leaves: parent.then_some(leaves),
        held_by: computed.holder(plan, id).map(str::to_string),
    }
}

fn step(plan: &Plan, computed: &Computed, id: &TaskId, go: Go) -> Step {
    Step {
        go,
        at: at(plan, computed, id),
        description: plan.task(id).and_then(|n| n.file.description.clone()),
    }
}

/// Up from `from` to the lowest task above both, then down to `to`; with none above both, up from each.
fn steps(
    plan: &Plan,
    computed: &Computed,
    from: &TaskId,
    to: &TaskId,
) -> (Vec<Step>, Option<String>) {
    let mine = plan.path_to(from);
    let theirs = plan.path_to(to);
    let mut out = vec![step(plan, computed, from, Go::Here)];
    let common = mine.iter().zip(&theirs).take_while(|(a, b)| a == b).count();
    if common == 0 {
        out.extend(
            mine.iter()
                .rev()
                .skip(1)
                .map(|t| step(plan, computed, t, Go::Up)),
        );
        out.push(step(plan, computed, to, Go::Apart));
        out.extend(
            theirs
                .iter()
                .rev()
                .skip(1)
                .map(|t| step(plan, computed, t, Go::Up)),
        );
        return (out, None);
    }
    out.extend(
        mine[common - 1..mine.len() - 1]
            .iter()
            .rev()
            .map(|t| step(plan, computed, t, Go::Up)),
    );
    out.extend(
        theirs[common..]
            .iter()
            .map(|t| step(plan, computed, t, Go::Down)),
    );
    (out, Some(mine[common - 1].to_string()))
}

/// The path from one task to another.
pub fn to_task(plan: &Plan, computed: &Computed, from: &TaskId, to: &TaskId) -> Route {
    let (steps, above_both) = steps(plan, computed, from, to);
    Route {
        from: from.to_string(),
        steps,
        above_both,
        end: End {
            task: Some(to.to_string()),
            node: None,
            stands: None,
            says: None,
            writers: Vec::new(),
            was_to_give: None,
            inside: None,
            command: None,
        },
    }
}

/// The owners of the marks that are kept, in the order of the plan, each once, with its role.
fn owners(marks: &[Mark], keep: impl Fn(&Mark) -> bool) -> Vec<(TaskId, Option<Role>)> {
    let mut seen = BTreeSet::new();
    marks
        .iter()
        .filter(|m| keep(m))
        .filter(|m| seen.insert(m.owner.clone()))
        .map(|m| (m.owner.clone(), Some(m.touch.role)))
        .collect()
}

/// The leaves that create `node`; with none, and the node one that is only implied by what is planned inside it, the leaves that create inside it
/// (`true`: the node is made by what they write).
fn creators(
    computed: &Computed,
    marks: &[Mark],
    node: &Address,
) -> (Vec<(TaskId, Option<Role>)>, bool) {
    let creates = |m: &Mark| m.touch.role == Role::Creates;
    let own = owners(marks, |m| creates(m) && &m.touch.node == node);
    if own.is_empty() && computed.tree().ghost(node).is_some_and(|g| g.implied()) {
        return (
            owners(marks, |m| creates(m) && inside(&m.touch.node, node)),
            true,
        );
    }
    (own, false)
}

fn writers(
    plan: &Plan,
    computed: &Computed,
    from: &TaskId,
    found: Vec<(TaskId, Option<Role>)>,
    implies: bool,
) -> Vec<Writer> {
    found
        .into_iter()
        .map(|(id, role)| Writer {
            at: at(plan, computed, &id),
            role: role.map(|r| r.as_str()),
            implies,
            // a need that is not met, of the first task or of a leaf under it, on this one
            waited_for: computed.needs().iter().any(|n| {
                !n.met
                    && n.on == id
                    && computed.not_started(&n.holder)
                    && plan.path_to(&n.holder).contains(from)
            }),
        })
        .collect()
}

/// The path from a task to the task that writes `node`: the leaf that creates it (or whose write implies its file or folder), else the draft the first task expects it
/// from, else the one leaf that changes it. Several: no path, each named. None: nobody plans it.
pub fn to_node(plan: &Plan, computed: &Computed, from: &TaskId, node: &Address) -> Route {
    let marks = marks(plan);
    let stands = computed.tree().stands(plan, from, node);
    let (mut found, implies) = creators(computed, &marks, node);
    let created = !found.is_empty();
    let mut dropped = None;
    let mut says = None;
    if let Stands::Dropped { creator } = &stands {
        says = Some(dropped_words(plan, creator));
        dropped = Some(creator.clone());
    } else if found.is_empty()
        && let Stands::Planned {
            given: Some(given), ..
        } = &stands
    {
        found = vec![(given.clone(), None)];
    }
    if found.is_empty() {
        found = owners(&marks, |m| {
            m.touch.role.is_write() && m.touch.role != Role::Creates && &m.touch.node == node
        });
    }
    let standing = match stands {
        Stands::Here => Standing::Here,
        Stands::Planned { .. }
            if created
                && found
                    .iter()
                    .all(|(id, _)| plan.state(id) == Some(Stored::Done)) =>
        {
            Standing::Finished
        }
        Stands::Planned { .. } => Standing::Planned,
        Stands::Dropped { .. } => Standing::Dropped,
        Stands::Nowhere => Standing::Nowhere,
    };
    // a node nobody plans, inside one that is planned: who makes the outer one is whom it concerns
    let around = (found.is_empty() && standing == Standing::Nowhere)
        .then(|| {
            chain(node, &infer_kind(node))
                .into_iter()
                .rev()
                .skip(1)
                .find_map(|(outer, _)| {
                    let (found, implies) = creators(computed, &marks, &outer);
                    (!found.is_empty()).then(|| Around {
                        node: outer.to_string(),
                        writers: writers(plan, computed, from, found, implies),
                    })
                })
        })
        .flatten();
    // a deleted task has nothing to show: what is said of the node names its id
    let was_to_give = dropped
        .filter(|task| found.is_empty() && plan.task(task).is_some())
        .and_then(|task| writers(plan, computed, from, vec![(task, None)], false).pop());
    let (steps, above_both) = match found.as_slice() {
        [(one, _)] => steps(plan, computed, from, one),
        _ => (Vec::new(), None),
    };
    let task = match found.as_slice() {
        [(one, _)] => Some(one.to_string()),
        _ => None,
    };
    Route {
        from: from.to_string(),
        steps,
        above_both,
        end: End {
            task,
            node: Some(node.to_string()),
            stands: Some(standing),
            says,
            writers: writers(plan, computed, from, found, implies),
            was_to_give,
            inside: around,
            command: (standing == Standing::Here).then(|| format!("vnoc show {}", node.typed())),
        },
    }
}

// ------------------------------------------------------------------------------------------------------------------ where a node is, in one line

/// What a task's state is called on a path and at its end: a plan not yet approved says so.
pub fn state_words(state: &'static str) -> &'static str {
    match state {
        "proposed" => "not approved yet",
        state => state,
    }
}

/// Where a node a task reads is, in the words of its brief's CONTEXT (`loop/5-build/2-l1.md` commit 7): what [`to_node`] finds at the end of the path to it, in one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Where {
    /// `here`, `planned by 1.1.2 (Add likes › Store likes) · ready · you wait for it`, …
    pub words: String,
    /// the same words, to an agent ([`Reader`])
    pub to_agent: String,
    pub stands: Standing,
    /// the task that plans it, by its key or number; several: `1.1.2 and 1.1.3`
    pub by: Option<String>,
    /// its state, when one task plans it
    pub state: Option<&'static str>,
    /// the reader waits for it
    pub waits: bool,
}

/// Where `node` is for `reader`. **The same [`to_node`] that `path` prints**, so the two never say two things of one node.
pub fn where_is(plan: &Plan, computed: &Computed, reader: &TaskId, node: &Address) -> Where {
    let route = to_node(plan, computed, reader, node);
    let end = route.end;
    let stands = end.stands.unwrap_or(Standing::Nowhere);
    let name = |w: &Writer| w.at.number.clone().unwrap_or_else(|| w.at.id.clone());
    // the tasks above the one that plans it, but for the top of the plan: what it is a part of
    let above = |w: &Writer| -> String {
        let Ok(id) = TaskId::parse(&w.at.id) else {
            return String::new();
        };
        let path = plan.path_to(&id);
        let titles: Vec<String> = path
            .iter()
            .take(path.len().saturating_sub(1))
            .filter(|t| plan.top() != Some(*t))
            .map(|t| title_of(plan, t))
            .collect();
        if titles.is_empty() {
            String::new()
        } else {
            format!(" ({})", titles.join(" › "))
        }
    };
    let writers = end.writers.as_slice();
    let by = match writers {
        [] => end.was_to_give.as_ref().map(&name),
        [one] => Some(name(one)),
        several => Some(listed(&several.iter().map(&name).collect::<Vec<_>>())),
    };
    let waited: Vec<String> = writers.iter().filter(|w| w.waited_for).map(&name).collect();
    let waits = !waited.is_empty() || end.was_to_give.as_ref().is_some_and(|w| w.waited_for);
    let state = match writers {
        [one] => Some(state_words(one.at.state)),
        _ => None,
    };
    let words = |to: Reader| match stands {
        Standing::Here => "here".to_string(),
        Standing::Dropped => end.says.clone().unwrap_or_default(),
        Standing::Finished => format!(
            "{} finished it, and it is not in this checkout",
            by.clone().unwrap_or_default()
        ),
        Standing::Nowhere => "nobody plans it".to_string(),
        Standing::Planned => match writers {
            [] => "planned".to_string(),
            [one] => {
                let mut said = match one.role {
                    // the draft it is expected from
                    None => format!("{}{} is to give it", name(one), above(one)),
                    Some(_) => format!("planned by {}{}", name(one), above(one)),
                };
                said.push_str(&format!(" · {}", to.state(state_words(one.at.state))));
                if one.waited_for {
                    said.push_str(" · you wait for it");
                }
                said
            }
            several => {
                let each: Vec<String> = several
                    .iter()
                    .map(|w| format!("{}{} ({})", name(w), above(w), to.state(state_words(w.at.state))))
                    .collect();
                let mut said = format!("planned by {}", listed(&each));
                if waits {
                    said.push_str(&format!(" · you wait for {}", listed(&waited)));
                }
                said
            }
        },
    };
    Where {
        words: words(Reader::User),
        to_agent: words(Reader::Agent),
        stands,
        by,
        state,
        waits,
    }
}

/// `1.1.2 and 1.1.3`, `1.1, 1.2 and 1.3`.
fn listed(names: &[String]) -> String {
    match names {
        [first @ .., last] if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => names.concat(),
    }
}

impl Standing {
    /// The word `--json` gives it.
    pub fn word(self) -> &'static str {
        match self {
            Standing::Here => "here",
            Standing::Planned => "planned",
            Standing::Finished => "finished",
            Standing::Dropped => "dropped",
            Standing::Nowhere => "nowhere",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::compute::compute;
    use super::super::testplan::{Rows, T};
    use super::*;

    const LIKE: &str = "blog/models/like.py::Like";
    const SAVE: &str = "blog/store/likes.py::save_like";
    const COUNT: &str = "blog/store/likes.py::count_likes";
    const RANK: &str = "blog/feed.py::rank_posts";

    fn a(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    fn code() -> ListCode {
        ListCode::parse(&format!("{RANK}\nblog/feed.py::build_feed"))
    }

    /// `Miniblog › likes › (store › like, save, count) (show › rank)`, the leaves by name.
    struct Made {
        rows: Rows,
        top: TaskId,
        store: TaskId,
        show: TaskId,
        like: TaskId,
        save: TaskId,
        count: TaskId,
        rank: TaskId,
    }

    fn made() -> Made {
        let mut rows = Rows::new();
        let top = rows.top("Miniblog");
        let store = rows.group(&top, "Store likes");
        let like = rows.leaf(&store, "todo", &[T::creates_class(LIKE, "a like")]);
        let save = rows.leaf(
            &store,
            "todo",
            &[
                T::creates(SAVE, "keep one like"),
                T::reads(LIKE, "what it is"),
            ],
        );
        let count = rows.leaf(&store, "todo", &[T::creates(COUNT, "how many likes")]);
        let show = rows.group(&top, "Show them");
        let rank = rows.leaf(&show, "todo", &[T::changes(RANK, "rank by the count")]);
        Made {
            rows,
            top,
            store,
            show,
            like,
            save,
            count,
            rank,
        }
    }

    fn walk(route: &Route) -> Vec<(Go, String)> {
        route
            .steps
            .iter()
            .map(|s| (s.go, s.at.id.clone()))
            .collect()
    }

    fn step_of(go: Go, id: &TaskId) -> (Go, String) {
        (go, id.to_string())
    }

    #[test]
    fn a_path_goes_up_to_the_lowest_task_above_both_and_then_down() {
        let m = made();
        let plan = m.rows.plan();
        let code = code();
        let computed = compute(&plan, &code);
        let route = |from: &TaskId, to: &TaskId| to_task(&plan, &computed, from, to);

        let sibling = route(&m.like, &m.save);
        assert_eq!(
            walk(&sibling),
            [
                step_of(Go::Here, &m.like),
                step_of(Go::Up, &m.store),
                step_of(Go::Down, &m.save)
            ]
        );
        assert_eq!(sibling.above_both, Some(m.store.to_string()));

        let across = route(&m.save, &m.rank);
        assert_eq!(
            walk(&across),
            [
                step_of(Go::Here, &m.save),
                step_of(Go::Up, &m.store),
                step_of(Go::Up, &m.top),
                step_of(Go::Down, &m.show),
                step_of(Go::Down, &m.rank)
            ]
        );
        assert_eq!(across.above_both, Some(m.top.to_string()));

        let itself = route(&m.save, &m.save);
        assert_eq!(walk(&itself), [step_of(Go::Here, &m.save)]);

        let up = route(&m.save, &m.store);
        assert_eq!(
            walk(&up),
            [step_of(Go::Here, &m.save), step_of(Go::Up, &m.store)]
        );
        assert_eq!(up.above_both, Some(m.store.to_string()));

        let down = route(&m.store, &m.save);
        assert_eq!(
            walk(&down),
            [step_of(Go::Here, &m.store), step_of(Go::Down, &m.save)]
        );
        assert_eq!(down.above_both, Some(m.store.to_string()));
    }

    #[test]
    fn two_tasks_with_no_task_above_both_have_the_lines_up_from_each() {
        let mut m = made();
        let other = m.rows.top("Another");
        let leaf = m.rows.leaf(&other, "todo", &[T::changes(RANK, "sort it")]);
        let plan = m.rows.plan();
        let code = code();
        let computed = compute(&plan, &code);
        let route = to_task(&plan, &computed, &m.save, &leaf);
        assert_eq!(
            walk(&route),
            [
                step_of(Go::Here, &m.save),
                step_of(Go::Up, &m.store),
                step_of(Go::Up, &m.top),
                step_of(Go::Apart, &leaf),
                step_of(Go::Up, &other)
            ]
        );
        assert_eq!(route.above_both, None);
    }

    #[test]
    fn a_word_is_an_id_when_it_is_one_then_an_address_then_the_start_of_an_id() {
        let m = made();
        let plan = m.rows.plan();
        // `a00` starts every id of these rows, and is a folder too
        let code = ListCode::parse(&format!("{RANK}\na00/x.py::f"));
        let computed = compute(&plan, &code);
        let asked = |text: &str| asked(&plan, &computed, &code, text);

        assert_eq!(asked(m.save.as_str()), Asked::Id);
        assert_eq!(asked("a00"), Asked::Node(a("a00")));
        assert_eq!(asked("a0"), Asked::Id, "no node: the start of several ids");
        assert_eq!(asked(RANK), Asked::Node(a(RANK)));
        assert_eq!(asked(SAVE), Asked::Node(a(SAVE)), "a planned node");
        assert_eq!(asked("blog/nothing.py"), Asked::Node(a("blog/nothing.py")));
        assert_eq!(
            asked("save_like"),
            Asked::Neither(vec![a(SAVE)]),
            "the name of a planned node is what is near"
        );
        assert_eq!(asked("zz9"), Asked::Neither(Vec::new()));
        assert!(matches!(asked("blog/a.py::"), Asked::Bad(_)));
    }

    #[test]
    fn the_end_of_a_node_is_the_creator_then_the_one_that_changes_it_and_several_draw_no_path() {
        let mut m = made();
        let again = m
            .rows
            .leaf(&m.show, "todo", &[T::changes(SAVE, "say no twice")]);
        let second = m
            .rows
            .leaf(&m.show, "todo", &[T::changes(RANK, "and by date")]);
        let plan = m.rows.plan();
        let code = code();
        let computed = compute(&plan, &code);
        let end = |from: &TaskId, node: &str| to_node(&plan, &computed, from, &a(node));
        let ids = |route: &Route| {
            route
                .end
                .writers
                .iter()
                .map(|w| w.at.id.clone())
                .collect::<Vec<_>>()
        };

        // two tasks write it: the one that creates it
        let created = end(&m.rank, SAVE);
        assert_eq!(created.end.task, Some(m.save.to_string()));
        assert_eq!(created.end.stands, Some(Standing::Planned));
        assert_eq!(ids(&created), [m.save.to_string()]);
        assert_ne!(ids(&created), [again.to_string()]);

        // several change it: no path
        let several = end(&m.save, RANK);
        assert_eq!(several.end.task, None);
        assert!(several.steps.is_empty());
        assert_eq!(several.above_both, None);
        assert_eq!(several.end.stands, Some(Standing::Here));
        assert_eq!(ids(&several), [m.rank.to_string(), second.to_string()]);
        assert_eq!(several.end.command, Some(format!("vnoc show {RANK}")));

        // a file that no task creates and two write into
        let implied = end(&m.rank, "blog/store/likes.py");
        assert_eq!(ids(&implied), [m.save.to_string(), m.count.to_string()]);
        assert!(implied.end.writers.iter().all(|w| w.implies));
        assert!(implied.steps.is_empty());

        // in the code and nobody writes it
        let untouched = end(&m.rank, "blog/feed.py::build_feed");
        assert_eq!(untouched.end.stands, Some(Standing::Here));
        assert!(untouched.end.writers.is_empty() && untouched.steps.is_empty());

        // nobody plans it; a method of a planned class names the leaf that makes the class
        let nobody = end(&m.rank, "blog/nothing.py::gone");
        assert_eq!(nobody.end.stands, Some(Standing::Nowhere));
        assert_eq!(nobody.end.inside, None);
        let inner = end(&m.rank, "blog/models/like.py::Like.liked_by");
        assert_eq!(inner.end.stands, Some(Standing::Nowhere));
        assert!(inner.end.writers.is_empty() && inner.steps.is_empty());
        let around = inner.end.inside.unwrap();
        assert_eq!(around.node, LIKE);
        assert_eq!(around.writers[0].at.id, m.like.to_string());
    }

    #[test]
    fn a_leaf_that_is_done_and_whose_node_is_not_here_has_finished_it() {
        let mut m = made();
        m.rows.restate(&m.save, "done");
        let plan = m.rows.plan();
        let code = code();
        let computed = compute(&plan, &code);
        let route = to_node(&plan, &computed, &m.rank, &a(SAVE));
        assert_eq!(route.end.stands, Some(Standing::Finished));
        assert_eq!(route.end.task, Some(m.save.to_string()));
    }

    #[test]
    fn a_dropped_task_is_at_the_end_only_when_it_is_named_by_its_id() {
        let mut m = made();
        let reader = m.rows.leaf(
            &m.show,
            "todo",
            &[
                T::changes("blog/feed.py::build_feed", "show the likes"),
                T::reads(SAVE, "to keep one").from(&m.save),
            ],
        );
        m.rows.restate(&m.save, "dropped");
        let plan = m.rows.plan();
        let code = code();
        let computed = compute(&plan, &code);
        let by_node = to_node(&plan, &computed, &reader, &a(SAVE));
        assert!(by_node.steps.is_empty());
        assert_eq!(by_node.end.task, None);
        assert!(by_node.end.writers.is_empty());
        assert_eq!(by_node.end.stands, Some(Standing::Dropped));
        assert_eq!(by_node.end.says.as_deref(), Some("nobody plans it any more: 1.2 was to create it, and is dropped"));
        let was = by_node.end.was_to_give.unwrap();
        assert_eq!(was.at.id, m.save.to_string());
        assert_eq!(was.at.state, "dropped");
        // nobody else reads it `from` there: for another task it is what nobody plans
        let other = to_node(&plan, &computed, &m.rank, &a(SAVE));
        assert_eq!(other.end.stands, Some(Standing::Nowhere));
        assert_eq!(other.end.was_to_give, None);
        let by_id = to_task(&plan, &computed, &reader, &m.save);
        assert_eq!(by_id.end.task, Some(m.save.to_string()));
        assert!(!by_id.steps.is_empty());
    }

    #[test]
    fn a_giver_that_is_deleted_is_said_as_a_dropped_one() {
        let mut m = made();
        let gone = TaskId::parse("zzzz").unwrap();
        let reader = m.rows.leaf(
            &m.show,
            "todo",
            &[
                T::changes("blog/feed.py::build_feed", "show the likes"),
                T::reads("blog/store/gone.py::keep", "to keep one").from(&gone),
            ],
        );
        let plan = m.rows.plan();
        let code = code();
        let computed = compute(&plan, &code);
        let route = to_node(&plan, &computed, &reader, &a("blog/store/gone.py::keep"));
        assert_eq!(route.end.stands, Some(Standing::Dropped));
        assert_eq!(route.end.says.as_deref(), Some("nobody plans it any more: zzzz was to create it, and is deleted"));
        assert!(route.end.writers.is_empty() && route.end.was_to_give.is_none() && route.steps.is_empty());
    }

    #[test]
    fn a_read_from_a_draft_ends_at_the_draft() {
        let mut m = made();
        let draft = m.rows.draft(&m.show, "Tell the author");
        let reader = m.rows.leaf(
            &m.show,
            "todo",
            &[
                T::changes("blog/feed.py::build_feed", "say who"),
                T::reads("blog/mail.py::send", "to tell").from(&draft),
            ],
        );
        let plan = m.rows.plan();
        let code = code();
        let computed = compute(&plan, &code);
        let route = to_node(&plan, &computed, &reader, &a("blog/mail.py::send"));
        assert_eq!(route.end.stands, Some(Standing::Planned));
        assert_eq!(route.end.task, Some(draft.to_string()));
        assert_eq!(route.end.writers[0].role, None);
        assert!(route.end.writers[0].waited_for);
    }
}
