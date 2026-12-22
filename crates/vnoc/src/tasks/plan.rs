//! The fold: many `task.toml` in, one tree out (`docs/29-tasks/build/03-phase-1-files-and-commands.md` TK1, `model/00-one-rule.md` §4, `model/01` §2).
//! Pure: it is given the files that were read, with the id each folder has, and never reads one.
//!
//! The tree is built in memory from each task's `parent`. The children are in the order of their `place`; the numbers (`2.3`) are computed from the
//! places and are never stored. What cannot be placed is not lost: a task whose parent is not in the plan is in
//! [`Plan::unplaced`] with one [`Problem`] each, and what hangs under it hangs there (*a task that could not be read*, `storage/02` §7). A loop of
//! parents is one problem and its tasks are placed at the top.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use super::id::TaskId;
use super::kinds::Kinds;
use super::when::Settings;
use super::task::{Claim, Role, Stored, TaskFile, Touch};
use super::told;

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
    number: Option<String>,
    state: Option<Stored>,
    touches_ignored: bool,
}

/// What a text typed where an id is asked names ([`Plan::typed`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typed {
    /// the task with exactly this id
    Id(TaskId),
    /// the number of this task, and no task's id: it is refused, with the id
    Number(TaskId),
    /// the tasks whose id starts so: one is that task, several are ambiguous, none is no task
    Starts(Vec<TaskId>),
}

/// The plan: every task that was given, in a tree.
#[derive(Debug, Clone)]
pub struct Plan {
    nodes: BTreeMap<TaskId, Node>,
    roots: Vec<TaskId>,
    unplaced: Vec<TaskId>,
    pub problems: Vec<Problem>,
    /// the kinds of the project (`.vnoc/vnoc.toml`), which the walk reads a task's `kind` through; none for a plan made with no project (`Plan::with_kinds`)
    pub kinds: Arc<Kinds>,
    /// what the project's and this clone's files of settings say of tasks (`[tasks] children`), which the walk reads under a task's own lines; built in for a plan made with no project
    pub settings: Arc<Settings>,
}

/// The order of siblings: by place, and by id between two that have the same.
fn sort_by_place(ids: &mut [TaskId], nodes: &BTreeMap<TaskId, Node>) {
    let place = |id: &TaskId| nodes[id].file.place.unwrap_or(f64::MAX);
    ids.sort_by(|a, b| place(a).total_cmp(&place(b)).then_with(|| a.cmp(b)));
}

/// Builds the plan from the files of the tasks, each with the id of its folder. The folder's name is the id: a file whose `id` says another is read
/// as the folder says, with one problem. Never fails.
pub fn fold(files: Vec<(TaskId, TaskFile)>) -> Plan {
    fold_with(files, Arc::new(Kinds::none()))
}

