//! The rules of a plan, asked of the plan the file would make (`agents/02` §4, `model/01` §3 and §4, `model/02` §2 and §5, `model/03` §1), and the answer.
//!
//! **All reasons at once.** Every rule runs whatever the others found: the agent reads the refusal and sends the file again, once.

use std::collections::BTreeMap;

use super::answer::{Answer, AnswerTask, DiffRow, NamedIn, NeedLine, NewNode, ToldLeaf, Widest};
use super::build::B;
use super::{GiveSpec, Refusal, group, said};
use crate::tasks::address::{Address, Kind};
use crate::tasks::brief::RULE_LINES;
use crate::tasks::code::{Code, Found, Lie, inside, lie, split_name, whole_word};
use crate::tasks::compute::{self, Computed, NeedKind};
use crate::tasks::ghost_tree::{GhostTree, Presence};
use crate::tasks::id::TaskId;
use crate::tasks::plan::Plan;
use crate::tasks::similar::{self, Elsewhere, Finding};
use crate::tasks::task::{Mode, Role, Stored, TaskType};
use crate::tasks::told::{self, Source};
use crate::tasks::when::{self, Name, Who};
use crate::tasks::why;

pub(super) struct RuleOut {
    pub refusals: Vec<Refusal>,
    pub answer: Answer,
}

struct Rc<'a, 'b> {
    plan: &'a Plan,
    code: &'a dyn Code,
    tree: &'a GhostTree<'a>,
    b: &'a B<'b>,
    refusals: Vec<Refusal>,
    tasks: BTreeMap<TaskId, AnswerTask>,
    notices: Vec<String>,
    widest: Vec<Widest>,
    bare: bool,
}

/// The node's own name as a whole word: a function's or a class's last piece (`body` of `Post.body`), the text inside the quotes or brackets of a
/// computed name, a file's name without its extension, a folder's.
pub fn short_name(address: &Address) -> String {
    match &address.name {
        Some(name) => {
            let parts = split_name(name);
            let own = match parts.len() {
                0 | 1 => name.clone(),
                n => name[parts[n - 2].len() + 1..].to_string(),
            };
            let own = own.split('#').next().unwrap_or(&own).to_string();
            let trimmed = own.trim_matches(|c| matches!(c, '"' | '\'' | '`' | '[' | ']'));
            trimmed.to_string()
        }
        None => {
            let last = address.path.as_str().rsplit('/').next().unwrap_or("");
            match last.rsplit_once('.') {
                Some((stem, _)) if !stem.is_empty() => stem.to_string(),
                _ => last.to_string(),
            }
        }
    }
}

fn names(text: &str, name: &str) -> bool {
    whole_word(name).is_some_and(|re| re.is_match(text))
}

impl Rc<'_, '_> {
    fn label(&self, id: &TaskId) -> String {
        self.b
            .key_of
            .get(id)
            .cloned()
            .unwrap_or_else(|| self.plan.label(id))
    }

    fn refuse(&mut self, id: &TaskId, why: impl Into<String>, fix: impl Into<String>) {
        let label = self.label(id);
        self.refusals.push(Refusal::new(Some(&label), why, fix));
    }

    fn drafts(&self) -> String {
        let list: Vec<String> = self
            .plan
            .depth_first()
            .into_iter()
            .filter(|t| {
                self.plan.state(t) == Some(Stored::Draft) && self.plan.children(t).is_empty()
            })
            .map(|t| {
                format!(
                    "{} {} ({t})",
                    self.plan.number(&t).unwrap_or("·"),
                    crate::tasks::brief::title_of(self.plan, &t)
                )
            })
            .collect();
        if list.is_empty() {
            "the plan has no draft".to_string()
        } else {
            format!("drafts of the plan: {}", list.join(" · "))
        }
    }

