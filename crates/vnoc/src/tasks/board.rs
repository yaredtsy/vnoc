//! The Board, ready to draw (`docs/29-tasks/screens/02-the-screens-plan.md` §5.3, `build/05` TK35a): where the work is. **Read only**: it shows states, and nothing here moves a card (a drag is not built; a state
//! changes only through a verb). Every column, card, word and count is made here (P1): the page draws what it is given.
//!
//! - **the columns** are *Todo · Doing · Needs you · Review · Done*, each with its count. *Needs you* and *Review* are yours (`yours`). A column with no card has its words.
//! - **a card** is a task one level under the focus (`show: cards`), or a leaf under the focus in rows by the focus's children (`show: leaves`: a *lane* for each child that is a parent, and one headless lane for
//!   the leaves that stand directly under the focus). A card is the List's row (mark, number, title, bar, who has it, size, date), in the column of its state; **a parent's card is in the column of the state it
//!   rolls up to** (the outline's roll-up, `compute::rolled`). In *Todo* the ready cards come first and the waiting ones after them, each waiting one with what it waits for (the row's right word; for a parent, what
//!   its leaves wait for outside it) and `waiting` set, so that the page dims it.
//! - **the proposed line**: each proposed task at the cards' level, as one line with the core's *Approve* (the button the panel has, `serve::buttons`: there when the verb works). A draft and a dropped task are on no
//!   column and no line: their leaves are not work.
//! - **`meets`** on each card: the other cards on the Board that write a node it writes. **A card's nodes are what its leaf writes and the nodes of its ripples** (a card that is a parent: those of its leaves); two
//!   cards meet where they have one node, exactly. A card in the proposed line is not on the Board and meets nothing.
//!
//! Kept as the Order is, under the store's stamp and the day.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;

use super::brief;
use super::compute::{Computed, Shown};
use super::day::Day;
use super::frame::{Frame, focus_of, frame, no_store_frame};
use super::ghosts::{How, leaf_touches};
use super::id::TaskId;
use super::list::{self, ListAsk, ListRow, gather, plural};
use super::log::{Log, Record};
use super::overview::OverviewAsk;
use super::plan::{Plan, Problem};
use super::serve::{Button, Draw, NOTHING_WAITS, Right, RowKind, buttons, plan_summary};

/// What the Board says when there is nothing under the focus to put on it.
pub const NOTHING_ON_THE_BOARD: &str = "nothing here to put on the board";

// ------------------------------------------------------------------------------------------------------------------ what is asked

/// What a request for the Board asks: where it is, and whether a card is a task one level under the focus or a leaf.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BoardAsk {
    /// the task the page is focused on; none is the project
    pub focus: Option<TaskId>,
    /// `show: leaves`: every leaf under the focus, in rows by the focus's children
    pub leaves: bool,
}

impl BoardAsk {
    /// The ask of a request's words. A word that is none of the ones there are is refused with the ones there are.
    pub fn from_words(focus: Option<&str>, show: Option<&str>) -> Result<BoardAsk, String> {
        Ok(BoardAsk {
            focus: OverviewAsk::from_words(focus)?.focus,
            leaves: match show.unwrap_or("cards") {
                "cards" => false,
                "leaves" => true,
                other => return Err(format!("`{other}` is not a way to show: cards · leaves")),
            },
        })
    }

    /// The ask as one text: what the core keeps an answer under.
    pub fn key(&self) -> String {
        format!(
            "{}|{}",
            self.focus
                .as_ref()
                .map_or(String::new(), ToString::to_string),
            self.show()
        )
    }

    fn show(&self) -> &'static str {
        if self.leaves { "leaves" } else { "cards" }
    }

    fn base(&self) -> OverviewAsk {
        OverviewAsk {
            focus: self.focus.clone(),
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ what is answered

/// A column: its key, its words, how many cards are in it, and what to say when it has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoardColumn {
    /// `todo` · `doing` · `needs-you` · `review` · `done`
    pub key: &'static str,
    /// `Todo` · `Doing` · `Needs you` · `Review` · `Done`
    pub title: &'static str,
    pub count: usize,
    /// *Needs you* and *Review* wait for a person: the page tints them
    pub yours: bool,
    /// what an empty column says
    pub empty: &'static str,
}

/// The other card a card meets, and the nodes they have in common.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Meet {
    pub id: String,
    pub number: Option<String>,
    /// the addresses of the nodes both write
    pub nodes: Vec<String>,
}

