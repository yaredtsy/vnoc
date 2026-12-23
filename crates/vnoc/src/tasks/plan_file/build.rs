//! `check`: the tasks a plan file would make, every rule at once, and the change that writes them.
//!
//! The file's tasks are made in memory first: ids, parents, places from the file's order, a state, the touches. They are folded into the plan they join
//! (the old plan, less what `--replace` swaps), and every rule is asked of that plan, with the code asked through [`Code`]: the same plan the work will
//! read, so a rule never sees a second picture. Nothing is written until every reason is clear.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::answer::{Already, Answer};
use super::{GiveSpec, PlanFile, PlanTask, Refusal, address_of, kind_of, rules, said, start_state};
use crate::tasks::address::Address;
use crate::tasks::code::Code;
use crate::tasks::id::TaskId;
use crate::tasks::log::{self, EntryId, Head, How, Made, Record};
use crate::tasks::plan::{Plan, fold_with};
use crate::tasks::store::{Change, StoreError};
use crate::tasks::task::{Need, Role, Stored, TaskFile, Touch, Words};
use crate::tasks::told::{self, ListNotes};
use crate::tasks::who::{By, Reader};

/// What the file is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    /// a new tree, in its own place
    New,
    /// a new tree in the place of a task nobody approved (`--replace <task>`)
    Replace(TaskId),
    /// the part under a draft: its subtasks, or its write (`--under <draft>`); with `replace`, the part planned again (`--under <id> --replace`)
    Under { draft: TaskId, replace: bool },
}

/// What `check` is given of the world.
pub struct Ctx<'a> {
    pub plan: &'a Plan,
    pub code: &'a dyn Code,
    pub notes: Option<&'a ListNotes>,
    pub by: &'a By,
    pub intent: Intent,
    /// every id that is taken: in the plan, and in the trash
    pub taken: HashSet<TaskId>,
    /// the opened folder is a bare repository: there are no files to find a node in
    pub bare: bool,
    /// UTC, `2026-12-01T09:02:00Z`
    pub now: String,
    /// what the draft's `plan.md` says now, for the log of a split
    pub old_plan: Option<String>,
}

/// A task to write.
#[derive(Debug, Clone)]
pub struct NewTask {
    pub id: TaskId,
    pub file: TaskFile,
    /// the files of its folder, whole: `plan.md` when it has words, and each `[[task.doc]]` with a `text`
    pub texts: Vec<(String, String)>,
    /// the file's own key, for the answer
    pub key: Option<String>,
}

/// A line to add to a log, made into a record when the write knows the next id.
#[derive(Debug, Clone)]
pub enum Pending {
    Made(How),
    State {
        from: Stored,
        to: Stored,
        why: String,
    },
    Note(String),
    Touch(log::TouchHow, Box<Touch>),
    /// an agent's proposal, kept for your yes (`answer`, `state: proposed`)
    Proposal(Box<Proposal>),
    /// your yes to one (`answer`, `option: yes`)
    Accepted {
        name: String,
        why: Option<String>,
    },
    /// your no: the one record of a no (`model/05` §5), on the proposal that was refused
    SentBack {
        on: log::EntryId,
        text: String,
    },
}

/// What an agent proposes: the name of the situation, and what would change.
#[derive(Debug, Clone, Default)]
pub struct Proposal {
    pub name: String,
    /// `renamed`: the node's address now
    pub node: Option<Address>,
    /// `renamed`: its new address
    pub text: Option<String>,
    /// `replanned`: the new words
    pub title: Option<log::Reword>,
    pub description: Option<log::Reword>,
    pub why: Option<String>,
}

/// A task that already was there and is written again.
#[derive(Debug, Clone)]
pub struct Rewritten {
    pub id: TaskId,
    pub file: TaskFile,
    /// the files of its folder this change writes, whole (`Some`), or takes away (`None`)
    pub texts: Vec<(String, Option<String>)>,
    pub records: Vec<Pending>,
}

/// What the check came to.
#[derive(Debug, Clone, Default)]
pub struct Checked {
    pub refusals: Vec<Refusal>,
    /// the same plan, sent twice: nothing is written
    pub already: Option<Already>,
    pub new: Vec<NewTask>,
    pub rewritten: Vec<Rewritten>,
    /// the tasks that go to the trash, under an entry named for the first
    pub trash: Option<(TaskId, Vec<TaskId>)>,
    pub answer: Answer,
}

impl Checked {
    pub fn is_refused(&self) -> bool {
        !self.refusals.is_empty()
    }

    /// Puts the change on the write: every new task whole, the tasks that were rewritten, what is swapped out. `by` is who it is by **now**, under the lock
    /// (a session's first write has taken its name).
    pub fn write(&self, change: &mut Change, by: &str, now: &str) -> Result<(), StoreError> {
        self.claims_still_allow(change, Reader::of(by))?;
        if let Some((entry, tasks)) = &self.trash {
            change.trash_tasks(entry, tasks)?;
        }
        for new in &self.new {
            if change.task(&new.id).is_some() {
                return Err(StoreError::Refused(format!(
                    "the id {} was taken while the plan was checked: send it again",
                    new.id
                )));
            }
            let mut file = new.file.clone();
            file.by = Some(by.to_string());
            change.put_task(&new.id, &file);
            for (name, text) in &new.texts {
                change.put_text(&new.id, name, text);
            }
            append(change, &new.id, by, now, &[Pending::Made(How::Plan)]);
        }
        for re in &self.rewritten {
            change.put_task(&re.id, &re.file);
            for (name, text) in &re.texts {
                match text {
                    Some(text) => change.put_text(&re.id, name, text),
                    None => change.remove_text(&re.id, name),
                }
            }
            append(change, &re.id, by, now, &re.records);
        }
        Ok(())
    }
}

impl Checked {
    /// `next` and `take` write while another command is being checked: read under the lock, a task that is rewritten must have the claim the check saw
    /// and not have been started since, a move must still break no claim, and nothing that goes to the trash may be held.
    fn claims_still_allow(&self, change: &Change, to: Reader) -> Result<(), StoreError> {
        let plan = change.plan();
        let again = |id: &TaskId| {
            StoreError::Refused(format!(
                "who holds {} or what is started there changed while the command was checked. Run it again",
                super::said(&plan, id)
            ))
        };
        for re in &self.rewritten {
            let Some(now) = plan.task(&re.id) else {
                continue;
            };
            if now.file.claim != re.file.claim
                || (now.file.state == Some(Stored::Doing) && re.file.state != Some(Stored::Doing))
            {
                return Err(again(&re.id));
            }
            if now.file.parent != re.file.parent
                && let Some((why, fix)) =
                    crate::tasks::work::move_breaks(&plan, &re.id, re.file.parent.as_ref(), false, to)
            {
                return Err(StoreError::Refused(format!("{why}. {fix}")));
            }
        }
        if let Some((_, tasks)) = &self.trash {
            for id in tasks {
                if plan.task(id).is_some_and(|n| n.file.claim.is_some()) {
                    return Err(again(id));
                }
            }
        }
        Ok(())
    }
}

