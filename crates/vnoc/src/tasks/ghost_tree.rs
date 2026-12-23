//! The ghost tree (`docs/29-tasks/model/02-ghosts-and-new-code.md` §1, §2, §7; `build/03` TK3): built in memory each time the plan is read, laid over
//! the code, and never stored.
//!
//! ```text
//!  1. collect   every address a `creates` touch names, from every open task
//!  2. split     each into its chain: app/ → app/discounts/ → app/discounts/store.py → …::find_discount
//!  3. ask       the code, link by link: is it here?
//!  4. make      a ghost for each link that is not, with its creating leaf, or *implied* (no leaf creates it)
//!  5. link      each ghost ⇄ the leaf that creates it, the leaves that write into it, the leaves that read it
//!  6. lay over  the code: [`GhostTree::find`] says *here*, *a ghost* or *nothing*
//! ```
//!
//! It is an overlay: the code is never changed and no ghost has an ID. A ghost goes by itself when its address is found in the code: the next build
//! of the tree does not make it. What is wrong with the plan's addresses (a path that is a file and a folder, a function in a file with no driver, two
//! paths that differ only by case) is a [`Refusal`] made here.

use std::collections::{BTreeMap, BTreeSet};

use super::address::{Address, Kind};
use super::code::{Code, Found, chain, has_driver, infer_kind};
use super::compute::{Refusal, RefusalKind};
use super::id::TaskId;
use super::plan::Plan;
use super::task::{Role, Stored, Touch};

// ------------------------------------------------------------------------------------------------------------------ the marks

/// One touch of one task, read as the work it asks for, and whose work it is.
#[derive(Debug, Clone)]
pub(super) struct Mark {
    /// who does it: the leaf
    pub owner: TaskId,
    pub touch: Touch,
}

impl Mark {
    pub fn kind(&self) -> Kind {
        self.touch
            .kind
            .clone()
            .unwrap_or_else(|| infer_kind(&self.touch.node))
    }
}

/// Whether the task, or something it hangs under, is dropped: a dropped task has no ghost and asks nothing.
pub(super) fn is_dropped(plan: &Plan, id: &TaskId) -> bool {
    plan.path_to(id)
        .iter()
        .any(|t| plan.state(t) == Some(Stored::Dropped))
}

/// Every touch that asks for work, of every open leaf, in the order of the plan. A touch the core found (`found`) and the scope of a draft (`about`) are not asked for.
pub(super) fn marks(plan: &Plan) -> Vec<Mark> {
    let mut out = Vec::new();
    for id in plan.depth_first() {
        if !plan.children(&id).is_empty() || is_dropped(plan, &id) {
            continue;
        }
        for touch in plan.touches(&id) {
            if touch.role == Role::About || touch.found {
                continue;
            }
            out.push(Mark {
                owner: id.clone(),
                touch: touch.clone(),
            });
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------------------------ the tree

/// A node that is planned and not in the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GhostNode {
    pub address: Address,
    pub kind: Kind,
    /// the leaves that create it, in the order of the plan. Empty: it is **implied**, a file, a folder or a class that a planned node sits in
    pub creators: Vec<TaskId>,
    /// the creating leaf's description, its own or the one above it: what the ghost is for
    pub description: Option<String>,
    /// the leaves that write into it (not the ones that create it)
    pub writers: Vec<TaskId>,
    /// the leaves that read it
    pub readers: Vec<TaskId>,
}

impl GhostNode {
    /// No leaf creates it yet.
    pub fn implied(&self) -> bool {
        self.creators.is_empty()
    }
}

/// What the code and the plan say of an address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Presence<'g> {
    /// in the code
    Here(Found),
    /// planned, and not in the code
    Ghost(&'g GhostNode),
    /// nowhere; what is near it, when the code says
    Nothing(Vec<Address>),
}

/// Where a node stands for the task that reads it: what a brief's CONTEXT says, and what `task path` says at its end. One function answers both
/// ([`GhostTree::stands`]), so the two never say two things of one node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stands {
    /// in the code
    Here,
    /// planned, and not in the code. `creator`: the first leaf that creates it, none for a node that is implied; `given`: the task the read names with `from`
    Planned {
        creator: Option<TaskId>,
        given: Option<TaskId>,
    },
    /// not in the code, and the task the reader's read is `from` is [`gone`]: `creator` was to create it, and nothing else plans it
    Dropped { creator: TaskId },
    /// not in the code, and nothing plans it
    Nowhere,
}

/// How a task that is gone stands: dropped (it, or a task it hangs under), or deleted (no task of the plan has its id: a delete is no damage, and `restore`
/// brings it back).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gone {
    Dropped,
    Deleted,
}