/// One card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoardCard {
    #[serde(flatten)]
    pub row: ListRow,
    pub column: &'static str,
    /// in *Todo*, and not ready: the page draws it dim, with what it waits for (`row.right`)
    pub waiting: bool,
    /// the other cards that write a node this one writes
    pub meets: Vec<Meet>,
}

/// The cards of a lane in one column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoardCell {
    pub column: &'static str,
    pub cards: Vec<BoardCard>,
}

/// A row of the Board: with `show: leaves` a lane for each child of the focus that is a parent; with `show: cards` one lane with no head.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoardLane {
    /// the task that heads the lane, as the List draws it; none for the one lane of cards, and for the leaves that stand directly under the focus
    pub head: Option<ListRow>,
    /// one cell for each column, in the columns' order
    pub cells: Vec<BoardCell>,
}

/// A proposed task, as one line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProposedLine {
    #[serde(flatten)]
    pub row: ListRow,
    /// `proposed by claude-c · 4 leaves`
    pub words: String,
    /// *Approve*, where the verb works: the button of the panel
    pub buttons: Vec<Button>,
}

/// The head of the Board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoardHead {
    pub title: String,
    /// `3 units · 10 leaves`
    pub size: String,
    /// `cards` · `leaves`
    pub show: &'static str,
}

/// The Board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoardView {
    #[serde(flatten)]
    pub frame: Frame,
    pub head: BoardHead,
    pub columns: Vec<BoardColumn>,
    pub lanes: Vec<BoardLane>,
    /// the proposed line: under the columns
    pub proposed: Vec<ProposedLine>,
    /// what to say when there is nothing to put on the Board
    pub empty: Option<String>,
}

const COLUMNS: [(&str, &str, bool, &str); 5] = [
    ("todo", "Todo", false, "nothing waits to be started"),
    ("doing", "Doing", false, "nothing is being worked on"),
    ("needs-you", "Needs you", true, NOTHING_WAITS),
    ("review", "Review", true, "nothing to review"),
    ("done", "Done", false, "nothing is done yet"),
];

/// The Board of a project with no store.
pub fn no_store(ask: &BoardAsk, today: Day, folder: &str) -> BoardView {
    BoardView {
        frame: no_store_frame(&ask.base(), today, folder),
        head: BoardHead {
            title: String::new(),
            size: String::new(),
            show: ask.show(),
        },
        columns: Vec::new(),
        lanes: Vec::new(),
        proposed: Vec::new(),
        empty: None,
    }
}

// ------------------------------------------------------------------------------------------------------------------ making it

/// The column a state is in: none for a draft, a proposed task and a dropped one (they are not work).
pub(super) fn column_of(shown: Option<Shown>) -> Option<&'static str> {
    match shown? {
        Shown::Ready | Shown::Waiting => Some("todo"),
        Shown::Doing => Some("doing"),
        Shown::NeedsYou => Some("needs-you"),
        Shown::Review => Some("review"),
        Shown::Done => Some("done"),
        Shown::Draft | Shown::Proposed | Shown::Dropped => None,
    }
}

/// The leaves at or under `id`, in the plan's order.
fn leaves_under(draw: &Draw, id: &TaskId, out: &mut Vec<TaskId>) {
    if draw.kind_of(id) == RowKind::Leaf {
        out.push(id.clone());
    }
    for child in draw.shown_under(id) {
        leaves_under(draw, &child, out);
    }
}

/// A task's row as the List draws it, for the Board. **Its `changed` is none**: it says the newest line of the logs under the task, and the Board reads only the logs of the tasks that have a claim, so it would
/// say what some of the logs say. The Board draws no such date.
fn board_row(maker: &list::Maker, id: &TaskId) -> ListRow {
    let mut row = maker.row_at(id, 0, None);
    row.changed = None;
    row
}

/// The nodes a leaf writes, and those of its ripples: where it can meet another card.
fn nodes_of_leaf(plan: &Plan, leaf: &TaskId) -> Vec<String> {
    leaf_touches(plan, leaf)
        .into_iter()
        .filter(|(touch, how)| match how {
            How::Writes => touch.role.is_write() && !touch.found,
            How::Ripple => true,
            How::Reads | How::About => false,
        })
        .map(|(touch, _)| touch.node.to_string())
        .collect()
}