/// [`fold`] in a project that has these kinds: what `kind = "research"` brings (`no-code`) is part of what a task is, and of the state it is shown in.
pub fn fold_with(files: Vec<(TaskId, TaskFile)>, kinds: Arc<Kinds>) -> Plan {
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

    // where each task hangs: `Some(parent)`, or `None` for a top. A parent that is not there cannot place it
    let mut link: BTreeMap<TaskId, Option<TaskId>> = BTreeMap::new();
    let mut unplaced: BTreeSet<TaskId> = BTreeSet::new();
    for id in &ids {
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

    // the order: places for the children and the tops
    for id in &ids {
        let mut children = std::mem::take(&mut nodes.get_mut(id).expect("a task").children);
        sort_by_place(&mut children, &nodes);
        nodes.get_mut(id).expect("a task").children = children;
    }
    sort_by_place(&mut roots, &nodes);

    let mut plan = Plan {
        nodes,
        roots,
        unplaced: unplaced.into_iter().collect(),
        problems,
        kinds,
        settings: Arc::new(Settings::none()),
    };
    plan.compute();
    plan
}

impl Plan {
    /// The same plan in a project and a clone whose files of settings say this.
    pub fn with_settings(mut self, settings: Arc<Settings>) -> Plan {
        self.settings = settings;
        self
    }

    /// Everything that is computed from the tree and never stored: the numbers, the states, and the rules of the marks.
    fn compute(&mut self) {
        self.number_the_tree();
        self.set_states();
        self.check_the_tasks();
    }

    /// The tree is numbered from the tasks under each top: **a top has no number**, whether it has tasks under it or is a leaf; the tasks under it are
    /// 1, 2, … by place, and under them 2.1, 2.2, … Two tops each number their own tasks from 1 (`model/07` §4.6).
    /// A number is its place among its siblings counted from 1, whatever a place is: no task is `0`.
    fn number_the_tree(&mut self) {
        for root in self.roots.clone() {
            self.number_children(&root, None);
        }
    }

    /// The children of `parent`, numbered `{prefix}.{n}` (`{n}` alone for the tasks under a top).
    fn number_children(&mut self, parent: &TaskId, prefix: Option<&str>) {
        let children = self.nodes[parent].children.clone();
        for (i, child) in children.iter().enumerate() {
            let n = i + 1;
            let number = match prefix {
                Some(prefix) => format!("{prefix}.{n}"),
                None => n.to_string(),
            };
            self.number_under(child, number);
        }
    }

    fn number_under(&mut self, id: &TaskId, number: String) {
        self.nodes.get_mut(id).expect("a task").number = Some(number.clone());
        self.number_children(id, Some(&number));
    }

    fn set_states(&mut self) {
        let ids: Vec<TaskId> = self.nodes.keys().cloned().collect();
        for id in &ids {
            let node = &self.nodes[id];
            let stored = node.file.state;
            let state = if !node.children.is_empty() {
                // a parent stores `draft`, `proposed` and `dropped`: its other states are its children's, added up
                stored.filter(|s| matches!(s, Stored::Draft | Stored::Proposed | Stored::Dropped))
            } else if !node.file.has_write()
                && stored != Some(Stored::Dropped)
                && !told::is_no_code(self, id)
            {
                // a task with no children, no write and no `no-code` (its own, or the nearest above it) is a draft, whatever its state says
                Some(Stored::Draft)
            } else {
                stored
            };
            self.nodes.get_mut(id).expect("a task").state = state;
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
            if file.has_write()
                && let Some(held) = told::no_code(self, &id).filter(|h| h.value)
            {
                problem(
                    &id,
                    match held.from {
                        Some(above) => format!(
                            "has a write under {}, which is `no-code`: nothing under it writes code (put the task under another task, or write `no-code = false` on it)",
                            self.label(&above)
                        ),
                        None => "is `no-code` and has a write: a task that writes no code has no write (take the write out, or write `no-code = false`)".to_string(),
                    },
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
                keys.entry((self.work_of(&id), key.clone()))
                    .or_default()
                    .push(id.clone());
            }
        }
        for ((_, key), tasks) in keys.into_iter().filter(|(_, tasks)| tasks.len() > 1) {
            let names: Vec<String> = tasks.iter().map(|t| format!("`{t}`")).collect();
            problem(
                &tasks[0],
                format!(
                    "the `key` `{key}` is used by {} in one plan: a key is unique in its plan (the task under the top that holds it)",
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

    /// Every task, in the order of the tree: the tops, then what could not be placed, each task before what is under it.
    pub fn depth_first(&self) -> Vec<TaskId> {
        fn walk(plan: &Plan, id: &TaskId, out: &mut Vec<TaskId>) {
            out.push(id.clone());
            let node = &plan.nodes[id];
            for child in &node.children {
                walk(plan, child, out);
            }
        }
        let mut out = Vec::new();
        for id in self.roots.iter().chain(&self.unplaced) {
            walk(self, id, &mut out);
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

    /// What could not be placed (*could not be placed*): the tasks whose parent is not in the plan. What
    /// hangs under one is in [`Plan::children`] of it.
    pub fn unplaced(&self) -> &[TaskId] {
        &self.unplaced
    }

    /// The subtasks of a task, in the order of their places.
    pub fn children(&self, id: &TaskId) -> &[TaskId] {
        self.nodes.get(id).map_or(&[], |n| &n.children)
    }

    /// What a task hangs under: its parent. `None` for a top and for what could not be placed.
    pub fn parent(&self, id: &TaskId) -> Option<&TaskId> {
        self.nodes.get(id)?.parent.as_ref()
    }

    /// **What a text typed where a command takes an id names.** One rule for every such place (`--to`, `--under`, `--on` and the rest too): the exact id wins; then a
    /// text that is the number of a task names no task, since numbers move when the plan does; then it is the start of an id.
    pub fn typed(&self, text: &str) -> Typed {
        let text = text.trim();
        let ids = self.depth_first();
        if let Some(exact) = ids.iter().find(|i| i.as_str() == text) {
            return Typed::Id(exact.clone());
        }
        if let Some(numbered) = ids.iter().find(|i| self.number(i) == Some(text)) {
            return Typed::Number(numbered.clone());
        }
        Typed::Starts(
            ids.into_iter()
                .filter(|i| !text.is_empty() && i.as_str().starts_with(text))
                .collect(),
        )
    }

    /// The tasks `name` holds, the claim being on them, in the order of the tree. What is under them is not listed.
    pub fn held_by(&self, name: &str) -> Vec<TaskId> {
        self.depth_first()
            .into_iter()
            .filter(|id| {
                self.nodes[id]
                    .file
                    .claim
                    .as_ref()
                    .is_some_and(|c| c.who == name)
            })
            .collect()
    }

    /// The claim that holds `task`: the one on it, else on the nearest task above it, with the task it is on. `None`: nobody holds it.
    pub fn holder_of(&self, task: &TaskId) -> Option<(TaskId, &Claim)> {
        self.path_to(task)
            .into_iter()
            .rev()
            .find_map(|id| self.nodes[&id].file.claim.as_ref().map(|c| (id, c)))
    }

    /// The names that hold a claim, one entry for each claim: what a new session's name may not be (`tasks::who`).
    pub fn holders(&self) -> Vec<&str> {
        self.nodes
            .values()
            .filter_map(|n| n.file.claim.as_ref())
            .map(|c| c.who.as_str())
            .collect()
    }

    /// The leaves: tasks with no subtasks, in the order of the tree. A draft is one.
    pub fn leaf_ids(&self) -> Vec<TaskId> {
        self.depth_first()
            .into_iter()
            .filter(|id| self.nodes[id].children.is_empty())
            .collect()
    }

    /// The top of the tree a task is in (itself, for a top). For a task that could not be placed: the top of what hangs there.
    pub fn root_of(&self, id: &TaskId) -> TaskId {
        self.path_to(id)
            .into_iter()
            .next()
            .unwrap_or_else(|| id.clone())
    }

    /// From the top down to the task, both included. Empty for an id that is not in the plan.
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

    /// The number: `2.3`, from the places. None for a top (the tasks under it are 1, 2, …), and for what could not be placed.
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
    /// write, of the type `work`, is a draft.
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

    /// The top of the tree: the one task with no parent, when the plan has just one and it has tasks under it. With several tops (separate plans, side by side), or one that
    /// is a leaf, there is none, and the level under the project is each of them ([`Plan::level`]).
    pub fn top(&self) -> Option<&TaskId> {
        match self.roots.as_slice() {
            [only] if !self.children(only).is_empty() => Some(only),
            _ => None,
        }
    }

    /// The task one level under the top that holds `id`, or `id` itself when it is that task; with no top task (several tops, or a lone leaf), the top that holds it.
    /// What the words of a plan name: *Add likes*, when the task is *Store likes* under it.
    pub fn work_of(&self, id: &TaskId) -> Option<TaskId> {
        let path = self.path_to(id);
        match (self.top(), path.as_slice()) {
            (Some(top), [first, second, ..]) if first == top => Some(second.clone()),
            (_, [first, ..]) => Some(first.clone()),
            _ => None,
        }
    }

    /// The tasks a view shows one level under `focus`: its children. At the top, with no focus: the top task's children, or every top when the plan has several.
    pub fn level(&self, focus: Option<&TaskId>) -> Vec<TaskId> {
        match focus.or_else(|| self.top()) {
            Some(task) => self.children(task).to_vec(),
            None => self.roots.clone(),
        }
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

    /// A number is no id, and a start of an id still is when it is no task's number: the ids here begin with digits, as a real one may.
    #[test]
    fn a_text_typed_as_an_id_is_the_exact_id_then_a_number_that_is_refused_then_the_start_of_an_id() {
        let file = |text: &str| TaskFile::parse(text).unwrap();
        let top = TaskId::parse("9999").unwrap();
        let first = TaskId::parse("x1aa").unwrap();
        let second = TaskId::parse("14rn").unwrap();
        let child = |place: u32| file(&format!("parent = \"9999\"\nplace = {place}.0\ntitle = \"a\"\n"));
        let plan = fold_with(
            vec![
                (top.clone(), file("title = \"top\"\n")),
                (first.clone(), child(1)),
                (second.clone(), child(2)),
            ],
            Arc::new(Kinds::none()),
        );
        // `1` is the number of the first, and the start of the second's id: it is neither taken for the second nor for anything
        assert_eq!(plan.typed("1"), Typed::Number(first.clone()));
        assert_eq!(plan.typed(" 2 "), Typed::Number(second.clone()));
        assert_eq!(plan.typed("14rn"), Typed::Id(second.clone()));
        assert_eq!(plan.typed("14"), Typed::Starts(vec![second]));
        assert_eq!(plan.typed("9"), Typed::Starts(vec![top]));
        assert_eq!(plan.typed("7.7"), Typed::Starts(Vec::new()));
        assert_eq!(plan.typed(""), Typed::Starts(Vec::new()));
    }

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
            &format!("{state}{rest}\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\n"),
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
        // a project top, above two tasks: it has no number; the tasks are 1 and 2, their leaves 1.1, 1.2 …
        let files = [
            ("k0t0", task(None, 1.0, "title = \"Miniblog\"\n")),
            ("k1w1", task(Some("k0t0"), 1.0, "")),
            ("k2w2", task(Some("k0t0"), 2.0, "")),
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
        // the Minicart plan: two tops. Each top has no number; each numbers its own tasks from 1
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
                    "state = \"todo\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\n",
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
        assert_eq!(p.top(), None, "several tops: the plan has no top task");
        assert_eq!(
            p.level(None),
            ids(&["k1a1", "k2b2", "k3m3"]),
            "each top is a task of the level"
        );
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

    /// Numbers start at 1 everywhere: a first child at place 0, or below it, is `1` like any first child.
    #[test]
    fn a_first_child_is_1_whatever_its_place_is() {
        let files = [
            ("k0t0", task(None, 1.0, "title = \"Miniblog\"\n")),
            ("k1w1", task(Some("k0t0"), 0.0, "")),
            ("k1e1", leaf("k1w1", 0.0, "")),
            ("k1e2", leaf("k1w1", 1.0, "")),
            ("k2w2", task(Some("k0t0"), 1.0, "")),
            ("k2e1", leaf("k2w2", 0.5, "")),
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
                ("k2w2", Some("2")),
                ("k2e1", Some("2.1")),
            ])
        );
    }

    #[test]
    fn no_number_ends_in_0_whatever_the_places_are() {
        // children at 0, at 0 twice, and below 0: each is its place among its siblings, from 1
        let files = [
            ("k0t0", task(None, 1.0, "title = \"top\"\n")),
            ("k1a1", leaf("k0t0", -1.0, "")),
            ("k1a2", leaf("k0t0", 0.0, "")),
            ("k1a3", leaf("k0t0", 0.0, "")),
            ("k1a4", leaf("k0t0", 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        assert_eq!(
            numbers(&plan(&refs)),
            pairs(&[
                ("k0t0", None),
                ("k1a1", Some("1")),
                ("k1a2", Some("2")),
                ("k1a3", Some("3")),
                ("k1a4", Some("4"))
            ])
        );
    }

    #[test]
    fn the_top_is_the_one_task_with_tasks_under_it_and_the_level_is_what_is_one_under_the_focus() {
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1w1", task(Some("k0t0"), 1.0, "")),
            ("k1e1", leaf("k1w1", 1.0, "")),
            ("k2w2", task(Some("k0t0"), 2.0, "")),
            ("k2e1", leaf("k2w2", 1.0, "")),
            ("k9e9", leaf("k0t0", 3.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let p = plan(&refs);
        assert_eq!(p.top(), Some(&id("k0t0")));
        assert_eq!(
            p.level(None),
            ids(&["k1w1", "k2w2", "k9e9"]),
            "at the top: the top task's children, a leaf among them"
        );
        assert_eq!(p.level(Some(&id("k1w1"))), ids(&["k1e1"]));
        assert_eq!(p.level(Some(&id("k9e9"))), ids(&[]));
        // the task one level under the top that holds a task: what a plan's words name
        assert_eq!(p.work_of(&id("k1e1")), Some(id("k1w1")));
        assert_eq!(p.work_of(&id("k1w1")), Some(id("k1w1")));
        assert_eq!(p.work_of(&id("k9e9")), Some(id("k9e9")));
        assert_eq!(
            p.work_of(&id("k0t0")),
            Some(id("k0t0")),
            "the top has none above it"
        );
        // a plan of one task alone has no top: the level is that task
        let alone = task(
            None,
            1.0,
            "state = \"todo\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\n",
        );
        let p = plan(&[("k0t0", &alone)]);
        assert_eq!(p.top(), None);
        assert_eq!(p.level(None), ids(&["k0t0"]));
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
        // `no-code`, its own or the nearest above it: a question, a piece of research and a thing done by hand are not drafts
        for (name, extra) in [
            ("a question", "no-code = true\noptions = [\"a\", \"b\"]\n"),
            ("research", "no-code = true\n"),
            ("by hand", "no-code = true\nassigned = \"you\"\n"),
        ] {
            let other = task(Some("k0t0"), 1.0, &format!("state = \"todo\"\n{extra}"));
            let p = plan(&[("k0t0", &top), ("k1e1", &other)]);
            assert_eq!(p.state(&id("k1e1")), Some(Stored::Todo), "{name}");
            assert_eq!(p.problems, vec![], "{name}");
        }
        // a leaf with no write under a task that is `no-code` is one too; `no-code = false` under it is a draft again
        let research = task(Some("k0t0"), 1.0, "no-code = true\n");
        let under = task(Some("k1e1"), 1.0, "state = \"todo\"\n");
        let writes = task(Some("k1e1"), 2.0, "state = \"todo\"\nno-code = false\n");
        let p = plan(&[
            ("k0t0", &top),
            ("k1e1", &research),
            ("k1f1", &under),
            ("k1f2", &writes),
        ]);
        assert_eq!(p.state(&id("k1f1")), Some(Stored::Todo));
        assert_eq!(p.state(&id("k1f2")), Some(Stored::Draft));
        // an idea: no write, and neither line
        let idea = task(Some("k0t0"), 1.0, "state = \"todo\"\n");
        let p = plan(&[("k0t0", &top), ("k1e1", &idea)]);
        assert_eq!(p.state(&id("k1e1")), Some(Stored::Draft));
        // a dropped one stays dropped
        let dropped = task(Some("k0t0"), 1.0, "state = \"dropped\"\n");
        assert_eq!(
            plan(&[("k0t0", &top), ("k1e1", &dropped)]).state(&id("k1e1")),
            Some(Stored::Dropped)
        );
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
    fn two_tasks_with_one_key_in_a_plan_are_one_problem_and_in_two_plans_none() {
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1w1", task(Some("k0t0"), 1.0, "")),
            ("k2w2", task(Some("k0t0"), 2.0, "")),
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
        // two tasks directly under the top are two plans: the same key is no problem. Under a top that is alone with no top above it, its tasks are one plan
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1e1", leaf("k0t0", 1.0, "key = \"A\"\n")),
            ("k1e2", leaf("k0t0", 2.0, "key = \"A\"\n")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        assert_eq!(plan(&refs).problems.len(), 0);
    }

    #[test]
    fn a_write_under_a_no_code_task_is_one_problem_and_a_read_is_none() {
        let top = task(None, 1.0, "");
        let bad = task(
            Some("k0t0"),
            1.0,
            "no-code = true\nstate = \"todo\"\noptions = [\"a\"]\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\n",
        );
        let ok = task(
            Some("k0t0"),
            2.0,
            "no-code = true\nstate = \"todo\"\n[[touch]]\nrole = \"reads\"\nnode = \"a.py::f\"\nwhy = \"to see what it does\"\n",
        );
        let p = plan(&[("k0t0", &top), ("k1e1", &bad), ("k1e2", &ok)]);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert_eq!(p.problems[0].task, Some(id("k1e1")));
        // from above: the same one problem, and it says where
        let research = task(Some("k0t0"), 3.0, "no-code = true\n");
        let below = leaf("k1e3", 1.0, "");
        let p = plan(&[("k0t0", &top), ("k1e3", &research), ("k1e4", &below)]);
        assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
        assert!(
            p.problems[0].why.contains("which is `no-code`"),
            "{}",
            p.problems[0].why
        );
    }

    #[test]
    fn a_task_nests_in_a_task_to_any_depth_and_a_word_this_version_does_not_know_is_no_problem() {
        // one task in another, and in another: nothing in a plan says how deep, and a stored file with keys of a version before is read like any file with an unknown key
        let files = [
            ("k0t0", task(None, 1.0, "")),
            ("k1w1", task(Some("k0t0"), 1.0, "")),
            ("k2w2", task(Some("k1w1"), 1.0, "")),
            ("k3w3", task(Some("k2w2"), 1.0, "")),
            ("k3e1", leaf("k3w3", 1.0, "")),
            ("k4w4", task(Some("k0t0"), 2.0, "words = true\n")),
            ("k4e1", leaf("k4w4", 1.0, "")),
        ];
        let refs: Vec<(&str, &str)> = files.iter().map(|(i, t)| (*i, t.as_str())).collect();
        assert_eq!(plan(&refs).problems, vec![]);
    }

    #[test]
    fn a_from_that_names_no_task_is_one_problem() {
        let top = task(None, 1.0, "");
        let reads = task(
            Some("k0t0"),
            1.0,
            "state = \"todo\"\n[[touch]]\nrole = \"changes\"\nnode = \"a.py::f\"\n\n[[touch]]\nrole = \"reads\"\nnode = \"b.py::g\"\nwhy = \"to look the code up\"\nfrom = \"k3d8\"\n",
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

    #[test]
    fn who_holds_a_task_is_the_claim_on_it_or_on_the_nearest_task_above_it() {
        let claim = |who: &str| format!("state = \"todo\"\n[claim]\nwho = \"{who}\"\n");
        // a top, a part under it, two leaves; a second top
        let rows = |top: &str, part: &str, one: &str| {
            plan(&[
                ("aaaa", &task(None, 1.0, top)),
                ("bbbb", &task(Some("aaaa"), 1.0, part)),
                ("cccc", &leaf("bbbb", 1.0, one)),
                ("dddd", &leaf("bbbb", 2.0, "")),
                ("eeee", &task(None, 2.0, "")),
            ])
        };
        let on = |p: &Plan, t: &str| {
            p.holder_of(&id(t))
                .map(|(at, c)| (at.to_string(), c.who.clone()))
        };
        let held = |at: &str, who: &str| Some((at.to_string(), who.to_string()));

        // on the leaf
        let p = rows("", "", &claim("claude-A"));
        assert_eq!(on(&p, "cccc"), held("cccc", "claude-A"));
        assert_eq!((on(&p, "dddd"), on(&p, "bbbb")), (None, None));
        assert_eq!(p.held_by("claude-A"), ids(&["cccc"]));
        assert_eq!(p.holders(), ["claude-A"]);

        // on its parent: the claim is on the parent only, and holds what is under it
        let p = rows("", &claim("claude-A"), "");
        assert_eq!(on(&p, "cccc"), held("bbbb", "claude-A"));
        assert_eq!(on(&p, "bbbb"), held("bbbb", "claude-A"));
        assert_eq!(on(&p, "aaaa"), None);
        assert_eq!(p.held_by("claude-A"), ids(&["bbbb"]));

        // on the top
        let p = rows(&claim("claude-B"), "", "");
        assert_eq!(on(&p, "cccc"), held("aaaa", "claude-B"));
        assert_eq!(on(&p, "eeee"), None);
        assert_eq!(p.held_by("claude-B"), ids(&["aaaa"]));
        assert!(p.held_by("claude-A").is_empty());

        // none
        let p = rows("", "", "");
        assert_eq!(on(&p, "cccc"), None);
        assert!(p.held_by("claude-A").is_empty() && p.holders().is_empty());
    }
}
