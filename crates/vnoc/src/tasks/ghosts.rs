//! Ghosts as entries (`docs/29-tasks/model/02-ghosts-and-new-code.md` §4, `build/03` TK9): the ghost tree, read as a list of things a person or a search
//! can name, each with what a row says of it: its kind and name, its line (the description of the leaf that creates it), that leaf and its number, who has it,
//! whether it is *implied*, and the leaves that wait for it and read it.
//!
//! The list is in the order of **the ghosts' own tree**: a ghost whose parent is in the code comes first among its brothers by the plan's order (the first leaf
//! that creates it, or for an implied one the first that writes into it), each followed by what is under it. So whoever lays them under the code's tree puts
//! each after its parent's real children, in the plan's order (`screens/02` §7), and no consumer sorts.
//!
//! A ghost is never code: the entries are of what the plan makes and the code has not. A ghost whose address the code has is not an entry (the ghost tree
//! does not make it), and a dropped task makes none.
//!
//! The second half is what the plan puts **on the code** (`screens/02` §7, `build/05` TK25a), ready to draw: [`on_code`] is the ghosts placed under their parents and
//! the marks on real nodes (`▣ n` and its lines, `✎` `⊕` `−`, `+2 planned`), and [`task_nodes`] is the nodes one task lights on the canvas. Where a ghost stands, what
//! a mark counts and says, and which nodes a task lights are decided here and never by a page (P1).

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;

use super::address::{Address, Kind};
use super::brief;
use super::code::{Found, IndexCode, chain, inside};
use super::compute::{Computed, Shown, compute};
use super::ghost_tree::{GhostNode, Presence};
use super::id::TaskId;
use super::place::Place;
use super::plan::Plan;
use super::serve::mark_of;
use super::store::Store;
use super::task::{Role, Touch};
use crate::index::Index;
use crate::project::Project;

/// What the structure and the search say of a ghost's state, until a ghost is on a branch (TK13) or in an experiment (TK15).
pub const PLANNED: &str = "planned";

/// One ghost, as a row says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GhostEntry {
    pub address: Address,
    pub kind: Kind,
    /// the last piece: `count_likes`, `likes.py`, `store`; for a method `Like.count`
    pub name: String,
    /// the node it stands under: the code's or a ghost's. `None`: it stands under the opened folder
    pub parent: Option<Address>,
    /// what it is for: the description of the leaf that creates it. An implied ghost has none
    pub line: Option<String>,
    /// the leaves that create it, in the plan's order; empty when it is implied
    pub creators: Vec<TaskId>,
    /// the leaf a row names: the first that creates it, or for an implied ghost the first that writes into it
    pub leaf: Option<TaskId>,
    /// the numbers of the leaves that make it: its creators', or for an implied ghost the leaves that write into it
    pub numbers: Vec<String>,
    /// who has the leaf that creates it (the first of them that is held)
    pub who: Option<String>,
    /// no leaf creates it: a file, a folder or a class that a planned node sits in
    pub implied: bool,
    /// the leaves that wait for it: a need on its creator, about this node, not yet met
    pub waiting: Vec<TaskId>,
    /// the leaves that read it
    pub readers: Vec<TaskId>,
}

impl GhostEntry {
    /// `planned · 1.1.3`; `planned · 1.1.3, 2.1` when two leaves create it; an implied ghost says who will: `created by 1.1.1`, `created by the first of
    /// 1.1.2, 1.1.3`.
    pub fn words(&self) -> String {
        if self.implied {
            return match self.numbers.as_slice() {
                [] => PLANNED.to_string(),
                [one] => format!("created by {one}"),
                many => format!("created by the first of {}", many.join(", ")),
            };
        }
        if self.numbers.is_empty() {
            PLANNED.to_string()
        } else {
            format!("{PLANNED} · {}", self.numbers.join(", "))
        }
    }

    /// The node a ghost stands under, as the structure's tree id: the code's own ids are repo paths, and `/` is the opened folder, which is the project's top
    /// folder or, when a folder of the repository was opened (`prefix`, a repo path), that folder.
    pub fn parent_id(&self, prefix: &str) -> String {
        match &self.parent {
            Some(p) if p.name.is_none() && !prefix.is_empty() && p.path.as_str() == prefix => {
                "/".to_string()
            }
            Some(p) => p.to_string(),
            None => "/".to_string(),
        }
    }

