//! The Order, ready to draw (`docs/29-tasks/screens/02-the-screens-plan.md` §5.4, `build/05` TK34a): what comes after what, and the longest chain. **Order, not time**: nobody
//! estimated anything. Every lane, column, arrow, reason and count is made here (P1): the page draws what it is given.
//!
//! - **a lane** is a task one level under the focus, with its leaves in the order they can be done. At the top the lanes are the units (an idea is no lane: it is the Backlog's, and has
//!   no leaves). When what is under the focus is leaves only, there is one lane, the focus itself.
//! - **a column** is *now* (0: ready, in work, or done) and then one more for each need the leaf still waits on, **the longest way**: a leaf's column is one more than the highest column of
//!   the leaves it waits for. Only the needs that are not met and whose holder has not started count (as *next up* counts them). The columns are of what is under the focus.
//! - **an arrow** is a need between two leaves, from the one that is waited for to the one that waits, with its reason in a few words, whether it was given by hand (`need`), and whether it
//!   goes from one lane to another. A need that is met is an arrow too (it says what was waited for) and says so.
//! - **the longest chain** under the focus: the leaves of the longest way, and its length. A tie is broken by the plan's order.
//! - on each leaf, how many wait for it: the same count as *next up*.
//! - a lane's **commit points** (`model/00` §4): a task with `commit` under it, put after the last of its leaves in the lane's order; and its **due date**, said as the List says it.
//!
//! A need that points to a leaf outside what is under the focus is not an arrow: it is on the leaf that waits, as `outside`, with its words.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;

use super::address::Address;
use super::brief;
use super::compute::{Computed, Need, NeedKind, Shown};
use super::day::Day;
use super::frame::{Frame, focus_of, frame, no_store_frame};
use super::id::TaskId;
use super::list::{ListDue, plural};
use super::log::Log;
use super::plan::{Plan, Problem};
use super::sections::verb_of;
use super::serve::{Draw, RowView};
use super::task::CommitMark;

use super::overview::OverviewAsk;

/// What the Order says when there is nothing to order under the focus.
pub const NOTHING_TO_ORDER: &str = "nothing to put in order here: no leaf is under it";

// ------------------------------------------------------------------------------------------------------------------ what is asked

/// What the page has picked in the Order: a leaf, or an arrow (its two ends).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    Leaf(TaskId),
    Arrow(TaskId, TaskId),
}

/// What a request for the Order asks: where it is, and what the page has picked (TK34c): the answer then says the **chain** of the pick.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OrderAsk {
    /// the task the page is focused on; none is the project
    pub focus: Option<TaskId>,
    pub pick: Option<Pick>,
}

impl OrderAsk {
    /// The ask from the words of a request. A leaf and an arrow together are refused: the page holds one pick.
    pub fn from_words(
        focus: Option<&str>,
        leaf: Option<&str>,
        arrow: Option<(&str, &str)>,
    ) -> Result<OrderAsk, String> {
        let id = |text: &str| TaskId::parse(text).map_err(|_| format!("`{text}` is no task id"));
        let pick = match (leaf.filter(|l| !l.is_empty()), arrow) {
            (Some(_), Some(_)) => {
                return Err("ask for the chain of a leaf or of an arrow, not both".to_string());
            }
            (Some(leaf), None) => Some(Pick::Leaf(id(leaf)?)),
            (None, Some((from, to))) => Some(Pick::Arrow(id(from)?, id(to)?)),
            (None, None) => None,
        };
        Ok(OrderAsk {
            focus: OverviewAsk::from_words(focus)?.focus,
            pick,
        })
    }

    /// The ask as one text: what the core keeps an answer under.
    pub fn key(&self) -> String {
        let focus = self
            .focus
            .as_ref()
            .map_or(String::new(), ToString::to_string);
        match &self.pick {
            None => focus,
            Some(Pick::Leaf(l)) => format!("{focus}|{l}"),
            Some(Pick::Arrow(f, t)) => format!("{focus}|{f}>{t}"),
        }
    }

    /// The part of the ask every view has: where the page is.
    fn base(&self) -> OverviewAsk {
        OverviewAsk {
            focus: self.focus.clone(),
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ what is answered

/// A column: its number and its word. *now*, *then*, *after that*, and then *after that +1*, …
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Column {
    pub index: usize,
    pub title: String,
}

/// A task a leaf waits for, that is not under the focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outside {
    pub id: String,
    pub number: Option<String>,
    /// the task as the plan names it: `2 Follow users`
    pub line: String,
    /// the words: `reads Post, which 2.1 creates`
    pub reason: String,
}

/// A leaf, in its lane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OrderLeaf {
    #[serde(flatten)]
    pub row: RowView,
    pub column: usize,
    /// how many leaves wait for this one (the same count as *next up*)
    pub waited_for: usize,
    /// `3 wait for it`; none for 0
    pub waited_words: Option<String>,
    /// the leaf is on the longest chain
    pub chain: bool,
    /// what it also waits for, outside what is under the focus
    pub outside: Vec<Outside>,
}

/// A commit point on a lane: where the work will be saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Commit {
    pub number: usize,
    /// the task that carries the mark
    pub task: String,
    /// the leaf that closes it: the last of its leaves in the lane
    pub after: String,
    pub after_number: Option<String>,
    pub message: String,
    /// `commit 1: after 1.1.3`
    pub text: String,
}

/// One lane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lane {
    #[serde(flatten)]
    pub row: RowView,
    /// its date, as the List says it: on the task that carries it, and below it only when late
    pub due: Option<ListDue>,
    pub commits: Vec<Commit>,
    /// in the order they can be done: by column, then the plan's
    pub leaves: Vec<OrderLeaf>,
}