/// Adds records to a task's log, each with the next id.
pub fn append(change: &mut Change, id: &TaskId, by: &str, now: &str, records: &[Pending]) {
    for pending in records {
        let head = Head::new(change.next_entry(id), by, now);
        let record = match pending {
            Pending::Made(how) => Record::Made(Made { head, how: *how }),
            Pending::State { from, to, why } => Record::State(log::StateChange {
                head,
                from: *from,
                to: *to,
                why: Some(why.clone()),
            }),
            Pending::Note(text) => Record::Note(log::Note {
                head,
                text: text.clone(),
                command: None,
                result: None,
            }),
            Pending::Proposal(p) => Record::Answer(log::Answer {
                head,
                q: log::Q::Situation {
                    name: p.name.clone(),
                    node: p.node.clone(),
                    with: None,
                },
                option: None,
                pick: None,
                text: p.text.clone(),
                title: p.title.clone(),
                description: p.description.clone(),
                why: p.why.clone(),
                state: log::AnswerState::Proposed,
            }),
            Pending::SentBack { on, text } => Record::SentBack(log::SentBack {
                head,
                on: *on,
                text: text.clone(),
                instead: None,
            }),
            Pending::Accepted { name, why } => Record::Answer(log::Answer {
                head,
                q: log::Q::Situation {
                    name: name.clone(),
                    node: None,
                    with: None,
                },
                option: Some("yes".to_string()),
                pick: None,
                text: None,
                title: None,
                description: None,
                why: why.clone(),
                state: log::AnswerState::Answered,
            }),
            Pending::Touch(how, touch) => Record::Touch(log::TouchRecord {
                head,
                how: *how,
                touch: (**touch).clone(),
            }),
        };
        change.append(id, record);
    }
}

#[allow(dead_code)]
fn _entry(_: EntryId) {}

// ------------------------------------------------------------------------------------------------------------------ the entries

/// One task of the file, with what it was made into.
struct Entry {
    task: PlanTask,
    id: TaskId,
    parent: Option<TaskId>,
    place: f64,
    children: Vec<usize>,
    /// the draft's own entry, under `--under`: it is not a new task
    own: bool,
    /// matched to an old leaf that is kept (`--under <id> --replace`)
    kept: Option<TaskId>,
}

pub(super) struct B<'a> {
    pub(super) ctx: &'a Ctx<'a>,
    file: &'a PlanFile,
    pub(super) refusals: Vec<Refusal>,
    entries: Vec<Entry>,
    by_key: HashMap<String, usize>,
    pub(super) key_of: HashMap<TaskId, String>,
    taken: HashSet<TaskId>,
    /// every file of the plan, as it will be
    files: Vec<(TaskId, TaskFile)>,
    new_ids: Vec<TaskId>,
    texts: HashMap<TaskId, Vec<(String, String)>>,
    rewritten: Vec<Rewritten>,
    trash: Option<(TaskId, Vec<TaskId>)>,
    /// the tasks of the plan the file swaps out
    removed: HashSet<TaskId>,
    /// the parent the roots of the file hang on, and the place the first has
    root_parent: Option<TaskId>,
    root_place: Option<f64>,
    answered_expected: Vec<String>,
    difference_old: Vec<TaskId>,
    /// what `plan` says that a change by hand does not: the once-only notices (*nothing here commits*, *nothing is reviewed*, *no kinds*) and the parents outside their limit of children (`wide`, `single`)
    pub(super) says_plan: bool,
}

pub fn check(file: &PlanFile, ctx: &Ctx) -> Checked {
    check_saying(file, ctx, true)
}

/// [`check`], with what `plan` says said (`plan`, `import`) or not (a task made by hand: `add`).
pub fn check_saying(file: &PlanFile, ctx: &Ctx, says_plan: bool) -> Checked {
    let b = B {
        ctx,
        file,
        refusals: Vec::new(),
        entries: Vec::new(),
        by_key: HashMap::new(),
        key_of: HashMap::new(),
        taken: ctx.taken.clone(),
        files: Vec::new(),
        new_ids: Vec::new(),
        texts: HashMap::new(),
        rewritten: Vec::new(),
        trash: None,
        removed: HashSet::new(),
        root_parent: None,
        root_place: None,
        answered_expected: Vec::new(),
        difference_old: Vec::new(),
        says_plan,
    };
    b.run()
}

/// The one check for every change to a task (`model/08` §5): the changed tasks go through the same rules as a new plan, with whatever they meet. The
/// plan is the old one with these files in place of the old ones.
pub fn check_changed(ctx: &Ctx, changed: Vec<Rewritten>) -> Checked {
    let empty = PlanFile::default();
    let mut b = B {
        ctx,
        file: &empty,
        refusals: Vec::new(),
        entries: Vec::new(),
        by_key: HashMap::new(),
        key_of: HashMap::new(),
        taken: ctx.taken.clone(),
        files: existing_files(ctx.plan),
        new_ids: Vec::new(),
        texts: HashMap::new(),
        rewritten: Vec::new(),
        trash: None,
        removed: HashSet::new(),
        root_parent: None,
        root_place: None,
        answered_expected: Vec::new(),
        difference_old: Vec::new(),
        says_plan: false,
    };
    for r in &changed {
        if let Some(slot) = b.files.iter_mut().find(|(id, _)| *id == r.id) {
            slot.1 = r.file.clone();
        } else {
            b.files.push((r.id.clone(), r.file.clone()));
        }
    }
    b.rewritten = changed;
    b.finish(ctx)
}

fn existing_files(plan: &Plan) -> Vec<(TaskId, TaskFile)> {
    plan.depth_first()
        .into_iter()
        .filter_map(|id| plan.task(&id).map(|n| (id, n.file.clone())))
        .collect()
}

/// The tasks under `id`, itself first: its subtasks, with what is under them.
pub(super) fn tree_of(plan: &Plan, id: &TaskId, out: &mut Vec<TaskId>) {
    out.push(id.clone());
    for c in plan.children(id) {
        tree_of(plan, c, out);
    }
}