impl Gone {
    pub fn word(self) -> &'static str {
        match self {
            Gone::Dropped => "dropped",
            Gone::Deleted => "deleted",
        }
    }
}

/// **The one function that says how a task that is gone stands**, for the brief, `path`, `take`, `next` and the lists. `None`: it is in the plan and not
/// dropped.
pub fn gone(plan: &Plan, id: &TaskId) -> Option<Gone> {
    if plan.task(id).is_none() {
        Some(Gone::Deleted)
    } else {
        is_dropped(plan, id).then_some(Gone::Dropped)
    }
}

/// What the brief, `task path` and the panel say of a node whose creator was dropped or deleted (`loop/5-build/2-l1.md` commits 7 and 8). A deleted task is called by its id.
pub fn dropped_words(plan: &Plan, creator: &TaskId) -> String {
    let word = gone(plan, creator).unwrap_or(Gone::Dropped).word();
    format!("nobody plans it any more: {} was to create it, and is {word}", plan.label(creator))
}

/// The ghost tree, laid over a [`Code`].
pub struct GhostTree<'c> {
    code: &'c dyn Code,
    nodes: BTreeMap<Address, GhostNode>,
    /// what a `creates` names and the code already has: *the touch stays*, shown as *created by 1.1*
    created_here: Vec<(Address, TaskId)>,
    refusals: Vec<Refusal>,
}

fn pair_kind(a: &Kind, b: &Kind) -> Option<RefusalKind> {
    match (a, b) {
        (Kind::File, Kind::Folder) | (Kind::Folder, Kind::File) => Some(RefusalKind::PathClash),
        (Kind::Class, Kind::Function) | (Kind::Function, Kind::Class) => {
            Some(RefusalKind::NotAClass)
        }
        _ => None,
    }
}