    /// Whether the ghost is in the opened folder: every one is, when the project's top folder was opened (`prefix` empty).
    pub fn is_under(&self, prefix: &str) -> bool {
        prefix.is_empty()
            || self
                .address
                .path
                .as_str()
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with('/'))
    }
}

/// The last piece of a name as a search or a row shows it: `count_likes`, `Like.count` is `count`; for a file or a folder the last piece of its path.
pub fn short_of(address: &Address) -> String {
    match &address.name {
        Some(name) => name
            .rsplit_once('.')
            .filter(|_| !name.contains("<locals>"))
            .map_or(name.clone(), |(_, last)| last.to_string()),
        None => address
            .path
            .as_str()
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string(),
    }
}

/// The ghost above an address in the chain that leads to it: the link before it. `None` for the top folder of the project.
fn parent_of(node: &GhostNode) -> Option<Address> {
    let links = chain(&node.address, &node.kind);
    links
        .iter()
        .position(|(a, _)| *a == node.address)
        .and_then(|at| at.checked_sub(1))
        .map(|before| links[before].0.clone())
}

/// Every ghost of the plan as an entry, in the order of the ghosts' tree (see the top of this file).
pub fn entries(plan: &Plan, computed: &Computed) -> Vec<GhostEntry> {
    let order: HashMap<TaskId, usize> = plan
        .depth_first()
        .into_iter()
        .enumerate()
        .map(|(i, t)| (t, i))
        .collect();
    let rank = |node: &GhostNode| -> usize {
        node.creators
            .iter()
            .chain(&node.writers)
            .chain(&node.readers)
            .filter_map(|t| order.get(t))
            .min()
            .copied()
            .unwrap_or(usize::MAX)
    };

    let tree = computed.tree();
    let nodes: Vec<&GhostNode> = tree.ghosts().collect();
    let mut by_parent: BTreeMap<Option<Address>, Vec<&GhostNode>> = BTreeMap::new();
    for node in &nodes {
        by_parent.entry(parent_of(node)).or_default().push(node);
    }
    for list in by_parent.values_mut() {
        list.sort_by(|a, b| {
            rank(a)
                .cmp(&rank(b))
                .then_with(|| a.address.cmp(&b.address))
        });
    }

    let make = |node: &GhostNode| -> GhostEntry {
        let numbers_of = |ids: &[TaskId]| -> Vec<String> {
            ids.iter()
                .filter_map(|t| plan.number(t).map(str::to_string))
                .collect()
        };
        let makers: &[TaskId] = if node.creators.is_empty() {
            &node.writers
        } else {
            &node.creators
        };
        let who = node.creators.iter().find_map(|t| {
            plan.task(t)
                .and_then(|n| n.file.claim.as_ref())
                .map(|c| c.who.clone())
        });
        let mut waiting: Vec<TaskId> = Vec::new();
        for need in computed.needs() {
            if !need.met
                && need.nodes.contains(&node.address)
                && node.creators.contains(&need.on)
                && !waiting.contains(&need.holder)
            {
                waiting.push(need.holder.clone());
            }
        }
        GhostEntry {
            address: node.address.clone(),
            kind: node.kind.clone(),
            name: short_of(&node.address),
            parent: parent_of(node),
            line: node.description.clone().filter(|w| !w.trim().is_empty()),
            creators: node.creators.clone(),
            leaf: makers.first().cloned(),
            numbers: numbers_of(makers),
            who,
            implied: node.implied(),
            waiting,
            readers: node.readers.clone(),
        }
    };

    // depth first: a ghost, then what stands under it
    fn walk<'n>(
        parent: &Option<Address>,
        by_parent: &BTreeMap<Option<Address>, Vec<&'n GhostNode>>,
        make: &dyn Fn(&GhostNode) -> GhostEntry,
        out: &mut Vec<GhostEntry>,
    ) {
        for node in by_parent.get(parent).into_iter().flatten() {
            out.push(make(node));
            walk(&Some(node.address.clone()), by_parent, make, out);
        }
    }
    // the roots are the ghosts whose parent is not a ghost: in the code, or the opened folder itself
    let mut out = Vec::new();
    let mut roots: Vec<&GhostNode> = nodes
        .iter()
        .copied()
        .filter(|n| {
            parent_of(n)
                .as_ref()
                .is_none_or(|p| tree.ghost(p).is_none())
        })
        .collect();
    roots.sort_by(|a, b| {
        rank(a)
            .cmp(&rank(b))
            .then_with(|| a.address.cmp(&b.address))
    });
    for root in roots {
        out.push(make(root));
        walk(&Some(root.address.clone()), &by_parent, &make, &mut out);
    }
    out
}