    /// A node the plan touches and does not create: in the code, or planned, or a draft will give it (`from`).
    fn exists(&mut self, id: &TaskId, role: Role, addr: &Address, from: Option<&TaskId>) {
        match self.tree.find(addr, None) {
            Presence::Here(_) | Presence::Ghost(_) => {}
            Presence::Nothing(near) => {
                if self.bare {
                    self.refuse(
                        id,
                        format!("`{addr}`: there are no files here to find the node in (this is a bare repository)"),
                        "plan this from a worktree of the repository: in a bare folder only `creates` can be planned",
                    );
                    return;
                }
                if let Some(draft) = from {
                    if self.plan.state(draft) != Some(Stored::Draft) {
                        self.refuse(
                            id,
                            format!("`from` names {}, which is not a draft: only a draft gives what is not planned yet", said(self.plan, draft)),
                            "a node a leaf creates needs no `from`; one that nothing creates yet says which draft will",
                        );
                    }
                    return;
                }
                let near = super::near_text(&Found::Near(near));
                let fix = if role == Role::Reads {
                    format!(
                        "a leaf of this plan creates it (`creates = \"{addr}\"`), or a draft will: `from = \"<draft>\"` ({}); or the address is wrong: `vnoc find <name>`",
                        self.drafts()
                    )
                } else {
                    format!(
                        "`{}` needs a node that is there. New code is `creates`; for a node a draft will give, `from = \"<draft>\"` ({})",
                        role.as_str(),
                        self.drafts()
                    )
                };
                self.refuse(
                    id,
                    format!(
                        "`{}` `{addr}` is not in the code and no leaf creates it.{near}",
                        role.as_str()
                    ),
                    fix,
                );
            }
        }
    }

    // ------------------------------------------------------------------------------------------------------------------- a leaf

    fn leaf(&mut self, id: &TaskId) {
        let Some(node) = self.plan.task(id) else {
            return;
        };
        let file = node.file.clone();
        let mut line = AnswerTask {
            id: id.to_string(),
            key: self.b.key_of.get(id).cloned(),
            number: self.plan.number(id).map(str::to_string),
            line: String::new(),
            state: self.plan.state(id).map_or("", Stored::as_str).to_string(),
            appended: self.b.is_appended(id),
            ghosts: Vec::new(),
            needs: Vec::new(),
            similar: Vec::new(),
            named_in: None,
            answered: Vec::new(),
            untied: Vec::new(),
        };
        line.line = match file.write() {
            Some(w) => format!("{} {}", mark(w.role), w.node),
            None if !file.title.is_empty() => file.title.clone(),
            None => String::new(),
        };
        if file.task_type == TaskType::NoCode && line.line.is_empty() {
            line.line = "a question".to_string();
        }
        let appended = line.appended;
        // every read says why, in one line (a write has no why: its words are the task's description, checked with every task's, in `description`)
        if !appended {
            for t in file
                .touches
                .iter()
                .filter(|t| t.role == Role::Reads && !t.found && t.skip.is_none())
            {
                if let Err(problem) = why::check(t.why.as_deref(), t.role, &t.node) {
                    self.refuse(
                        id,
                        format!("the read of `{}`: {problem}", t.node),
                        "each read says what its node is needed for, in one line",
                    );
                }
            }
        }
        if let Some(w) = file.write().cloned() {
            if w.role == Role::Creates {
                line.ghosts.push(w.node.to_string());
                if !appended {
                    self.creates(
                        id,
                        &w.node,
                        w.kind.clone().unwrap_or(Kind::Function),
                        &file.ok.0,
                        &mut line,
                    );
                }
            } else {
                self.exists(id, w.role, &w.node, w.from.as_ref());
            }
            if matches!(w.role, Role::Changes | Role::Removes) {
                self.named(id, &w.node, &mut line);
            }
            if w.role == Role::Removes {
                self.removal(id, &w.node, &file.ok.0, &mut line);
            }
        }
        for t in file
            .touches
            .iter()
            .filter(|t| t.role == Role::Reads && t.skip.is_none())
        {
            self.exists(id, Role::Reads, &t.node, t.from.as_ref());
        }
        let ripples = self.plan.ripples(id).to_vec();
        for r in ripples {
            self.ripple(id, &r, &mut line);
        }
        self.tasks.insert(id.clone(), line);
    }

    /// The description of a task (`model/01` §3, rule S9 of `model/00` §8): one line of at most 120 characters, whatever the task is; a leaf's own that
    /// writes a node says more than its role and the node's name; a top has one of its own, as nothing is above it to give it.
    fn description(&mut self, id: &TaskId) {
        let Some(node) = self.plan.task(id) else {
            return;
        };
        let file = node.file.clone();
        let own = file.description.as_deref();
        if let Some(text) = own {
            let write = if self.plan.children(id).is_empty() {
                file.write().map(|w| (w.role, &w.node))
            } else {
                None
            };
            if let Err(problem) = why::description(text, write) {
                let fix = match write {
                    Some(_) => {
                        "`description` is one line of at most 120 characters: what this leaf does to its node. Leave it out to have the one above it"
                    }
                    None => {
                        "`description` is one line of at most 120 characters: what this task does. Leave it out to have the one above it"
                    }
                };
                self.refuse(id, format!("the description: {problem}"), fix);
            }
        }
        if own.is_none() && self.plan.roots().contains(id) && !self.b.names_a_parent(id) {
            self.refuse(
                id,
                "a top task has no description, and nothing above it to give one",
                "say what it is in one line: `description = \"a small blog: posts, comments and a feed\"` in a plan file, `--description \"…\"` on `add` or `edit`",
            );
        }
    }

