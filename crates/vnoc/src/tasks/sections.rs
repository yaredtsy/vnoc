//! The panel's sections, as data (`docs/29-tasks/screens/02-the-screens-plan.md` §6, `build/05` TK38): what a person reads of a task, in the order of the panel,
//! each part only when it has something. **The page draws these and chooses only how a field is drawn**: every word, count, reason and node kind is made here.
//!
//! They are the brief's data in another shape. The brief ([`super::brief`]) is what the agent reads and what `vnoc task show` prints; it stays as it is, for the command
//! line and for [`super::serve::PanelView::agent_brief`]. A section is never made from the lines the command line prints.
//!
//! What is not among them is what only the agent needs: LEAVE, the rest of the file, MORE, a context's command.

use std::collections::BTreeMap;

use serde::Serialize;
use vnoc_domain::NodeId;

use super::address::{Address, Kind};
use super::brief::{self, Brief, Ctx};
use super::code::{Found, infer_kind};
use super::compute::{Computed, Need, NeedKind};
use super::edit::Allows;
use super::ghost_tree::Presence;
use super::id::TaskId;
use super::log::{Log, Record};
use super::serve::{Draw, RowView, time_of};
use super::task::{Role, Touch};
use super::told::{self, Level, Source};

// ------------------------------------------------------------------------------------------------------------------ what a node is called

/// A node as the page draws its name: the kind's icon and colour, then the name; the full address is the tooltip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NodeRef {
    /// `blog/store/likes.py::save_like`
    pub address: String,
    /// the last piece: `save_like`, `likes.py`
    pub name: String,
    /// `function` · `class` · `file` · `folder`: from the code for a node that is there, `node-kind` for a ghost
    pub kind: String,
}

/// The node at `address`, with its kind: the code's when it is there, a ghost's when it is planned, else the one the plan says.
pub fn node_ref(
    computed: &Computed,
    address: &Address,
    id: Option<&NodeId>,
    said: Option<&Kind>,
) -> NodeRef {
    let kind = match computed.tree().find(address, id) {
        Presence::Here(Found::Here { kind, .. }) => kind,
        Presence::Ghost(ghost) => ghost.kind.clone(),
        _ => said.cloned().unwrap_or_else(|| infer_kind(address)),
    };
    NodeRef {
        address: address.to_string(),
        name: brief::short_name(address),
        kind: kind.as_str().to_string(),
    }
}

fn touch_ref(computed: &Computed, touch: &Touch) -> NodeRef {
    node_ref(
        computed,
        &touch.node,
        touch.id.as_ref(),
        touch.kind.as_ref(),
    )
}

// ------------------------------------------------------------------------------------------------------------------ the sections

/// How many lines of a long plan the panel shows before **Show all** (`screens/02` §6).
pub const PLAN_SHOWN: usize = 8;

/// What it was sent back with, while nothing has answered it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SentBack {
    pub by: String,
    /// `2026-12-01 10:44`
    pub when: String,
    pub text: String,
}

/// What a holder left when it handed the task back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HandoffNote {
    pub by: String,
    pub when: String,
    /// why it was handed back: `out-of-context`, …
    pub why: String,
    pub next: Option<String>,
    pub tried: Option<String>,
    pub watch_out: Option<String>,
    pub branch: Option<String>,
}

/// Where a node is: *here*, *planned* (and by which task), or *nowhere*.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    /// `here` · `planned` · `nowhere`
    pub kind: String,
    /// `here`, `planned`, `planned 1.1.1`, `nowhere`
    pub text: String,
}

/// One touch: what the task does to a node, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TouchRow {
    /// `creates` · `changes` · `adds` · `removes` · `reads`
    pub role: String,
    /// `+` · `✎` · `⊕` · `−` · `·`
    pub mark: &'static str,
    pub node: NodeRef,
    /// the file the node is in; none for a file or a folder
    pub file: Option<String>,
    pub why: Option<String>,
    pub place: Place,
    /// a write into a new file or folder that no task creates, one for each, the outermost first: the path, and what is said of it (*does not exist yet: create it if it is not there*)
    pub implied: Vec<Implied>,
    /// the why may be edited here (`edit --why --touch`): the core's `allows.why`, on the task's own reads (a write has no why)
    pub edit: bool,
}