// ------------------------------------------------------------------------------------------------------------------ what a task touches

/// Whether a task is open: not done, not dropped. The one test of what `▣ n` counts and of the Overview's *busy nodes*.
pub(super) fn is_open(computed: &Computed, id: &TaskId) -> bool {
    !matches!(
        computed.shown(id),
        Some(Shown::Done | Shown::Dropped) | None
    )
}

/// How a task touches a node. The order is the order of a mark's lines: what writes it, then what reads it, then an idea about it, then a ripple that has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    Writes,
    Reads,
    About,
    Ripple,
}

/// The touches of one open leaf, as the Overview's *busy nodes* and the marks on the code count them (one function for both): its own, then those of its
/// ripples (a ripple's nodes are its leaf's). A touch a ripple marks `skip` is none.
pub(super) fn leaf_touches<'p>(plan: &'p Plan, leaf: &TaskId) -> Vec<(&'p Touch, How)> {
    leaf_touch_sources(plan, leaf)
        .into_iter()
        .map(|(touch, how, _)| (touch, how))
        .collect()
}

/// [`leaf_touches`], and for a ripple's touch the ripple it is of (the row `screens/02` §8 says `↳ ripple of 3.1` on).
pub(super) fn leaf_touch_sources<'p>(
    plan: &'p Plan,
    leaf: &TaskId,
) -> Vec<(&'p Touch, How, Option<&'p TaskId>)> {
    let own = plan.touches(leaf).iter().map(|t| {
        let how = match t.role {
            Role::Reads => How::Reads,
            Role::About => How::About,
            _ => How::Writes,
        };
        (t, how, None)
    });
    let ripples = plan.ripples(leaf).iter().flat_map(|r| {
        plan.touches(r)
            .iter()
            .map(move |t| (t, How::Ripple, Some(r)))
    });
    own.chain(ripples)
        .filter(|(t, _, _)| t.skip.is_none())
        .collect()
}

// ------------------------------------------------------------------------------------------------------------------ what stands on the code

/// One ghost, placed: where it stands in the structure's own tree and what its row and its card say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GhostView {
    /// its tree id: the address, as a node's is
    pub id: String,
    /// the tree id of the node it stands under (`/` is the opened folder): a node of the code, or a ghost that comes before it in this list
    pub parent: String,
    /// `folder` · `file` · `class` · `function`
    pub kind: String,
    pub name: String,
    /// where its file or folder is, from the opened folder (a node's `path` in the structure); `qualname`: for a class or a function, its name in the file
    pub path: String,
    pub qualname: Option<String>,
    /// `planned`, until a ghost is on a branch (TK13) or in an experiment (TK15)
    pub state: &'static str,
    /// the leaf that creates it: `1.1.2`; none for a ghost nothing creates and nothing writes into
    pub number: Option<String>,
    /// the words of its row and the second line of its card: `planned · 1.1.2 · claude-A`; an implied one: `created by 1.1.1`
    pub words: String,
    pub who: Option<String>,
    /// what it is for: the description of the leaf that creates it, its own or the one above it
    pub description: Option<String>,
    /// the leaf, as `vnoc/task` takes it
    pub task: Option<String>,
    /// no leaf creates it
    pub implied: bool,
    /// the numbers of the leaves that read it, and of those that wait for it
    pub read_by: Vec<String>,
    pub waited_by: Vec<String>,
}

/// One open task on a real node: a line of its mark.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MarkRow {
    pub task: String,
    pub number: Option<String>,
    /// the role of the touch: `changes`, `reads`, …
    pub role: &'static str,
    /// `+` · `✎` · `⊕` · `−` · `·` · `○`
    pub mark: &'static str,
    /// `writes` · `reads` · `about` · `ripple`: how the task has the node
    pub how: How,
    /// the state's word, and its mark
    pub state: String,
    pub state_mark: &'static str,
    /// what the node's mark says in one line: the leaf's description when it writes the node (its own, or the one above it); the why of the read otherwise
    pub line: Option<String>,
}