    fn creates(
        &mut self,
        id: &TaskId,
        node: &Address,
        kind: Kind,
        ok: &[(String, String)],
        line: &mut AnswerTask,
    ) {
        let found = similar::judge(self.plan, self.code, self.tree, id, node, &kind);
        let answered = ok
            .iter()
            .find(|(n, _)| n == "similar")
            .map(|(_, w)| w.clone());
        for f in found {
            match f {
                Finding::InCode => self.refuse(
                    id,
                    format!("`{node}` exists"),
                    "use `changes` to change it, or `reads` to read it",
                ),
                Finding::SameUnit(other) => self.refuse(
                    id,
                    format!("`{node}` is also created by {} of the same unit: one unit does not create a thing twice", said(self.plan, &other)),
                    "read it instead (`reads`), or take one of the two out",
                ),
                Finding::OtherUnit(other) => {
                    line.similar.push(format!(
                        "`{node}` is planned by {} ({}): read it instead, and you will wait for it",
                        said(self.plan, &other),
                        crate::tasks::brief::title_of(self.plan, self.plan.unit_of(&other).as_ref().unwrap_or(&other))
                    ));
                }
                Finding::Name(name, elsewhere) => {
                    let where_: Vec<String> = elsewhere
                        .iter()
                        .map(|e| match e {
                            Elsewhere::Code(a) => format!("{a} (in the code)"),
                            Elsewhere::Planned(a, by) => format!("{a} (planned by {})", said(self.plan, by)),
                        })
                        .collect();
                    match (&answered, when::who(Name::Similar)) {
                        (Some(why), _) => line.similar.push(format!("`{name}` is also at {}; answered: {why}", where_.join(" · "))),
                        (None, Who::Off | Who::Show) => line.similar.push(format!("`{name}` is also at {}", where_.join(" · "))),
                        (None, _) => {
                            line.similar.push(format!("`{name}` is also at {}: to answer", where_.join(" · ")));
                            self.refuse(
                                id,
                                format!("similar: `{name}` is also at {}", where_.join(" · ")),
                                "read it instead (`reads`), or say why it is not the same: `ok = { similar = \"<why it is not the same>\" }` on this task",
                            );
                        }
                    }
                }
            }
        }
    }

    /// In how many other nodes a changed or removed node is named, beside how many the ripples list.
    fn named(&mut self, id: &TaskId, node: &Address, line: &mut AnswerTask) {
        if node.name.is_none() || !self.code.find(node, None).is_here() {
            return;
        }
        // the word a ripple says, else the node's own name: a line, never a refusal
        let mut words: Vec<String> = Vec::new();
        for r in self.plan.ripples(id) {
            for w in self
                .plan
                .task(r)
                .map(|n| n.file.names.clone())
                .unwrap_or_default()
            {
                if !words.contains(&w) {
                    words.push(w);
                }
            }
        }
        let searched = if words.is_empty() {
            vec![short_name(node)]
        } else {
            words.clone()
        };
        let mut others: Vec<Address> = Vec::new();
        for name in &searched {
            for a in self.code.named_in(name) {
                // a node with a name: a file that only imports it, outside any def, is no node that names it
                if a.name.is_some() && a != *node && !inside(&a, node) && !others.contains(&a) {
                    others.push(a);
                }
            }
        }
        let ripple: usize = self
            .plan
            .ripples(id)
            .iter()
            .map(|r| self.plan.touches(r).len())
            .sum();
        line.named_in = Some(NamedIn {
            node: node.to_string(),
            others: others.len(),
            ripple,
            words,
        });
    }