impl<'a> B<'a> {
    fn refuse(&mut self, task: Option<&str>, why: impl Into<String>, fix: impl Into<String>) {
        self.refusals.push(Refusal::new(task, why, fix));
    }

    fn by_you(&self) -> bool {
        self.ctx.by.is_you()
    }

    fn new_id(&mut self) -> TaskId {
        let id = TaskId::new(&self.taken);
        self.taken.insert(id.clone());
        id
    }

    fn run(mut self) -> Checked {
        let ctx = self.ctx;
        self.intent();
        self.entries();
        if self.refusals.is_empty()
            && let Some(already) = self.already()
        {
            return Checked {
                already: Some(already),
                ..Checked::default()
            };
        }
        self.build();
        self.finish(ctx)
    }

    // -------------------------------------------------------------------------------------------------------------- intent

    fn intent(&mut self) {
        let plan = self.ctx.plan;
        match self.ctx.intent.clone() {
            Intent::New => {}
            Intent::Replace(old) => {
                let Some(node) = plan.task(&old) else {
                    self.refuse(
                        Some(old.as_str()),
                        format!("there is no task {old}"),
                        "name a task of `vnoc task list`",
                    );
                    return;
                };
                let mut tasks = Vec::new();
                tree_of(plan, &old, &mut tasks);
                let started: Vec<String> = tasks
                    .iter()
                    .filter(|t| {
                        let stored = plan
                            .task(t)
                            .and_then(|n| n.file.state)
                            .unwrap_or(Stored::Proposed);
                        !matches!(stored, Stored::Proposed | Stored::Draft)
                    })
                    .map(|t| said(plan, t))
                    .collect();
                if !started.is_empty() {
                    self.refuse(
                        Some(old.as_str()),
                        format!(
                            "{} is approved ({} not proposed): an approved plan is not swapped under an agent that works on it",
                            said(plan, &old),
                            started.join(", ")
                        ),
                        "add, edit and drop tasks one by one (`vnoc task add`, `edit`, `drop`), or plan the part again where it is wrong: `vnoc task plan --under <id> --replace`",
                    );
                    return;
                }
                self.root_parent = node.file.parent.clone();
                self.root_place = node.file.place;
                self.difference_old = plan
                    .leaf_ids()
                    .into_iter()
                    .filter(|l| tasks.contains(l))
                    .collect();
                self.removed.extend(tasks.iter().cloned());
                self.trash = Some((old, tasks));
            }
            Intent::Under { draft, replace } => {
                let Some(node) = plan.task(&draft) else {
                    self.refuse(
                        Some(draft.as_str()),
                        format!("there is no task {draft}"),
                        "name a draft of `vnoc task list --state draft`",
                    );
                    return;
                };
                self.root_parent = Some(draft.clone());
                let has_children = !plan.children(&draft).is_empty();
                if !replace {
                    if plan.state(&draft) != Some(Stored::Draft) || has_children {
                        self.refuse(
                            Some(draft.as_str()),
                            format!(
                                "{} is not a draft ({}): `--under` splits a draft that has no subtasks and no write",
                                said(plan, &draft),
                                plan.state(&draft).map_or("no state", Stored::as_str)
                            ),
                            "to plan the part under a task again: `vnoc task plan --under <id> --replace --file <f>`; to add a task: `vnoc task add --under <id>`",
                        );
                    }
                    return;
                }
                // `--under <id> --replace`: what nobody has started is swapped, what is doing, in review or done is kept
                if !self.by_you()
                    && plan
                        .path_to(&draft)
                        .iter()
                        .chain(plan.children(&draft))
                        .any(|t| plan.state(t) == Some(Stored::Todo))
                {
                    let to = Reader::of(&self.ctx.by.name);
                    self.refuse(
                        Some(draft.as_str()),
                        format!("{} is approved: planning its part again is a change of the plan that waits for {} yes", said(plan, &draft), to.users()),
                        format!("ask {} to do it", to.user()),
                    );
                }
                let mut under = Vec::new();
                for c in plan.children(&draft) {
                    tree_of(plan, c, &mut under);
                }
                self.difference_old = plan
                    .leaf_ids()
                    .into_iter()
                    .filter(|l| under.contains(l))
                    .collect();
                let _ = node;
                // what is kept: a leaf in doing, review or done
                let kept: Vec<TaskId> = self
                    .difference_old
                    .iter()
                    .filter(|l| {
                        matches!(
                            plan.state(l),
                            Some(Stored::Doing | Stored::Review | Stored::Done)
                        )
                    })
                    .cloned()
                    .collect();
                let mut gone: Vec<TaskId> = Vec::new();
                for t in &under {
                    let keeps = kept.contains(t);
                    if !keeps {
                        gone.push(t.clone());
                    }
                }
                if let Some((held, who)) = gone
                    .iter()
                    .find_map(|t| Some((t, plan.task(t)?.file.claim.as_ref()?.who.clone())))
                {
                    let who = Reader::of(&self.ctx.by.name).name(&who);
                    self.refuse(
                        Some(draft.as_str()),
                        format!(
                            "{who} holds {}, which this plan would take to the trash",
                            said(plan, held)
                        ),
                        format!("{who} finishes it or hands it back first"),
                    );
                    return;
                }
                self.removed.extend(gone.iter().cloned());
                if !gone.is_empty() {
                    self.trash = Some((draft, gone));
                }
            }
        }
    }

    // -------------------------------------------------------------------------------------------------------------- entries