/// A leaf that changes, adds to or removes a node: said on the node itself, with the leaf's number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Change {
    /// `✎` · `⊕` · `−`
    pub mark: &'static str,
    pub number: Option<String>,
    pub task: String,
}

/// What the plan says of a node that is in the code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NodeMarks {
    /// the node's tree id
    pub id: String,
    /// `▣ n`: its open tasks, every role, a read too and a ripple that has it, each task once
    pub count: usize,
    /// one line for each, the tasks that write first
    pub tasks: Vec<MarkRow>,
    /// the leaves that change it, add to it or remove it
    pub changes: Vec<Change>,
    /// an open leaf removes it: the row is struck through
    pub removed: bool,
    /// a folder or a file: how many things a plan will make in it that are not written yet, each one that stands under code (the ghosts under a ghost are its own)
    pub planned: usize,
    /// `+2 planned`; none when there is nothing
    pub planned_words: Option<String>,
}

/// `vnoc/tasksOnCode`: what the plan puts on the code, ready to draw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OnCodeView {
    /// whether there is a store at all
    pub store: bool,
    /// the store's `rev` this was made from; `0` with no store
    pub rev: u64,
    /// every ghost, each after the one it stands under and, among its brothers, in the plan's order: put each after its parent's real children
    pub ghosts: Vec<GhostView>,
    /// every node of the code with something to say, by id
    pub marks: Vec<NodeMarks>,
}

/// What a request with no store answers: nothing, and nothing is made.
pub fn no_store() -> OnCodeView {
    OnCodeView {
        store: false,
        rev: 0,
        ghosts: Vec::new(),
        marks: Vec::new(),
    }
}

/// What is gathered of one node of the code: its lines (how, the task's place in the plan, the line), what changes it, and whether a leaf removes it.
type OnNode = (Vec<(How, usize, MarkRow)>, Vec<Change>, bool);

fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string)
}

fn kind_words(kind: &Kind) -> String {
    kind.as_str().to_string()
}

/// Whether an address is `under` (or is it): everything inside a folder, a file or a class.
pub(super) fn is_in(address: &Address, under: Option<&Address>) -> bool {
    under.is_none_or(|u| address == u || inside(address, u))
}

