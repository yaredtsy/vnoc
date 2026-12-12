//! The fold: many `task.toml` in, one tree out (`docs/29-tasks/build/03-phase-1-files-and-commands.md` TK1, `model/00-one-rule.md` §4, `model/01` §2).
//! Pure: it is given the files that were read, with the id each folder has, and never reads one.
//!
//! The tree is built in memory from each task's `parent`. The children are in the order of their `place`; the numbers (`2.3`) are computed from the
//! places and are never stored. What cannot be placed is not lost: a task whose parent is not in the plan, or a ripple whose leaf is not a leaf, is in
//! [`Plan::unplaced`] with one [`Problem`] each, and what hangs under it hangs there (*a task that could not be read*, `storage/02` §7). A loop of
//! parents is one problem and its tasks are placed at the top.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::id::TaskId;
use super::task::{Mode, Role, Stored, TaskFile, TaskType, Touch};

/// One thing wrong in the files, that the rest of the plan goes on without. Never stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// the task it is about; `None` for a problem of the plan as a whole
    pub task: Option<TaskId>,
    pub why: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.task {
            Some(task) => write!(f, "{task}: {}", self.why),
            None => f.write_str(&self.why),
        }
    }
}

/// One task of the plan, with where it is.
#[derive(Debug, Clone)]
pub struct Node {
    pub id: TaskId,
    pub file: TaskFile,
    parent: Option<TaskId>,
    children: Vec<TaskId>,
    ripples: Vec<TaskId>,
    number: Option<String>,
    state: Option<Stored>,
    touches_ignored: bool,
}

/// The plan: every task that was given, in a tree.
#[derive(Debug, Clone)]
pub struct Plan {
    nodes: BTreeMap<TaskId, Node>,
    roots: Vec<TaskId>,
    unplaced: Vec<TaskId>,
    pub problems: Vec<Problem>,
}

/// The order of siblings: by place, and by id between two that have the same.
fn sort_by_place(ids: &mut [TaskId], nodes: &BTreeMap<TaskId, Node>) {
    let place = |id: &TaskId| nodes[id].file.place.unwrap_or(f64::MAX);
    ids.sort_by(|a, b| place(a).total_cmp(&place(b)).then_with(|| a.cmp(b)));
}

/// Builds the plan from the files of the tasks, each with the id of its folder. The folder's name is the id: a file whose `id` says another is read
/// as the folder says, with one problem. Never fails.
pub fn fold(files: Vec<(TaskId, TaskFile)>) -> Plan {
    let mut problems: Vec<Problem> = Vec::new();
    let mut nodes: BTreeMap<TaskId, Node> = BTreeMap::new();
    for (id, file) in files {
        let about = |why: String| Problem {
            task: Some(id.clone()),
            why,
        };
        if nodes.contains_key(&id) {
            problems.push(about("two files for one id: the first is read".to_string()));
            continue;
        }
        problems.extend(file.problems.iter().cloned().map(&about));
        if let Some(own) = file.id.as_ref().filter(|own| **own != id) {
            problems.push(about(format!(
                "its `id` says `{own}`: the folder's name is its id"
            )));
        }
        nodes.insert(
            id.clone(),
            Node {
                id,
                file,
                parent: None,
                children: Vec::new(),
                ripples: Vec::new(),
                number: None,
                state: None,
                touches_ignored: false,
            },
        );
    }
    let ids: Vec<TaskId> = nodes.keys().cloned().collect();
    let mut problem = |task: &TaskId, why: String| {
        problems.push(Problem {
            task: Some(task.clone()),
            why,
        })
    };

    // where each task that is not a ripple hangs: `Some(parent)`, or `None` for a top. A parent that is not there, or is a ripple, cannot place it
    let mut link: BTreeMap<TaskId, Option<TaskId>> = BTreeMap::new();
    let mut unplaced: BTreeSet<TaskId> = BTreeSet::new();
    for id in &ids {
        if nodes[id].file.is_ripple() {
            continue;
        }
        match nodes[id].file.parent.clone() {
            None => {
                link.insert(id.clone(), None);
            }
            Some(parent) if !nodes.contains_key(&parent) => {
                problem(
                    id,
                    format!("its parent `{parent}` is not in the plan: could not be placed"),
                );
                unplaced.insert(id.clone());
            }
            Some(parent) if nodes[&parent].file.is_ripple() => {
                problem(
                    id,
                    format!(
                        "its parent `{parent}` is a ripple, which has no children: could not be placed"
                    ),
                );
                unplaced.insert(id.clone());
            }
            Some(parent) => {
                link.insert(id.clone(), Some(parent));
            }
        }
    }

    // a loop of parents is one problem, and its tasks are placed at the top
    let mut done: BTreeSet<TaskId> = BTreeSet::new();
    for start in link.keys().cloned().collect::<Vec<_>>() {
        let mut path: Vec<TaskId> = Vec::new();
        let mut here = Some(start);
        while let Some(current) = here {
            if done.contains(&current) {
                break;
            }
            if let Some(at) = path.iter().position(|p| *p == current) {
                let mut members: Vec<TaskId> = path[at..].to_vec();
                members.sort();
                let names: Vec<String> = members.iter().map(|m| format!("`{m}`")).collect();
                problem(
                    &members[0],
                    format!(
                        "{} are each other's parent: placed at the top",
                        names.join(", ")
                    ),
                );
                for member in &members {
                    link.insert(member.clone(), None);
                }
                break;
            }
            path.push(current.clone());
            here = match link.get(&current) {
                Some(Some(parent)) => Some(parent.clone()),
                _ => None,
            };
        }
        done.extend(path);
    }

    // the children of each task, and the tops
    let mut roots: Vec<TaskId> = Vec::new();
    for (id, parent) in &link {
        match parent {
            None => roots.push(id.clone()),
            Some(parent) => {
                nodes
                    .get_mut(parent)
                    .expect("a parent that is there")
                    .children
                    .push(id.clone());
                nodes.get_mut(id).expect("a task").parent = Some(parent.clone());
            }
        }
    }

    // a ripple hangs on a leaf that is there: not a ripple, and with no children
    for id in &ids {
        if !nodes[id].file.is_ripple() {
            continue;
        }
        match nodes[id].file.of.clone() {
            None => {
                problem(
                    id,
                    "a ripple has `of`: the leaf it hangs on: could not be placed".to_string(),
                );
                unplaced.insert(id.clone());
            }
            Some(leaf) => match nodes.get(&leaf) {
                Some(l) if !l.file.is_ripple() && l.children.is_empty() => {
                    nodes
                        .get_mut(&leaf)
                        .expect("the leaf")
                        .ripples
                        .push(id.clone());
                    nodes.get_mut(id).expect("a ripple").parent = Some(leaf);
                }
                _ => {
                    problem(
                        id,
                        format!(
                            "its `of` is `{leaf}`, which is not a leaf of the plan: could not be placed"
                        ),
                    );
                    unplaced.insert(id.clone());
                }
            },
        }
    }

    // the order: places for the children and the tops; `with` before `after` for the ripples of one leaf
    for id in &ids {
        let mut children = std::mem::take(&mut nodes.get_mut(id).expect("a task").children);
        sort_by_place(&mut children, &nodes);
        let mut ripples = std::mem::take(&mut nodes.get_mut(id).expect("a task").ripples);
        ripples.sort_by_key(|r| (nodes[r].file.mode != Some(Mode::With), r.clone()));
        let node = nodes.get_mut(id).expect("a task");
        node.children = children;
        node.ripples = ripples;
    }
    sort_by_place(&mut roots, &nodes);

    let mut plan = Plan {
        nodes,
        roots,
        unplaced: unplaced.into_iter().collect(),
        problems,
    };
    plan.compute();
    plan
}