/// A new file or folder that no task creates: its path, which the page draws as code, and the core's words about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Implied {
    pub path: String,
    pub says: String,
}

/// Why a task waits for another, or is waited for by it, in a few words: *reads* `save_like`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reason {
    pub words: String,
    pub node: Option<NodeRef>,
    /// how many other reasons there are between the same two tasks
    pub more: usize,
}

/// A task that is waited for, or that waits, as a task row with its reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Relation {
    pub row: RowView,
    pub reason: Reason,
}

/// A task that is waited for or waits, and everything under it that is too: **a group** (`screens/02` §6, *waits for · waited for by*). Its row is the task's own, `words` is the core's
/// count (`10 wait for this`, `waits for 3 of it`), `items` are made the same way one level down.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WaitGroup {
    pub row: RowView,
    /// how many of the listed tasks are in it, at any depth (the task itself too when it is one of them)
    pub count: usize,
    pub words: String,
    pub items: Vec<WaitItem>,
}

/// One line of a block of waits: a task of its own, with its reason, or a group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum WaitItem {
    Row(Relation),
    Group(WaitGroup),
}

/// A block of the panel's waits: grouped by where the tasks are (`tree`), and the same tasks one after the other (`flat`), for the page's switch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Waits {
    pub tree: Vec<WaitItem>,
    pub flat: Vec<Relation>,
}

/// One meeting of two tasks on a node, from the side of the task the panel is about (`model/00` §5): information, never a wait.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MeetRow {
    /// the leaf outside, as a task row
    pub row: RowView,
    /// the leaf under the task that meets it; none when the task is that leaf
    pub mine: Option<MeetMine>,
    pub node: NodeRef,
    /// the situation's name: `both-change`
    pub name: String,
    /// its words: *both change it*
    pub words: String,
}

/// The leaf under a task that meets another: its id, to select it, its number and what it is called.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MeetMine {
    pub id: String,
    pub number: Option<String>,
    pub line: String,
}

/// Where a rule comes from, as data: the page makes a link of it (a task: select it; a node: reveal it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum RuleSource {
    /// the task it is from
    Task { id: String },
    /// the node a rule note is on, and the file it is in (none for a folder): the click opens it until the canvas can reveal a node
    Node {
        address: String,
        file: Option<String>,
    },
}

/// A rule, and where it is from: a note on the code is one rule of as many lines as its body has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleRow {
    /// every line of the rule, none blank, none cut (the cut at forty lines is the agent's): the page draws the first, and the rest when it is clicked
    pub lines: Vec<String>,
    /// where it is from, in words: `the project`, a task's title, `this task`, or the address of the node a note is on
    pub from: String,
    pub source: RuleSource,
}

/// The task's documents, as one block (`build/06` FR7): its own files, the ones above it that are marked `always`, and what is only named.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocumentsBlock {
    /// the files: the task's own first (`plan.md` before the others, then by name), then the `always` ones from above, the top first. The text of each is whole
    pub files: Vec<DocFile>,
    /// what is named and never printed: a `path`, a `url`, and a file of a task above that a pointer names
    pub links: Vec<DocLink>,
    /// names in its `docs` that no task above has a document called
    pub unknown: Vec<String>,
}

/// One file of a task's folder, drawn: its text, whole, with where it is from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocFile {
    /// what it is called: its line's `name`, else its file's name
    pub name: String,
    /// the file in its task's folder: what `edit --doc` is given
    pub file: String,
    pub text: String,
    /// how many lines it has
    pub lines: usize,
    /// more than [`PLAN_SHOWN`] lines: its first ones, what the panel shows until **Show all**; none for a shorter text
    pub head: Option<String>,
    pub always: bool,
    pub why: Option<String>,
    /// the task above it is from: none when it is the task's own (and its ✎ is drawn)
    pub from: Option<DescribedFrom>,
    /// a line names it and it is not in the folder
    pub missing: bool,
    /// a page for people (`.html`, `build/06` FR9): the panel draws a row with **Open**, not its words. `text` is the page, for the tab that opens it; `head` is none
    pub page: bool,
}