/// The ghosts, and the marks on the code, of the plan. `under`: only what is in that node (and the node); `prefix`: the opened folder, as a repo path.
pub fn on_code(
    plan: &Plan,
    computed: &Computed,
    rev: u64,
    under: Option<&Address>,
    prefix: &str,
) -> OnCodeView {
    let entries: Vec<GhostEntry> = entries(plan, computed)
        .into_iter()
        .filter(|e| e.is_under(prefix))
        .collect();
    let number_of = |t: &TaskId| plan.number(t).map(str::to_string);
    let numbers = |ids: &[TaskId]| -> Vec<String> { ids.iter().filter_map(number_of).collect() };

    // `+2 planned`: for every node of the code a ghost stands in, one for each ghost that stands directly under code, up the chain
    let ghost_ids: HashSet<&Address> = entries.iter().map(|e| &e.address).collect();
    let mut planned: BTreeMap<String, usize> = BTreeMap::new();
    for entry in entries
        .iter()
        .filter(|e| e.parent.as_ref().is_none_or(|p| !ghost_ids.contains(p)))
    {
        for (above, _) in chain(&entry.address, &entry.kind) {
            if above != entry.address && !ghost_ids.contains(&above) && is_in(&above, under) {
                *planned.entry(above.to_string()).or_default() += 1;
            }
        }
    }

    let ghosts: Vec<GhostView> = entries
        .iter()
        .filter(|e| is_in(&e.address, under))
        .map(|e| {
            let mut words = e.words();
            if let Some(who) = &e.who {
                words.push_str(&format!(" · {who}"));
            }
            GhostView {
                id: e.address.to_string(),
                parent: e.parent_id(prefix),
                kind: kind_words(&e.kind),
                name: e.name.clone(),
                path: shown_path(e.address.path.as_str(), prefix),
                qualname: e.address.name.clone(),
                state: PLANNED,
                number: e.numbers.first().cloned(),
                words,
                who: e.who.clone(),
                description: e.line.clone(),
                task: e.leaf.as_ref().map(ToString::to_string),
                implied: e.implied,
                read_by: numbers(&e.readers),
                waited_by: numbers(&e.waiting),
            }
        })
        .collect();

    // the marks: each open leaf once on each node it touches, in the best way it has it
    let mut on: BTreeMap<String, OnNode> = BTreeMap::new();
    let order: HashMap<TaskId, usize> = plan
        .depth_first()
        .into_iter()
        .enumerate()
        .map(|(i, t)| (t, i))
        .collect();
    for leaf in plan.leaf_ids().into_iter().filter(|l| is_open(computed, l)) {
        let shown = computed.shown(&leaf);
        let state = brief::shown_of(computed, plan, &leaf).to_string();
        let mut best: BTreeMap<String, (How, &Touch)> = BTreeMap::new();
        for (touch, how) in leaf_touches(plan, &leaf) {
            let Presence::Here(Found::Here { .. }) =
                computed.tree().find(&touch.node, touch.id.as_ref())
            else {
                continue;
            };
            if !is_in(&touch.node, under) || !is_under_prefix(&touch.node, prefix) {
                continue;
            }
            let id = touch.node.to_string();
            match best.get(&id) {
                Some((had, _)) if *had <= how => {}
                _ => {
                    best.insert(id, (how, touch));
                }
            }
        }
        for (id, (how, touch)) in best {
            let entry = on.entry(id).or_default();
            entry.0.push((
                how,
                order.get(&leaf).copied().unwrap_or(usize::MAX),
                MarkRow {
                    task: leaf.to_string(),
                    number: number_of(&leaf),
                    role: touch.role.as_str(),
                    mark: brief::glyph_of(touch.role),
                    how,
                    state: state.clone(),
                    state_mark: shown.map_or("◇", mark_of),
                    line: match how {
                        How::Writes => brief::description_line(plan, &leaf).map(|d| d.text),
                        _ => touch.why.clone(),
                    }
                    .as_deref()
                    .and_then(first_line),
                },
            ));
            // said on the node itself: what a leaf does to it, not what a ripple does
            if how == How::Writes
                && matches!(touch.role, Role::Changes | Role::Adds | Role::Removes)
            {
                entry.1.push(Change {
                    mark: brief::glyph_of(touch.role),
                    number: number_of(&leaf),
                    task: leaf.to_string(),
                });
                entry.2 |= touch.role == Role::Removes;
            }
        }
    }

    let mut marks: Vec<NodeMarks> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (id, (mut rows, changes, removed)) in on {
        rows.sort_by_key(|(how, at, _)| (*how, *at));
        let planned_here = planned.get(&id).copied().unwrap_or(0);
        seen.insert(id.clone());
        marks.push(NodeMarks {
            id,
            count: rows.len(),
            tasks: rows.into_iter().map(|(_, _, row)| row).collect(),
            changes,
            removed,
            planned: planned_here,
            planned_words: (planned_here > 0).then(|| format!("+{planned_here} planned")),
        });
    }
    for (id, n) in planned {
        if !seen.contains(&id) {
            marks.push(NodeMarks {
                id,
                count: 0,
                tasks: Vec::new(),
                changes: Vec::new(),
                removed: false,
                planned: n,
                planned_words: Some(format!("+{n} planned")),
            });
        }
    }
    marks.sort_by(|a, b| a.id.cmp(&b.id));
    OnCodeView {
        store: true,
        rev,
        ghosts,
        marks,
    }
}

/// A repo path as the structure shows it: from the opened folder.
pub(super) fn shown_path(repo_path: &str, prefix: &str) -> String {
    if prefix.is_empty() {
        return repo_path.to_string();
    }
    repo_path
        .strip_prefix(prefix)
        .and_then(|p| p.strip_prefix('/'))
        .unwrap_or(repo_path)
        .to_string()
}

