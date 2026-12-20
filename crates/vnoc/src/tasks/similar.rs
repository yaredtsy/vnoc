//! Not creating a node twice (`docs/29-tasks/model/02-ghosts-and-new-code.md` §5, `build/03` TK5).
//!
//! For each `creates`, the code and the ghosts are asked for the same **address** and the same **name**:
//!
//! | it finds | it does |
//! |---|---|
//! | the same address, in the code | refuses: use `changes` or `reads` |
//! | the same address, a ghost made by the same plan file | refuses: one plan file does not create a thing twice |
//! | the same address, a ghost of a plan already in the store | accepts, and says so (it is the meeting *both create it*, `compute::Meeting`) |
//! | the same name elsewhere, real or planned | `similar`: accepted only when the task answers it, `ok = { similar = "…" }` |
//!
//! "Real" is the [`Code`], and a name is looked up through the index's names ([`Code::nodes_named`]); a planned name is looked up in the ghost tree. TK9 put the
//! ghosts into search (`ghosts::entries`, `search::ghost_corpus`) for `find` and `tree`, which rank by tiers: here the rule is the **exact** name, so the two
//! lookups stay as they were (build/05, *Increment 7, as built*).

use super::address::{Address, Kind};
use super::code::Code;
use super::ghost_tree::GhostTree;
use super::id::TaskId;
use super::plan::Plan;

/// Where the same name is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Elsewhere {
    /// in the code
    Code(Address),
    /// planned, by this leaf
    Planned(Address, TaskId),
}

impl Elsewhere {
    pub fn address(&self) -> &Address {
        match self {
            Elsewhere::Code(a) | Elsewhere::Planned(a, _) => a,
        }
    }
}

/// What a `creates` meets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// refused: the node is in the code
    InCode,
    /// refused: another leaf of the same plan file creates this address
    SameFile(TaskId),
    /// accepted, and said: a leaf of a plan already in the store creates this address
    OtherPlan(TaskId),
    /// the same name somewhere else: the task must answer it
    Name(String, Vec<Elsewhere>),
}

/// What `leaf`'s `creates` on `node` meets, in the code and among the ghosts. A file and a folder have no name to look up: only the address is.
pub fn judge(
    plan: &Plan,
    code: &dyn Code,
    tree: &GhostTree,
    leaf: &TaskId,
    node: &Address,
    _kind: &Kind,
    same_file: &dyn Fn(&TaskId) -> bool,
) -> Vec<Finding> {
    let mut out = Vec::new();
    if code.find(node, None).is_here() {
        out.push(Finding::InCode);
        return out;
    }
    let _ = plan;
    if let Some(ghost) = tree.ghost(node) {
        for other in ghost.creators.iter().filter(|c| *c != leaf) {
            out.push(if same_file(other) {
                Finding::SameFile(other.clone())
            } else {
                Finding::OtherPlan(other.clone())
            });
        }
    }
    if let Some(name) = &node.name {
        let mut elsewhere: Vec<Elsewhere> = code
            .nodes_named(name)
            .into_iter()
            .filter(|a| a != node)
            .map(Elsewhere::Code)
            .collect();
        for ghost in tree.ghosts() {
            if ghost.address != *node
                && ghost.address.name.as_deref() == Some(name.as_str())
                && let Some(by) = ghost.creators.iter().find(|c| *c != leaf)
            {
                elsewhere.push(Elsewhere::Planned(ghost.address.clone(), by.clone()));
            }
        }
        if !elsewhere.is_empty() {
            out.push(Finding::Name(name.clone(), elsewhere));
        }
    }
    out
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
    fn the_same_address_in_the_code_is_refused_a_ghost_of_the_same_file_too_and_another_plans_is_said()
     {
        let code = ListCode::parse("blog/store/posts.py::save_post\nblog/other.py::count");
        let mut p = Rows::new();
        let top = p.top("Blog");
        let likes = p.group(&top, "Likes");
        let one = p.leaf(
            &likes,
            "todo",
            &[T::creates(
                "blog/store/likes.py::save_like",
                "keep one like",
            )],
        );
        let two = p.leaf(
            &likes,
            "todo",
            &[T::creates(
                "blog/store/likes.py::save_like",
                "keep it again",
            )],
        );
        let follows = p.group(&top, "Follows");
        let three = p.leaf(
            &follows,
            "todo",
            &[T::creates(
                "blog/store/likes.py::save_like",
                "keep one like, here",
            )],
        );
        let four = p.leaf(
            &follows,
            "todo",
            &[T::creates(
                "blog/store/posts.py::save_post",
                "save a post again",
            )],
        );
        let five = p.leaf(
            &follows,
            "todo",
            &[T::creates("blog/new.py::count", "count something else")],
        );
        let plan = p.plan();
        let tree = GhostTree::build(&plan, &code);
        let kind = Kind::Function;
        assert_eq!(
            judge(
                &plan,
                &code,
                &tree,
                &one,
                &a("blog/store/likes.py::save_like"),
                &kind,
                &|t| *t == one || *t == two
            ),
            vec![Finding::SameFile(two), Finding::OtherPlan(three)]
        );
        assert_eq!(
            judge(
                &plan,
                &code,
                &tree,
                &four,
                &a("blog/store/posts.py::save_post"),
                &kind,
                &|_| false
            ),
            vec![Finding::InCode]
        );
        let found = judge(
            &plan,
            &code,
            &tree,
            &five,
            &a("blog/new.py::count"),
            &kind,
            &|_| false,
        );
        assert_eq!(
            found,
            vec![Finding::Name(
                "count".to_string(),
                vec![Elsewhere::Code(a("blog/other.py::count"))]
            )]
        );
    }
}