/// What a panel names and does not print.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocLink {
    /// `file` (of a task above, named by a pointer) · `path` · `url`
    pub kind: String,
    /// the file's name, a path in the repository, or a page outside it
    pub at: String,
    /// a page for people (`.html`): a `path` that ends in it, or a file of a task above that a pointer names. The panel draws **Open** on it
    pub page: bool,
    pub name: Option<String>,
    pub why: Option<String>,
    pub from: Option<DescribedFrom>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LabelRow {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkillRow {
    pub name: String,
    pub because: String,
}

/// Who made the task, and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Made {
    pub by: String,
    pub when: String,
    /// how: `plan`, `add`, …
    pub how: String,
}

/// The small facts: id, kind, labels, who made it and when, the skills that hold, who it is assigned to, and whether it writes no code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fields {
    pub id: String,
    /// the task's word for it: `feature`, `bug`
    pub kind: Option<String>,
    /// its icon (a codicon's name), and what its table says it is for: none for a task with no kind; a word with no table has the plain icon and no words
    pub kind_icon: Option<String>,
    pub kind_description: Option<String>,
    pub labels: Vec<LabelRow>,
    pub made: Option<Made>,
    pub skills: Vec<SkillRow>,
    /// `assigned`: `you`, or an agent's name; the task's own, or the nearest above it
    pub assigned: Option<String>,
    /// the task above that says it, when it is not the task's own
    pub assigned_from: Option<DescribedFrom>,
    /// the kind whose table says it, when it is not written on a task
    pub assigned_kind: Option<String>,
    /// `no-code`: the task writes no code. Only when it is `true`
    pub no_code: bool,
    /// the task above that says it, when it is not the task's own
    pub no_code_from: Option<DescribedFrom>,
    /// the kind whose table says it, when it is not written on a task
    pub no_code_kind: Option<String>,
    /// the other lines the walk gives the task (`experiment`, `reviewers`), each with where it is from
    pub lines: Vec<FieldLine>,
    /// what the kinds on the way up say to do, the top first, each with its source
    pub instructions: Vec<InstructionRow>,
}

/// One line the walk gives a task: its name, its words, and where it is from (a task above, a kind, or both).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldLine {
    /// `review` · `branch` · `experiment` · `children` · `reviewers`
    pub name: String,
    pub text: String,
    pub from: Option<DescribedFrom>,
    pub kind: Option<String>,
}

/// One instruction of a kind, with its source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstructionRow {
    pub text: String,
    pub kind: String,
    /// the task above whose kind it is; none when it is the task's own
    pub from: Option<DescribedFrom>,
}

/// The task a description is from: its id, to select it, and its title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DescribedFrom {
    pub id: String,
    pub title: String,
}

impl DescribedFrom {
    pub fn of(from: &brief::DescriptionFrom) -> DescribedFrom {
        DescribedFrom {
            id: from.id.clone(),
            title: from.title.clone(),
        }
    }
}

/// Every section of the panel's Brief tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sections {
    pub sent_back: Option<SentBack>,
    pub handoff: Option<HandoffNote>,
    /// what changed in what it was planned against: *`a.py::f` is now `a.py::g`*
    pub changed_since: Vec<String>,
    /// one line: what the task does, its own or the one above it (`model/00` §7)
    pub description: Option<String>,
    /// the task above that says it, when it is not the task's own
    pub description_from: Option<DescribedFrom>,
    pub touches: Vec<TouchRow>,
    pub waits_for: Waits,
    pub waited_for_by: Waits,
    /// what the leaves under the task meet outside it, one row for each meeting (`model/00` §5)
    pub meets: Vec<MeetRow>,
    /// the command
    pub check: Option<String>,
    pub rules: Vec<RuleRow>,
    pub documents: DocumentsBlock,
    pub fields: Fields,
}