impl Plan {
    /// Everything that is computed from the tree and never stored: the numbers, the states, and the rules of the marks.
    fn compute(&mut self) {
        self.number_the_tree();
        self.set_states();
        self.check_the_tasks();
    }

    fn has_unit_below(&self, id: &TaskId) -> bool {
        self.nodes[id]
            .children
            .iter()
            .any(|c| self.nodes[c].file.unit || self.has_unit_below(c))
    }

    /// The tree is numbered from the tasks under each top: **a top has no number**, whether it is a unit, above units or a leaf; the tasks under it are
    /// 1, 2, … by place, and under them 2.1, 2.2, … Two tops each number their own tasks from 1 (`model/07` §4.6).
    ///
    /// **Place 0** (`model/02` §2): the first child, when its place is exactly 0, is `0` (the step of new folders and files), and the others count from 1,
    /// so adding that step moves no number. Only the first child can be `0`; a first child at 0.5, or a second at 0, counts from 1 like the rest.
    fn number_the_tree(&mut self) {
        for root in self.roots.clone() {
            self.number_children(&root, None);
        }
    }

    /// The children of `parent`, numbered `{prefix}.{n}` (`{n}` alone for the tasks under a top).
    fn number_children(&mut self, parent: &TaskId, prefix: Option<&str>) {
        let children = self.nodes[parent].children.clone();
        let step = children
            .first()
            .is_some_and(|c| self.nodes[c].file.place == Some(0.0));
        for (i, child) in children.iter().enumerate() {
            let n = if step { i } else { i + 1 };
            let number = match prefix {
                Some(prefix) => format!("{prefix}.{n}"),
                None => n.to_string(),
            };
            self.number_under(child, number);
        }
    }

    fn number_under(&mut self, id: &TaskId, number: String) {
        let ripples = {
            let node = self.nodes.get_mut(id).expect("a task");
            node.number = Some(number.clone());
            node.ripples.clone()
        };
        self.number_children(id, Some(&number));
        for ripple in ripples {
            self.nodes.get_mut(&ripple).expect("a ripple").number = Some(format!("{number}↳"));
        }
    }

    fn set_states(&mut self) {
        let ids: Vec<TaskId> = self.nodes.keys().cloned().collect();
        for id in &ids {
            let node = &self.nodes[id];
            if node.file.is_ripple() {
                continue;
            }
            let stored = node.file.state;
            let state = if !node.children.is_empty() {
                // a parent stores `draft`, `proposed` and `dropped`: its other states are its children's, added up
                stored.filter(|s| matches!(s, Stored::Draft | Stored::Proposed | Stored::Dropped))
            } else if node.file.task_type == TaskType::Work
                && !node.file.has_write()
                && stored != Some(Stored::Dropped)
            {
                // a task with no children and no write is a draft, whatever its state says
                Some(Stored::Draft)
            } else {
                stored
            };
            self.nodes.get_mut(id).expect("a task").state = state;
        }
        for id in &ids {
            let node = &self.nodes[id];
            if !node.file.is_ripple() {
                continue;
            }
            // a `with` ripple has its leaf's state; an `after` ripple has its own
            let state = match (node.file.mode, &node.parent) {
                (Some(Mode::With), Some(leaf)) => self.nodes[leaf].state,
                _ => node.file.state,
            };
            self.nodes.get_mut(id).expect("a ripple").state = state;
        }
    }

    fn check_the_tasks(&mut self) {
        let mut found: Vec<Problem> = Vec::new();
        let mut problem = |task: &TaskId, why: String| {
            found.push(Problem {
                task: Some(task.clone()),
                why,
            })
        };
        let mut ignored: Vec<TaskId> = Vec::new();
        let mut keys: BTreeMap<(Option<TaskId>, String), Vec<TaskId>> = BTreeMap::new();
        for id in self.depth_first() {
            let node = &self.nodes[&id];
            let file = &node.file;
            if !node.children.is_empty() && file.touches.iter().any(|t| t.role != Role::About) {
                problem(
                    &id,
                    "has subtasks and touches: only a leaf has touches, and they are not read"
                        .to_string(),
                );
                ignored.push(id.clone());
            }
            if file.unit
                && self
                    .path_to(&id)
                    .iter()
                    .rev()
                    .skip(1)
                    .any(|above| self.nodes[above].file.unit)
            {
                problem(
                    &id,
                    "is a `unit` inside a `unit`: one branch has one owner".to_string(),
                );
            }
            if file.step
                && node
                    .children
                    .iter()
                    .any(|c| !self.nodes[c].children.is_empty())
            {
                problem(
                    &id,
                    "is a `step`, and not all its subtasks are leaves".to_string(),
                );
            }
            if file.task_type == TaskType::NoCode && file.has_write() {
                problem(
                    &id,
                    "is a `no-code` leaf and has a write: it writes no code".to_string(),
                );
            }
            for touch in &file.touches {
                if let Some(from) = touch
                    .from
                    .as_ref()
                    .filter(|from| !self.nodes.contains_key(from))
                {
                    problem(
                        &id,
                        format!(
                            "`{} {}` has `from = \"{from}\"`: no such task",
                            touch.role.as_str(),
                            touch.node
                        ),
                    );
                }
            }
            if let Some(key) = &file.key {
                keys.entry((self.unit_of(&id), key.clone()))
                    .or_default()
                    .push(id.clone());
            }
        }
        for ((_, key), tasks) in keys.into_iter().filter(|(_, tasks)| tasks.len() > 1) {
            let names: Vec<String> = tasks.iter().map(|t| format!("`{t}`")).collect();
            problem(
                &tasks[0],
                format!(
                    "the `key` `{key}` is used by {} in one unit: a key is unique in its unit",
                    names.join(", ")
                ),
            );
        }
        for id in ignored {
            self.nodes.get_mut(&id).expect("a task").touches_ignored = true;
        }
        self.problems.extend(found);
    }