    fn entries(&mut self) {
        let plan = self.ctx.plan;
        let draft = match &self.ctx.intent {
            Intent::Under { draft, .. } => Some(draft.clone()),
            _ => None,
        };
        for (i, task) in self.file.tasks.iter().enumerate() {
            let own = draft.as_ref().is_some_and(|d| task.key == d.as_str());
            let id = match (&draft, own) {
                (Some(d), true) => d.clone(),
                _ => self.new_id(),
            };
            self.by_key.insert(task.key.clone(), i);
            self.entries.push(Entry {
                task: task.clone(),
                id,
                parent: None,
                place: 0.0,
                children: Vec::new(),
                own,
                kept: None,
            });
        }
        // parents
        let mut counters: HashMap<Option<TaskId>, f64> = HashMap::new();
        for i in 0..self.entries.len() {
            if self.entries[i].own {
                continue;
            }
            let under = self.entries[i].task.under.clone();
            let key = self.entries[i].task.key.clone();
            let parent: Option<TaskId> = match under {
                Some(u) => match self.by_key.get(&u).copied() {
                    Some(j) if j < i => Some(self.entries[j].id.clone()),
                    Some(j) if j == i => {
                        self.refuse(
                            Some(&key),
                            format!("`{key}` is under itself"),
                            "`under` names another task of the file",
                        );
                        None
                    }
                    Some(_) => {
                        self.refuse(Some(&key), format!("`under = \"{u}\"` names a task that comes later in the file"), "put the task before the ones that hang on it: the order of the file is the order of the plan");
                        None
                    }
                    None => match TaskId::parse(&u)
                        .ok()
                        .filter(|t| plan.task(t).is_some() && !self.removed.contains(t))
                    {
                        Some(t) => Some(t),
                        _ => {
                            let keys: Vec<&str> = self.file.tasks[..i]
                                .iter()
                                .map(|t| t.key.as_str())
                                .collect();
                            let near = super::nearest(&u, &keys)
                                .map_or(String::new(), |n| format!(" Did you mean `{n}`?"));
                            self.refuse(
                                Some(&key),
                                format!("`under = \"{u}\"` names no earlier key of the file and no task of the plan.{near}"),
                                "`under` is the `key` of an earlier task, or the id of a task that is there (`vnoc task list --all`)",
                            );
                            None
                        }
                    },
                },
                None => self.root_parent.clone(),
            };
            let under_set = self.file.tasks[i].under.is_some();
            let place = match &parent {
                Some(p) if self.entries.iter().any(|e| e.id == *p && !e.own) => {
                    let c = counters.entry(Some(p.clone())).or_insert(0.0);
                    *c += 1.0;
                    *c
                }
                _ => {
                    // under a task of the plan (or the top of the plan): after what is there
                    let first = !counters.contains_key(&parent);
                    let c = counters.entry(parent.clone()).or_insert_with(|| {
                        let siblings: Vec<f64> = match &parent {
                            Some(p) => plan
                                .children(p)
                                .iter()
                                .filter(|c| !self.removed.contains(c))
                                .filter_map(|c| plan.task(c).and_then(|n| n.file.place))
                                .collect(),
                            None => plan
                                .roots()
                                .iter()
                                .filter(|c| !self.removed.contains(c))
                                .filter_map(|c| plan.task(c).and_then(|n| n.file.place))
                                .collect(),
                        };
                        siblings.into_iter().fold(0.0, f64::max)
                    });
                    *c += 1.0;
                    let mut place = *c;
                    if !under_set && let Some(first_place) = self.root_place {
                        // `--replace`: the task that was is where the new one is, and what follows it follows it still
                        let n = (place - 1.0).max(0.0);
                        place = first_place + 0.001 * n;
                    }
                    let _ = first;
                    place
                }
            };
            self.entries[i].parent = parent.clone();
            self.entries[i].place = place;
            if let Some(p) = &parent
                && let Some(j) = self.entries.iter().position(|e| e.id == *p && !e.own)
            {
                self.entries[j].children.push(i);
            }
        }
    }

    // -------------------------------------------------------------------------------------------------------------- already

    /// The same tasks as a plan still proposed: compared, nothing stored for it (`model/06` E11).
    fn already(&self) -> Option<Already> {
        if self.ctx.intent != Intent::New {
            return None;
        }
        let plan = self.ctx.plan;
        // the tops of the file: what hangs on no other task of the file
        let roots: Vec<usize> = (0..self.entries.len())
            .filter(|&i| !self.entries[i].own)
            .filter(|&i| {
                self.entries[i]
                    .parent
                    .as_ref()
                    .is_none_or(|p| !self.entries.iter().any(|e| e.id == *p && !e.own))
            })
            .collect();
        if roots.is_empty() {
            return None;
        }
        let mut first: Option<(TaskId, String, usize)> = None;
        let mut used: HashSet<TaskId> = HashSet::new();
        for &r in &roots {
            let mut want = Vec::new();
            self.sig_file(r, 0, &mut want);
            let found = plan.depth_first().into_iter().find(|t| {
                !used.contains(t)
                    && plan.parent(t) == self.entries[r].parent.as_ref()
                    && plan.state(t) == Some(Stored::Proposed)
                    && {
                        let mut have = Vec::new();
                        sig_plan(plan, t, 0, &mut have);
                        have == want
                    }
            })?;
            let n = want
                .iter()
                .filter(|l| l.starts_with(char::is_numeric))
                .count();
            used.insert(found.clone());
            if first.is_none() {
                let title = plan
                    .task(&found)
                    .map(|n| n.file.title.clone())
                    .unwrap_or_default();
                first = Some((found, title, n));
            }
        }
        let (id, title, _) = first?;
        let tasks = roots.iter().map(|&r| self.count(r)).sum();
        Some(Already {
            id: id.to_string(),
            title,
            tasks,
        })
    }

    fn count(&self, i: usize) -> usize {
        1 + self.entries[i]
            .children
            .iter()
            .map(|&c| self.count(c))
            .sum::<usize>()
    }

    fn sig_file(&self, i: usize, depth: usize, out: &mut Vec<String>) {
        let e = &self.entries[i];
        let t = &e.task;
        let mut line = format!("{depth} {} | {:?}", t.title, t.kind);
        if let Some(due) = &t.due {
            line += &format!(" | due {due}");
        }
        if let Some(text) = t.description.as_deref().map(str::trim) {
            line += &format!(" | description {text}");
        }
        if let Some((role, node)) = &t.write {
            line += &format!(" | {} {}", role.as_str(), node);
        }
        out.push(line);
        for r in &t.reads {
            out.push(format!(
                "{depth} read {} | {}",
                r.node,
                r.why.clone().unwrap_or_default()
            ));
        }
        for &c in &e.children {
            self.sig_file(c, depth + 1, out);
        }
    }

    // -------------------------------------------------------------------------------------------------------------- build

    fn key_label(&self, i: usize) -> String {
        self.entries[i].task.key.clone()
    }

    fn resolve_task(&self, text: &str, before: Option<usize>) -> Option<TaskId> {
        if let Some(&j) = self.by_key.get(text) {
            let _ = before;
            return Some(self.entries[j].id.clone());
        }
        TaskId::parse(text)
            .ok()
            .filter(|t| self.ctx.plan.task(t).is_some() && !self.removed.contains(t))
    }

