//! From a node to its tasks (`docs/29-tasks/screens/02` §8, `build/05` TK25b): the open tasks that touch a node, and how each one does. **A selected file or folder counts everything in it, a
//! class its methods** (the node itself, and what is inside it by its address, a ghost too: a leaf that reads `save_like` is on `blog/store` before the function is written). *Touches*
//! is any role, a read too, an idea *about* the node, and a node of a ripple. Each task is once, in the best way it has the node: what writes it, then what reads it, then an idea about it,
//! then a ripple (`ghosts::How`, the order the marks' lines have). A ripple that is the way is its own row, under its leaf: `↳ ripple of 3.1`.
//!
//! The rows of the tree and of the List say it with one [`TouchView`] each; the order (the tasks that write first, then those that read, then the ripples) and which parents stand above
//! them are made here and in `serve` and `list`, never by a page (P1).

use std::collections::HashMap;

use serde::Serialize;

use super::address::Address;
use super::brief;
use super::compute::Computed;
use super::ghosts::{How, is_in, is_open, is_under_prefix, leaf_touch_sources, shown_path};
use super::id::TaskId;
use super::plan::Plan;

/// How a task touches the node asked for: said by the core, drawn as it comes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TouchView {
    pub how: How,
    /// the role's mark (`✎`), `·` for a read, `○` for an idea, `↳` for a ripple
    pub mark: &'static str,
    /// what the row says: `✎ 1.1.2` · `· reads 1.2.1` · `· about 1.4` · `↳ ripple of 3.1`
    pub words: String,
    /// the node of the touch, as a tree id: the node asked for, or one inside it
    pub node: String,
}

/// The node a filtered answer is about, and what to say of it: the page draws `words ✕`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OnNodeView {
    /// the node, as a tree id
    pub node: String,
    /// `On blog/feed.py::rank_posts`: what the list is filtered by
    pub words: String,
    /// how many tasks touch it
    pub count: usize,
    /// *nothing planned here*, when none does
    pub none: Option<&'static str>,
}

pub const NOTHING_PLANNED: &str = "nothing planned here";

impl OnNodeView {
    pub fn of(node: &Address, count: usize, prefix: &str) -> OnNodeView {
        let path = shown_path(node.path.as_str(), prefix);
        let shown = match &node.name {
            Some(name) => format!("{path}::{name}"),
            None => path,
        };
        OnNodeView {
            node: node.to_string(),
            words: format!("On {shown}"),
            count,
            none: (count == 0).then_some(NOTHING_PLANNED),
        }
    }
}

/// The tasks that touch `node` and how, by the task the row is of: a leaf, or the ripple that has the node when that is the leaf's best way. Only open tasks: a done or a dropped one is
/// none (*Task History* is the Timeline's, piece G).
pub fn touching(
    plan: &Plan,
    computed: &Computed,
    node: &Address,
    prefix: &str,
) -> HashMap<TaskId, TouchView> {
    let mut out = HashMap::new();
    for leaf in plan.leaf_ids().into_iter().filter(|l| is_open(computed, l)) {
        let mut best = None;
        for (touch, how, ripple) in leaf_touch_sources(plan, &leaf) {
            if !is_in(&touch.node, Some(node)) || !is_under_prefix(&touch.node, prefix) {
                continue;
            }
            if best.as_ref().is_none_or(|(had, _, _)| how < *had) {
                best = Some((how, touch, ripple));
            }
        }
        let Some((how, touch, ripple)) = best else {
            continue;
        };
        let number = plan
            .number(&leaf)
            .map_or_else(|| plan.label(&leaf), str::to_string);
        let (mark, words) = match how {
            How::Writes => {
                let mark = brief::glyph_of(touch.role);
                (mark, format!("{mark} {number}"))
            }
            How::Reads => ("·", format!("· reads {number}")),
            How::About => ("○", format!("· about {number}")),
            How::Ripple => ("↳", format!("↳ ripple of {number}")),
        };
        out.insert(
            ripple.unwrap_or(&leaf).clone(),
            TouchView {
                how,
                mark,
                words,
                node: touch.node.to_string(),
            },
        );
    }
    out
}

/// Every task of the answer, with the best way (the least `How`) any task at or under it touches the node: the touching tasks and the ones above them. The tasks of the answer are its keys.
pub fn ranked(plan: &Plan, touching: &HashMap<TaskId, TouchView>) -> HashMap<TaskId, How> {
    let mut best: HashMap<TaskId, How> = HashMap::new();
    for (id, touch) in touching {
        let mut here = Some(id);
        while let Some(task) = here {
            best.entry(task.clone())
                .and_modify(|had| *had = (*had).min(touch.how))
                .or_insert(touch.how);
            here = plan.parent(task);
        }
    }
    best
}