pub(super) fn is_under_prefix(address: &Address, prefix: &str) -> bool {
    prefix.is_empty()
        || address
            .path
            .as_str()
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

// ------------------------------------------------------------------------------------------------------------------ the lens

/// A node a task lights on the canvas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LitNode {
    /// its tree id
    pub id: String,
    pub kind: String,
    /// it is a ghost: not in the code yet
    pub ghost: bool,
    /// what the leaf does to it: `+` · `✎` · `⊕` · `−`, or a ripple's touch
    pub mark: &'static str,
    /// it is a ripple's node, not the leaf's own
    pub ripple: bool,
    /// the leaf that lights it
    pub task: String,
    pub number: Option<String>,
}

/// `vnoc/taskNodes`: the nodes a task lights on the canvas (`screens/02` §7): what it writes, and its ripples' nodes; for a parent everything under it. What a task only
/// reads is not lit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaskNodesView {
    pub store: bool,
    /// the task asked for; none when the store has no such task
    pub task: Option<String>,
    /// `ring` (a leaf: its node, ringed and brought into view) or `fit` (a parent: the canvas fits its nodes)
    pub mode: &'static str,
    /// the node to ring and bring into view, in `ring` mode
    pub ring: Option<String>,
    pub nodes: Vec<LitNode>,
}

pub fn no_task_nodes(store: bool) -> TaskNodesView {
    TaskNodesView {
        store,
        task: None,
        mode: "ring",
        ring: None,
        nodes: Vec::new(),
    }
}

/// The nodes `id` lights, in the order of the plan, each once; a task that is dropped lights none.
pub fn task_nodes(plan: &Plan, computed: &Computed, id: &TaskId, prefix: &str) -> TaskNodesView {
    if plan.task(id).is_none() {
        return no_task_nodes(true);
    }
    // the leaves of the work under it (itself, a leaf), in the plan's order
    let mut leaves: Vec<TaskId> = Vec::new();
    let mut stack = vec![id.clone()];
    while let Some(t) = stack.pop() {
        if plan.children(&t).is_empty() {
            leaves.push(t);
        } else {
            stack.extend(plan.children(&t).iter().rev().cloned());
        }
    }
    let is_leaf = plan.children(id).is_empty();
    let mut nodes: Vec<LitNode> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for leaf in leaves
        .iter()
        .filter(|l| computed.shown(l) != Some(Shown::Dropped))
    {
        for (touch, how) in leaf_touches(plan, leaf) {
            if how == How::Reads || how == How::About {
                continue;
            }
            if how == How::Writes && !touch.role.is_write() {
                continue;
            }
            if !is_under_prefix(&touch.node, prefix) {
                continue;
            }
            let (ghost, kind) = match computed.tree().find(&touch.node, touch.id.as_ref()) {
                Presence::Here(Found::Here { kind, .. }) => (false, kind),
                Presence::Ghost(g) => (true, g.kind.clone()),
                _ => continue,
            };
            let key = touch.node.to_string();
            if !seen.insert(key.clone()) {
                continue;
            }
            nodes.push(LitNode {
                id: key,
                kind: kind_words(&kind),
                ghost,
                mark: brief::glyph_of(touch.role),
                ripple: how == How::Ripple,
                task: leaf.to_string(),
                number: plan.number(leaf).map(str::to_string),
            });
        }
    }
    TaskNodesView {
        store: true,
        task: Some(id.to_string()),
        mode: if is_leaf { "ring" } else { "fit" },
        ring: is_leaf
            .then(|| {
                nodes
                    .iter()
                    .find(|n| !n.ripple)
                    .or(nodes.first())
                    .map(|n| n.id.clone())
            })
            .flatten(),
        nodes,
    }
}