    /// Makes the files of the plan: the old ones less what is swapped, and the new ones.
    fn build(&mut self) {
        let plan = self.ctx.plan;
        let mut files: Vec<(TaskId, TaskFile)> = existing_files(plan)
            .into_iter()
            .filter(|(id, _)| !self.removed.contains(id))
            .collect();
        let by_you = self.by_you();
        let by_text = self.ctx.by.text();
        let kept = self.match_kept();
        for i in 0..self.entries.len() {
            let has_children = !self.entries[i].children.is_empty();
            let task = self.entries[i].task.clone();
            let key = self.key_label(i);
            if let Some(k) = kept.get(&i) {
                // a leaf that is kept takes the place of the entry that names its node
                self.entries[i].kept = Some(k.clone());
                if let Some((_, f)) = files.iter_mut().find(|(id, _)| id == k) {
                    f.parent = self.entries[i].parent.clone();
                    f.place = Some(self.entries[i].place);
                    self.rewritten.push(Rewritten {
                        id: k.clone(),
                        file: f.clone(),
                        texts: Vec::new(),
                        records: Vec::new(),
                    });
                }
                self.entries[i].id = k.clone();
                continue;
            }
            if self.entries[i].own {
                self.own_entry(i, &mut files);
                continue;
            }
            let is_draft = task.is_draft(has_children, self.no_code_of(i))
                && (!task.about.is_empty() || task.write.is_none());
            let state = start_state(is_draft && !has_children, by_you);
            let state = if has_children && !by_you {
                Stored::Proposed
            } else if has_children {
                Stored::Todo
            } else {
                state
            };
            let mut file = TaskFile::new();
            let id = self.entries[i].id.clone();
            file.id = Some(id.clone());
            file.title = task.title.clone();
            file.description = task.description.clone().map(|d| d.trim().to_string());
            file.parent = self.entries[i].parent.clone();
            file.place = Some(self.entries[i].place);
            file.state = Some(state);
            file.check = task.check.clone();
            file.kind = task.kind.clone();
            file.due = task.due.clone();
            file.commit = task.commit.clone();
            file.review = task.review;
            file.branch = task.branch.clone();
            file.children = task.children;
            file.ok = Words(task.ok.clone());
            file.options = task.options.clone();
            file.no_code = task.no_code;
            file.assigned = task.assigned.clone();
            file.skills = task.skills.clone();
            file.home = task.home.clone();
            file.doc_names = task.doc_names.clone();
            file.docs = task.docs.clone();
            file.labels = Words(task.labels.clone());
            file.made = Some(self.ctx.now.clone());
            file.by = Some(by_text.clone());
            for n in &task.needs {
                match self.resolve_task(n, Some(i)) {
                    Some(on) => file.needs.push(Need {
                        task: on,
                        why: None,
                        from: Some(self.ctx.by.name.clone()),
                    }),
                    None => {
                        let keys: Vec<&str> =
                            self.file.tasks.iter().map(|t| t.key.as_str()).collect();
                        let near = super::nearest(n, &keys)
                            .map_or(String::new(), |n| format!(" Did you mean `{n}`?"));
                        self.refuse(Some(&key), format!("`needs` names `{n}`, which is no key of the file and no task of the plan.{near}"), "`needs = [\"<key>\"]` names the task that must be done first");
                    }
                }
            }
            self.structure(i, has_children);
            self.touches(i, &mut file);
            self.texts.insert(id.clone(), task.all_texts());
            self.new_ids.push(id.clone());
            self.key_of.insert(id.clone(), key.clone());
            files.push((id, file));
        }
        // a draft that gets subtasks is a parent now: it takes the state the plan starts in, and says so (`model/07` §4.1: the split makes it proposed)
        let mut parents: Vec<TaskId> = Vec::new();
        for e in &self.entries {
            if let Some(p) = &e.parent
                && !e.own
                && !parents.contains(p)
            {
                parents.push(p.clone());
            }
        }
        for p in parents {
            if self.new_ids.contains(&p)
                || self.rewritten.iter().any(|r| r.id == p)
                || plan.state(&p) != Some(Stored::Draft)
                || self.removed.contains(&p)
            {
                continue;
            }
            let state = if by_you {
                Stored::Todo
            } else {
                Stored::Proposed
            };
            if let Some((_, f)) = files.iter_mut().find(|(id, _)| *id == p) {
                f.state = Some(state);
                self.rewritten.push(Rewritten {
                    id: p.clone(),
                    file: f.clone(),
                    texts: Vec::new(),
                    records: vec![Pending::State {
                        from: Stored::Draft,
                        to: state,
                        why: "subtasks were planned under it".to_string(),
                    }],
                });
            }
        }
        self.files = files;
    }

    /// The entries that name the node of a leaf that is kept, for `--under <id> --replace`.
    fn match_kept(&mut self) -> HashMap<usize, TaskId> {
        let mut out = HashMap::new();
        if !matches!(self.ctx.intent, Intent::Under { replace: true, .. }) {
            return out;
        }
        let plan = self.ctx.plan;
        for old in self.difference_old.clone() {
            if !matches!(
                plan.state(&old),
                Some(Stored::Doing | Stored::Review | Stored::Done)
            ) {
                continue;
            }
            let Some(write) = plan.task(&old).and_then(|n| n.file.write().cloned()) else {
                continue;
            };
            let found = (0..self.entries.len()).find(|&i| {
                self.entries[i]
                    .task
                    .write
                    .as_ref()
                    .is_some_and(|(role, node)| {
                        *role == write.role && Address::parse(node).is_ok_and(|a| a == write.node)
                    })
            });
            match found {
                Some(i) => {
                    out.insert(i, old);
                }
                None => {
                    let state = plan.state(&old).map_or("", Stored::as_str);
                    self.refuse(
                        Some(&said(plan, &old)),
                        format!(
                            "{} is {state} and the new split does not write its node `{}`: work that was begun is not thrown away",
                            said(plan, &old),
                            write.node
                        ),
                        format!(
                            "keep a leaf that {} `{}`, or send the leaf back first (`vnoc task send-back {old} \"<line>\"`)",
                            write.role.as_str(),
                            write.node
                        ),
                    );
                }
            }
        }
        out
    }