    /// `still-used`: every node that names what is removed is changed by another leaf of the plan, or is in the removal's ripple, or is answered.
    fn removal(
        &mut self,
        id: &TaskId,
        node: &Address,
        ok: &[(String, String)],
        line: &mut AnswerTask,
    ) {
        if !self.code.find(node, None).is_here() {
            return;
        }
        let ripple_nodes: Vec<Address> = self
            .plan
            .ripples(id)
            .iter()
            .flat_map(|r| self.plan.touches(r).iter().map(|t| t.node.clone()))
            .collect();
        let writers: Vec<(TaskId, Address)> = self
            .plan
            .leaf_ids()
            .into_iter()
            .filter(|l| l != id)
            .filter_map(|l| {
                self.plan
                    .task(&l)
                    .and_then(|n| n.file.write().cloned())
                    .filter(|w| w.role.is_write())
                    .map(|w| (l, w.node))
            })
            .collect();
        let mut loose: Vec<(Address, Address)> = Vec::new();
        for (caller, named) in compute::callers_of(self.code, node) {
            let in_ripple = ripple_nodes
                .iter()
                .any(|r| *r == caller || inside(&caller, r));
            let written = writers
                .iter()
                .any(|(_, w)| *w == caller || inside(&caller, w));
            if !in_ripple && !written {
                loose.push((caller, named));
            }
        }
        if loose.is_empty() {
            return;
        }
        let list: Vec<String> = loose
            .iter()
            .map(|(c, n)| {
                format!(
                    "`{}` is still named in `{c}`, which nothing here changes",
                    short_name(n)
                )
            })
            .collect();
        match ok.iter().find(|(n, _)| n == "still-used") {
            Some((_, why)) => line.answered.push(format!("still-used: {why} ({} caller{})", loose.len(), if loose.len() == 1 { "" } else { "s" })),
            None if matches!(when::who(Name::StillUsed), Who::Off | Who::Show) => {}
            None => self.refuse(
                id,
                format!("still-used: {}", list.join("; ")),
                "change it in an earlier leaf, or put it in this removal's ripple (`with`), or say why it is not a use: `ok = { still-used = \"<why it is not a use>\" }`",
            ),
        }
    }

    // ------------------------------------------------------------------------------------------------------------------- a ripple

    fn ripple(&mut self, leaf: &TaskId, ripple: &TaskId, line: &mut AnswerTask) {
        let Some(rnode) = self.plan.task(ripple) else {
            return;
        };
        let rfile = rnode.file.clone();
        let Some(w) = self.plan.task(leaf).and_then(|n| n.file.write().cloned()) else {
            self.refuse(
                leaf,
                "a ripple on a task that writes nothing",
                "a ripple hangs on a leaf that writes",
            );
            return;
        };
        let leaf_text = if w.role == Role::Creates {
            None
        } else {
            self.code.text(&w.node)
        };
        // the words its nodes must name: the ripple's `names`, else the leaf's node's own name
        let words: Vec<String> = if rfile.names.is_empty() {
            vec![short_name(&w.node)]
        } else {
            rfile.names.clone()
        };
        let leaf_name = words.join("` or `");
        let mode = rfile.mode.unwrap_or(Mode::With);
        let mut groups: Vec<&str> = Vec::new();
        for t in &rfile.touches {
            if let Some(own) = &t.why
                && let Err(problem) = why::check(Some(own), t.role, &t.node)
            {
                self.refuse(
                    leaf,
                    format!("the why of the ripple node `{}`: {problem}", t.node),
                    "a node's own why is one line; with none it has the ripple's",
                );
            }
            let Some(tie) = t.tie.as_ref().map(|t| t.as_str().to_string()) else {
                continue;
            };
            groups.push(match tie.as_str() {
                "caller" => "callers",
                "test" => "tests",
                "list" => "lists",
                "user" => "users",
                "helper" => "helpers",
                _ => "others",
            });
            if t.role != Role::Creates {
                self.exists(leaf, t.role, &t.node, None);
            }
            if leaf_text.is_none() && w.role != Role::Creates {
                continue;
            }
            // a ripple on a leaf that creates its own node is checked when it is finished (TK17)
            let Some(leaf_text) = &leaf_text else {
                continue;
            };
            let here = self.code.find(&t.node, None).is_here();
            let tied = if tie == "helper" {
                // the other way round: the leaf's node, before the change, names the removed one
                names(leaf_text, &short_name(&t.node))
            } else if here {
                let node_text = self.code.text(&t.node).unwrap_or_default();
                let is_test = tie != "test"
                    || t.node
                        .path
                        .as_str()
                        .split('/')
                        .any(|s| s == "tests" || s == "test")
                    || short_name(&t.node).starts_with("test");
                if !is_test {
                    self.refuse(
                        leaf,
                        format!("the ripple node `{}` has the tie `test` and is not a test: it is not under a tests folder and its name does not start with `test`", t.node),
                        "a test is under `tests/`, or is called `test_…`; any other node needs another tie",
                    );
                    continue;
                }
                words.iter().any(|word| names(&node_text, word))
            } else {
                true
            };
            if !tied {
                match t.ok.get("untied") {
                    Some(why) => line.untied.push(format!("`{}` does not name `{leaf_name}`; answered: {why}", t.node)),
                    None if matches!(when::who(Name::Untied), Who::Off | Who::Show) => {}
                    None => self.refuse(
                        leaf,
                        format!(
                            "untied: the ripple node `{}` (tie `{tie}`) does not {} `{}`",
                            t.node,
                            if tie == "helper" { "get named by" } else { "name" },
                            if tie == "helper" { w.node.to_string() } else { leaf_name.clone() }
                        ),
                        "make it a leaf of its own (another reason to change it), or say why it hangs on this one: `ok = { untied = \"<why>\" }` on that node",
                    ),
                }
            }
        }
        let count = rfile.touches.len();
        let answered = rfile.ok.get("wide-ripple").map(str::to_string);
        if mode == Mode::With && count > 3 {
            match (&answered, when::who(Name::WideRipple)) {
                (Some(why), _) => line.answered.push(format!("wide-ripple: {why}")),
                (None, Who::Off | Who::Show) => {}
                (None, _) => self.refuse(
                    leaf,
                    format!("wide-ripple: the `with` ripple has {count} nodes: more than three must say why it cannot be done in steps"),
                    format!(
                        "can it be `after`? make the change in steps that each pass:\n      {n}  ✎ {node}   accepts the old way and, for now, the new\n      {n}↳ ripple · after   the {count} nodes move one by one\n      {n2}  ✎ {node}   the old way is no longer accepted\n    when it cannot (a rename, a type that cannot be both): `ok = {{ wide-ripple = \"<why not in steps>\" }}` on the ripple",
                        n = self.plan.number(leaf).unwrap_or("N"),
                        n2 = "N+1",
                        node = w.node
                    ),
                ),
            }
        }
        self.widest.push(Widest {
            number: self.plan.number(ripple).map(str::to_string),
            mode: if mode == Mode::With { "with" } else { "after" }.to_string(),
            count,
            why: rfile.why.clone().unwrap_or_default(),
            groups: group(groups.iter().copied()).into_iter().collect(),
            answered,
        });
    }
}