/// A need between two leaves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Arrow {
    /// the leaf that is waited for
    pub from: String,
    /// the leaf that waits
    pub to: String,
    pub from_lane: String,
    pub to_lane: String,
    /// from one lane to another: a plan that waits for another is what a manager must see
    pub between: bool,
    /// given by hand (`vnoc task need`)
    pub by_hand: bool,
    /// where it comes from: `ghost` · `giver` · `order` · `removal` · `typed`
    pub kind: &'static str,
    /// the giver is closed: it waits for nothing any more
    pub met: bool,
    /// on the longest chain
    pub chain: bool,
    /// `reads save_like, which 1.1.2 creates`
    pub reason: String,
    /// the whole: `1.2.1 reads save_like, which 1.1.2 creates`
    pub sentence: String,
}

/// The head: where the order stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OrderHead {
    pub title: String,
    /// `3 lanes · 11 leaves`
    pub size: String,
    pub leaves: usize,
    /// the length of the longest chain in leaves; 0 when nothing waits for anything
    pub chain_length: usize,
    /// `the longest chain: 4 leaves`; `nothing waits for anything` when there is none
    pub chain_words: String,
    /// the leaves of the chain, first to last
    pub chain: Vec<String>,
}

/// What was picked, as the answer says it back: the page draws the chain only while it is the one it asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PickedOf {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leaf: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrow: Option<PickedArrow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PickedArrow {
    pub from: String,
    pub to: String,
}

/// The chain of a picked leaf or arrow (TK34c): **every leaf it waits for, and what those wait for; every leaf that waits for it, and so on**; and the arrows between them. For an arrow: the chain before its start
/// and after its end, with its two ends and the arrow itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OrderSelection {
    pub of: PickedOf,
    /// the leaves of the chain, the picked ones among them, in the plan's order
    pub leaves: Vec<String>,
    /// the arrows between them, in the order of `arrows`
    pub arrows: Vec<PickedArrow>,
}

/// The Order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OrderView {
    #[serde(flatten)]
    pub frame: Frame,
    pub head: OrderHead,
    pub columns: Vec<Column>,
    pub lanes: Vec<Lane>,
    pub arrows: Vec<Arrow>,
    /// what to say when there is no lane
    pub empty: Option<String>,
    /// the chain of what the ask picked; not in an answer to an ask that picked nothing, or a leaf that is not in view
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<OrderSelection>,
}

/// The word of a column.
pub fn column_word(index: usize) -> String {
    match index {
        0 => "now".to_string(),
        1 => "then".to_string(),
        2 => "after that".to_string(),
        n => format!("after that +{}", n - 2),
    }
}

/// The Order of a project with no store.
pub fn no_store(ask: &OrderAsk, today: Day, folder: &str) -> OrderView {
    OrderView {
        frame: no_store_frame(&ask.base(), today, folder),
        head: head("", 0, 0, 0, Vec::new()),
        columns: Vec::new(),
        lanes: Vec::new(),
        arrows: Vec::new(),
        empty: None,
        selection: None,
    }
}

fn head(title: &str, lanes: usize, leaves: usize, length: usize, chain: Vec<String>) -> OrderHead {
    OrderHead {
        title: title.to_string(),
        size: if lanes == 0 {
            String::new()
        } else {
            format!(
                "{} · {}",
                plural(lanes, "lane", "lanes"),
                plural(leaves, "leaf", "leaves")
            )
        },
        leaves,
        chain_length: length,
        chain_words: if length >= 2 {
            format!("the longest chain: {}", plural(length, "leaf", "leaves"))
        } else {
            "nothing waits for anything".to_string()
        },
        chain,
    }
}

// ------------------------------------------------------------------------------------------------------------------ making it

/// Whether a task is an idea (`screens/02` §5.5): a draft that stands directly under a task above the units, with the mark `unit` or without it. It is the Backlog's, never a lane.
pub(super) fn is_idea(plan: &Plan, computed: &Computed, id: &TaskId) -> bool {
    computed.shown(id) == Some(Shown::Draft)
        && plan
            .parent(id)
            .is_some_and(|p| computed.item(p).is_some_and(|i| i.unit.is_none()))
}

/// The leaves of the work at or under `id`, in the plan's order: no subtasks, not a ripple, not dropped.
fn open_leaves(plan: &Plan, computed: &Computed, id: &TaskId, out: &mut Vec<TaskId>) {
    if computed.shown(id) == Some(Shown::Dropped) {
        return;
    }
    let children = plan.children(id);
    if children.is_empty() {
        if plan.task(id).is_some_and(|n| !n.file.is_ripple()) {
            out.push(id.clone());
        }
        return;
    }
    for child in children {
        open_leaves(plan, computed, child, out);
    }
}

/// The units under a task above units, in the plan's order.
fn units_under(plan: &Plan, computed: &Computed, id: &TaskId, out: &mut Vec<TaskId>) {
    for child in plan.children(id) {
        if computed.shown(child) == Some(Shown::Dropped) {
            continue;
        }
        let unit = computed.item(child).and_then(|i| i.unit.as_ref()) == Some(child);
        if unit {
            out.push(child.clone());
        } else if !plan.children(child).is_empty() {
            units_under(plan, computed, child, out);
        }
    }
}