    /// The draft's own entry under `--under`: its new words, and its write when it becomes a leaf.
    fn own_entry(&mut self, i: usize, files: &mut [(TaskId, TaskFile)]) {
        let by_you = self.by_you();
        let id = self.entries[i].id.clone();
        let task = self.entries[i].task.clone();
        let has_children = self
            .entries
            .iter()
            .any(|e| e.parent.as_ref() == Some(&id) && !e.own);
        let state = if by_you {
            Stored::Todo
        } else {
            Stored::Proposed
        };
        let from = self.ctx.plan.state(&id).unwrap_or(Stored::Draft);
        let Some((_, file)) = files.iter_mut().find(|(t, _)| *t == id) else {
            return;
        };
        let mut records = Vec::new();
        if task.write.is_some() && has_children {
            self.refuse(
                Some(&task.key),
                "the draft is given a write and subtasks",
                "a task with subtasks has no write: it becomes a leaf, or it is split",
            );
        }
        file.state = Some(state);
        if from != state {
            records.push(Pending::State {
                from,
                to: state,
                why: "split".to_string(),
            });
        }
        let mut texts: Vec<(String, Option<String>)> = Vec::new();
        if let Some(words) = &task.plan
            && !words.trim().is_empty()
        {
            if let Some(old) = &self.ctx.old_plan
                && old.trim() != words.trim()
            {
                records.push(Pending::Note(format!(
                    "its words before the split: {}",
                    old.trim()
                )));
            }
            texts.push((
                super::super::docs::PLAN_FILE.to_string(),
                Some(words.clone()),
            ));
        }
        // the draft's other files, and the lines that say what a file needs said
        for (name, text) in &task.texts {
            texts.push((name.clone(), Some(text.clone())));
        }
        file.docs
            .extend(task.docs.iter().filter(|d| d.file.is_none()).cloned());
        for line in task.docs.iter().filter(|d| d.file.is_some()) {
            file.docs.retain(|d| d.file != line.file);
            file.docs.push(line.clone());
        }
        if !task.title.is_empty() {
            file.title = task.title.clone();
        }
        if let Some(d) = &task.description {
            file.description = Some(d.trim().to_string());
        }
        // the lines that say what the draft is turned into: a task that writes no code, who does it, the options of a question
        if task.no_code.is_some() {
            file.no_code = task.no_code;
        }
        if task.assigned.is_some() {
            file.assigned = task.assigned.clone();
        }
        if task.review.is_some() {
            file.review = task.review;
        }
        if task.branch.is_some() {
            file.branch = task.branch.clone();
        }
        if task.children.is_some() {
            file.children = task.children;
        }
        if !task.ok.is_empty() {
            file.ok = Words(task.ok.clone());
        }
        if task.options.is_some() {
            file.options = task.options.clone();
        }
        let mut done = file.clone();
        if task.write.is_some() {
            // the scope is consumed: the draft is a leaf with its write
            done.touches.retain(|t| t.role != Role::About);
        }
        for (node, why_) in &task.about {
            if let Ok(addr) = Address::parse(node)
                && !done
                    .touches
                    .iter()
                    .any(|t| t.role == Role::About && t.node == addr)
                && task.write.is_none()
            {
                let mut touch = Touch::new(Role::About, addr);
                touch.why = why_.clone();
                done.touches.push(touch);
            }
        }
        // the draft becomes a leaf with its write: the same touches as any leaf
        self.touches_into(i, &task, &mut done);
        self.structure(i, has_children);
        if let Some((_, slot)) = files.iter_mut().find(|(t, _)| *t == id) {
            *slot = done.clone();
        }
        self.rewritten.push(Rewritten {
            id: id.clone(),
            file: done,
            texts,
            records,
        });
    }

    /// Whether the entry writes no code: the nearest `no-code`, on the entry, on one above it in the file, or on the task of the plan the file hangs on.
    fn no_code_of(&self, i: usize) -> bool {
        let mut at = i;
        loop {
            let entry = &self.entries[at];
            if let Some(says) = entry.task.no_code {
                return says;
            }
            match &entry.parent {
                Some(p) => match self.entries.iter().position(|e| e.id == *p && !e.own) {
                    Some(above) => at = above,
                    None => return told::is_no_code(self.ctx.plan, p),
                },
                // the draft `--under` plans again is a task of the plan, with the line it has
                None if entry.own => return told::is_no_code(self.ctx.plan, &entry.id),
                None => return false,
            }
        }
    }

    /// The structure of one entry: what a leaf is, what a task with subtasks is not.
    fn structure(&mut self, i: usize, has_children: bool) {
        let t = self.entries[i].task.clone();
        let key = self.key_label(i);
        let no_code = self.no_code_of(i);
        if t.options.is_some() && !no_code {
            self.refuse(
                Some(&key),
                "`options` on a task that is not `no-code`: only a task that writes no code is a question",
                "write `no-code = true` on it (or on a task above it)",
            );
        }
        if has_children {
            if t.write.is_some() {
                self.refuse(Some(&key), "has subtasks and a write: only a leaf writes", "a task with subtasks has none of `creates`, `changes`, `adds`, `removes`: put the write in a leaf under it");
            }
            if !t.reads.is_empty() {
                self.refuse(
                    Some(&key),
                    "has subtasks and reads: they belong to a leaf",
                    "move them to the leaf that needs them",
                );
            }
        } else if t.write.is_none() {
            // research reads; a draft has none, its scope is `about`
            if !t.reads.is_empty() && !no_code {
                self.refuse(Some(&key), "reads on a task that writes nothing and is not `no-code`: a draft has none, its scope is `about`", "write `no-code = true` on it (research reads), give the task its write (`creates`, `changes`, `adds`, `removes`), or take them out");
            }
            if t.options.as_ref().is_some_and(|o| o.len() < 2) {
                self.refuse(
                    Some(&key),
                    "a question has at least two options",
                    "write `options = [\"…\", \"…\"]`",
                );
            }
        }
        if !t.about.is_empty() && (t.write.is_some() || has_children) && !self.entries[i].own {
            self.refuse(
                Some(&key),
                "`about` is the scope of a draft: this task has a write or subtasks",
                "take `about` out, or leave the task a draft",
            );
        }
    }

    /// The touches of an entry: its write, its reads, its scope.
    fn touches(&mut self, i: usize, file: &mut TaskFile) {
        let task = self.entries[i].task.clone();
        self.touches_into(i, &task, file);
    }