fn mark(role: Role) -> &'static str {
    match role {
        Role::Creates => "+",
        Role::Changes => "✎",
        Role::Adds => "⊕",
        Role::Removes => "−",
        Role::Reads => "·",
        Role::About => "~",
    }
}

fn kind_word(kind: &Kind) -> String {
    kind.as_str().to_string()
}

/// Runs every rule over the plan the file would make, and makes the answer.
pub(super) fn run(b: &mut B, plan: &Plan, before: &Plan, gives: &[(String, GiveSpec)]) -> RuleOut {
    let code = b.ctx.code;
    let tree = GhostTree::build(plan, code);
    let computed: Computed = compute::compute(plan, code);
    let checked: Vec<TaskId> = {
        let mut ids: Vec<TaskId> = b.new_ids().to_vec();
        ids.extend(b.rewritten_ids());
        ids
    };
    let mut rc = Rc {
        plan,
        code,
        tree: &tree,
        b,
        refusals: Vec::new(),
        tasks: BTreeMap::new(),
        notices: Vec::new(),
        widest: Vec::new(),
        bare: b.ctx.bare,
    };
    for id in plan.depth_first() {
        if !checked.contains(&id) {
            continue;
        }
        let is_ripple = plan.task(&id).is_some_and(|n| n.file.is_ripple());
        if is_ripple {
            continue;
        }
        if !rc.b.is_appended(&id) {
            rc.description(&id);
        }
        if plan.children(&id).is_empty() {
            rc.leaf(&id);
        } else if plan.task(&id).is_some_and(|n| n.file.has_write()) {
            rc.refuse(&id, "has subtasks and a write", "only a leaf writes");
        }
    }
    // what the order of the plan may not be, that the file made: a loop, a removal before a caller, a path that is a file and a folder, a leaf under no unit
    let known: Vec<String> = compute::compute(before, code)
        .refusals()
        .iter()
        .map(|r| r.why.clone())
        .collect();
    for r in computed.refusals() {
        if !known.contains(&r.why) {
            rc.refusals.push(Refusal::new(
                r.tasks.first().map(|t| rc.label(t)).as_deref(),
                r.why.clone(),
                r.fix.clone(),
            ));
        }
    }
    let was: Vec<String> = before.problems.iter().map(ToString::to_string).collect();
    for p in &plan.problems {
        if !was.contains(&p.to_string()) && p.task.as_ref().is_some_and(|t| checked.contains(t)) {
            rc.refusals.push(Refusal::new(
                p.task.as_ref().map(|t| rc.label(t)).as_deref(),
                p.why.clone(),
                "see `vnoc guide task`",
            ));
        }
    }
    let mut refusals = std::mem::take(&mut rc.refusals);
    let mut tasks = std::mem::take(&mut rc.tasks);
    let notices = std::mem::take(&mut rc.notices);
    let mut widest = std::mem::take(&mut rc.widest);
    let mut answer = Answer {
        notices,
        ..Answer::default()
    };
    // needs
    for id in &checked {
        let Some(t) = tasks.get_mut(id) else { continue };
        for need in computed.needs_of(id) {
            let _ = NeedKind::Ghost;
            let nodes: Vec<String> = need.nodes.iter().map(ToString::to_string).collect();
            match t.needs.iter_mut().find(|n| n.on == need.on.as_str()) {
                Some(have) => {
                    for n in nodes {
                        if !have.nodes.contains(&n) {
                            have.nodes.push(n);
                        }
                    }
                }
                None => t.needs.push(NeedLine {
                    on: need.on.to_string(),
                    number: plan.number(&need.on).map(str::to_string),
                    nodes,
                }),
            }
        }
    }
    // the tasks, in the order of the plan: the ones this file made (and a draft that was split in place)
    let own = b.own_ids();
    for id in plan.depth_first() {
        let new = b.new_ids().contains(&id) || own.contains(&id);
        if !new {
            continue;
        }
        let Some(node) = plan.task(&id) else { continue };
        let f = &node.file;
        if let Some(t) = tasks.remove(&id) {
            answer.tasks.push(t);
        } else if f.is_ripple() {
            let mode = if f.mode == Some(Mode::After) {
                "after"
            } else {
                "with"
            };
            answer.tasks.push(AnswerTask {
                id: id.to_string(),
                key: b.key_of.get(&id).cloned(),
                number: plan.number(&id).map(str::to_string),
                line: format!(
                    "ripple · {mode} · {}: {}",
                    crate::tasks::plan_file::plural_nodes(f.touches.len()),
                    f.why.clone().unwrap_or_default()
                ),
                state: plan.state(&id).map_or("", Stored::as_str).to_string(),
                appended: false,
                ghosts: Vec::new(),
                needs: Vec::new(),
                similar: Vec::new(),
                named_in: None,
                answered: Vec::new(),
                untied: Vec::new(),
            });
        } else {
            // a task with subtasks, a draft, a question, a step: its words
            answer.tasks.push(AnswerTask {
                id: id.to_string(),
                key: b.key_of.get(&id).cloned(),
                number: plan.number(&id).map(str::to_string),
                line: if f.title.is_empty() {
                    "a question".to_string()
                } else {
                    f.title.clone()
                },
                state: plan.state(&id).map_or("", Stored::as_str).to_string(),
                appended: false,
                ghosts: Vec::new(),
                needs: Vec::new(),
                similar: Vec::new(),
                named_in: None,
                answered: Vec::new(),
                untied: Vec::new(),
            });
        }
    }
    widest.sort_by(|a, c| c.count.cmp(&a.count));
    answer.widest = widest.into_iter().filter(|w| w.count > 0).take(3).collect();
    // new folders and files
    answer.new_files = new_tree(b, plan, &tree);
    answer.steps_without_commit = b
        .made_steps()
        .iter()
        .map(|s| format!("{} new folders and files", plan.number(s).unwrap_or("0")))
        .collect();
    // a leaf another unit waits for that has no commit point of its own
    for need in computed.needs() {
        if !b.new_ids().contains(&need.on) || need.kind == NeedKind::After {
            continue;
        }
        let (a, c) = (plan.unit_of(&need.holder), plan.unit_of(&need.on));
        if a == c {
            continue;
        }
        let has_commit = |t: &TaskId| plan.task(t).is_some_and(|n| n.file.commit.is_some());
        let parent_commit = plan.parent(&need.on).is_some_and(has_commit);
        if !has_commit(&need.on) && !parent_commit {
            let line = format!(
                "{} is waited for by {} of another unit and has no commit point of its own",
                said(plan, &need.on),
                said(plan, &need.holder)
            );
            if !answer.waited_for.contains(&line) {
                answer.waited_for.push(line);
            }
        }
    }
    // what each leaf is told
    if let Some(notes) = b.ctx.notes {
        for id in plan.depth_first().iter().filter(|t| checked.contains(t)) {
            let Some(n) = plan.task(id) else { continue };
            if n.file.is_ripple() || !plan.children(id).is_empty() || !n.file.has_write() {
                continue;
            }
            let t = told::told(plan, id, notes);
            let mut rules: Vec<String> = Vec::new();
            let mut lines = 0usize;
            for r in t.code_rules.iter().chain(&t.work_rules) {
                lines += r.text.lines().filter(|l| !l.trim().is_empty()).count();
                let from = match &r.source {
                    Source::Note(a) => a.to_string(),
                    Source::Task { task, .. } => {
                        format!("rules.md of {}", crate::tasks::brief::title_of(plan, task))
                    }
                };
                rules.push(match &r.title {
                    Some(title) => format!("{title} ({from})"),
                    None => from,
                });
            }
            let skills: Vec<String> = t.skills.iter().map(|s| s.name.clone()).collect();
            if rules.is_empty() && skills.is_empty() {
                continue;
            }
            answer.told.push(ToldLeaf {
                number: plan.number(id).map(str::to_string),
                id: id.to_string(),
                rules,
                skills,
                lines,
                over_the_limit: lines > RULE_LINES,
            });
        }
        answer.unnamed_folders = unnamed_folders(b, plan, notes);
    }
    // the difference, node by node
    if !b.difference_old().is_empty() || matches!(b.ctx.intent, super::build::Intent::Replace(_)) {
        answer.difference = difference(b, plan, before);
    }
    scope(b, plan, &mut answer);
    for e in std::mem::take(b.answered_expected()) {
        answer.expected.push(e);
    }
    for (_key, _g) in gives {}
    refusals.dedup();
    RuleOut { refusals, answer }
}

