//! Ghosts as entries (`docs/29-tasks/model/02-ghosts-and-new-code.md` §4, `build/03` TK9): the ghost tree, read as a list of things a person or a search
//! can name, each with what a row says of it: its kind and name, its line (the why of the leaf that creates it), that leaf and its number, who has it,
//! whether it is *implied*, and the leaves that wait for it and read it.
//!
//! The list is in the order of **the ghosts' own tree**: a ghost whose parent is in the code comes first among its brothers by the plan's order (the first leaf
//! that creates it, or for an implied one the first that writes into it), each followed by what is under it. So whoever lays them under the code's tree puts
//! each after its parent's real children, in the plan's order (`screens/02` §7), and no consumer sorts.
//!
//! A ghost is never code: the entries are of what the plan makes and the code has not. A ghost whose address the code has is not an entry (the ghost tree
//! does not make it), and a dropped task makes none.

use std::collections::{BTreeMap, HashMap};

use super::address::{Address, Kind};
use super::code::{IndexCode, chain};
use super::compute::{Computed, compute};
use super::ghost_tree::GhostNode;
use super::id::TaskId;
use super::place::Place;
use super::plan::Plan;
use super::store::Store;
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
    /// what it is for: the why of the leaf that creates it. An implied ghost has none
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

    /// The node a ghost stands under, as a tree id: the code's own ids are repo paths, and `/` is the opened folder.
    pub fn parent_id(&self) -> String {
        self.parent
            .as_ref()
            .map_or_else(|| "/".to_string(), ToString::to_string)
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
            line: node.why.clone().filter(|w| !w.trim().is_empty()),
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
}