    fn touches_into(&mut self, i: usize, task: &PlanTask, file: &mut TaskFile) {
        let key = self.key_label(i);
        let mut refusals = Vec::new();
        if let Some((role, text)) = &task.write
            && let Some(addr) =
                address_of(&key, text, &format!("`{}`", role.as_str()), &mut refusals)
        {
            let mut touch = Touch::new(*role, addr.clone());
            if *role == Role::Creates {
                match task.node_kind.as_deref().and_then(kind_of) {
                    Some(kind) => {
                        if !addr.agrees(&kind) {
                            refusals.push(Refusal::new(
                                Some(&key),
                                format!("`node-kind = \"{}\"` does not fit `{addr}`", kind.as_str()),
                                "a function or a class has a name after `::`; a file or a folder is its path alone",
                            ));
                        }
                        touch.kind = Some(kind);
                    }
                    None => refusals.push(Refusal::new(
                        Some(&key),
                        match &task.node_kind {
                            Some(k) => format!("`node-kind = \"{k}\"` is not a kind"),
                            None => "a `creates` has no `node-kind`".to_string(),
                        },
                        "there is no code to read the kind from: `node-kind = \"function\"`, `class`, `file` or `folder`",
                    )),
                }
            }
            file.touches.push(touch);
        }
        for read in &task.reads {
            let Some(addr) = address_of(&key, &read.node, "a read", &mut refusals) else {
                continue;
            };
            let mut touch = Touch::new(Role::Reads, addr.clone());
            touch.why = read.why.clone().filter(|w| !w.trim().is_empty());
            if let Some(from) = &read.from {
                match self.resolve_task(from, Some(i)) {
                    Some(id) => touch.from = Some(id),
                    None => refusals.push(Refusal::new(
                        Some(&key),
                        format!(
                            "`from = \"{from}\"` names no key of the file and no task of the plan"
                        ),
                        "`from` is the `key` of a draft of this file, or the id of one",
                    )),
                }
            }
            file.touches.push(touch);
        }
        for (node, why_) in &task.about {
            let Some(addr) = address_of(&key, node, "`about`", &mut refusals) else {
                continue;
            };
            let mut touch = Touch::new(Role::About, addr);
            touch.why = why_.clone();
            file.touches.push(touch);
        }
        self.refusals.extend(refusals);
    }

    // -------------------------------------------------------------------------------------------------------------- expected, scope

    /// What others read from the draft under `--under`: each node is created by the split, or answered with `gives` or `not-given`; else refused, each one
    /// named (`model/03` §1, *the split answers each expected node*).
    fn expected_and_scope(&mut self) {
        let Intent::Under { draft, .. } = self.ctx.intent.clone() else {
            return;
        };
        let plan = self.ctx.plan;
        let code = self.ctx.code;
        // readers, in the order of the plan: (reader, the touch that reads it from the draft)
        let mut readers: Vec<(TaskId, Touch)> = Vec::new();
        for id in plan.depth_first() {
            if self.removed.contains(&id) || id == draft {
                continue;
            }
            for t in plan.touches(&id) {
                if t.from.as_ref() == Some(&draft) {
                    readers.push((id.clone(), t.clone()));
                }
            }
        }
        let creates: Vec<Address> = self
            .entries
            .iter()
            .filter_map(|e| match &e.task.write {
                Some((Role::Creates, node)) => Address::parse(node).ok(),
                _ => None,
            })
            .collect();
        let gives = self.gives();
        let mut used: Vec<usize> = Vec::new();
        let mut expected: Vec<Address> = Vec::new();
        for (_, t) in &readers {
            if !expected.contains(&t.node) {
                expected.push(t.node.clone());
            }
        }
        for node in expected {
            let who: Vec<String> = readers
                .iter()
                .filter(|(_, t)| t.node == node)
                .map(|(r, t)| format!("{} ({})", said(plan, r), t.why.clone().unwrap_or_default()))
                .collect();
            let text = node.to_string();
            let hit = gives.iter().position(|(_, g)| g.expected == text);
            if code.find(&node, None).is_here() || creates.contains(&node) {
                self.answered_expected.push(format!(
                    "`{node}`: created by the split, as named · read by {}",
                    who.join(", ")
                ));
                continue;
            }
            let Some(i) = hit else {
                self.refuse(
                    Some(&said(plan, &draft)),
                    format!("`{node}` is expected of this split and nothing answers it: read by {}", who.join(", ")),
                    format!("create it as named (`creates = \"{node}\"`), or give it another name or place: `gives = [{{ expected = \"{node}\", node = \"<new address>\", why = \"…\" }}]`, or say it will not exist: `not-given = [{{ expected = \"{node}\", why = \"…\" }}]`"),
                );
                continue;
            };
            used.push(i);
            let (_, give) = gives[i].clone();
            let why_ = give.why.clone().filter(|w| !w.trim().is_empty());
            let Some(why_) = why_ else {
                self.refuse(
                    Some(&said(plan, &draft)),
                    format!("the answer for `{node}` has no `why`"),
                    "the reader is told the answer with its why",
                );
                continue;
            };
            let new_node = match &give.node {
                Some(n) => match Address::parse(n) {
                    Ok(a) => {
                        if !creates.contains(&a) && !code.find(&a, None).is_here() {
                            self.refuse(Some(&said(plan, &draft)), format!("`gives` names `{a}` for `{node}`, and no leaf of the split creates it"), "give a node that this split creates, or one that is in the code");
                            continue;
                        }
                        Some(a)
                    }
                    Err(e) => {
                        self.refuse(
                            Some(&said(plan, &draft)),
                            format!("`gives` for `{node}`: {e}"),
                            "an address is `path::name`",
                        );
                        continue;
                    }
                },
                None => None,
            };
            for (reader, touch) in readers.iter().filter(|(_, t)| t.node == node) {
                let Some((_, file)) = self.files.iter_mut().find(|(i, _)| i == reader) else {
                    continue;
                };
                let mut changed = None;
                for t in file.touches.iter_mut() {
                    if t.node == touch.node && t.from.as_ref() == Some(&draft) {
                        match &new_node {
                            Some(n) => {
                                t.node = n.clone();
                                t.from = None;
                                changed = Some(t.clone());
                            }
                            None => {
                                // the read is deleted: its record keeps the splitter's why
                                let mut gone = t.clone();
                                gone.why = Some(why_.clone());
                                changed = Some(gone);
                            }
                        }
                    }
                }
                if new_node.is_none() {
                    file.touches
                        .retain(|t| !(t.node == touch.node && t.from.as_ref() == Some(&draft)));
                }
                if let Some(t) = changed {
                    let line = match &new_node {
                        Some(n) => format!("`{node}` is now `{n}`: {why_}"),
                        None => format!("`{node}` will not exist: {why_}"),
                    };
                    let file = file.clone();
                    let how = if new_node.is_some() {
                        log::TouchHow::Changed
                    } else {
                        log::TouchHow::Removed
                    };
                    self.rewritten.push(Rewritten {
                        id: reader.clone(),
                        file,
                        texts: Vec::new(),
                        records: vec![Pending::Touch(how, Box::new(t)), Pending::Note(line)],
                    });
                }
            }
            self.answered_expected.push(match &new_node {
                Some(n) => format!(
                    "`{node}`: given as `{n}` ({why_}) · the readers follow: {}",
                    who.join(", ")
                ),
                None => format!(
                    "`{node}`: not given ({why_}) · their touches are gone: {}",
                    who.join(", ")
                ),
            });
        }
        for (i, (key, g)) in gives.iter().enumerate() {
            if !used.contains(&i) {
                self.refuse(Some(key), format!("`{}` is answered and no task reads it from this draft", g.expected), "take the answer out: `gives` and `not-given` answer what others read from the draft");
            }
        }
    }