// ------------------------------------------------------------------------------------------------------------------- the new tree

fn new_tree(b: &B, plan: &Plan, tree: &GhostTree) -> Vec<NewNode> {
    let new: Vec<&TaskId> = b.new_ids().iter().collect();
    let new_files: Vec<Address> = tree
        .ghosts()
        .filter(|g| matches!(g.kind, Kind::File | Kind::Folder))
        .map(|g| g.address.clone())
        .collect();
    let mut ghosts: Vec<&crate::tasks::ghost_tree::GhostNode> = tree
        .ghosts()
        .filter(|g| {
            // a new folder or file, and what is in them: a function in a file that is there is not "new folders and files"
            matches!(g.kind, Kind::File | Kind::Folder)
                || new_files.iter().any(|f| inside(&g.address, f))
        })
        .filter(|g| {
            g.creators.iter().any(|c| new.contains(&c))
                || g.writers.iter().any(|c| new.contains(&c))
                || g.readers.iter().any(|c| new.contains(&c))
        })
        .collect();
    ghosts.sort_by(|a, c| a.address.cmp(&c.address));
    let addresses: Vec<Address> = ghosts.iter().map(|g| g.address.clone()).collect();
    ghosts
        .iter()
        .map(|g| {
            let depth = addresses.iter().filter(|a| inside(&g.address, a)).count();
            let creator = g.creators.first();
            let mut waiting: Vec<String> = g
                .writers
                .iter()
                .chain(&g.readers)
                .filter(|w| Some(*w) != creator)
                .filter(|w| new.contains(w))
                .filter_map(|w| plan.number(w).map(str::to_string))
                .collect();
            waiting.dedup();
            NewNode {
                depth,
                address: g.address.to_string(),
                kind: kind_word(&g.kind),
                line: g.description.clone(),
                made_by: creator.and_then(|c| plan.number(c).map(str::to_string)),
                appended: creator.is_some_and(|c| b.is_appended(c)),
                waiting,
            }
        })
        .collect()
}