/// The sections of one task's panel. `brief` is the task's own brief, `log` its log.
pub(super) fn sections(
    ctx: &Ctx,
    draw: &Draw,
    brief: &Brief,
    id: &TaskId,
    allows: &Allows,
    log: &Log,
) -> Sections {
    let plan = ctx.plan;
    let node = plan.task(id);
    let told = told::told(plan, id, ctx.notes);
    Sections {
        sent_back: brief.sent_back.as_ref().map(|s| SentBack {
            by: s.by.clone(),
            when: time_of(&s.at),
            text: s.text.clone(),
        }),
        handoff: brief.handoff.as_ref().map(|h| HandoffNote {
            by: h.by.clone(),
            when: time_of(&h.at),
            why: h.why.clone(),
            next: h.next.clone(),
            tried: h.tried.clone(),
            watch_out: h.watch_out.clone(),
            branch: h.branch.clone(),
        }),
        changed_since: brief.since_planned.clone(),
        description: brief.description.as_ref().map(|d| d.text.clone()),
        description_from: brief
            .description
            .as_ref()
            .and_then(|d| d.from.as_ref())
            .map(DescribedFrom::of),
        touches: touches(ctx, id, allows),
        waits_for: grouped(draw, id, waits_on(draw, id), true),
        waited_for_by: grouped(draw, id, waited_on(draw, id), false),
        meets: meet_rows(ctx, draw, id),
        check: brief.check.clone(),
        rules: rules(ctx, &told),
        documents: documents_block(ctx, &told, id),
        fields: Fields {
            id: id.to_string(),
            kind: brief.head.kind.clone(),
            kind_icon: brief
                .head
                .kind
                .as_deref()
                .map(|k| ctx.plan.kinds.icon_of(k).to_string()),
            kind_description: brief
                .head
                .kind
                .as_deref()
                .and_then(|k| ctx.plan.kinds.get(k))
                .and_then(|k| k.description.clone()),
            labels: node
                .map(|n| {
                    n.file
                        .labels
                        .0
                        .iter()
                        .map(|(key, value)| LabelRow {
                            key: key.clone(),
                            value: value.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            made: log.records.iter().find_map(|r| match r {
                Record::Made(m) => Some(Made {
                    by: m.head.by.clone(),
                    when: time_of(&m.head.at),
                    how: serde_json::to_value(m.how)
                        .ok()
                        .and_then(|v| v.as_str().map(str::to_string))
                        .unwrap_or_default(),
                }),
                _ => None,
            }),
            skills: brief
                .skills
                .iter()
                .map(|s| SkillRow {
                    name: s.name.clone(),
                    because: s.because.clone(),
                })
                .collect(),
            assigned: brief.assigned.as_ref().map(|a| a.value.clone()),
            assigned_from: brief
                .assigned
                .as_ref()
                .and_then(|a| a.from.as_ref())
                .map(DescribedFrom::of),
            assigned_kind: brief.assigned.as_ref().and_then(|a| a.kind.clone()),
            no_code: brief.no_code.is_some(),
            no_code_from: brief
                .no_code
                .as_ref()
                .and_then(|n| n.from.as_ref())
                .map(DescribedFrom::of),
            no_code_kind: brief.no_code.as_ref().and_then(|n| n.kind.clone()),
            lines: {
                let mut lines = Vec::new();
                if let Some(r) = &brief.review {
                    lines.push(FieldLine {
                        name: "review".to_string(),
                        text: "reviewed when it closes".to_string(),
                        from: r.from.as_ref().map(DescribedFrom::of),
                        kind: r.kind.clone(),
                    });
                }
                if let Some(b) = &brief.branch {
                    lines.push(FieldLine {
                        name: "branch".to_string(),
                        text: b.value.clone(),
                        from: b.from.as_ref().map(DescribedFrom::of),
                        kind: b.kind.clone(),
                    });
                }
                if let Some(e) = &brief.experiment {
                    lines.push(FieldLine {
                        name: "experiment".to_string(),
                        text: "an experiment".to_string(),
                        from: e.from.as_ref().map(DescribedFrom::of),
                        kind: e.kind.clone(),
                    });
                }
                if let Some(c) = &brief.children_limit {
                    lines.push(FieldLine {
                        name: "children".to_string(),
                        text: c.value.clone(),
                        from: c.from.as_ref().map(DescribedFrom::of),
                        kind: c.kind.clone(),
                    });
                }
                if let Some(r) = &brief.reviewers {
                    lines.push(FieldLine {
                        name: "reviewers".to_string(),
                        text: if r.value.is_empty() {
                            "none".to_string()
                        } else {
                            r.value.join(", ")
                        },
                        from: r.from.as_ref().map(DescribedFrom::of),
                        kind: r.kind.clone(),
                    });
                }
                lines
            },
            instructions: brief
                .instructions
                .iter()
                .map(|i| InstructionRow {
                    text: i.text.clone(),
                    kind: i.kind.clone(),
                    from: i.from.as_ref().map(DescribedFrom::of),
                })
                .collect(),
        },
    }
}

// ------------------------------------------------------------------------------------------------------------------ touches

/// Where a node is, in words: the plan says *planned 1.1.1* of a node another leaf makes, and only *planned* of one this task makes itself.
fn place_of(ctx: &Ctx, task: &TaskId, node: &Address) -> Place {
    let (kind, by) = brief::whereabouts(ctx, task, node);
    let own = ctx.plan.label(task);
    let text = match (kind.as_str(), by) {
        ("planned", Some(by)) if by != own => format!("planned {by}"),
        (word, _) => word.to_string(),
    };
    Place { kind, text }
}

fn touch_row(ctx: &Ctx, task: &TaskId, touch: &Touch, edit: bool) -> TouchRow {
    let node = touch_ref(ctx.computed, touch);
    TouchRow {
        role: touch.role.as_str().to_string(),
        mark: brief::glyph_of(touch.role),
        file: touch
            .node
            .name
            .is_some()
            .then(|| touch.node.path.to_string()),
        why: touch.why.clone(),
        place: place_of(ctx, task, &touch.node),
        implied: if touch.role.is_write() {
            brief::implied_paths(ctx.computed, touch)
                .into_iter()
                .map(|path| Implied {
                    path,
                    says: brief::IMPLIED_SAYS.to_string(),
                })
                .collect()
        } else {
            Vec::new()
        },
        edit,
        node,
    }
}

/// The task's own writes; then what it reads.
fn touches(ctx: &Ctx, id: &TaskId, allows: &Allows) -> Vec<TouchRow> {
    let plan = ctx.plan;
    let own = plan.touches(id);
    // the why of a touch is edited where the core says (`edit::has_a_why`): a read's; never a write's
    let editable = |t: &Touch| allows.why && super::edit::has_a_why(t);
    let is_write = |t: &&Touch| t.role.is_write() && !t.found;
    let mut rows: Vec<TouchRow> = own
        .iter()
        .filter(is_write)
        .map(|t| touch_row(ctx, id, t, editable(t)))
        .collect();
    rows.extend(
        own.iter()
            .filter(|t| !is_write(t))
            .map(|t| touch_row(ctx, id, t, editable(t))),
    );
    rows
}

// ------------------------------------------------------------------------------------------------------------------ waits for, waited for by

/// What a leaf does to a node, as a verb.
pub(super) fn verb_of(role: Role) -> &'static str {
    match role {
        Role::Reads => "reads",
        Role::Changes => "changes",
        Role::Adds => "adds to",
        Role::Creates => "creates",
        Role::Removes => "removes",
        Role::About => "is about",
    }
}

/// One need, in a few words. `waiting`: from the side of the task that waits (the row is what it waits for); else from the side of the task that is waited for
/// (the row is the one that waits).
fn reason_of(draw: &Draw, need: &Need, waiting: bool) -> Reason {
    let plan = draw.plan;
    let node = need.nodes.first();
    let held = node.and_then(|n| plan.touches(&need.holder).iter().find(|t| &t.node == n));
    let node_ref = |n: &Address| node_ref_of(draw.computed, n, held);
    let (words, shown) = match need.kind {
        NeedKind::Ghost | NeedKind::Giver => match (held, node) {
            (Some(touch), _) => (verb_of(touch.role).to_string(), node.map(node_ref)),
            (None, Some(n)) => {
                // the node the task waiting writes in: the file or the folder it is in
                let kind = node_ref(n).kind;
                let words = if waiting {
                    format!("creates its {kind}")
                } else {
                    format!("writes in its {kind}")
                };
                (words, None)
            }
            _ => ("needs it".to_string(), None),
        },
        NeedKind::Typed => (
            need.why
                .clone()
                .unwrap_or_else(|| "needed by hand".to_string()),
            None,
        ),
    };
    Reason {
        words,
        node: shown,
        more: 0,
    }
}

fn node_ref_of(computed: &Computed, address: &Address, held: Option<&Touch>) -> NodeRef {
    node_ref(
        computed,
        address,
        held.and_then(|t| t.id.as_ref()),
        held.and_then(|t| t.kind.as_ref()),
    )
}

/// What the leaves under `id` meet outside it, a row for each meeting, in the order of the plan.
fn meet_rows(ctx: &Ctx, draw: &Draw, id: &TaskId) -> Vec<MeetRow> {
    let plan = ctx.plan;
    let leaf = plan.children(id).is_empty();
    ctx.computed
        .meets_of(plan, id)
        .groups
        .into_iter()
        .flat_map(|g| g.with)
        .map(|m| MeetRow {
            row: draw.row(&m.other, plan.parent(&m.other), 0),
            mine: (!leaf).then(|| MeetMine {
                id: m.mine.to_string(),
                number: plan.number(&m.mine).map(str::to_string),
                line: brief::title_of(plan, &m.mine),
            }),
            node: node_ref_of(ctx.computed, &m.node, None),
            name: m.name.as_str().to_string(),
            words: m.name.words().to_string(),
        })
        .collect()
}

/// The tasks that `id` waits for, each with why: one row for each task, however many ways it is waited for.
pub(super) fn waits_for(draw: &Draw, id: &TaskId) -> Vec<Relation> {
    waits_on(draw, id).into_iter().map(|(_, r)| r).collect()
}

fn waits_on(draw: &Draw, id: &TaskId) -> Vec<(TaskId, Relation)> {
    relations(draw, draw.computed.unmet(id).collect(), true)
}

/// The tasks that wait for `id`.
fn waited_on(draw: &Draw, id: &TaskId) -> Vec<(TaskId, Relation)> {
    let needs: Vec<&Need> = draw
        .computed
        .needs()
        .iter()
        .filter(|n| &n.on == id && !n.met)
        .collect();
    relations(draw, needs, false)
}

fn relations(draw: &Draw, needs: Vec<&Need>, waiting: bool) -> Vec<(TaskId, Relation)> {
    // one row for a task, in the order of the plan's needs
    let mut order: Vec<&TaskId> = Vec::new();
    let mut by: BTreeMap<&TaskId, Vec<&Need>> = BTreeMap::new();
    for need in needs {
        let other = if waiting { &need.on } else { &need.holder };
        if !order.contains(&other) {
            order.push(other);
        }
        by.entry(other).or_default().push(need);
    }
    order
        .into_iter()
        .map(|other| {
            let group = &by[other];
            let mut reason = reason_of(draw, group[0], waiting);
            reason.more = group.len() - 1;
            (
                other.clone(),
                Relation {
                    row: draw.row(other, draw.plan.parent(other), 0),
                    reason,
                },
            )
        })
        .collect()
}

/// A related task with its path from the top.
struct Member {
    id: TaskId,
    relation: Relation,
    path: Vec<TaskId>,
}

/// Where in `path` the task that stands for it is: the one level below the deepest task that is above both `mine` and the task, or the task's top when none is. A task that is above `mine`
/// or under it is its own row.
fn group_index(mine: &[TaskId], path: &[TaskId]) -> usize {
    let common = mine.iter().zip(path).take_while(|(a, b)| a == b).count();
    let at = common.min(mine.len() - 1).min(path.len() - 1);
    if mine.contains(&path[at]) {
        path.len() - 1
    } else {
        at
    }
}

/// The block's two views: the tasks grouped by where they are, and in a line. `me` is the selected task.
fn grouped(draw: &Draw, me: &TaskId, related: Vec<(TaskId, Relation)>, waiting: bool) -> Waits {
    let flat: Vec<Relation> = related.iter().map(|(_, r)| r.clone()).collect();
    let mine = draw.plan.path_to(me);
    let order: BTreeMap<TaskId, usize> = draw
        .plan
        .depth_first()
        .into_iter()
        .enumerate()
        .map(|(i, t)| (t, i))
        .collect();
    let members: Vec<Member> = related
        .into_iter()
        .map(|(id, relation)| Member {
            path: draw.plan.path_to(&id),
            id,
            relation,
        })
        .collect();
    let tree = if mine.is_empty() {
        members
            .into_iter()
            .map(|m| WaitItem::Row(m.relation))
            .collect()
    } else {
        level(draw, &order, &mine, members, None, waiting)
    };
    Waits { tree, flat }
}

/// One level of a block. `under`: the index in the paths of the group these are the children of (none at the top). A task alone under its key is its own row, whatever level the key is at; two or
/// more are a group, whose own task (when it is one of them) is the group's row and not a child. Rows first, then groups, each in the plan's order.
fn level(
    draw: &Draw,
    order: &BTreeMap<TaskId, usize>,
    mine: &[TaskId],
    members: Vec<Member>,
    under: Option<usize>,
    waiting: bool,
) -> Vec<WaitItem> {
    let place = |t: &TaskId| order.get(t).copied().unwrap_or(usize::MAX);
    let mut by: BTreeMap<TaskId, (usize, Vec<Member>)> = BTreeMap::new();
    for m in members {
        let at = under.map_or_else(|| group_index(mine, &m.path), |k| k + 1);
        let entry = by.entry(m.path[at].clone()).or_insert((at, Vec::new()));
        entry.1.push(m);
    }
    let mut rows: Vec<(usize, WaitItem)> = Vec::new();
    let mut groups: Vec<(usize, WaitItem)> = Vec::new();
    for (key, (at, mut members)) in by {
        if members.len() == 1 {
            let m = members.remove(0);
            rows.push((place(&m.id), WaitItem::Row(m.relation)));
            continue;
        }
        let count = members.len();
        let words = if waiting {
            format!("waits for {count} of it")
        } else {
            format!("{count} wait for this")
        };
        let children: Vec<Member> = members.into_iter().filter(|m| m.id != key).collect();
        groups.push((
            place(&key),
            WaitItem::Group(WaitGroup {
                row: draw.row(&key, draw.plan.parent(&key), 0),
                count,
                words,
                items: level(draw, order, mine, children, Some(at), waiting),
            }),
        ));
    }
    rows.sort_by_key(|(p, _)| *p);
    groups.sort_by_key(|(p, _)| *p);
    rows.into_iter().chain(groups).map(|(_, i)| i).collect()
}

// ------------------------------------------------------------------------------------------------------------------ rules

/// Where a piece told to the task comes from, in the words the panel's dim tag has: the project, a task's title, or the node of a note.
fn source_words(ctx: &Ctx, source: &Source) -> String {
    match source {
        Source::Note(node) => node.to_string(),
        Source::Task { task, level } => match level {
            Level::Project => "the project".to_string(),
            Level::Above => brief::title_of(ctx.plan, task),
            Level::Own => "this task".to_string(),
        },
    }
}

/// A node as a rule's source: its address, and its file.
fn node_source(node: &Address) -> RuleSource {
    RuleSource::Node {
        address: node.to_string(),
        file: (infer_kind(node) != Kind::Folder).then(|| node.path.to_string()),
    }
}

/// The same place as data, for the link.
fn rule_source(source: &Source) -> RuleSource {
    match source {
        Source::Note(node) => node_source(node),
        Source::Task { task, .. } => RuleSource::Task {
            id: task.to_string(),
        },
    }
}

fn lines_of(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect()
}

/// The task's rules: a note on the code is one rule of its lines.
fn rules(ctx: &Ctx, told: &told::Told) -> Vec<RuleRow> {
    let mut rows = Vec::new();
    for rule in &told.code_rules {
        let lines = lines_of(&rule.text);
        if !lines.is_empty() {
            rows.push(RuleRow {
                lines,
                from: source_words(ctx, &rule.source),
                source: rule_source(&rule.source),
            });
        }
    }
    rows
}

/// The documents of a task as the panel draws them: from the one walk (`told`), so that the panel and the brief name the same files in the same order.
fn documents_block(ctx: &Ctx, told: &told::Told, task: &TaskId) -> DocumentsBlock {
    let from = |source: &Source| match source {
        Source::Task { task: t, .. } if t != task => {
            Some(DescribedFrom::of(&brief::from_of(ctx.plan, t)))
        }
        _ => None,
    };
    let (mut files, mut links) = (Vec::new(), Vec::new());
    for d in &told.docs {
        // a page for people is a row with **Open**, never its words: a file of the task's own or marked `always` has its text for the tab that opens it, any other page is named
        if d.page && !d.missing {
            match &d.page_text {
                Some(text) => files.push(DocFile {
                    name: d.called(),
                    file: d.file.clone().unwrap_or_default(),
                    text: text.clone(),
                    lines: text.lines().count(),
                    head: None,
                    always: d.always,
                    why: d.why.clone(),
                    from: from(&d.source),
                    missing: false,
                    page: true,
                }),
                None => links.push(DocLink {
                    kind: if d.file.is_some() { "file" } else { "path" }.to_string(),
                    at: d.file.clone().or_else(|| d.path.clone()).unwrap_or_default(),
                    page: true,
                    name: d.name.clone(),
                    why: d.why.clone(),
                    from: from(&d.source),
                }),
            }
            continue;
        }
        match (&d.file, &d.text) {
            (Some(file), Some(text)) => {
                let lines = text.lines().count();
                files.push(DocFile {
                    name: d.called(),
                    file: file.clone(),
                    text: text.clone(),
                    lines,
                    head: (lines > PLAN_SHOWN)
                        .then(|| text.lines().take(PLAN_SHOWN).collect::<Vec<_>>().join("\n")),
                    always: d.always,
                    why: d.why.clone(),
                    from: from(&d.source),
                    missing: false,
                    page: false,
                });
            }
            (Some(file), None)
                if d.missing && matches!(&d.source, Source::Task { task: t, .. } if t == task) =>
            {
                files.push(DocFile {
                    name: d.called(),
                    file: file.clone(),
                    text: String::new(),
                    lines: 0,
                    head: None,
                    always: d.always,
                    why: d.why.clone(),
                    from: None,
                    missing: true,
                    page: false,
                })
            }
            (Some(file), _) => links.push(DocLink {
                kind: "file".to_string(),
                at: file.clone(),
                page: false,
                name: d.name.clone(),
                why: d.why.clone(),
                from: from(&d.source),
            }),
            (None, _) => links.push(DocLink {
                kind: if d.path.is_some() { "path" } else { "url" }.to_string(),
                at: d.path.clone().or_else(|| d.url.clone()).unwrap_or_default(),
                page: false,
                name: d.name.clone(),
                why: d.why.clone(),
                from: from(&d.source),
            }),
        }
    }
    DocumentsBlock {
        files,
        links,
        unknown: told.unknown_docs.clone(),
    }
}