/// The lanes of a focus: the tasks that each hold a row of the Order.
fn lanes_of(draw: &Draw, focus: Option<&TaskId>) -> Vec<TaskId> {
    let (plan, computed) = (draw.plan, draw.computed);
    match focus {
        None => draw
            .tops()
            .0
            .into_iter()
            .filter(|t| !is_idea(plan, computed, t))
            .collect(),
        Some(f) => {
            let above_units = computed.item(f).is_some_and(|i| i.unit.is_none());
            if above_units {
                let mut units = Vec::new();
                units_under(plan, computed, f, &mut units);
                units.retain(|u| !is_idea(plan, computed, u));
                return units;
            }
            let kids: Vec<TaskId> = plan
                .children(f)
                .iter()
                .filter(|c| computed.shown(c) != Some(Shown::Dropped))
                .cloned()
                .collect();
            if kids.is_empty() {
                Vec::new()
            } else if kids.iter().all(|k| plan.children(k).is_empty()) {
                // leaves only: one lane, the focus itself
                vec![f.clone()]
            } else {
                kids
            }
        }
    }
}

/// How two leaves are tied, over every need between them.
struct Pair {
    needs: Vec<Need>,
}

impl Pair {
    fn met(&self) -> bool {
        self.needs.iter().all(|n| n.met)
    }

    fn by_hand(&self) -> bool {
        self.needs.iter().any(|n| n.kind == NeedKind::Typed)
    }

    /// The need that says the most: by hand first, then what is read, then an order inside a unit, then a removal.
    fn main(&self) -> &Need {
        let rank = |k: NeedKind| match k {
            NeedKind::Typed => 0,
            NeedKind::Ghost => 1,
            NeedKind::Giver => 2,
            NeedKind::Removal => 3,
            NeedKind::Order => 4,
            NeedKind::After => 5,
        };
        self.needs
            .iter()
            .min_by_key(|n| rank(n.kind))
            .expect("a pair has a need")
    }
}

fn kind_word(kind: NeedKind) -> &'static str {
    match kind {
        NeedKind::Ghost => "ghost",
        NeedKind::Giver => "giver",
        NeedKind::Order => "order",
        NeedKind::Removal => "removal",
        NeedKind::Typed => "typed",
        NeedKind::After => "after",
    }
}

/// The number the plan gives a task, else what it calls it.
fn number_of(plan: &Plan, id: &TaskId) -> String {
    plan.number(id)
        .map_or_else(|| plan.label(id), str::to_string)
}

/// A need in a few words, from the leaf that waits: `reads save_like, which 1.1.2 creates`.
fn reason_of(plan: &Plan, holder: &TaskId, giver: &TaskId, pair: &Pair) -> String {
    let need = pair.main();
    let theirs = number_of(plan, giver);
    let node = need.nodes.first();
    let name = |n: &Address| format!("`{}`", brief::short_name(n));
    match need.kind {
        NeedKind::Typed => match &need.why {
            Some(why) => format!("by hand: {why}"),
            None => format!("by hand: not before {theirs}"),
        },
        NeedKind::Ghost | NeedKind::Giver => {
            let own = node.and_then(|n| plan.touches(holder).iter().find(|t| &t.node == n));
            let gives = node.and_then(|n| plan.touches(giver).iter().find(|t| &t.node == n));
            let draft = need.kind == NeedKind::Giver;
            match (own, node) {
                (Some(touch), Some(n)) => {
                    let verb = gives.map_or(if draft { "will give" } else { "makes" }, |t| {
                        verb_of(t.role)
                    });
                    format!("{} {}, which {theirs} {verb}", verb_of(touch.role), name(n))
                }
                // the node it writes in: the file or the folder the other leaf makes
                (None, Some(n)) => format!("writes in {}, which {theirs} makes", name(n)),
                _ => format!("needs {theirs}"),
            }
        }
        NeedKind::Order => match node {
            Some(n) => format!("goes after {theirs}: both write {}", name(n)),
            None => format!("goes after {theirs}"),
        },
        NeedKind::Removal => match node {
            Some(n) => format!("uses {}, which {theirs} removes", name(n)),
            None => format!("uses what {theirs} removes"),
        },
        NeedKind::After => format!("goes after {theirs}"),
    }
}

/// What the page picked and the chain of it: the pick as said back, its leaves, and the pairs (giver, holder) the walk crossed.
type Chain<'a> = (
    PickedOf,
    HashSet<&'a TaskId>,
    HashSet<(&'a TaskId, &'a TaskId)>,
);

/// What a leaf waits for and what waits for it, walked as far as it goes: the leaves and the pairs (giver, holder) the walk crosses. A loop that is read is cut by the visited set.
fn walk<'a>(
    start: &'a TaskId,
    next: &HashMap<&'a TaskId, Vec<&'a TaskId>>,
    forward: bool,
) -> (HashSet<&'a TaskId>, Vec<(&'a TaskId, &'a TaskId)>) {
    let mut seen: HashSet<&TaskId> = HashSet::new();
    let mut edges = Vec::new();
    let mut stack = vec![start];
    seen.insert(start);
    while let Some(id) = stack.pop() {
        for other in next.get(id).into_iter().flatten() {
            edges.push(if forward { (id, *other) } else { (*other, id) });
            if seen.insert(other) {
                stack.push(other);
            }
        }
    }
    (seen, edges)
}