/// A leaf that creates a node in a folder with no rule note, beside a folder that has one, is named once.
fn unnamed_folders(b: &B, plan: &Plan, notes: &crate::tasks::told::ListNotes) -> Vec<String> {
    let tag = when::answer(when::Setting::RuleTag).word();
    let with_rules: Vec<Address> = notes
        .all()
        .iter()
        .filter(|(_, n)| n.tags.iter().any(|t| t == tag))
        .map(|(a, _)| a.clone())
        .filter(|a| a.name.is_none())
        .collect();
    let parent_of = |a: &Address| -> Option<String> {
        a.path.as_str().rsplit_once('/').map(|(p, _)| p.to_string())
    };
    let mut out: Vec<String> = Vec::new();
    for id in b.new_ids() {
        let Some(w) = plan.task(id).and_then(|n| n.file.write().cloned()) else {
            continue;
        };
        if w.role != Role::Creates {
            continue;
        }
        let Some(folder) = parent_of(&w.node) else {
            continue;
        };
        let Some(up) = folder.rsplit_once('/').map(|(p, _)| p.to_string()) else {
            continue;
        };
        let own = with_rules.iter().any(|a| a.path.as_str() == folder);
        let beside = with_rules.iter().find(|a| {
            a.path.as_str() != folder
                && a.path.as_str().rsplit_once('/').map(|(p, _)| p) == Some(up.as_str())
        });
        if let (false, Some(beside)) = (own, beside) {
            let line = format!(
                "`{folder}/` has no rule note of its own; `{}/` beside it has one",
                beside.path
            );
            if !out.contains(&line) {
                out.push(line);
            }
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------------------------- the difference

fn difference(b: &B, plan: &Plan, before: &Plan) -> Vec<DiffRow> {
    let key_of = |p: &Plan, id: &TaskId| -> Option<(Role, Address, Option<String>)> {
        p.task(id).and_then(|n| {
            n.file
                .write()
                .map(|w| (w.role, w.node.clone(), n.file.description.clone()))
        })
    };
    let old: Vec<TaskId> = b.difference_old().to_vec();
    let new_leaves: Vec<TaskId> = plan
        .leaf_ids()
        .into_iter()
        .filter(|l| b.new_ids().contains(l) && !b.is_appended(l))
        .collect();
    let mut rows = Vec::new();
    let mut matched: Vec<TaskId> = Vec::new();
    for o in &old {
        let Some((role, node, why)) = key_of(before, o) else {
            continue;
        };
        let started = matches!(
            before.state(o),
            Some(Stored::Doing | Stored::Review | Stored::Done)
        );
        let same = plan.leaf_ids().into_iter().find(|n| {
            (new_leaves.contains(n) || n == o)
                && key_of(plan, n).is_some_and(|(r, a, _)| r == role && a == node)
        });
        let at = before.number(o).map(str::to_string);
        match same {
            Some(n) if started => {
                matched.push(n);
                rows.push(DiffRow {
                    mark: "kept".to_string(),
                    node: format!("{} {node}", mark(role)),
                    number: at,
                    note: Some(before.state(o).map_or("", Stored::as_str).to_string()),
                });
            }
            Some(n) => {
                let now = key_of(plan, &n).and_then(|(_, _, w)| w);
                let note = (now != why).then(|| "the description changed".to_string());
                matched.push(n.clone());
                rows.push(DiffRow {
                    mark: "=".to_string(),
                    node: format!("{} {node}", mark(role)),
                    number: plan.number(&n).map(str::to_string).or(at),
                    note,
                });
            }
            None => rows.push(DiffRow {
                mark: if started { "kept" } else { "-" }.to_string(),
                node: format!("{} {node}", mark(role)),
                number: at,
                note: Some(if started {
                    before.state(o).map_or("", Stored::as_str).to_string()
                } else {
                    "not started".to_string()
                }),
            }),
        }
    }
    for n in &new_leaves {
        if matched.contains(n) {
            continue;
        }
        if let Some((role, node, _)) = key_of(plan, n) {
            rows.push(DiffRow {
                mark: "+".to_string(),
                node: format!("{} {node}", mark(role)),
                number: plan.number(n).map(str::to_string),
                note: None,
            });
        }
    }
    rows
}

// ------------------------------------------------------------------------------------------------------------------- the scope of a draft

/// A split against the draft's scope: a node of its `about` that nothing under it writes, a write outside it (`model/07` §4.1).
fn scope(b: &B, plan: &Plan, answer: &mut Answer) {
    let super::build::Intent::Under { draft, .. } = &b.ctx.intent else {
        return;
    };
    let mut about: Vec<Address> = b
        .ctx
        .plan
        .task(draft)
        .map(|n| {
            n.file
                .touches
                .iter()
                .filter(|t| t.role == Role::About)
                .map(|t| t.node.clone())
                .collect()
        })
        .unwrap_or_default();
    for e in b.about_of_own() {
        if !about.contains(&e) {
            about.push(e);
        }
    }
    if about.is_empty() {
        answer
            .scope
            .push("not checked: this draft names no code".to_string());
        return;
    }
    let writes: Vec<(TaskId, Address)> = plan
        .leaf_ids()
        .into_iter()
        .filter(|l| b.new_ids().contains(l) || *l == *draft)
        .filter_map(|l| {
            plan.task(&l)
                .and_then(|n| n.file.write().cloned())
                .map(|w| (l, w.node))
        })
        .collect();
    for a in &about {
        let written = writes
            .iter()
            .any(|(_, w)| w == a || inside(w, a) || inside(a, w));
        if !written {
            answer.scope.push(format!(
                "`{a}` is in the scope of the draft and nothing under it writes it"
            ));
        }
    }
    for (l, w) in &writes {
        let inside_scope = about
            .iter()
            .any(|a| w == a || inside(w, a) || inside(a, w) || lie(w, a) != Lie::Apart);
        if !inside_scope && !b.is_appended(l) {
            answer.scope.push(format!(
                "out-of-scope: {} writes `{w}`, which is outside the scope of the draft",
                said(plan, l)
            ));
        }
    }
}