    // ---- reading

    /// Every task, in the order of the tree: the tops, then what could not be placed, each task before what is under it, a leaf's ripples right after it.
    pub fn depth_first(&self) -> Vec<TaskId> {
        fn walk(plan: &Plan, id: &TaskId, out: &mut Vec<TaskId>) {
            out.push(id.clone());
            let node = &plan.nodes[id];
            for child in &node.children {
                walk(plan, child, out);
            }
            out.extend(node.ripples.iter().cloned());
        }
        let mut out = Vec::new();
        for id in self.roots.iter().chain(&self.unplaced) {
            // an unplaced ripple has no leaf to follow
            if self.nodes[id].file.is_ripple() {
                out.push(id.clone());
            } else {
                walk(self, id, &mut out);
            }
        }
        out
    }

    pub fn task(&self, id: &TaskId) -> Option<&Node> {
        self.nodes.get(id)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The tops, in the order of their places.
    pub fn roots(&self) -> &[TaskId] {
        &self.roots
    }

    /// What could not be placed (*could not be placed*): the tasks whose parent is not in the plan, and the ripples whose leaf is not one. What
    /// hangs under one is in [`Plan::children`] of it.
    pub fn unplaced(&self) -> &[TaskId] {
        &self.unplaced
    }

    /// The subtasks of a task, in the order of their places. A leaf's ripples are not among them: they are [`Plan::ripples`].
    pub fn children(&self, id: &TaskId) -> &[TaskId] {
        self.nodes.get(id).map_or(&[], |n| &n.children)
    }

    /// The ripples that hang on a leaf: the one `with` first, then the one `after`.
    pub fn ripples(&self, id: &TaskId) -> &[TaskId] {
        self.nodes.get(id).map_or(&[], |n| &n.ripples)
    }

    /// What a task hangs under: its parent, and for a ripple the leaf it hangs on. `None` for a top and for what could not be placed.
    pub fn parent(&self, id: &TaskId) -> Option<&TaskId> {
        self.nodes.get(id)?.parent.as_ref()
    }

    /// The leaves: tasks with no subtasks that are not ripples, in the order of the tree. A draft is one.
    pub fn leaf_ids(&self) -> Vec<TaskId> {
        self.depth_first()
            .into_iter()
            .filter(|id| self.nodes[id].children.is_empty() && !self.nodes[id].file.is_ripple())
            .collect()
    }

    /// The top of the tree a task is in (itself, for a top). For a task that could not be placed: the top of what hangs there.
    pub fn root_of(&self, id: &TaskId) -> TaskId {
        self.path_to(id)
            .into_iter()
            .next()
            .unwrap_or_else(|| id.clone())
    }

    /// From the top down to the task, both included. A ripple's path is its leaf's, and the ripple. Empty for an id that is not in the plan.
    pub fn path_to(&self, id: &TaskId) -> Vec<TaskId> {
        if !self.nodes.contains_key(id) {
            return Vec::new();
        }
        let mut path = vec![id.clone()];
        let mut here = id;
        while let Some(parent) = self.nodes[here].parent.as_ref() {
            path.push(parent.clone());
            here = parent;
        }
        path.reverse();
        path
    }

    /// The number: `2.3`, from the places; `2.3↳` for a ripple. None for a top (the tasks under it are 1, 2, …), for the ripple of a top, and for what could
    /// not be placed.
    pub fn number(&self, id: &TaskId) -> Option<&str> {
        self.nodes.get(id)?.number.as_deref()
    }

    /// What is shown for a task in place of its title's number: its `key` when it has one, else its number, else its id.
    pub fn label(&self, id: &TaskId) -> String {
        self.nodes
            .get(id)
            .and_then(|n| n.file.key.clone().or_else(|| n.number.clone()))
            .unwrap_or_else(|| id.to_string())
    }

    /// The state that is stored, as the plan reads it: a parent's is ignored but for `draft`, `proposed` and `dropped`; a task with no subtasks and no
    /// write, of the type `work`, is a draft; a `with` ripple has its leaf's.
    pub fn state(&self, id: &TaskId) -> Option<Stored> {
        self.nodes.get(id)?.state
    }

    /// The touches that are read: a task with subtasks has none that are read (one problem says so; an `about` touch, its scope, is not one).
    pub fn touches(&self, id: &TaskId) -> &[Touch] {
        match self.nodes.get(id) {
            Some(n) if !n.touches_ignored => &n.file.touches,
            _ => &[],
        }
    }

    /// The unit a task is worked in: the nearest task at or above it with the mark `unit`; with no mark under its top, that top. `None` for a task
    /// above units ([`model/00`] §4).
    pub fn unit_of(&self, id: &TaskId) -> Option<TaskId> {
        let path = self.path_to(id);
        if let Some(unit) = path.iter().rev().find(|t| self.nodes[*t].file.unit) {
            return Some(unit.clone());
        }
        let top = path.first()?;
        (!self.has_unit_below(top)).then(|| top.clone())
    }
}

impl Node {
    /// What the plan reads of this task's state: see [`Plan::state`].
    pub fn state(&self) -> Option<Stored> {
        self.state
    }