    /// The `about` nodes of the draft's own entry.
    pub(super) fn about_of_own(&self) -> Vec<Address> {
        self.entries
            .iter()
            .filter(|e| e.own)
            .flat_map(|e| {
                e.task
                    .about
                    .iter()
                    .filter_map(|(n, _)| Address::parse(n).ok())
            })
            .collect()
    }

    // -------------------------------------------------------------------------------------------------------------- finish

    fn finish(mut self, ctx: &Ctx) -> Checked {
        let plan_before = ctx.plan;
        self.expected_and_scope();
        // the hypothetical plan
        let mut plan = fold_with(self.files.clone(), plan_before.kinds.clone()).with_settings(plan_before.settings.clone());
        self.mark_givers(&mut plan);
        let gives = self.gives();
        let mut out = rules::run(&mut self, &plan, plan_before, &gives);
        // the new tasks, in the order of the plan
        let order: Vec<TaskId> = plan.depth_first();
        let mut new: Vec<NewTask> = Vec::new();
        for id in order {
            if !self.new_ids.contains(&id) {
                continue;
            }
            let Some(node) = plan.task(&id) else { continue };
            let texts = self.texts.get(&id).cloned().unwrap_or_default();
            new.push(NewTask {
                id: id.clone(),
                file: node.file.clone(),
                texts,
                key: self.key_of.get(&id).cloned(),
            });
        }
        let mut refusals = std::mem::take(&mut self.refusals);
        refusals.append(&mut out.refusals);
        let answer = out.answer;
        // rewritten tasks as the hypothetical plan has them
        let rewritten = std::mem::take(&mut self.rewritten);
        Checked {
            refusals,
            already: None,
            new,
            rewritten,
            trash: self.trash.clone(),
            answer,
        }
    }

    /// The `gives` and `not-given` of every entry.
    fn gives(&self) -> Vec<(String, GiveSpec)> {
        let mut out: Vec<(String, GiveSpec)> = Vec::new();
        for e in &self.entries {
            for g in &e.task.gives {
                out.push((e.task.key.clone(), g.clone()));
            }
            for (expected, why_) in &e.task.not_given {
                out.push((
                    e.task.key.clone(),
                    GiveSpec {
                        expected: expected.clone(),
                        node: None,
                        why: why_.clone(),
                    },
                ));
            }
        }
        out
    }

    /// A read or a change of a node that a leaf creates keeps who gives it: `from` (`model/02` §1). Written by the core, for the touches of the tasks this
    /// check is about, so that the node's rename is followed by whoever reads it.
    fn mark_givers(&mut self, plan: &mut Plan) {
        let tree = crate::tasks::ghost_tree::GhostTree::build(plan, self.ctx.code);
        let mine: Vec<TaskId> = self
            .new_ids
            .iter()
            .cloned()
            .chain(self.rewritten.iter().map(|r| r.id.clone()))
            .collect();
        let mut changed = false;
        for (id, file) in self.files.iter_mut() {
            if !mine.contains(id) {
                continue;
            }
            for t in file.touches.iter_mut() {
                if t.from.is_some() || t.role == Role::Creates || t.role == Role::About {
                    continue;
                }
                if let Some(ghost) = tree.ghost(&t.node)
                    && let Some(giver) = ghost.creators.iter().find(|c| *c != id)
                {
                    t.from = Some(giver.clone());
                    changed = true;
                }
            }
        }
        if changed {
            *plan = fold_with(self.files.clone(), plan.kinds.clone()).with_settings(plan.settings.clone());
            for r in self.rewritten.iter_mut() {
                if let Some((_, f)) = self.files.iter().find(|(i, _)| *i == r.id) {
                    r.file = f.clone();
                }
            }
        }
    }

    /// The drafts this file splits in place: their rows are in the answer though they were there before.
    pub(super) fn own_ids(&self) -> Vec<TaskId> {
        self.entries
            .iter()
            .filter(|e| e.own)
            .map(|e| e.id.clone())
            .collect()
    }

    /// The file's task says where it hangs (`under`), whether or not that names a task: the refusal of a wrong `under` is its own, and the task is not
    /// a top with no description (S9) as well.
    pub(super) fn names_a_parent(&self, id: &TaskId) -> bool {
        self.entries
            .iter()
            .any(|e| e.id == *id && !e.own && e.task.under.is_some())
    }

    /// The files a task of this plan writes: `plan.md` and each `[[task.doc]]` with a text.
    pub(super) fn texts_of(&self, id: &TaskId) -> Vec<(String, String)> {
        self.texts.get(id).cloned().unwrap_or_default()
    }

    pub(super) fn new_ids(&self) -> &[TaskId] {
        &self.new_ids
    }

    pub(super) fn rewritten_ids(&self) -> Vec<TaskId> {
        self.rewritten.iter().map(|r| r.id.clone()).collect()
    }

    pub(super) fn difference_old(&self) -> &[TaskId] {
        &self.difference_old
    }

    pub(super) fn answered_expected(&mut self) -> &mut Vec<String> {
        &mut self.answered_expected
    }
}

/// The tasks under one as text, to compare two plans: the same tasks, titles, descriptions, touches, whys of the reads, and order.
fn sig_plan(plan: &Plan, id: &TaskId, depth: usize, out: &mut Vec<String>) {
    let Some(node) = plan.task(id) else { return };
    let f = &node.file;
    let mut line = format!("{depth} {} | {:?}", f.title, f.kind);
    if let Some(due) = &f.due {
        line += &format!(" | due {due}");
    }
    if let Some(text) = f.description.as_deref().map(str::trim) {
        line += &format!(" | description {text}");
    }
    if let Some(w) = f.write() {
        line += &format!(" | {} {}", w.role.as_str(), w.node);
    }
    out.push(line);
    for t in f.touches.iter().filter(|t| t.role == Role::Reads) {
        out.push(format!(
            "{depth} read {} | {}",
            t.node,
            t.why.clone().unwrap_or_default()
        ));
    }
    for c in plan.children(id) {
        sig_plan(plan, c, depth + 1, out);
    }
}

#[allow(dead_code)]
fn _unused(_: BTreeMap<u8, u8>) {}