/// The Order, under the focus the ask names, at `today`.
pub fn order(
    plan: &Plan,
    problems: &[Problem],
    computed: &Computed,
    rev: u64,
    ask: &OrderAsk,
    today: Day,
) -> OrderView {
    let logs: BTreeMap<TaskId, Log> = BTreeMap::new();
    let draw = Draw {
        plan,
        computed,
        logs: &logs,
    };
    let (focus, focus_gone) = focus_of(plan, computed, &ask.base());
    let lane_tasks = lanes_of(&draw, focus.as_ref());

    let position: HashMap<TaskId, usize> = plan
        .depth_first()
        .into_iter()
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect();
    let at = |id: &TaskId| position.get(id).copied().unwrap_or(usize::MAX);

    // the leaves of each lane, and the lane of each leaf
    let mut lane_leaves: Vec<Vec<TaskId>> = Vec::new();
    let mut lane_of: HashMap<TaskId, usize> = HashMap::new();
    for (i, lane) in lane_tasks.iter().enumerate() {
        let mut leaves = Vec::new();
        open_leaves(plan, computed, lane, &mut leaves);
        for leaf in &leaves {
            lane_of.insert(leaf.clone(), i);
        }
        lane_leaves.push(leaves);
    }
    let total = lane_of.len();

    // the needs between the leaves in view: one pair for each (giver, holder); and what the leaves wait for that is not in view
    let mut pairs: BTreeMap<(TaskId, TaskId), Pair> = BTreeMap::new();
    let mut outside: HashMap<TaskId, Vec<(TaskId, Pair)>> = HashMap::new();
    let mut under_cache: HashMap<TaskId, Vec<TaskId>> = HashMap::new();
    for need in computed.needs() {
        if !lane_of.contains_key(&need.holder) {
            continue;
        }
        let givers: Vec<TaskId> = if plan.children(&need.on).is_empty() {
            vec![need.on.clone()]
        } else {
            under_cache
                .entry(need.on.clone())
                .or_insert_with(|| {
                    let mut leaves = Vec::new();
                    open_leaves(plan, computed, &need.on, &mut leaves);
                    leaves
                })
                .clone()
        };
        for giver in givers {
            if giver == need.holder {
                continue;
            }
            if lane_of.contains_key(&giver) {
                pairs
                    .entry((giver, need.holder.clone()))
                    .or_insert_with(|| Pair { needs: Vec::new() })
                    .needs
                    .push(need.clone());
            } else if !need.met && computed.shown(&giver) != Some(Shown::Dropped) {
                let list = outside.entry(need.holder.clone()).or_default();
                match list.iter_mut().find(|(g, _)| *g == giver) {
                    Some((_, pair)) => pair.needs.push(need.clone()),
                    None => list.push((
                        giver,
                        Pair {
                            needs: vec![need.clone()],
                        },
                    )),
                }
            }
        }
    }

    // a leaf's column: one more than the highest column of the leaves it still waits for
    let mut waits_on: HashMap<&TaskId, Vec<&TaskId>> = HashMap::new();
    for ((giver, holder), pair) in &pairs {
        if !pair.met() && computed.not_started(holder) {
            waits_on.entry(holder).or_default().push(giver);
        }
    }
    for list in waits_on.values_mut() {
        list.sort_by_key(|g| at(g));
    }
    let mut column: HashMap<TaskId, usize> = HashMap::new();
    for leaf in lane_of.keys() {
        // an iterative walk: a plan of a thousand leaves in a line is no recursion's depth. A loop is refused when it is made; one that is read is cut where it closes
        let mut stack: Vec<(TaskId, usize)> = vec![(leaf.clone(), 0)];
        let mut on_path: HashSet<TaskId> = HashSet::new();
        while let Some((id, next)) = stack.pop() {
            if column.contains_key(&id) {
                continue;
            }
            let givers = waits_on.get(&id).map_or(&[][..], |g| g.as_slice());
            if next == 0 {
                on_path.insert(id.clone());
            }
            if let Some(g) = givers.get(next) {
                stack.push((id.clone(), next + 1));
                if !column.contains_key(*g) && !on_path.contains(*g) {
                    stack.push(((*g).clone(), 0));
                }
            } else {
                let col = givers
                    .iter()
                    .filter_map(|g| column.get(*g))
                    .map(|c| c + 1)
                    .max()
                    .unwrap_or(0);
                column.insert(id.clone(), col);
                on_path.remove(&id);
            }
        }
    }

    // the longest chain, the last of the leaves of the highest column, walked back by the first leaf that holds it up
    let top_column = column.values().copied().max().unwrap_or(0);
    let mut chain: Vec<TaskId> = Vec::new();
    if top_column >= 1 {
        let mut ends: Vec<&TaskId> = column
            .iter()
            .filter(|(_, c)| **c == top_column)
            .map(|(id, _)| id)
            .collect();
        ends.sort_by_key(|id| at(id));
        let mut current = ends[0].clone();
        chain.push(current.clone());
        for want in (0..top_column).rev() {
            let before = waits_on
                .get(&current)
                .and_then(|g| g.iter().find(|g| column.get(**g) == Some(&want)))
                .map(|g| (*g).clone());
            match before {
                Some(g) => {
                    chain.push(g.clone());
                    current = g;
                }
                None => break,
            }
        }
        chain.reverse();
    }
    let on_chain: HashSet<&TaskId> = chain.iter().collect();
    let chain_edges: HashSet<(&TaskId, &TaskId)> =
        chain.windows(2).map(|w| (&w[0], &w[1])).collect();

    // the chain of what the page picked (TK34c), over the same needs the columns are made from: what each leaf still waits for, and what waits for it
    let selection: Option<Chain> = {
        let mut holds: HashMap<&TaskId, Vec<&TaskId>> = HashMap::new();
        for (holder, givers) in &waits_on {
            for giver in givers {
                holds.entry(*giver).or_default().push(*holder);
            }
        }
        let in_view = |id: &TaskId| lane_of.contains_key(id);
        match &ask.pick {
            Some(Pick::Leaf(leaf)) if in_view(leaf) => {
                let (before, back) = walk(leaf, &waits_on, false);
                let (after, forth) = walk(leaf, &holds, true);
                let leaves: HashSet<&TaskId> = before.union(&after).copied().collect();
                let edges = back.into_iter().chain(forth).collect();
                Some((
                    PickedOf {
                        leaf: Some(leaf.to_string()),
                        arrow: None,
                    },
                    leaves,
                    edges,
                ))
            }
            Some(Pick::Arrow(from, to)) if pairs.contains_key(&(from.clone(), to.clone())) => {
                let (before, back) = walk(from, &waits_on, false);
                let (after, forth) = walk(to, &holds, true);
                let leaves: HashSet<&TaskId> = before.union(&after).copied().collect();
                let mut edges: HashSet<(&TaskId, &TaskId)> =
                    back.into_iter().chain(forth).collect();
                edges.insert((from, to));
                Some((
                    PickedOf {
                        leaf: None,
                        arrow: Some(PickedArrow {
                            from: from.to_string(),
                            to: to.to_string(),
                        }),
                    },
                    leaves,
                    edges,
                ))
            }
            _ => None,
        }
    };

    // how many wait for each leaf, as *next up* counts them
    let mut waiters: HashMap<&TaskId, HashSet<&TaskId>> = HashMap::new();
    for need in computed.needs() {
        if !need.met && computed.not_started(&need.holder) {
            waiters.entry(&need.on).or_default().insert(&need.holder);
        }
    }

    // the lanes
    let mut lanes: Vec<Lane> = Vec::new();
    for (i, lane) in lane_tasks.iter().enumerate() {
        let mut leaves: Vec<&TaskId> = lane_leaves[i].iter().collect();
        leaves.sort_by_key(|l| (column.get(*l).copied().unwrap_or(0), at(l)));
        let place: HashMap<&TaskId, usize> =
            leaves.iter().enumerate().map(|(n, l)| (*l, n)).collect();
        let cards: Vec<OrderLeaf> = leaves
            .iter()
            .map(|leaf| {
                let n = waiters.get(*leaf).map_or(0, HashSet::len);
                OrderLeaf {
                    row: draw.row(leaf, plan.parent(leaf), 0),
                    column: column.get(*leaf).copied().unwrap_or(0),
                    waited_for: n,
                    waited_words: match n {
                        0 => None,
                        1 => Some("1 waits for it".to_string()),
                        n => Some(format!("{n} wait for it")),
                    },
                    chain: on_chain.contains(*leaf),
                    outside: outside
                        .get(*leaf)
                        .into_iter()
                        .flatten()
                        .map(|(giver, pair)| Outside {
                            id: giver.to_string(),
                            number: plan.number(giver).map(str::to_string),
                            line: format!(
                                "{} {}",
                                number_of(plan, giver),
                                brief::title_of(plan, giver)
                            ),
                            reason: reason_of(plan, leaf, giver, pair),
                        })
                        .collect(),
                }
            })
            .collect();
        lanes.push(Lane {
            row: draw.row(lane, plan.parent(lane), 0),
            due: brief::due_line(plan, computed, lane, today)
                .filter(|d| d.from.is_none() || d.mark == Some(brief::LATE))
                .map(ListDue::of),
            commits: commits_of(plan, computed, lane, &place),
            leaves: cards,
        });
    }

    let mut arrows: Vec<((usize, usize), Arrow)> = Vec::new();
    for ((giver, holder), pair) in &pairs {
        let main = pair.main();
        let reason = reason_of(plan, holder, giver, pair);
        let key = (at(holder), at(giver));
        arrows.push((
            key,
            Arrow {
                from: giver.to_string(),
                to: holder.to_string(),
                from_lane: lane_tasks[lane_of[giver]].to_string(),
                to_lane: lane_tasks[lane_of[holder]].to_string(),
                between: lane_of[giver] != lane_of[holder],
                by_hand: pair.by_hand(),
                kind: kind_word(main.kind),
                met: pair.met(),
                chain: chain_edges.contains(&(giver, holder)),
                sentence: format!("{} {reason}", number_of(plan, holder)),
                reason,
            },
        ));
    }
    // the plan's order: by the leaf that waits, then by the one it waits for
    arrows.sort_by_key(|(key, _)| *key);
    let arrows: Vec<Arrow> = arrows.into_iter().map(|(_, a)| a).collect();
    let selection = selection.map(|(of, leaves, edges)| {
        let edges: HashSet<(String, String)> = edges
            .into_iter()
            .map(|(g, h)| (g.to_string(), h.to_string()))
            .collect();
        let mut leaves: Vec<&TaskId> = leaves.into_iter().collect();
        leaves.sort_by_key(|l| at(l));
        OrderSelection {
            of,
            leaves: leaves.iter().map(|l| l.to_string()).collect(),
            arrows: arrows
                .iter()
                .filter(|a| edges.contains(&(a.from.clone(), a.to.clone())))
                .map(|a| PickedArrow {
                    from: a.from.clone(),
                    to: a.to.clone(),
                })
                .collect(),
        }
    });

    let columns: Vec<Column> = (0..=if total == 0 { 0 } else { top_column })
        .map(|index| Column {
            index,
            title: column_word(index),
        })
        .collect();
    let title = match &focus {
        Some(f) => brief::title_of(plan, f),
        None => plan
            .roots()
            .iter()
            .find(|r| computed.item(r).is_some_and(|i| i.unit.is_none()))
            .map(|t| brief::title_of(plan, t))
            .unwrap_or_default(),
    };
    let empty = total == 0;
    let chain_ids: Vec<String> = chain.iter().map(ToString::to_string).collect();
    OrderView {
        frame: frame(
            plan,
            problems,
            computed,
            rev,
            focus.as_ref(),
            focus_gone,
            today,
            empty,
        ),
        head: head(
            &title,
            lanes.len(),
            total,
            if chain.is_empty() { 0 } else { chain.len() },
            chain_ids,
        ),
        columns: if empty { Vec::new() } else { columns },
        lanes,
        arrows,
        empty: empty.then(|| NOTHING_TO_ORDER.to_string()),
        selection,
    }
}