impl<'c> GhostTree<'c> {
    pub fn build(plan: &Plan, code: &'c dyn Code) -> GhostTree<'c> {
        let marks = marks(plan);
        let label = |ids: &[TaskId]| -> String {
            let mut names: Vec<String> = ids.iter().map(|t| plan.label(t)).collect();
            names.sort();
            names.dedup();
            names.join(", ")
        };
        let mut nodes: BTreeMap<Address, GhostNode> = BTreeMap::new();
        let mut wanted: BTreeMap<Address, Vec<(TaskId, Kind)>> = BTreeMap::new();
        let mut created_here = Vec::new();
        let mut refusals: Vec<Refusal> = Vec::new();

        // 1 to 4: collect, split, ask, make
        for m in marks.iter().filter(|m| m.touch.role == Role::Creates) {
            let (address, kind) = (&m.touch.node, m.kind());
            if address.name.is_some() && !has_driver(&address.path) {
                refusals.push(Refusal {
                    kind: RefusalKind::NoDriver,
                    tasks: vec![m.owner.clone()],
                    why: format!(
                        "{} plans `{address}`, and `{}` is a file no language driver reads: it has no functions or classes to name",
                        plan.label(&m.owner),
                        address.path
                    ),
                    fix: format!(
                        "plan the file `{}` itself, or put the function in a file a driver reads (`vnoc task edit {} --node <address>`)",
                        address.path,
                        m.owner
                    ),
                });
            }
            let links = chain(address, &kind);
            let last = links.len() - 1;
            let mut missing = false;
            for (i, (link, wants)) in links.iter().enumerate() {
                if !missing {
                    match code.find(link, None) {
                        Found::Here { kind: has, .. } => {
                            // what the plan creates and the code has is TK5's *exists*; here only a path that is two things is a clash
                            let found = pair_kind(&has, wants)
                                .filter(|rk| i < last || *rk == RefusalKind::PathClash);
                            if let Some(rk) = found {
                                refusals.push(clash(
                                    plan,
                                    rk,
                                    link,
                                    &has,
                                    wants,
                                    "the code",
                                    std::slice::from_ref(&m.owner),
                                ));
                            }
                            if i == last {
                                created_here.push((link.clone(), m.owner.clone()));
                            }
                            continue;
                        }
                        _ => missing = true,
                    }
                }
                wanted
                    .entry(link.clone())
                    .or_default()
                    .push((m.owner.clone(), wants.clone()));
                let ghost = nodes.entry(link.clone()).or_insert_with(|| GhostNode {
                    address: link.clone(),
                    kind: wants.clone(),
                    creators: Vec::new(),
                    description: None,
                    writers: Vec::new(),
                    readers: Vec::new(),
                });
                if i == last {
                    if !ghost.creators.contains(&m.owner) {
                        ghost.creators.push(m.owner.clone());
                    }
                    ghost.kind = kind.clone();
                    if ghost.description.is_none() {
                        ghost.description = super::told::described(plan, &m.owner).map(|d| d.text);
                    }
                }
            }
        }

        // what the plan wants of one path, twice and differently
        for (address, list) in &wanted {
            let kinds: Vec<&Kind> = list.iter().map(|(_, k)| k).collect();
            for (i, a) in kinds.iter().enumerate() {
                for b in &kinds[i + 1..] {
                    if let Some(rk) = pair_kind(a, b) {
                        let tasks: Vec<TaskId> = list.iter().map(|(t, _)| t.clone()).collect();
                        let mut r = clash(plan, rk, address, a, b, "the plan", &tasks);
                        r.tasks.dedup();
                        if !refusals.iter().any(|x| x.kind == r.kind && x.why == r.why) {
                            refusals.push(r);
                        }
                    }
                }
            }
        }

        // two paths that differ only by case
        let mut by_lower: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for address in nodes.keys().filter(|a| a.name.is_none()) {
            by_lower
                .entry(address.path.as_str().to_lowercase())
                .or_default()
                .insert(address.path.to_string());
        }
        let clashing: BTreeSet<&String> = by_lower
            .iter()
            .filter(|(_, paths)| paths.len() > 1)
            .map(|(k, _)| k)
            .collect();
        for (lower, paths) in &by_lower {
            let parent_clashes = lower
                .rsplit_once('/')
                .is_some_and(|(parent, _)| clashing.contains(&parent.to_string()));
            if paths.len() < 2 || parent_clashes {
                continue;
            }
            let tasks: Vec<TaskId> = wanted
                .iter()
                .filter(|(a, _)| paths.contains(a.path.as_str()) && a.name.is_none())
                .flat_map(|(_, list)| list.iter().map(|(t, _)| t.clone()))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let names: Vec<String> = paths.iter().map(|p| format!("`{p}`")).collect();
            refusals.push(Refusal {
                kind: RefusalKind::CaseClash,
                why: format!(
                    "{} differ only by case ({}): one folder on macOS and Windows, two on Linux",
                    names.join(" and "),
                    label(&tasks)
                ),
                fix: "use one spelling for the path in every task (`vnoc task edit <task> --node <address>`)".to_string(),
                tasks,
            });
        }

        // 5: link the leaves that write into a ghost and the leaves that read it
        for m in &marks {
            let kind = m.kind();
            for (link, _) in chain(&m.touch.node, &kind) {
                let Some(ghost) = nodes.get_mut(&link) else {
                    continue;
                };
                let it_is = link == m.touch.node;
                let list = match (it_is, m.touch.role) {
                    (true, Role::Creates) => continue,
                    (true, Role::Reads) => &mut ghost.readers,
                    (true, _)
                    | (false, Role::Creates | Role::Changes | Role::Adds | Role::Removes) => {
                        &mut ghost.writers
                    }
                    (false, _) => continue,
                };
                if !list.contains(&m.owner) {
                    list.push(m.owner.clone());
                }
            }
        }

        GhostTree {
            code,
            nodes,
            created_here,
            refusals,
        }
    }

    /// What there is at an address: in the code, a ghost, or nothing. One function answers for every address, and everything in `tasks/` asks it.
    pub fn find(&self, address: &Address, id: Option<&vnoc_domain::NodeId>) -> Presence<'_> {
        match self.code.find(address, id) {
            found @ Found::Here { .. } => Presence::Here(found),
            other => match self.nodes.get(address) {
                Some(ghost) => Presence::Ghost(ghost),
                None => Presence::Nothing(match other {
                    Found::Near(near) => near,
                    _ => Vec::new(),
                }),
            },
        }
    }