/// What a waiting parent waits for outside itself, said as a leaf's row says it: `needs 2 Follow users`, with `+n` for more. None when it waits for nothing outside.
fn parent_waits(plan: &Plan, computed: &Computed, id: &TaskId) -> Option<Right> {
    let groups = computed.waits_on(plan, id).groups;
    let first = groups.first()?;
    let more = groups.len() - 1;
    let label = plan.label(&first.outside);
    Some(Right {
        kind: "needs",
        text: if more == 0 {
            format!("needs {label}")
        } else {
            format!("needs {label} +{more}")
        },
    })
}

/// Who proposed a plan: the author of the record that made its task, as the log says.
fn made_by(log: &Log) -> Option<String> {
    log.records.iter().find_map(|r| match r {
        Record::Made(m) => Some(m.head.by.clone()),
        _ => None,
    })
}

/// The Board, under the focus the ask names, at `today`. `logs` are the logs of the tasks that have a claim (a card says how often it changed hands); `log_of` reads the log of a proposed task, to say who proposed it.
#[allow(clippy::too_many_arguments)]
pub fn board(
    plan: &Plan,
    problems: &[Problem],
    computed: &Computed,
    logs: &BTreeMap<TaskId, Log>,
    log_of: &dyn Fn(&TaskId) -> Log,
    rev: u64,
    ask: &BoardAsk,
    today: Day,
) -> BoardView {
    let draw = Draw {
        plan,
        computed,
        logs,
    };
    let (focus, focus_gone) = focus_of(plan, computed, &ask.base());
    // the tasks one level under the focus: what the List has as its rows' top
    let tops: Vec<TaskId> = match &focus {
        Some(f) => draw.shown_under(f),
        None => draw.tops().0,
    }
    .into_iter()
    .filter(|t| draw.kind_of(t) != RowKind::Ripple)
    .collect();

    let list_ask = ListAsk {
        focus: None,
        search: String::new(),
        group: list::Group::Plan,
        sort: None,
        leaves_only: false,
        node: None,
    };
    let (maker, _) = gather(
        Draw {
            plan,
            computed,
            logs,
        },
        &list_ask,
        today,
        &tops,
    );

    // the proposed line: a proposed task at the cards' level
    let proposed_ids: Vec<&TaskId> = tops
        .iter()
        .filter(|t| computed.shown(t) == Some(Shown::Proposed))
        .collect();

    // what is on the Board: each card's task, in the lane it is in. A lane is a head (or none) and the tasks under it
    let mut lanes: Vec<(Option<TaskId>, Vec<TaskId>)> = Vec::new();
    if ask.leaves {
        let mut loose: Vec<TaskId> = Vec::new();
        let flush = |loose: &mut Vec<TaskId>, lanes: &mut Vec<(Option<TaskId>, Vec<TaskId>)>| {
            if !loose.is_empty() {
                lanes.push((None, std::mem::take(loose)));
            }
        };
        for top in &tops {
            if draw.kind_of(top) == RowKind::Leaf {
                loose.push(top.clone());
                continue;
            }
            flush(&mut loose, &mut lanes);
            let mut leaves = Vec::new();
            leaves_under(&draw, top, &mut leaves);
            lanes.push((Some(top.clone()), leaves));
        }
        flush(&mut loose, &mut lanes);
    } else {
        lanes.push((None, tops.clone()));
    }
    // a card is on the Board when its state has a column; a lane with no card is not drawn (with leaves)
    let on_board = |id: &TaskId| column_of(computed.shown(id)).is_some();
    for (_, tasks) in &mut lanes {
        tasks.retain(|t| on_board(t));
    }
    if ask.leaves {
        lanes.retain(|(_, tasks)| !tasks.is_empty());
    }

    // meets: the cards that have a node in common, exactly
    let position: HashMap<TaskId, usize> = plan
        .depth_first()
        .into_iter()
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect();
    let mut nodes_of: HashMap<TaskId, BTreeSet<String>> = HashMap::new();
    let mut by_node: HashMap<String, Vec<TaskId>> = HashMap::new();
    for (_, tasks) in &lanes {
        for card in tasks {
            let mut leaves = Vec::new();
            leaves_under(&draw, card, &mut leaves);
            let nodes: BTreeSet<String> = leaves
                .iter()
                .flat_map(|leaf| nodes_of_leaf(plan, leaf))
                .collect();
            for node in &nodes {
                by_node.entry(node.clone()).or_default().push(card.clone());
            }
            nodes_of.insert(card.clone(), nodes);
        }
    }
    let meets_of = |card: &TaskId| -> Vec<Meet> {
        let mut shared: BTreeMap<&TaskId, Vec<String>> = BTreeMap::new();
        for node in &nodes_of[card] {
            for other in &by_node[node] {
                if other != card {
                    shared.entry(other).or_default().push(node.clone());
                }
            }
        }
        let mut meets: Vec<(&TaskId, Vec<String>)> = shared.into_iter().collect();
        // in the plan's order
        meets.sort_by_key(|(id, _)| position.get(*id).copied().unwrap_or(usize::MAX));
        meets
            .into_iter()
            .map(|(id, nodes)| Meet {
                id: id.to_string(),
                number: plan.number(id).map(str::to_string),
                nodes,
            })
            .collect()
    };

    let mut counts: HashMap<&'static str, usize> = HashMap::new();
    let lanes_out: Vec<BoardLane> = lanes
        .iter()
        .map(|(head, tasks)| {
            let mut cells: Vec<BoardCell> = COLUMNS
                .iter()
                .map(|(key, ..)| BoardCell {
                    column: key,
                    cards: Vec::new(),
                })
                .collect();
            for id in tasks {
                let Some(column) = column_of(computed.shown(id)) else {
                    continue;
                };
                let mut row = board_row(&maker, id);
                let waiting = computed.shown(id) == Some(Shown::Waiting);
                if waiting && row.row.right.is_none() {
                    row.row.right = parent_waits(plan, computed, id);
                }
                *counts.entry(column).or_default() += 1;
                let at = COLUMNS
                    .iter()
                    .position(|(key, ..)| *key == column)
                    .unwrap_or(0);
                cells[at].cards.push(BoardCard {
                    row,
                    column,
                    waiting,
                    meets: meets_of(id),
                });
            }
            // in *Todo* the ready cards are on top, the waiting ones after them (the plan's order inside each)
            cells[0].cards.sort_by_key(|c| c.waiting);
            BoardLane {
                head: head.as_ref().map(|h| board_row(&maker, h)),
                cells,
            }
        })
        .collect();

    let columns: Vec<BoardColumn> = COLUMNS
        .iter()
        .map(|(key, title, yours, empty)| BoardColumn {
            key,
            title,
            count: counts.get(key).copied().unwrap_or(0),
            yours: *yours,
            empty,
        })
        .collect();

    let proposed: Vec<ProposedLine> = proposed_ids
        .into_iter()
        .map(|id| {
            let leaves = plan_summary(plan, id).leaves;
            let by = made_by(&log_of(id));
            ProposedLine {
                row: board_row(&maker, id),
                words: match by {
                    Some(who) => {
                        format!("proposed by {who} · {}", plural(leaves, "leaf", "leaves"))
                    }
                    None => format!("proposed · {}", plural(leaves, "leaf", "leaves")),
                },
                buttons: buttons(plan, computed, id)
                    .into_iter()
                    .filter(|b| b.verb == "approve")
                    .collect(),
            }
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
    let leaves_total = match &focus {
        Some(f) => computed.counts(f).leaves(),
        None => list::sum_counts(computed, &tops).leaves(),
    };
    let units = tops
        .iter()
        .filter(|t| draw.kind_of(t) == RowKind::Unit)
        .count();
    let size = if units > 0 {
        format!(
            "{} · {}",
            plural(units, "unit", "units"),
            plural(leaves_total, "leaf", "leaves")
        )
    } else {
        plural(leaves_total, "leaf", "leaves")
    };
    let empty = tops.is_empty();
    BoardView {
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
        head: BoardHead {
            title,
            size: if empty { String::new() } else { size },
            show: ask.show(),
        },
        columns: if empty { Vec::new() } else { columns },
        lanes: if empty { Vec::new() } else { lanes_out },
        proposed,
        empty: empty.then(|| NOTHING_ON_THE_BOARD.to_string()),
    }
}