/// The commit points of a lane: each task with `commit` at or under it, after the last of its leaves in the lane's order, numbered in that order.
fn commits_of(
    plan: &Plan,
    computed: &Computed,
    lane: &TaskId,
    place: &HashMap<&TaskId, usize>,
) -> Vec<Commit> {
    let mut found: Vec<(usize, TaskId, TaskId, String)> = Vec::new();
    let mut stack = vec![lane.clone()];
    while let Some(id) = stack.pop() {
        if computed.shown(&id) == Some(Shown::Dropped) {
            continue;
        }
        stack.extend(plan.children(&id).iter().cloned());
        let Some(mark) = plan.task(&id).and_then(|n| n.file.commit.as_ref()) else {
            continue;
        };
        let mut leaves = Vec::new();
        open_leaves(plan, computed, &id, &mut leaves);
        let Some((last, n)) = leaves
            .iter()
            .filter_map(|l| place.get(l).map(|n| (l, *n)))
            .max_by_key(|(_, n)| *n)
        else {
            continue;
        };
        let message = match mark {
            CommitMark::Message(m) => m.clone(),
            CommitMark::Auto => brief::title_of(plan, &id),
        };
        found.push((n, id.clone(), last.clone(), message));
    }
    found.sort_by_key(|(n, id, _, _)| (*n, id.to_string()));
    found
        .into_iter()
        .enumerate()
        .map(|(i, (_, task, after, message))| {
            let after_number = plan.number(&after).map(str::to_string);
            Commit {
                number: i + 1,
                text: format!(
                    "commit {}: after {}",
                    i + 1,
                    after_number.clone().unwrap_or_else(|| plan.label(&after))
                ),
                task: task.to_string(),
                after: after.to_string(),
                after_number,
                message,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::compute::compute;
    use super::super::testplan::{Rows, T, n};
    use super::*;

    const CODE: &str = "blog/models/post.py::Post";

    fn today() -> Day {
        Day::parse("2026-12-14").unwrap()
    }

    fn view_of(rows: &Rows, focus: Option<&TaskId>) -> (Plan, OrderView) {
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let ask = OrderAsk {
            focus: focus.cloned(),
            ..OrderAsk::default()
        };
        let view = order(&plan, &[], &computed, 1, &ask, today());
        (plan, view)
    }

    fn columns(view: &OrderView) -> BTreeMap<String, usize> {
        view.lanes
            .iter()
            .flat_map(|l| &l.leaves)
            .map(|l| (l.row.number.clone().unwrap(), l.column))
            .collect()
    }

    /// A unit of one part: `a` makes `X`; `b` reads `X` and makes `Y`; `c` reads `Y`; `d` reads `X`.
    fn chain_rows() -> (Rows, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let unit = r.unit(&top, "Add likes");
        let part = r.group(&unit, "Likes");
        r.leaf(&part, "todo", &[T::creates("a.py::x", "makes x")]);
        r.leaf(
            &part,
            "todo",
            &[
                T::creates("b.py::y", "makes y"),
                T::reads("a.py::x", "uses x"),
            ],
        );
        r.leaf(
            &part,
            "todo",
            &[
                T::creates("c.py::z", "makes z"),
                T::reads("b.py::y", "uses y"),
            ],
        );
        r.leaf(
            &part,
            "todo",
            &[
                T::creates("d.py::w", "makes w"),
                T::reads("a.py::x", "uses x too"),
            ],
        );
        (r, unit)
    }

    #[test]
    fn a_leafs_column_is_one_more_than_the_highest_of_what_it_waits_for_and_the_chain_is_the_longest_way()
     {
        let (rows, _) = chain_rows();
        let (_, view) = view_of(&rows, None);
        let cols = columns(&view);
        assert_eq!(
            cols.into_iter().collect::<Vec<_>>(),
            [
                ("1.1.1".to_string(), 0),
                ("1.1.2".to_string(), 1),
                ("1.1.3".to_string(), 2),
                ("1.1.4".to_string(), 1)
            ]
        );
        assert_eq!(view.head.chain_length, 3);
        assert_eq!(view.head.chain_words, "the longest chain: 3 leaves");
        let numbers: Vec<String> = view.lanes[0]
            .leaves
            .iter()
            .filter(|l| l.chain)
            .map(|l| l.row.number.clone().unwrap())
            .collect();
        assert_eq!(numbers, ["1.1.1", "1.1.2", "1.1.3"]);
        // inside the lane, by column and then the plan's
        let order: Vec<&str> = view.lanes[0]
            .leaves
            .iter()
            .map(|l| l.row.number.as_deref().unwrap())
            .collect();
        assert_eq!(order, ["1.1.1", "1.1.2", "1.1.4", "1.1.3"]);
        assert_eq!(view.lanes[0].leaves[0].waited_for, 2);
        assert_eq!(
            view.lanes[0].leaves[0].waited_words.as_deref(),
            Some("2 wait for it")
        );
        assert_eq!(
            view.lanes[0].leaves[1].waited_words.as_deref(),
            Some("1 waits for it")
        );
        assert_eq!(view.lanes[0].leaves[3].waited_words, None);
        // the arrows: the chain's two are marked, the other is not
        let marked: Vec<bool> = view.arrows.iter().map(|a| a.chain).collect();
        assert_eq!(marked, [true, true, false], "{:?}", view.arrows);
    }

    #[test]
    fn two_chains_of_one_length_give_the_one_that_comes_first_in_the_plan() {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let unit = r.unit(&top, "Two ways");
        let part = r.group(&unit, "Ways");
        let first = r.leaf(&part, "todo", &[T::creates("a.py::x", "x")]);
        let second = r.leaf(&part, "todo", &[T::creates("b.py::y", "y")]);
        r.leaf(
            &part,
            "todo",
            &[T::creates("c.py::z", "z"), T::reads("b.py::y", "y")],
        );
        r.leaf(
            &part,
            "todo",
            &[T::creates("d.py::w", "w"), T::reads("a.py::x", "x")],
        );
        let (_, view) = view_of(&r, None);
        assert_eq!(view.head.chain_length, 2);
        // the end of the chain is the first leaf of the last column: the one that reads `y` comes first
        let chain: Vec<&String> = view.head.chain.iter().collect();
        assert_eq!(*chain[0], second.to_string());
        assert_ne!(*chain[0], first.to_string());
    }

    #[test]
    fn a_need_that_is_met_is_an_arrow_and_puts_no_leaf_after_its_giver_and_a_started_leaf_is_now() {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let unit = r.unit(&top, "Add likes");
        let part = r.group(&unit, "Likes");
        r.leaf(&part, "done", &[T::creates("a.py::x", "x")]);
        r.leaf(
            &part,
            "todo",
            &[T::creates("b.py::y", "y"), T::reads("a.py::x", "x")],
        );
        r.leaf(
            &part,
            "doing",
            &[T::creates("c.py::z", "z"), T::reads("b.py::y", "y")],
        );
        let (_, view) = view_of(&r, None);
        let cols = columns(&view);
        assert_eq!(cols["1.1.2"], 0, "its giver is done: it is ready");
        assert_eq!(
            cols["1.1.3"], 0,
            "in hand: now, though its giver is not done"
        );
        let met: Vec<(bool, bool)> = view.arrows.iter().map(|a| (a.met, a.chain)).collect();
        assert_eq!(met, [(true, false), (false, false)]);
        assert_eq!(view.head.chain_length, 0);
        assert_eq!(view.head.chain_words, "nothing waits for anything");
    }

    #[test]
    fn a_need_on_a_leaf_outside_the_focus_is_on_the_leaf_that_waits_and_is_no_arrow() {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let likes = r.unit(&top, "Add likes");
        let giver = r.leaf(&likes, "todo", &[T::creates("a.py::x", "x")]);
        let follows = r.unit(&top, "Follow users");
        r.leaf(
            &follows,
            "todo",
            &[T::creates("b.py::y", "y"), T::reads("a.py::x", "x")],
        );
        // the whole project: one arrow, between two lanes
        let (_, view) = view_of(&r, None);
        assert_eq!(view.arrows.len(), 1);
        assert!(view.arrows[0].between);
        assert_eq!(columns(&view)["2.1"], 1);
        // under follows alone: the leaf is now, and says what it waits for
        let plan = r.plan();
        let (_, inside) = view_of(&r, Some(&n(&plan, "2")));
        assert!(inside.arrows.is_empty());
        let leaf = &inside.lanes[0].leaves[0];
        assert_eq!(leaf.column, 0);
        assert_eq!(leaf.outside.len(), 1);
        assert_eq!(leaf.outside[0].id, giver.to_string());
        assert_eq!(leaf.outside[0].reason, "reads `x`, which 1.1 creates");
    }

    #[test]
    fn an_idea_is_no_lane_and_a_part_of_leaves_is_one_lane_of_itself() {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let unit = r.unit(&top, "Add likes");
        let part = r.group(&unit, "Likes");
        r.leaf(&part, "todo", &[T::creates("a.py::x", "x")]);
        r.leaf(&part, "todo", &[T::creates("b.py::y", "y")]);
        r.draft(&top, "Tags on a post");
        let (plan, top_view) = view_of(&r, None);
        let lanes: Vec<&str> = top_view.lanes.iter().map(|l| l.row.line.as_str()).collect();
        assert_eq!(lanes, ["Add likes"], "the idea is the Backlog's");
        // focused on a part of leaves: one lane, the part
        let (_, inside) = view_of(&r, Some(&n(&plan, "1.1")));
        assert_eq!(inside.lanes.len(), 1);
        assert_eq!(inside.lanes[0].row.line, "Likes");
        assert_eq!(inside.lanes[0].leaves.len(), 2);
        // a leaf has no lane
        let (_, none) = view_of(&r, Some(&n(&plan, "1.1.1")));
        assert!(none.lanes.is_empty());
        assert_eq!(none.empty.as_deref(), Some(NOTHING_TO_ORDER));
    }

    #[test]
    fn how_many_wait_for_a_leaf_is_what_next_up_counts_and_a_commit_point_is_after_the_last_leaf_of_its_task()
     {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let unit = r.unit(&top, "Add likes");
        let part = r.raw(
            Some(&unit),
            None,
            "title = \"Store\"\ncommit = \"likes: store them\"\n",
            &[],
        );
        r.leaf(&part, "todo", &[T::creates("a.py::x", "x")]);
        r.leaf(
            &part,
            "todo",
            &[T::creates("b.py::y", "y"), T::reads("a.py::x", "x")],
        );
        let plan = r.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let view = order(&plan, &[], &computed, 1, &OrderAsk::default(), today());
        for lane in &view.lanes {
            for leaf in &lane.leaves {
                let id = TaskId::parse(&leaf.row.id).unwrap();
                assert_eq!(leaf.waited_for, computed.waited_for_by(&id).len());
            }
        }
        let lane = &view.lanes[0];
        assert_eq!(lane.commits.len(), 1);
        assert_eq!(lane.commits[0].text, "commit 1: after 1.1.2");
        assert_eq!(lane.commits[0].message, "likes: store them");
    }

    #[test]
    fn a_loop_that_is_read_is_cut_where_it_closes_and_does_not_end_the_answer() {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let unit = r.unit(&top, "Add likes");
        let part = r.group(&unit, "Likes");
        let a = r.leaf(&part, "todo", &[T::creates("a.py::x", "x")]);
        let b = r.leaf(&part, "todo", &[T::creates("b.py::y", "y")]);
        r.needs(&a, &b);
        r.needs(&b, &a);
        let (_, view) = view_of(&r, None);
        assert_eq!(view.lanes[0].leaves.len(), 2);
        assert!(columns(&view).values().all(|c| *c <= 1));
    }

    /// The numbers of the leaves of a view's selection, and its arrows as `from → to` numbers.
    fn picked(view: &OrderView) -> (Vec<String>, Vec<String>) {
        let number_of = |id: &str| -> String {
            view.lanes
                .iter()
                .flat_map(|l| &l.leaves)
                .find(|l| l.row.id == id)
                .and_then(|l| l.row.number.clone())
                .unwrap_or_default()
        };
        let sel = view.selection.as_ref().expect("a selection");
        (
            sel.leaves.iter().map(|l| number_of(l)).collect(),
            sel.arrows
                .iter()
                .map(|a| format!("{} → {}", number_of(&a.from), number_of(&a.to)))
                .collect(),
        )
    }

    fn ask_of(rows: &Rows, pick: Pick) -> OrderView {
        let plan = rows.plan();
        let code = ListCode::parse(CODE);
        let computed = compute(&plan, &code);
        let ask = OrderAsk {
            focus: None,
            pick: Some(pick),
        };
        order(&plan, &[], &computed, 1, &ask, today())
    }

    #[test]
    fn the_chain_of_a_leaf_is_what_it_waits_for_and_what_waits_for_it_both_ways_and_the_arrows_between_and_no_leaf_of_another_branch()
     {
        let (rows, _) = chain_rows();
        let plan = rows.plan();
        // 1.1.1 makes x; 1.1.2 reads x; 1.1.3 reads 1.1.2's y; 1.1.4 reads x too
        let b = n(&plan, "1.1.2");
        let view = ask_of(&rows, Pick::Leaf(b.clone()));
        let (leaves, arrows) = picked(&view);
        assert_eq!(leaves, ["1.1.1", "1.1.2", "1.1.3"]);
        assert_eq!(arrows, ["1.1.1 → 1.1.2", "1.1.2 → 1.1.3"]);
        assert_eq!(
            view.selection.as_ref().unwrap().of.leaf,
            Some(b.to_string())
        );
        // the first leaf: everything that waits for it, both of the branches
        let first = ask_of(&rows, Pick::Leaf(n(&plan, "1.1.1")));
        assert_eq!(picked(&first).0, ["1.1.1", "1.1.2", "1.1.3", "1.1.4"]);
        // the last of a branch: what it waits for, and nothing after it
        let last = ask_of(&rows, Pick::Leaf(n(&plan, "1.1.4")));
        assert_eq!(
            picked(&last),
            (
                vec!["1.1.1".to_string(), "1.1.4".to_string()],
                vec!["1.1.1 → 1.1.4".to_string()]
            )
        );
        // the answer to an ask that picked nothing has none, and says no key
        let (_, plain) = view_of(&rows, None);
        assert!(plain.selection.is_none());
        assert!(!serde_json::to_string(&plain).unwrap().contains("selection"));
    }

    #[test]
    fn the_chain_of_an_arrow_is_what_comes_before_its_start_and_after_its_end_and_not_what_comes_only_through_another_branch()
     {
        let (rows, _) = chain_rows();
        let plan = rows.plan();
        // the arrow 1.1.1 → 1.1.2: 1.1.4 also waits for 1.1.1, and only through that arrow's start
        let view = ask_of(&rows, Pick::Arrow(n(&plan, "1.1.1"), n(&plan, "1.1.2")));
        let (leaves, arrows) = picked(&view);
        assert_eq!(
            leaves,
            ["1.1.1", "1.1.2", "1.1.3"],
            "1.1.4 is after 1.1.1 only, not after the end of the arrow"
        );
        assert_eq!(arrows, ["1.1.1 → 1.1.2", "1.1.2 → 1.1.3"]);
        let sel = view.selection.unwrap();
        assert!(sel.of.leaf.is_none() && sel.of.arrow.is_some());
        // the arrow into the third: its start's own chain before it, and nothing after its end
        let tail = ask_of(&rows, Pick::Arrow(n(&plan, "1.1.2"), n(&plan, "1.1.3")));
        assert_eq!(picked(&tail).0, ["1.1.1", "1.1.2", "1.1.3"]);
    }

    #[test]
    fn a_pick_that_is_not_in_view_gives_no_chain_and_a_leaf_and_an_arrow_together_are_refused() {
        let (rows, unit) = chain_rows();
        let view = ask_of(&rows, Pick::Leaf(unit.clone()));
        assert!(view.selection.is_none(), "a unit is no leaf of a lane");
        let plan = rows.plan();
        let none = ask_of(&rows, Pick::Arrow(n(&plan, "1.1.1"), n(&plan, "1.1.3")));
        assert!(none.selection.is_none(), "no need joins them");
        let a = n(&plan, "1.1.1").to_string();
        let b = n(&plan, "1.1.2").to_string();
        assert!(OrderAsk::from_words(None, Some(&a), Some((&a, &b))).is_err());
        assert_ne!(
            OrderAsk::from_words(None, Some(&a), None).unwrap().key(),
            OrderAsk::from_words(None, Some(&b), None).unwrap().key(),
            "an answer is kept under what was picked"
        );
    }

    #[test]
    fn the_columns_have_their_words() {
        let words: Vec<String> = (0..5).map(column_word).collect();
        assert_eq!(
            words,
            [
                "now",
                "then",
                "after that",
                "after that +1",
                "after that +2"
            ]
        );
    }
}