    /// Where `node` stands for `reader`: its read of it gives the ID that follows a rename, and the draft it is expected `from`.
    pub fn stands(&self, plan: &Plan, reader: &TaskId, node: &Address) -> Stands {
        let read = plan
            .touches(reader)
            .iter()
            .find(|t| &t.node == node && t.role == Role::Reads);
        let given = read.and_then(|t| t.from.clone());
        match self.find(node, read.and_then(|t| t.id.as_ref())) {
            Presence::Here(_) => Stands::Here,
            Presence::Ghost(ghost) => Stands::Planned {
                creator: ghost.creators.first().cloned(),
                given,
            },
            Presence::Nothing(_) => match given {
                Some(given) if gone(plan, &given).is_some() => {
                    Stands::Dropped { creator: given }
                }
                Some(given) => Stands::Planned {
                    creator: None,
                    given: Some(given),
                },
                None => Stands::Nowhere,
            },
        }
    }

    /// The ghost at an address, if the plan has one there and the code does not.
    pub fn ghost(&self, address: &Address) -> Option<&GhostNode> {
        self.nodes.get(address)
    }

    /// Every ghost, by address: a folder before what is in it.
    pub fn ghosts(&self) -> impl Iterator<Item = &GhostNode> {
        self.nodes.values()
    }

    /// What a `creates` names and the code already has.
    pub fn created_here(&self) -> &[(Address, TaskId)] {
        &self.created_here
    }

    /// The implied files and folders: new, and no leaf creates them, each with the leaves that write into it (one or many), in the order of the plan. The first of them
    /// to be worked makes it (`model/02` §2); no need is computed from this list.
    pub fn implied_files(&self) -> Vec<(Address, Kind, Vec<TaskId>)> {
        self.nodes
            .values()
            .filter(|g| g.implied() && matches!(g.kind, Kind::File | Kind::Folder))
            .map(|g| (g.address.clone(), g.kind.clone(), g.writers.clone()))
            .collect()
    }

    /// What is wrong with the plan's addresses: every reason at once.
    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }
}