/// The ghosts of the project's plan, as the commands that browse the code see them (`find`, `tree`): none when there is no store, or the place of the store is
/// not found. **Nothing is made** and nothing is written: the store is read as `vnoc task list` reads it.
pub fn of_project(project: &Project, index: &Index) -> Vec<GhostEntry> {
    let Ok(place) = Place::find(project) else {
        return Vec::new();
    };
    let store = Store::open(place);
    if !store.exists() {
        return Vec::new();
    }
    let loaded = store.read();
    let code = IndexCode::new(project, index);
    let computed = compute(&loaded.plan, &code);
    entries(&loaded.plan, &computed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::code::ListCode;
    use crate::tasks::testplan::{Rows, T};

    fn a(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    #[test]
    fn a_ghost_has_its_line_its_leaf_its_number_and_who_waits_for_it() {
        let code = ListCode::parse("blog/store/base.py::Store\nblog/models/post.py::Post");
        let mut p = Rows::new();
        let top = p.top("Blog");
        let likes = p.unit(&top, "Likes");
        let _save = p.leaf(
            &likes,
            "todo",
            &[T::creates(
                "blog/store/likes.py::save_like",
                "keep one like",
            )],
        );
        let _count = p.leaf(
            &likes,
            "todo",
            &[T::creates(
                "blog/store/likes.py::count_likes",
                "count a post's likes",
            )],
        );
        let plan = p.plan();
        let computed = compute(&plan, &code);
        let list = entries(&plan, &computed);
        let seen: Vec<(String, String, Option<String>, bool)> = list
            .iter()
            .map(|e| (e.address.to_string(), e.words(), e.line.clone(), e.implied))
            .collect();
        assert_eq!(
            seen,
            vec![
                (
                    "blog/store/likes.py".to_string(),
                    "created by the first of 1.1, 1.2".to_string(),
                    None,
                    true
                ),
                (
                    "blog/store/likes.py::save_like".to_string(),
                    "planned · 1.1".to_string(),
                    Some("keep one like".to_string()),
                    false
                ),
                (
                    "blog/store/likes.py::count_likes".to_string(),
                    "planned · 1.2".to_string(),
                    Some("count a post's likes".to_string()),
                    false
                ),
            ],
            "the file first, then what is in it, in the plan's order"
        );
        assert_eq!(list[0].parent, Some(a("blog/store")));
        assert_eq!(list[1].parent, Some(a("blog/store/likes.py")));
        assert_eq!(list[1].name, "save_like");
    }

    #[test]
    fn a_ghost_that_the_code_has_is_no_entry_and_a_dropped_leaf_makes_none() {
        let code = ListCode::parse("blog/store/likes.py::save_like");
        let mut p = Rows::new();
        let top = p.top("Blog");
        let likes = p.unit(&top, "Likes");
        p.leaf(
            &likes,
            "todo",
            &[T::creates(
                "blog/store/likes.py::save_like",
                "keep one like",
            )],
        );
        p.leaf(
            &likes,
            "dropped",
            &[T::creates("blog/store/likes.py::forget", "forget one")],
        );
        let plan = p.plan();
        let computed = compute(&plan, &code);
        assert!(entries(&plan, &computed).is_empty());
    }

    #[test]
    fn a_method_is_named_by_its_last_piece() {
        assert_eq!(short_of(&a("blog/models/like.py::Like.count")), "count");
        assert_eq!(short_of(&a("blog/models/like.py::Like")), "Like");
        assert_eq!(short_of(&a("blog/models/like.py")), "like.py");
        assert_eq!(short_of(&a("blog/models")), "models");
        assert_eq!(
            short_of(&a("a.py::outer.<locals>.inner")),
            "outer.<locals>.inner"
        );
    }

    #[test]
    fn a_mark_counts_each_open_task_once_with_the_writer_first_and_says_what_a_leaf_removes() {
        let code = ListCode::parse(
            "blog/old.py::legacy\nblog/feed.py::rank_posts\nblog/store/base.py::Store",
        );
        let mut p = Rows::new();
        let top = p.top("Blog");
        let unit = p.unit(&top, "Clean up");
        // reads first in the plan, then the writer that removes it: the lines are the writer first
        let reader = p.leaf(&unit, "todo", &[T::reads("blog/old.py::legacy", "to see")]);
        let remover = p.leaf(
            &unit,
            "todo",
            &[T::removes("blog/old.py::legacy", "it is dead")],
        );
        // done: not counted
        p.leaf(
            &unit,
            "done",
            &[T::changes("blog/feed.py::rank_posts", "ranked")],
        );
        // two touches on one node: one task, counted once, as the write
        let twice = p.leaf(
            &unit,
            "todo",
            &[
                T::reads("blog/feed.py::rank_posts", "first lines"),
                T::changes("blog/feed.py::rank_posts", "then changes"),
            ],
        );
        p.leaf(
            &unit,
            "todo",
            &[T::creates(
                "blog/store/likes.py::save_like",
                "keep one like",
            )],
        );
        let plan = p.plan();
        let computed = compute(&plan, &code);
        let view = on_code(&plan, &computed, 7, None, "");
        assert_eq!(view.rev, 7);
        let by = |id: &str| view.marks.iter().find(|m| m.id == id).unwrap();
        let legacy = by("blog/old.py::legacy");
        assert_eq!(legacy.count, 2);
        assert!(legacy.removed);
        let lines: Vec<(&str, &str)> = legacy
            .tasks
            .iter()
            .map(|t| (t.number.as_deref().unwrap(), t.role))
            .collect();
        assert_eq!(lines, [("1.2", "removes"), ("1.1", "reads")]);
        assert_eq!(
            legacy.changes,
            vec![Change {
                mark: "−",
                number: plan.number(&remover).map(str::to_string),
                task: remover.to_string()
            }]
        );
        assert_eq!(legacy.tasks[1].task, reader.to_string());
        let rank = by("blog/feed.py::rank_posts");
        assert_eq!(
            rank.count, 1,
            "the done leaf is not counted, and a task counts once"
        );
        assert_eq!(rank.tasks[0].role, "changes");
        assert_eq!(rank.tasks[0].task, twice.to_string());
        assert_eq!(rank.tasks[0].line.as_deref(), Some("then changes"));
        assert!(!rank.removed);
        // a node the code has not is no mark (it is a ghost); the folder says what is planned in it
        assert!(
            view.marks
                .iter()
                .all(|m| m.id != "blog/store/likes.py::save_like")
        );
        let store = by("blog/store");
        assert_eq!(store.planned_words.as_deref(), Some("+1 planned"));
        // inside a node
        let inside_store = on_code(&plan, &computed, 7, Some(&a("blog/store")), "");
        assert_eq!(inside_store.ghosts.len(), 2, "the file and the function");
        assert!(
            inside_store
                .marks
                .iter()
                .all(|m| m.id.starts_with("blog/store"))
        );
        // an opened folder: a ghost outside it is none, and a ghost under it stands under `/`
        let opened = on_code(&plan, &computed, 7, None, "blog");
        assert_eq!(opened.ghosts[0].parent, "blog/store");
        assert!(opened.ghosts.iter().all(|g| g.id.starts_with("blog/")));
    }

    #[test]
    fn a_task_lights_its_writes_and_its_ripples_and_a_dropped_task_none() {
        let code = ListCode::parse(
            "blog/feed.py::rank_posts\nblog/feed.py::build_feed\nblog/api/app.py::create_app",
        );
        let mut p = Rows::new();
        let top = p.top("Blog");
        let unit = p.unit(&top, "Likes");
        let leaf = p.leaf(
            &unit,
            "todo",
            &[
                T::creates("blog/api/likes.py::like_post", "the route"),
                T::reads("blog/feed.py::rank_posts", "to see"),
            ],
        );
        p.ripple(
            &leaf,
            "with",
            "todo",
            &[T::adds("blog/api/app.py::create_app", "register it").tie("list")],
        );
        let gone = p.leaf(
            &unit,
            "dropped",
            &[T::changes("blog/feed.py::build_feed", "no longer")],
        );
        let plan = p.plan();
        let computed = compute(&plan, &code);
        let view = task_nodes(&plan, &computed, &leaf, "");
        assert_eq!(view.mode, "ring");
        assert_eq!(view.ring.as_deref(), Some("blog/api/likes.py::like_post"));
        let lit: Vec<(&str, bool, bool)> = view
            .nodes
            .iter()
            .map(|n| (n.id.as_str(), n.ghost, n.ripple))
            .collect();
        assert_eq!(
            lit,
            [
                ("blog/api/likes.py::like_post", true, false),
                ("blog/api/app.py::create_app", false, true)
            ],
            "what it only reads is not lit"
        );
        let parent = task_nodes(&plan, &computed, &unit, "");
        assert_eq!(parent.mode, "fit");
        assert_eq!(parent.ring, None);
        assert_eq!(parent.nodes.len(), 2, "the dropped leaf lights none");
        assert!(task_nodes(&plan, &computed, &gone, "").nodes.is_empty());
        assert_eq!(
            task_nodes(&plan, &computed, &TaskId::parse("zzzz").unwrap(), "").task,
            None
        );
    }
}