    pub fn number(&self) -> Option<&str> {
        self.number.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> TaskId {
        TaskId::parse(text).unwrap()
    }

    fn ids(list: &[&str]) -> Vec<TaskId> {
        list.iter().map(|t| id(t)).collect()
    }

    /// A plan from `(id, text of task.toml)`.
    fn plan(files: &[(&str, &str)]) -> Plan {
        fold(
            files
                .iter()
                .map(|(i, text)| {
                    (
                        id(i),
                        TaskFile::parse(text).unwrap_or_else(|e| panic!("{i}: {e}")),
                    )
                })
                .collect(),
        )
    }

    /// The text of a task: its parent, its place, and the rest as it is given.
    fn task(parent: Option<&str>, place: f64, rest: &str) -> String {
        let parent = parent
            .map(|p| format!("parent = \"{p}\"\n"))
            .unwrap_or_default();
        format!("{parent}place = {place:?}\n{rest}")
    }

    /// A leaf: one write.
    fn leaf(parent: &str, place: f64, rest: &str) -> String {
        let state = if rest.contains("state") {
            ""
        } else {
            "state = \"todo\"\n"
        };
        task(
            Some(parent),
            place,
            &format!(
                "{state}{rest}\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\nwhy = \"says what it does to this node\"\n"
            ),
        )
    }

    fn numbers(p: &Plan) -> Vec<(String, Option<String>)> {
        p.depth_first()
            .into_iter()
            .map(|t| (t.to_string(), p.number(&t).map(str::to_string)))
            .collect()
    }

    fn pairs(list: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
        list.iter()
            .map(|(t, n)| (t.to_string(), n.map(str::to_string)))
            .collect()
    }

    #[test]
    fn a_flat_list_becomes_the_tree_whatever_order_it_comes_in() {
        let files = [
            ("k1a2", leaf("k0t0", 2.0, "")),
            ("k0t0", task(None, 1.0, "title = \"top\"\n")),
            ("k1b3", leaf("k0t0", 1.0, "")),
            ("k2c4", leaf("k1c0", 1.0, "")),
            ("k1c0", task(Some("k0t0"), 3.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems, vec![]);
        assert_eq!(p.roots(), ids(&["k0t0"]));
        assert_eq!(
            p.children(&id("k0t0")),
            ids(&["k1b3", "k1a2", "k1c0"]),
            "by place, not by id and not by the order given"
        );
        assert_eq!(p.children(&id("k1c0")), ids(&["k2c4"]));
        assert_eq!(p.children(&id("k2c4")), ids(&[]));
        assert_eq!(p.parent(&id("k2c4")), Some(&id("k1c0")));
        assert_eq!(p.parent(&id("k0t0")), None);
        assert_eq!(p.unplaced(), ids(&[]));
        assert_eq!(
            p.depth_first(),
            ids(&["k0t0", "k1b3", "k1a2", "k1c0", "k2c4"])
        );
        assert_eq!(p.leaf_ids(), ids(&["k1b3", "k1a2", "k2c4"]));
        assert_eq!(p.root_of(&id("k2c4")), id("k0t0"));
        assert_eq!(p.path_to(&id("k2c4")), ids(&["k0t0", "k1c0", "k2c4"]));
        assert_eq!(p.path_to(&id("k0t0")), ids(&["k0t0"]));
        assert_eq!(p.path_to(&id("zzzz")), ids(&[]));
        assert_eq!(p.len(), 5);
    }

    #[test]
    fn two_tasks_with_one_place_are_in_the_order_of_their_ids_and_a_missing_place_is_last() {
        let (a, b, c, d) = (
            leaf("k0t0", 1.0, ""),
            leaf("k0t0", 1.0, ""),
            "parent = \"k0t0\"\nstate = \"todo\"\n".to_string(),
            task(None, 1.0, ""),
        );
        let p = plan(&[("k0t0", &d), ("k5a5", &a), ("k2b2", &b), ("k1c1", &c)]);
        assert_eq!(p.children(&id("k0t0")), ids(&["k2b2", "k5a5", "k1c1"]));
    }

    #[test]
    fn numbers_follow_the_places_and_a_place_between_two_sorts_between_them() {
        // a project top, above two units: it has no number; the units are 1 and 2, their leaves 1.1, 1.2 …
        let files = [
            ("k0t0", task(None, 1.0, "title = \"Miniblog\"\n")),
            ("k1w1", task(Some("k0t0"), 1.0, "unit = true\n")),
            ("k2w2", task(Some("k0t0"), 2.0, "unit = true\n")),
            ("k1e1", leaf("k1w1", 1.0, "")),
            ("k1e3", leaf("k1w1", 3.0, "")),
            ("k1e2", leaf("k1w1", 1.5, "")),
            ("k2e1", leaf("k2w2", 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems, vec![]);
        assert_eq!(
            numbers(&p),
            pairs(&[
                ("k0t0", None),
                ("k1w1", Some("1")),
                ("k1e1", Some("1.1")),
                ("k1e2", Some("1.2")),
                ("k1e3", Some("1.3")),
                ("k2w2", Some("2")),
                ("k2e1", Some("2.1"))
            ])
        );
        assert_eq!(
            p.children(&id("k1w1")),
            ids(&["k1e1", "k1e2", "k1e3"]),
            "1.5 is between 1.0 and 3.0"
        );
    }

    #[test]
    fn a_top_has_no_number_and_the_tasks_under_it_are_numbered_from_1() {
        // the Minicart plan: two tops, each a unit by having no mark under it. Each top has no number; each numbers its own tasks from 1
        let files = [
            ("k1a1", task(None, 1.0, "title = \"Add discount codes\"\n")),
            ("k2b2", task(None, 2.0, "title = \"Give the stock back\"\n")),
            ("k1e1", leaf("k1a1", 1.0, "")),
            ("k1e2", leaf("k1a1", 2.0, "")),
            ("k2e1", leaf("k2b2", 1.0, "")),
            (
                "k3m3",
                task(
                    None,
                    3.0,
                    "state = \"todo\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\nwhy = \"says what it does to this node\"\n",
                ),
            ),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(
            numbers(&p),
            pairs(&[
                ("k1a1", None),
                ("k1e1", Some("1")),
                ("k1e2", Some("2")),
                ("k2b2", None),
                ("k2e1", Some("1")),
                ("k3m3", None)
            ])
        );
        for t in ["k1a1", "k1e1", "k2e1"] {
            let unit = if t.starts_with("k1") { "k1a1" } else { "k2b2" };
            assert_eq!(p.unit_of(&id(t)), Some(id(unit)), "{t}");
        }
    }

    /// `model/07` §4.6, the picture: "Add discount codes" has no number; its tasks are 1 and 2; the third leaf of 2 is 2.3.
    #[test]
    fn the_minicart_feature_has_no_number_and_the_third_leaf_of_task_2_is_2_3() {
        let files = [
            ("k0d0", task(None, 1.0, "title = \"Add discount codes\"\n")),
            (
                "k1s1",
                task(Some("k0d0"), 1.0, "title = \"Store and look up codes\"\n"),
            ),
            (
                "k2a2",
                task(Some("k0d0"), 2.0, "title = \"Apply a discount\"\n"),
            ),
            ("k2e1", leaf("k2a2", 1.0, "")),
            ("k2e2", leaf("k2a2", 2.0, "")),
            ("k2e3", leaf("k2a2", 3.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.number(&id("k0d0")), None);
        assert_eq!(p.number(&id("k1s1")), Some("1"));
        assert_eq!(p.number(&id("k2a2")), Some("2"));
        assert_eq!(p.number(&id("k2e1")), Some("2.1"));
        assert_eq!(p.number(&id("k2e3")), Some("2.3"));
        assert_eq!(p.label(&id("k2e3")), "2.3");
    }

    /// `model/02` §2: the step of new folders and files has place 0, is `0`, and moves no other number.
    #[test]
    fn a_step_at_place_0_is_0_and_moves_no_other_number() {
        // a top with two tasks: 1 and 2, their leaves 1.1 and 2.1
        let without = [
            ("k0t0", task(None, 1.0, "title = \"Likes\"\n")),
            ("k1a1", task(Some("k0t0"), 1.0, "title = \"store\"\n")),
            ("k2b2", task(Some("k0t0"), 2.0, "title = \"show\"\n")),
            ("k1e1", leaf("k1a1", 1.0, "")),
            ("k2e1", leaf("k2b2", 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = without.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let before = numbers(&plan(&refs));
        // the same plan with the step at place 0, and two leaves in it
        let mut with: Vec<(&str, String)> = without.iter().map(|(i, t)| (*i, t.clone())).collect();
        with.push((
            "k0s0",
            task(Some("k0t0"), 0.0, "title = \"new folders and files\"\n"),
        ));
        with.push(("k0f1", leaf("k0s0", 1.0, "")));
        with.push(("k0f2", leaf("k0s0", 2.0, "")));
        let refs: Vec<(&str, &str)> = with.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let after = numbers(&plan(&refs));
        let get = |list: &[(String, Option<String>)], t: &str| {
            list.iter()
                .find(|(i, _)| i == t)
                .and_then(|(_, n)| n.clone())
        };
        for t in ["k1a1", "k2b2", "k1e1", "k2e1"] {
            assert_eq!(get(&after, t), get(&before, t), "{t} did not move");
        }
        assert_eq!(get(&after, "k1e1").as_deref(), Some("1.1"));
        assert_eq!(get(&after, "k0s0").as_deref(), Some("0"));
        assert_eq!(get(&after, "k0f1").as_deref(), Some("0.1"));
        assert_eq!(get(&after, "k0f2").as_deref(), Some("0.2"));
    }

    #[test]
    fn under_a_unit_numbered_1_the_step_is_1_0_and_its_leaf_1_0_1() {
        let files = [
            ("k0t0", task(None, 1.0, "title = \"Miniblog\"\n")),
            ("k1w1", task(Some("k0t0"), 1.0, "unit = true\n")),
            (
                "k1s0",
                task(Some("k1w1"), 0.0, "title = \"new folders and files\"\n"),
            ),
            ("k1f1", leaf("k1s0", 1.0, "")),
            ("k1e1", leaf("k1w1", 1.0, "")),
            ("k1e2", leaf("k1w1", 2.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems, vec![]);
        assert_eq!(
            numbers(&p),
            pairs(&[
                ("k0t0", None),
                ("k1w1", Some("1")),
                ("k1s0", Some("1.0")),
                ("k1f1", Some("1.0.1")),
                ("k1e1", Some("1.1")),
                ("k1e2", Some("1.2")),
            ])
        );
    }

    #[test]
    fn only_the_first_child_can_be_0_and_only_when_its_place_is_exactly_0() {
        // a first child at 0.5 is 1, whatever its size
        let files = [
            ("k0t0", task(None, 1.0, "title = \"top\"\n")),
            ("k1a1", leaf("k0t0", 0.5, "")),
            ("k1a2", leaf("k0t0", 2.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        assert_eq!(
            numbers(&plan(&refs)),
            pairs(&[("k0t0", None), ("k1a1", Some("1")), ("k1a2", Some("2"))])
        );
        // two children at 0: the first (by id) is 0, the second counts from 1
        let files = [
            ("k0t0", task(None, 1.0, "title = \"top\"\n")),
            ("k1a1", leaf("k0t0", 0.0, "")),
            ("k1a2", leaf("k0t0", 0.0, "")),
            ("k1a3", leaf("k0t0", 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        assert_eq!(
            numbers(&plan(&refs)),
            pairs(&[
                ("k0t0", None),
                ("k1a1", Some("0")),
                ("k1a2", Some("1")),
                ("k1a3", Some("2"))
            ])
        );
        // a place below 0 comes first and is not 0; the one at 0 after it is not the first child
        let files = [
            ("k0t0", task(None, 1.0, "title = \"top\"\n")),
            ("k1a1", leaf("k0t0", -1.0, "")),
            ("k1a2", leaf("k0t0", 0.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        assert_eq!(
            numbers(&plan(&refs)),
            pairs(&[("k0t0", None), ("k1a1", Some("1")), ("k1a2", Some("2"))])
        );
    }

    #[test]
    fn the_unit_of_a_task_is_the_nearest_mark_at_or_above_it_and_a_task_above_units_has_none() {
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1w1", task(Some("k0t0"), 1.0, "unit = true\n")),
            ("k1s1", task(Some("k1w1"), 1.0, "step = true\n")),
            ("k1e1", leaf("k1s1", 1.0, "")),
            ("k2g2", task(Some("k0t0"), 2.0, "")),
            ("k2w2", task(Some("k2g2"), 1.0, "unit = true\n")),
            ("k2e1", leaf("k2w2", 1.0, "")),
            ("k9e9", leaf("k0t0", 3.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        let unit = |t: &str| p.unit_of(&id(t));
        assert_eq!(unit("k1w1"), Some(id("k1w1")), "a unit is its own");
        assert_eq!(unit("k1s1"), Some(id("k1w1")));
        assert_eq!(unit("k1e1"), Some(id("k1w1")));
        assert_eq!(unit("k2e1"), Some(id("k2w2")));
        assert_eq!(unit("k0t0"), None, "above units");
        assert_eq!(unit("k2g2"), None, "above units");
        assert_eq!(
            unit("k9e9"),
            None,
            "a leaf under no unit, with units beside it"
        );
        assert_eq!(unit("zzzz"), None);
    }

    #[test]
    fn a_task_whose_parent_is_missing_is_under_could_not_be_placed_with_one_problem_and_what_hangs_on_it_hangs_there()
     {
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1e1", leaf("k0t0", 1.0, "")),
            ("k5x5", task(Some("k9z9"), 1.0, "")),
            ("k5e1", leaf("k5x5", 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert_eq!(p.problems[0].task, Some(id("k5x5")));
        assert!(
            p.problems[0].why.contains("k9z9") && p.problems[0].why.contains("could not be placed"),
            "{}",
            p.problems[0]
        );
        assert_eq!(p.roots(), ids(&["k0t0"]));
        assert_eq!(p.unplaced(), ids(&["k5x5"]));
        assert_eq!(p.children(&id("k5x5")), ids(&["k5e1"]));
        assert_eq!(p.root_of(&id("k5e1")), id("k5x5"));
        assert_eq!(p.number(&id("k5x5")), None);
        assert_eq!(p.number(&id("k5e1")), None);
        assert_eq!(p.depth_first(), ids(&["k0t0", "k1e1", "k5x5", "k5e1"]));
        assert_eq!(p.leaf_ids(), ids(&["k1e1", "k5e1"]));
        assert_eq!(p.parent(&id("k5x5")), None);
    }

    #[test]
    fn two_tasks_that_name_each_other_as_parent_are_one_problem_and_both_are_placed_at_the_top() {
        let files = [
            ("k1a1", task(Some("k2b2"), 1.0, "")),
            ("k2b2", task(Some("k1a1"), 2.0, "")),
            ("k3c3", leaf("k2b2", 1.0, "")),
            ("k4d4", task(Some("k4d4"), 3.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems.len(), 2, "{:?}", p.problems);
        assert!(
            p.problems
                .iter()
                .all(|p| p.why.contains("each other's parent")),
            "{:?}",
            p.problems
        );
        assert_eq!(p.roots(), ids(&["k1a1", "k2b2", "k4d4"]));
        assert_eq!(p.unplaced(), ids(&[]));
        assert_eq!(
            p.children(&id("k2b2")),
            ids(&["k3c3"]),
            "what hangs on one of them stays there"
        );
        assert_eq!(p.parent(&id("k1a1")), None);
        // a longer loop is one problem too, and a task under it is not part of it
        let files = [
            ("k1a1", task(Some("k3c3"), 1.0, "")),
            ("k2b2", task(Some("k1a1"), 1.0, "")),
            ("k3c3", task(Some("k2b2"), 1.0, "")),
            ("k4d4", leaf("k3c3", 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert_eq!(p.roots().len(), 3);
        assert_eq!(p.parent(&id("k4d4")), Some(&id("k3c3")));
    }

    #[test]
    fn a_task_with_children_and_touches_is_one_problem_and_its_touches_are_not_read() {
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1p1", leaf("k0t0", 1.0, "")),
            ("k1e1", leaf("k1p1", 1.0, "")),
            ("k2e2", leaf("k0t0", 2.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert_eq!(p.problems[0].task, Some(id("k1p1")));
        assert_eq!(p.touches(&id("k1p1")), &[]);
        assert_eq!(p.touches(&id("k1e1")).len(), 1);
        assert_eq!(p.touches(&id("k2e2")).len(), 1);
        // a draft that was split keeps its scope: `about` touches are no problem
        let scope = task(
            Some("k0t0"),
            1.0,
            "state = \"proposed\"\n[[touch]]\nrole = \"about\"\nnode = \"a.py::f\"\n",
        );
        let l = leaf("k1p1", 1.0, "");
        let t = task(None, 1.0, "");
        let p = plan(&[("k0t0", &t), ("k1p1", &scope), ("k1e1", &l)]);
        assert_eq!(p.problems, vec![]);
        assert_eq!(p.touches(&id("k1p1")).len(), 1);
    }

    #[test]
    fn a_parent_stores_only_draft_proposed_and_dropped_and_the_rest_of_what_it_says_is_ignored() {
        let mut result = Vec::new();
        for state in [
            "draft", "proposed", "todo", "doing", "review", "done", "dropped",
        ] {
            let top = task(None, 1.0, &format!("state = \"{state}\"\n"));
            let child = leaf("k0t0", 1.0, "");
            let p = plan(&[("k0t0", &top), ("k1e1", &child)]);
            result.push((state, p.state(&id("k0t0"))));
        }
        assert_eq!(
            result,
            [
                ("draft", Some(Stored::Draft)),
                ("proposed", Some(Stored::Proposed)),
                ("todo", None),
                ("doing", None),
                ("review", None),
                ("done", None),
                ("dropped", Some(Stored::Dropped)),
            ]
        );
        // a leaf keeps whatever it says
        let top = task(None, 1.0, "");
        let child = leaf("k0t0", 1.0, "");
        let p = plan(&[("k0t0", &top), ("k1e1", &child)]);
        assert_eq!(p.state(&id("k1e1")), Some(Stored::Todo));
        assert_eq!(p.state(&id("zzzz")), None);
    }

    #[test]
    fn a_work_task_with_no_children_and_no_write_is_a_draft_whatever_its_state_says() {
        for state in ["proposed", "todo", "doing", "review", "done"] {
            let top = task(None, 1.0, "");
            let bare = task(
                Some("k0t0"),
                1.0,
                &format!(
                    "state = \"{state}\"\n[[touch]]\nrole = \"reads\"\nnode = \"a.py::f\"\nwhy = \"to look at what it does\"\n"
                ),
            );
            let p = plan(&[("k0t0", &top), ("k1e1", &bare)]);
            assert_eq!(p.state(&id("k1e1")), Some(Stored::Draft), "{state}");
        }
        // a write is what makes it a leaf of work
        let top = task(None, 1.0, "");
        let written = leaf("k0t0", 1.0, "");
        assert_eq!(
            plan(&[("k0t0", &top), ("k1e1", &written)]).state(&id("k1e1")),
            Some(Stored::Todo)
        );
        // a touch the core found is not a write of its own
        let found = task(
            Some("k0t0"),
            1.0,
            "state = \"todo\"\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\nfound = true\n",
        );
        assert_eq!(
            plan(&[("k0t0", &top), ("k1e1", &found)]).state(&id("k1e1")),
            Some(Stored::Draft)
        );
        // only the type `work`: a question, a merge leaf, a ripple are not drafts
        for (kind, extra) in [
            ("no-code", "options = [\"a\", \"b\"]\n"),
            ("merge", "for = [\"f31\"]\n"),
        ] {
            let other = task(
                Some("k0t0"),
                1.0,
                &format!("type = \"{kind}\"\nstate = \"todo\"\n{extra}"),
            );
            let p = plan(&[("k0t0", &top), ("k1e1", &other)]);
            assert_eq!(p.state(&id("k1e1")), Some(Stored::Todo), "{kind}");
            assert_eq!(p.problems, vec![], "{kind}");
        }
        // a dropped one stays dropped
        let dropped = task(Some("k0t0"), 1.0, "state = \"dropped\"\n");
        assert_eq!(
            plan(&[("k0t0", &top), ("k1e1", &dropped)]).state(&id("k1e1")),
            Some(Stored::Dropped)
        );
    }

    fn ripple(of: &str, mode: &str, extra: &str) -> String {
        format!(
            "type = \"ripple\"\nof = \"{of}\"\nmode = \"{mode}\"\nwhy = \"everyone who calls it passes the order\"\n{extra}\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::g\"\ntie = \"caller\"\n"
        )
    }

    #[test]
    fn a_ripple_hangs_on_its_leaf_after_it_and_does_not_move_a_number() {
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1e1", leaf("k0t0", 1.0, "")),
            ("k1e2", leaf("k0t0", 2.0, "state = \"doing\"\n")),
            ("k1e3", leaf("k0t0", 3.0, "")),
            ("k9r1", ripple("k1e2", "after", "state = \"todo\"\n")),
            ("k9r2", ripple("k1e2", "with", "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems, vec![]);
        assert_eq!(
            p.children(&id("k0t0")),
            ids(&["k1e1", "k1e2", "k1e3"]),
            "a ripple is not a child"
        );
        assert_eq!(
            p.ripples(&id("k1e2")),
            ids(&["k9r2", "k9r1"]),
            "the one `with` first"
        );
        assert_eq!(p.parent(&id("k9r2")), Some(&id("k1e2")));
        assert_eq!(p.path_to(&id("k9r2")), ids(&["k0t0", "k1e2", "k9r2"]));
        assert_eq!(p.root_of(&id("k9r1")), id("k0t0"));
        assert_eq!(
            numbers(&p),
            pairs(&[
                ("k0t0", None),
                ("k1e1", Some("1")),
                ("k1e2", Some("2")),
                ("k9r2", Some("2↳")),
                ("k9r1", Some("2↳")),
                ("k1e3", Some("3"))
            ])
        );
        assert_eq!(
            p.leaf_ids(),
            ids(&["k1e1", "k1e2", "k1e3"]),
            "a ripple is not a leaf"
        );
        // `with`: its leaf's state. `after`: its own
        assert_eq!(p.state(&id("k9r2")), Some(Stored::Doing));
        assert_eq!(p.state(&id("k9r1")), Some(Stored::Todo));
        assert_eq!(p.unit_of(&id("k9r2")), Some(id("k0t0")));
    }

    #[test]
    fn a_ripple_whose_of_names_no_leaf_is_placed_under_could_not_be_placed() {
        let top = task(None, 1.0, "");
        let parent = task(Some("k0t0"), 1.0, "");
        let child = leaf("k1p1", 1.0, "");
        let cases = [
            ("a leaf that is not there", ripple("k7z7", "with", "")),
            ("a task that has children", ripple("k1p1", "with", "")),
            ("another ripple", ripple("k9r1", "with", "")),
        ];
        for (what, text) in cases {
            let first = ripple("k1e1", "with", "");
            let p = plan(&[
                ("k0t0", &top),
                ("k1p1", &parent),
                ("k1e1", &child),
                ("k9r1", &first),
                ("k9r2", &text),
            ]);
            let broken = id("k9r2");
            assert!(p.unplaced().contains(&broken), "{what}: {:?}", p.unplaced());
            assert!(
                p.problems.iter().any(
                    |x| x.task == Some(broken.clone()) && x.why.contains("could not be placed")
                ),
                "{what}: {:?}",
                p.problems
            );
            assert_eq!(p.number(&broken), None);
            assert_eq!(p.parent(&broken), None);
            assert!(p.depth_first().contains(&broken), "{what}");
        }
        // a ripple with no `of` at all
        let loose = "type = \"ripple\"\nmode = \"with\"\nwhy = \"x\"\n";
        let p = plan(&[("k0t0", &top), ("k9r2", loose)]);
        assert_eq!(p.unplaced(), ids(&["k9r2"]));
        assert_eq!(p.problems.len(), 2, "{:?}", p.problems);
        // a task whose parent is a ripple
        let first = ripple("k1e1", "with", "");
        let under = task(Some("k9r1"), 1.0, "");
        let p = plan(&[
            ("k0t0", &top),
            ("k1p1", &parent),
            ("k1e1", &child),
            ("k9r1", &first),
            ("k5w5", &under),
        ]);
        assert_eq!(p.unplaced(), ids(&["k5w5"]));
    }

    #[test]
    fn an_id_in_the_file_that_is_not_the_folders_is_one_problem_and_the_folder_wins() {
        let top = task(None, 1.0, "");
        let liar = format!("id = \"k9z9\"\n{}", leaf("k0t0", 1.0, ""));
        let p = plan(&[("k0t0", &top), ("k1e1", &liar)]);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert_eq!(p.problems[0].task, Some(id("k1e1")));
        assert!(
            p.problems[0].why.contains("k9z9") && p.problems[0].why.contains("folder"),
            "{}",
            p.problems[0]
        );
        assert!(p.task(&id("k1e1")).is_some());
        assert!(p.task(&id("k9z9")).is_none());
        assert_eq!(p.children(&id("k0t0")), ids(&["k1e1"]));
        // the same id is no problem; neither is none
        let same = format!("id = \"k1e1\"\n{}", leaf("k0t0", 1.0, ""));
        assert_eq!(plan(&[("k0t0", &top), ("k1e1", &same)]).problems, vec![]);
    }

    #[test]
    fn what_was_wrong_in_a_file_is_a_problem_of_that_task_and_the_rest_of_the_plan_is_there() {
        let top = task(None, 1.0, "");
        let bad = task(
            Some("k0t0"),
            1.0,
            "state = \"todo\"\n[[touch]]\nrole = \"teleports\"\nnode = \"a.py::f\"\n",
        );
        let good = leaf("k0t0", 2.0, "");
        let p = plan(&[("k0t0", &top), ("k1e1", &bad), ("k1e2", &good)]);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert_eq!(p.problems[0].task, Some(id("k1e1")));
        assert_eq!(p.children(&id("k0t0")), ids(&["k1e1", "k1e2"]));
        assert_eq!(p.problems[0].to_string().split(':').next(), Some("k1e1"));
    }

    #[test]
    fn two_files_for_one_id_are_one_problem_and_the_first_is_read() {
        let a = task(None, 1.0, "title = \"first\"\n");
        let b = task(None, 1.0, "title = \"second\"\n");
        let p = plan(&[("k0t0", &a), ("k0t0", &b)]);
        assert_eq!(p.problems.len(), 1);
        assert_eq!(p.task(&id("k0t0")).unwrap().file.title, "first");
    }

    #[test]
    fn the_label_is_the_key_when_there_is_one_and_the_number_when_there_is_not() {
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1e1", leaf("k0t0", 1.0, "key = \"TK17a\"\n")),
            ("k1e2", leaf("k0t0", 2.0, "")),
            ("k5x5", task(Some("k9z9"), 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.label(&id("k1e1")), "TK17a");
        assert_eq!(p.label(&id("k1e2")), "2");
        assert_eq!(p.label(&id("k0t0")), "k0t0", "a top has no number: the id");
        assert_eq!(p.label(&id("k5x5")), "k5x5", "no number: the id");
        assert_eq!(p.label(&id("zzzz")), "zzzz");
    }

    #[test]
    fn two_tasks_with_one_key_in_a_unit_are_one_problem_and_in_two_units_none() {
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1w1", task(Some("k0t0"), 1.0, "unit = true\n")),
            ("k2w2", task(Some("k0t0"), 2.0, "unit = true\n")),
            ("k1e1", leaf("k1w1", 1.0, "key = \"TK1\"\n")),
            ("k1e2", leaf("k1w1", 2.0, "key = \"TK1\"\n")),
            ("k1e3", leaf("k1w1", 3.0, "key = \"TK2\"\n")),
            ("k2e1", leaf("k2w2", 1.0, "key = \"TK1\"\n")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert!(
            p.problems[0].why.contains("TK1")
                && p.problems[0].why.contains("k1e1")
                && p.problems[0].why.contains("k1e2"),
            "{}",
            p.problems[0]
        );
        assert!(!p.problems[0].why.contains("k2e1"));
        // three tasks with one key are still one problem
        let more = leaf("k1w1", 4.0, "key = \"TK1\"\n");
        let mut with_more = files.to_vec();
        with_more.push(("k1e4", more));
        let refs: Vec<(&str, &str)> = with_more.iter().map(|(i, t)| (*i, t.as_str())).collect();
        assert_eq!(plan(&refs).problems.len(), 1);
        // with no unit mark, a top is the unit: its tasks share the keys of it
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1e1", leaf("k0t0", 1.0, "key = \"A\"\n")),
            ("k1e2", leaf("k0t0", 2.0, "key = \"A\"\n")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        assert_eq!(plan(&refs).problems.len(), 1);
    }

    #[test]
    fn a_no_code_leaf_with_a_write_is_one_problem() {
        let top = task(None, 1.0, "");
        let bad = task(
            Some("k0t0"),
            1.0,
            "type = \"no-code\"\nstate = \"todo\"\noptions = [\"a\"]\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\nwhy = \"says what it does to this node\"\n",
        );
        let ok = task(
            Some("k0t0"),
            2.0,
            "type = \"no-code\"\nstate = \"todo\"\n[[touch]]\nrole = \"reads\"\nnode = \"a.py::f\"\nwhy = \"to see what it does\"\n",
        );
        let p = plan(&[("k0t0", &top), ("k1e1", &bad), ("k1e2", &ok)]);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert_eq!(p.problems[0].task, Some(id("k1e1")));
    }

    #[test]
    fn a_unit_inside_a_unit_is_one_problem_for_the_inner_one() {
        let files = [
            ("k0t0", task(None, 1.0, "unit = true\n")),
            ("k1w1", task(Some("k0t0"), 1.0, "unit = true\n")),
            ("k2w2", task(Some("k1w1"), 1.0, "unit = true\n")),
            ("k2e1", leaf("k2w2", 1.0, "")),
            ("k3w3", task(Some("k0t0"), 2.0, "")),
            ("k3e1", leaf("k3w3", 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        let inner: Vec<_> = p.problems.iter().map(|x| x.task.clone().unwrap()).collect();
        assert_eq!(inner, ids(&["k1w1", "k2w2"]), "{:?}", p.problems);
        // units side by side, and one under a task that is not one: none
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1w1", task(Some("k0t0"), 1.0, "unit = true\n")),
            ("k2g2", task(Some("k0t0"), 2.0, "")),
            ("k2w2", task(Some("k2g2"), 1.0, "unit = true\n")),
            ("k1e1", leaf("k1w1", 1.0, "")),
            ("k2e1", leaf("k2w2", 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        assert_eq!(plan(&refs).problems, vec![]);
    }

    #[test]
    fn a_step_whose_subtasks_are_not_all_leaves_is_one_problem() {
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1s1", task(Some("k0t0"), 1.0, "step = true\n")),
            ("k1e1", leaf("k1s1", 1.0, "")),
            ("k1g2", task(Some("k1s1"), 2.0, "")),
            ("k1e3", leaf("k1g2", 1.0, "")),
            ("k2s2", task(Some("k0t0"), 2.0, "step = true\n")),
            ("k2e1", leaf("k2s2", 1.0, "")),
            ("k2e2", leaf("k2s2", 2.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert_eq!(p.problems[0].task, Some(id("k1s1")));
    }

    #[test]
    fn a_from_that_names_no_task_is_one_problem() {
        let top = task(None, 1.0, "");
        let reads = task(
            Some("k0t0"),
            1.0,
            "state = \"todo\"\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\nwhy = \"says what it does to this node\"\n\n[[touch]]\nrole = \"reads\"\nnode = \"b.py::g\"\nwhy = \"to look the code up\"\nfrom = \"k3d8\"\n",
        );
        let p = plan(&[("k0t0", &top), ("k1e1", &reads)]);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert!(p.problems[0].why.contains("k3d8"));
        let giver = leaf("k0t0", 2.0, "");
        assert_eq!(
            plan(&[("k0t0", &top), ("k1e1", &reads), ("k3d8", &giver)]).problems,
            vec![]
        );
    }

    #[test]
    fn nothing_in_a_plan_is_nothing() {
        let p = fold(Vec::new());
        assert!(p.is_empty());
        assert_eq!(
            (
                p.roots(),
                p.unplaced(),
                p.depth_first(),
                p.leaf_ids(),
                p.problems.len()
            ),
            (&[][..], &[][..], vec![], vec![], 0)
        );
    }

    #[test]
    fn a_state_of_nan_or_a_place_of_nan_does_not_panic_the_sort() {
        let top = task(None, 1.0, "");
        let a = "parent = \"k0t0\"\nplace = nan\nstate = \"todo\"\n";
        let b = leaf("k0t0", 1.0, "");
        let p = plan(&[("k0t0", &top), ("k1a1", a), ("k2b2", &b)]);
        assert_eq!(p.children(&id("k0t0")).len(), 2);
    }
}