fn clash(
    plan: &Plan,
    kind: RefusalKind,
    address: &Address,
    one: &Kind,
    other: &Kind,
    place: &str,
    tasks: &[TaskId],
) -> Refusal {
    let names: Vec<String> = {
        let mut v: Vec<String> = tasks.iter().map(|t| plan.label(t)).collect();
        v.sort();
        v.dedup();
        v
    };
    let why = match kind {
        RefusalKind::NotAClass => format!(
            "`{address}` is a {} in {place} and a {} in the plan ({}): a method needs a class to sit in",
            one.as_str(),
            other.as_str(),
            names.join(", ")
        ),
        _ => format!(
            "`{address}` is a {} in {place} and a {} in the plan ({}): a path is a file or a folder, not both",
            one.as_str(),
            other.as_str(),
            names.join(", ")
        ),
    };
    Refusal {
        kind,
        tasks: tasks.to_vec(),
        why,
        fix: "give the path one kind in every task (`vnoc task edit <task> --node <address>`)"
            .to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::testplan::{Rows, T, n};
    use super::*;

    fn a(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    /// The ghosts as `address (kind, creators' numbers)`.
    fn ghosts(plan: &Plan, tree: &GhostTree) -> Vec<String> {
        tree.ghosts()
            .map(|g| {
                let by: Vec<String> = g
                    .creators
                    .iter()
                    .map(|t| plan.number(t).unwrap_or("?").to_string())
                    .collect();
                format!(
                    "{} {} {}",
                    g.address,
                    g.kind.as_str(),
                    if by.is_empty() {
                        "implied".to_string()
                    } else {
                        by.join("+")
                    }
                )
            })
            .collect()
    }

    /// `blog/likes/store.py` with three functions, a leaf for the folder and one for the file.
    fn store_plan(with_file_leaf: bool, with_folder_leaf: bool) -> Rows {
        let mut r = Rows::new();
        let top = r.top("Likes");
        if with_folder_leaf {
            r.leaf(
                &top,
                "todo",
                &[T::creates_folder("blog/likes", "everything about likes")],
            );
        }
        if with_file_leaf {
            r.leaf(
                &top,
                "todo",
                &[T::creates_file(
                    "blog/likes/store.py",
                    "where likes are kept: the only file that knows the table",
                )],
            );
        }
        for f in ["save_like", "count_likes", "has_liked"] {
            r.leaf(
                &top,
                "todo",
                &[T::creates(
                    &format!("blog/likes/store.py::{f}"),
                    &format!("the {f} of the store, by post"),
                )],
            );
        }
        r
    }

    #[test]
    fn three_functions_a_file_and_a_folder_are_five_ghosts_each_with_its_leaf() {
        let plan = store_plan(true, true).plan();
        let code = ListCode::parse("blog/models/post.py::Post");
        let tree = GhostTree::build(&plan, &code);
        assert_eq!(
            ghosts(&plan, &tree),
            vec![
                "blog/likes folder 1",
                "blog/likes/store.py file 2",
                "blog/likes/store.py::count_likes function 4",
                "blog/likes/store.py::has_liked function 5",
                "blog/likes/store.py::save_like function 3",
            ]
        );
        assert_eq!(tree.refusals(), &[]);
        assert!(
            tree.implied_files().is_empty(),
            "nothing is implied: every link has its leaf"
        );
        // the ghost is what a creating leaf's description says
        assert_eq!(
            tree.ghost(&a("blog/likes/store.py"))
                .unwrap()
                .description
                .as_deref(),
            Some("where likes are kept: the only file that knows the table")
        );
        // the leaves that write into a ghost, and the ones that create it, are not the same list
        let file = tree.ghost(&a("blog/likes/store.py")).unwrap();
        assert_eq!(
            file.writers
                .iter()
                .map(|t| plan.number(t).unwrap())
                .collect::<Vec<_>>(),
            vec!["3", "4", "5"]
        );
        let folder = tree.ghost(&a("blog/likes")).unwrap();
        assert_eq!(
            folder
                .writers
                .iter()
                .map(|t| plan.number(t).unwrap())
                .collect::<Vec<_>>(),
            vec!["2", "3", "4", "5"],
            "the file's leaf writes into the folder, and so does each function's, at any depth"
        );
    }

    #[test]
    fn with_no_leaf_for_the_file_it_is_implied_with_three_leaves_under_it() {
        let plan = store_plan(false, true).plan();
        let code = ListCode::parse("blog/models/post.py::Post");
        let tree = GhostTree::build(&plan, &code);
        assert_eq!(
            ghosts(&plan, &tree),
            vec![
                "blog/likes folder 1",
                "blog/likes/store.py file implied",
                "blog/likes/store.py::count_likes function 3",
                "blog/likes/store.py::has_liked function 4",
                "blog/likes/store.py::save_like function 2",
            ]
        );
        let implied = tree.implied_files();
        assert_eq!(
            implied.len(),
            1,
            "the folder has a leaf: only the file is implied"
        );
        assert_eq!(implied[0].0, a("blog/likes/store.py"));
        assert_eq!(implied[0].1, Kind::File);
        assert_eq!(
            implied[0]
                .2
                .iter()
                .map(|t| plan.number(t).unwrap())
                .collect::<Vec<_>>(),
            vec!["2", "3", "4"]
        );
    }

    #[test]
    fn with_no_leaf_for_the_folder_or_the_file_both_are_implied() {
        let plan = store_plan(false, false).plan();
        let code = ListCode::parse("blog/models/post.py::Post");
        let tree = GhostTree::build(&plan, &code);
        let names: Vec<String> = tree
            .implied_files()
            .iter()
            .map(|(a, k, _)| format!("{a} {}", k.as_str()))
            .collect();
        assert_eq!(names, vec!["blog/likes folder", "blog/likes/store.py file"]);
    }

    #[test]
    fn a_leaf_alone_in_a_new_file_leaves_it_implied_with_that_leaf_as_its_one_writer() {
        let mut r = Rows::new();
        let top = r.top("Likes");
        r.leaf(
            &top,
            "todo",
            &[T::creates_class(
                "blog/models/like.py::Like",
                "who liked which post",
            )],
        );
        let plan = r.plan();
        let code = ListCode::parse("blog/models/post.py::Post");
        let tree = GhostTree::build(&plan, &code);
        assert_eq!(
            ghosts(&plan, &tree),
            vec![
                "blog/models/like.py file implied",
                "blog/models/like.py::Like class 1"
            ]
        );
        let implied = tree.implied_files();
        assert_eq!(implied.len(), 1, "one writer is enough");
        assert_eq!(implied[0].0, a("blog/models/like.py"));
        assert_eq!(implied[0].2, vec![plan.leaf_ids()[0].clone()]);
    }

    #[test]
    fn a_folder_that_exists_is_no_ghost() {
        let plan = store_plan(true, false).plan();
        let code = ListCode::parse("folder blog/likes\nblog/models/post.py::Post");
        let tree = GhostTree::build(&plan, &code);
        assert_eq!(
            ghosts(&plan, &tree),
            vec![
                "blog/likes/store.py file 1",
                "blog/likes/store.py::count_likes function 3",
                "blog/likes/store.py::has_liked function 4",
                "blog/likes/store.py::save_like function 2",
            ]
        );
    }

    #[test]
    fn a_ghost_that_is_here_is_no_ghost_and_the_touch_stays() {
        let plan = store_plan(true, true).plan();
        let code = ListCode::parse("blog/likes/store.py::save_like\nblog/models/post.py::Post");
        let tree = GhostTree::build(&plan, &code);
        assert_eq!(
            ghosts(&plan, &tree),
            vec![
                "blog/likes/store.py::count_likes function 4",
                "blog/likes/store.py::has_liked function 5",
            ],
            "the folder, the file and save_like are in the code: not ghosts"
        );
        assert_eq!(
            tree.created_here()
                .iter()
                .map(|(a, t)| format!("{a} by {}", plan.number(t).unwrap()))
                .collect::<Vec<_>>(),
            vec![
                "blog/likes by 1",
                "blog/likes/store.py by 2",
                "blog/likes/store.py::save_like by 3"
            ],
            "the touches stay: created by 1, 2, 3"
        );
        // the touch is still on its leaf
        assert_eq!(
            plan.touches(&n(&plan, "3"))[0].node,
            a("blog/likes/store.py::save_like")
        );
        // `find` says which it is
        assert!(matches!(
            tree.find(&a("blog/likes/store.py::save_like"), None),
            Presence::Here(_)
        ));
        assert!(matches!(
            tree.find(&a("blog/likes/store.py::count_likes"), None),
            Presence::Ghost(_)
        ));
        assert!(matches!(
            tree.find(&a("blog/likes/other.py"), None),
            Presence::Nothing(_)
        ));
    }

    #[test]
    fn find_gives_what_is_near_a_node_that_is_nowhere() {
        let plan = store_plan(true, true).plan();
        let code = ListCode::parse("blog/other.py::has_liked");
        let tree = GhostTree::build(&plan, &code);
        // `has_liked` is a ghost in store.py; in other.py it is real: a ghost at one address is no ghost at the other
        assert!(matches!(
            tree.find(&a("blog/other.py::has_liked"), None),
            Presence::Here(_)
        ));
        match tree.find(&a("blog/else.py::has_liked"), None) {
            Presence::Nothing(near) => assert_eq!(near, vec![a("blog/other.py::has_liked")]),
            other => panic!("{other:?}"),
        }
    }

    /// The refusals of one plan, as `kind: numbers`.
    fn refused(r: &Rows, code: &str) -> Vec<(RefusalKind, Vec<String>, String)> {
        let plan = r.plan();
        let code = ListCode::parse(code);
        let tree = GhostTree::build(&plan, &code);
        tree.refusals()
            .iter()
            .map(|x| {
                (
                    x.kind.clone(),
                    x.tasks
                        .iter()
                        .map(|t| plan.number(t).unwrap().to_string())
                        .collect(),
                    x.why.clone(),
                )
            })
            .collect()
    }

    #[test]
    fn app_and_app_differing_only_by_case_are_refused_with_both_named() {
        let mut r = Rows::new();
        let top = r.top("Case");
        r.leaf(
            &top,
            "todo",
            &[T::creates_file("App/x.py", "the first file of the app")],
        );
        r.leaf(
            &top,
            "todo",
            &[T::creates_file("app/y.py", "the second file of the app")],
        );
        let got = refused(&r, "");
        assert_eq!(
            got.len(),
            1,
            "one refusal for the folders, not one more for each file under them: {got:#?}"
        );
        assert_eq!(got[0].0, RefusalKind::CaseClash);
        assert_eq!(got[0].1, vec!["1", "2"]);
        assert!(
            got[0].2.contains("`App`") && got[0].2.contains("`app`"),
            "{}",
            got[0].2
        );
    }

    #[test]
    fn a_path_that_is_a_file_in_one_task_and_a_folder_in_another_is_refused() {
        let mut r = Rows::new();
        let top = r.top("Clash");
        r.leaf(
            &top,
            "todo",
            &[T::creates_file("a/b", "a file called b, with no extension")],
        );
        r.leaf(
            &top,
            "todo",
            &[T::creates_file("a/b/c.py", "a file inside the folder b")],
        );
        let got = refused(&r, "");
        assert_eq!(got.len(), 1, "{got:#?}");
        assert_eq!(got[0].0, RefusalKind::PathClash);
        assert_eq!(got[0].1, vec!["1", "2"]);
        assert!(
            got[0].2.contains("`a/b`") && got[0].2.contains("file") && got[0].2.contains("folder"),
            "{}",
            got[0].2
        );
    }

    #[test]
    fn a_file_in_the_code_where_the_plan_wants_a_folder_is_refused_too() {
        let mut r = Rows::new();
        let top = r.top("Clash");
        r.leaf(
            &top,
            "todo",
            &[T::creates_file("a/b/c.py", "a file inside the folder b")],
        );
        let got = refused(&r, "file a/b");
        assert_eq!(got.len(), 1, "{got:#?}");
        assert_eq!(got[0].0, RefusalKind::PathClash);
        assert!(got[0].2.contains("in the code"), "{}", got[0].2);
    }

    #[test]
    fn a_function_planned_in_a_file_with_no_driver_is_refused() {
        let mut r = Rows::new();
        let top = r.top("Notes");
        r.leaf(
            &top,
            "todo",
            &[T::creates(
                "notes.md::intro",
                "the introduction of the notes",
            )],
        );
        let got = refused(&r, "");
        assert_eq!(got.len(), 1, "{got:#?}");
        assert_eq!(got[0].0, RefusalKind::NoDriver);
        assert_eq!(got[0].1, vec!["1"]);
        assert!(got[0].2.contains("notes.md"), "{}", got[0].2);
        // the same function in a Python file is fine, and so is a TypeScript one
        let mut ok = Rows::new();
        let top = ok.top("Fine");
        ok.leaf(
            &top,
            "todo",
            &[T::creates("a.py::f", "a function of the module")],
        );
        ok.leaf(
            &top,
            "todo",
            &[T::creates("web/api.ts::g", "a function of the client")],
        );
        assert_eq!(refused(&ok, "").len(), 0);
    }

    #[test]
    fn a_method_planned_in_a_function_is_refused() {
        let mut r = Rows::new();
        let top = r.top("Method");
        r.leaf(
            &top,
            "todo",
            &[T::creates("a.py::helper", "a function that formats a line")],
        );
        r.leaf(
            &top,
            "todo",
            &[T::creates(
                "a.py::helper.run",
                "a method of what is not a class",
            )],
        );
        let got = refused(&r, "");
        assert_eq!(got.len(), 1, "{got:#?}");
        assert_eq!(got[0].0, RefusalKind::NotAClass);
        // and the code's own function counts the same
        let mut r = Rows::new();
        let top = r.top("Method");
        r.leaf(
            &top,
            "todo",
            &[T::creates(
                "a.py::helper.run",
                "a method of what is not a class",
            )],
        );
        let got = refused(&r, "function a.py::helper");
        assert_eq!(got.len(), 1, "{got:#?}");
        assert_eq!(got[0].0, RefusalKind::NotAClass);
        // a class is fine
        assert_eq!(refused(&r, "class a.py::helper").len(), 0);
    }

    #[test]
    fn dropped_tasks_and_drafts_make_no_ghost() {
        let mut r = Rows::new();
        let top = r.top("Likes");
        r.leaf(
            &top,
            "dropped",
            &[T::creates(
                "blog/likes.py::gone",
                "called off before it began",
            )],
        );
        r.draft(&top, "later");
        r.leaf(
            &top,
            "todo",
            &[T::creates(
                "blog/likes.py::kept",
                "the one that is still wanted",
            )],
        );
        let plan = r.plan();
        let code = ListCode::parse("blog/models/post.py::Post");
        let tree = GhostTree::build(&plan, &code);
        assert_eq!(
            ghosts(&plan, &tree),
            vec![
                "blog/likes.py file implied",
                "blog/likes.py::kept function 3"
            ]
        );
    }
}
