//! What a task is told: the one walk (`docs/29-tasks/model/00-one-rule.md` §7, `model/09`; `build/03` TK3). No disk: the notes are asked of a [`Notes`].
//!
//! Each piece has its source, so that *why am I told this* has an answer and you know where to change it:
//!
//! | Piece | Is | Source |
//! |---|---|---|
//! | the code's rules | for each node the task writes, the notes tagged `rule` on it and on every folder, file and class above it, the top first | a note on a node |
//! | the work's rules | `rules.md` of the project task, of each task above, of the task: they add up, the top first | a task |
//! | the ripple's rules | for the nodes of a leaf's ripple, titles only | a note on a node |
//! | skills | the task's own, those of the tasks above it, and those the rule notes name | a task, or a note |
//! | context | for each node a task reads, its why and its notes' titles; no rules of its folders: they are for writing there | the touch |
//!
//! The brief (TK4) lays this out and cuts it to its lines; this file is what is put in front of it.

use super::address::{Address, Kind};
use super::code::{chain, infer_kind};
use super::id::TaskId;
use super::plan::Plan;
use super::task::Role;
use super::when::{self, Setting};

/// A note on a node, as the walk needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub title: String,
    /// the words of the note, after its header
    pub body: String,
    pub tags: Vec<String>,
    /// `skills:` in its header: whoever writes under the node is told to use them
    pub skills: Vec<String>,
    /// `check:` in its header
    pub check: Option<String>,
}

impl Note {
    pub fn new(title: &str, body: &str) -> Note {
        Note {
            title: title.to_string(),
            body: body.to_string(),
            tags: Vec::new(),
            skills: Vec::new(),
            check: None,
        }
    }

    pub fn tagged(mut self, tag: &str) -> Note {
        self.tags.push(tag.to_string());
        self
    }

    pub fn skills(mut self, skills: &[&str]) -> Note {
        self.skills = skills.iter().map(|s| s.to_string()).collect();
        self
    }

    /// The first line of the body.
    pub fn first_line(&self) -> &str {
        self.body.lines().next().unwrap_or("")
    }
}

/// The notes on the nodes, and the `rules.md` of the tasks: what the walk reads that is not in the plan.
pub trait Notes {
    /// The notes attached to this node itself, not to the ones above it.
    fn on(&self, node: &Address) -> Vec<Note>;
    /// The text of `rules.md` in a task's folder, when it has one.
    fn task_rules(&self, task: &TaskId) -> Option<String>;
}

/// Notes as a list, for tests.
#[derive(Debug, Clone, Default)]
pub struct ListNotes {
    notes: Vec<(Address, Note)>,
    rules: Vec<(TaskId, String)>,
}

impl ListNotes {
    pub fn new() -> ListNotes {
        ListNotes::default()
    }

    pub fn note(mut self, node: &str, note: Note) -> ListNotes {
        self.notes
            .push((Address::parse(node).expect("an address"), note));
        self
    }

    pub fn rules(mut self, task: &TaskId, text: &str) -> ListNotes {
        self.rules.push((task.clone(), text.to_string()));
        self
    }
}

impl Notes for ListNotes {
    fn on(&self, node: &Address) -> Vec<Note> {
        self.notes
            .iter()
            .filter(|(a, _)| a == node)
            .map(|(_, n)| n.clone())
            .collect()
    }

    fn task_rules(&self, task: &TaskId) -> Option<String> {
        self.rules
            .iter()
            .find(|(t, _)| t == task)
            .map(|(_, r)| r.clone())
    }
}

/// How far from the work a task that holds a rule is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// the task at the top of the plan: the project
    Project,
    /// a task between the top and the one asked about
    Above,
    /// the task asked about
    Own,
}

/// Where a piece comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// a note on this node
    Note(Address),
    /// the task, and how far it is from the one asked about
    Task { task: TaskId, level: Level },
}

/// A rule: its words, and where it is from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// a note's title; none for a task's `rules.md`
    pub title: Option<String>,
    pub text: String,
    pub source: Source,
}

/// A rule, by its title and the node it is a note on: what a ripple's nodes bring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleTitle {
    pub title: String,
    pub node: Address,
    /// the ripple's node it reaches
    pub reaches: Address,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    pub source: Source,
}

/// A node a task reads: why, and what is known of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    pub node: Address,
    pub why: Option<String>,
    /// the titles of its notes
    pub notes: Vec<String>,
}

/// A node a task writes: its notes come before the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub node: Address,
    pub role: Role,
    pub why: Option<String>,
    pub notes: Vec<String>,
}

/// Everything a task is told.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Told {
    pub code_rules: Vec<Rule>,
    pub work_rules: Vec<Rule>,
    pub ripple_rules: Vec<RuleTitle>,
    pub skills: Vec<Skill>,
    pub context: Vec<Context>,
    pub writes: Vec<Written>,
}

fn is_rule(note: &Note, tag: &str) -> bool {
    note.tags.iter().any(|t| t == tag)
}

/// The nodes from the top of the project down to this one, each a place a note may be on: the folders, the file, the classes, the node.
fn nodes_down_to(node: &Address, kind: &Option<Kind>) -> Vec<Address> {
    let kind = kind.clone().unwrap_or_else(|| infer_kind(node));
    chain(node, &kind).into_iter().map(|(a, _)| a).collect()
}

/// What `task` is told. A task that writes no code, and a task with subtasks, are told the work's rules and skills and nothing of the code.
pub fn told(plan: &Plan, task: &TaskId, notes: &dyn Notes) -> Told {
    let tag = when::answer(Setting::RuleTag).word();
    let mut out = Told::default();

    // the work's rules and skills: the top first
    let path = plan.path_to(task);
    for (i, t) in path.iter().enumerate() {
        let level = match (i, path.len()) {
            (_, 1) => Level::Own,
            (0, _) => Level::Project,
            (i, n) if i + 1 == n => Level::Own,
            _ => Level::Above,
        };
        let source = Source::Task {
            task: t.clone(),
            level,
        };
        if let Some(text) = notes.task_rules(t).filter(|r| !r.trim().is_empty()) {
            out.work_rules.push(Rule {
                title: None,
                text,
                source: source.clone(),
            });
        }
    }

    // the code's rules: for each node it writes, the rule notes on it and on everything above it, the top first
    let touches = plan.touches(task);
    for touch in touches
        .iter()
        .filter(|t| t.role.is_write() && !t.found && t.skip.is_none())
    {
        for node in nodes_down_to(&touch.node, &touch.kind) {
            for note in notes.on(&node).into_iter().filter(|n| is_rule(n, tag)) {
                let rule = Rule {
                    title: Some(note.title.clone()),
                    text: note.body.clone(),
                    source: Source::Note(node.clone()),
                };
                if !out.code_rules.contains(&rule) {
                    out.code_rules.push(rule);
                }
                for skill in &note.skills {
                    if !out.skills.iter().any(|s| s.name == *skill) {
                        out.skills.push(Skill {
                            name: skill.clone(),
                            source: Source::Note(node.clone()),
                        });
                    }
                }
            }
        }
        out.writes.push(Written {
            node: touch.node.clone(),
            role: touch.role,
            why: touch.why.clone(),
            notes: notes.on(&touch.node).into_iter().map(|n| n.title).collect(),
        });
    }

    // a ripple's nodes: titles only
    for ripple in plan.ripples(task) {
        for touch in plan
            .touches(ripple)
            .iter()
            .filter(|t| !t.found && t.skip.is_none())
        {
            for node in nodes_down_to(&touch.node, &touch.kind) {
                for note in notes.on(&node).into_iter().filter(|n| is_rule(n, tag)) {
                    let title = RuleTitle {
                        title: note.title,
                        node: node.clone(),
                        reaches: touch.node.clone(),
                    };
                    let known = out.code_rules.iter().any(|r| {
                        r.title.as_deref() == Some(title.title.as_str())
                            && r.source == Source::Note(node.clone())
                    });
                    if !known && !out.ripple_rules.contains(&title) {
                        out.ripple_rules.push(title);
                    }
                }
            }
        }
    }

    // the skills of the tasks: the top first, after those the rules name
    for t in &path {
        let Some(node) = plan.task(t) else { continue };
        let level = if t == task {
            Level::Own
        } else if path.first() == Some(t) {
            Level::Project
        } else {
            Level::Above
        };
        for skill in &node.file.skills {
            if !out.skills.iter().any(|s| s.name == *skill) {
                out.skills.push(Skill {
                    name: skill.clone(),
                    source: Source::Task {
                        task: t.clone(),
                        level,
                    },
                });
            }
        }
    }

    // what it reads: why, and the titles of the node's notes
    for touch in touches
        .iter()
        .filter(|t| t.role == Role::Reads && !t.found && t.skip.is_none())
    {
        out.context.push(Context {
            node: touch.node.clone(),
            why: touch.why.clone(),
            notes: notes.on(&touch.node).into_iter().map(|n| n.title).collect(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::testplan::{Rows, T, n};
    use super::super::why;
    use super::*;

    fn a(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    fn note_source(node: &str) -> Source {
        Source::Note(a(node))
    }

    /// Minicart's plan, as the doc draws it: a project task above one leaf in `app/models/` and one in `api/`.
    fn minicart() -> (Rows, TaskId, TaskId, TaskId, TaskId) {
        let mut r = Rows::new();
        let project = r.top("Minicart");
        let cart = r.group(&project, "the cart");
        let model = r.leaf(
            &cart,
            "todo",
            &[
                T::creates_class(
                    "app/models/cart.py::Cart",
                    "the lines of a cart, and their total",
                ),
                T::reads(
                    "app/models/base.py::Model",
                    "every model extends it; see how id and created are declared",
                ),
                T::reads(
                    "app/models/order.py::Order",
                    "a model of the same shape, to follow",
                ),
            ],
        );
        let api = r.leaf(
            &cart,
            "todo",
            &[T::creates(
                "api/cart.py::show_cart",
                "the page of one cart, by its id",
            )],
        );
        (r, project, cart, model, api)
    }

    fn notes(project: &TaskId, cart: &TaskId) -> ListNotes {
        ListNotes::new()
            .note(
                "app",
                Note::new("Layout", "tests beside the code\none folder per part").tagged("rule"),
            )
            .note(
                "app/models",
                Note::new(
                    "Models",
                    "every model has an id and created\none model, one file",
                )
                .tagged("rule")
                .skills(&["pydantic-models"]),
            )
            .note(
                "api",
                Note::new("Api", "every route returns a model").tagged("rule"),
            )
            // a note that is no rule
            .note(
                "app/models/base.py::Model",
                Note::new("Why id is a string", "ids come from outside"),
            )
            .note(
                "app/models/base.py::Model",
                Note::new("created is set by the store", "not by the model"),
            )
            .note(
                "app/models/order.py::Order",
                Note::new("Orders are immutable", "").tagged("rule"),
            )
            .rules(project, "stage files by path")
            .rules(cart, "the cart never talks to payments directly")
    }

    #[test]
    fn a_leaf_in_app_models_gets_app_then_app_models_then_the_works_rules_each_with_its_source() {
        let (r, project, cart, model, _) = minicart();
        let plan = r.plan();
        let got = told(&plan, &model, &notes(&project, &cart));
        let code: Vec<(Option<&str>, &Source)> = got
            .code_rules
            .iter()
            .map(|r| (r.title.as_deref(), &r.source))
            .collect();
        assert_eq!(
            code,
            vec![
                (Some("Layout"), &note_source("app")),
                (Some("Models"), &note_source("app/models")),
            ],
            "the top folder first, and nothing of api/"
        );
        assert_eq!(
            got.code_rules[1].text,
            "every model has an id and created\none model, one file"
        );
        let work: Vec<(&str, &Source)> = got
            .work_rules
            .iter()
            .map(|r| (r.text.as_str(), &r.source))
            .collect();
        assert_eq!(
            work,
            vec![
                (
                    "stage files by path",
                    &Source::Task {
                        task: project.clone(),
                        level: Level::Project
                    }
                ),
                (
                    "the cart never talks to payments directly",
                    &Source::Task {
                        task: cart.clone(),
                        level: Level::Above
                    }
                ),
            ],
            "the project's first, then each task above"
        );
    }

    #[test]
    fn a_leaf_in_api_does_not_get_the_rules_of_app_models() {
        let (r, project, cart, _, api) = minicart();
        let plan = r.plan();
        let got = told(&plan, &api, &notes(&project, &cart));
        assert_eq!(
            got.code_rules
                .iter()
                .map(|r| r.title.clone().unwrap())
                .collect::<Vec<_>>(),
            vec!["Api"]
        );
        assert!(
            got.skills.is_empty(),
            "the skill is named by a rule it is not under"
        );
        // the work's rules are the same: they are about the job
        assert_eq!(got.work_rules.len(), 2);
    }

    #[test]
    fn a_skill_named_in_a_rule_note_is_in_skills_with_that_note_as_its_source() {
        let (r, project, cart, model, _) = minicart();
        let plan = r.plan();
        let got = told(&plan, &model, &notes(&project, &cart));
        assert_eq!(
            got.skills,
            vec![Skill {
                name: "pydantic-models".to_string(),
                source: note_source("app/models")
            }]
        );
    }

    #[test]
    fn the_skills_of_the_tasks_add_up_after_the_ones_the_rules_name_and_none_is_told_twice() {
        let mut r = Rows::new();
        let project = r.top("Minicart");
        r.also(&project, "skills = [\"commits\", \"pydantic-models\"]");
        let leaf = r.leaf_with(
            &project,
            "todo",
            "skills = [\"db-migrations\"]",
            &[T::creates_class(
                "app/models/cart.py::Cart",
                "the lines of a cart, and their total",
            )],
        );
        let plan = r.plan();
        let notes = ListNotes::new().note(
            "app/models",
            Note::new("Models", "one model, one file")
                .tagged("rule")
                .skills(&["pydantic-models"]),
        );
        let got = told(&plan, &leaf, &notes);
        let names: Vec<(&str, &Source)> = got
            .skills
            .iter()
            .map(|s| (s.name.as_str(), &s.source))
            .collect();
        assert_eq!(
            names,
            vec![
                ("pydantic-models", &note_source("app/models")),
                (
                    "commits",
                    &Source::Task {
                        task: project.clone(),
                        level: Level::Project
                    }
                ),
                (
                    "db-migrations",
                    &Source::Task {
                        task: leaf.clone(),
                        level: Level::Own
                    }
                ),
            ]
        );
    }

    #[test]
    fn what_a_read_brings_is_its_why_and_the_titles_of_its_notes_and_not_the_rules_of_its_folders()
    {
        let (r, project, cart, model, _) = minicart();
        let plan = r.plan();
        let got = told(&plan, &model, &notes(&project, &cart));
        assert_eq!(
            got.context,
            vec![
                Context {
                    node: a("app/models/base.py::Model"),
                    why: Some(
                        "every model extends it; see how id and created are declared".to_string()
                    ),
                    notes: vec![
                        "Why id is a string".to_string(),
                        "created is set by the store".to_string()
                    ],
                },
                Context {
                    node: a("app/models/order.py::Order"),
                    why: Some("a model of the same shape, to follow".to_string()),
                    notes: vec!["Orders are immutable".to_string()],
                },
            ]
        );
        // a rule note on a node that is only read is a note there, not a rule for the reader
        assert!(
            got.code_rules
                .iter()
                .all(|r| r.title.as_deref() != Some("Orders are immutable"))
        );
        // what it writes: its notes come first
        assert_eq!(got.writes.len(), 1);
        assert_eq!(got.writes[0].node, a("app/models/cart.py::Cart"));
    }

    #[test]
    fn a_rule_on_the_node_a_task_writes_is_told_after_the_ones_above_it() {
        let mut r = Rows::new();
        let top = r.top("Cart");
        let leaf = r.leaf(
            &top,
            "todo",
            &[T::changes(
                "app/models/cart.py::Cart.total",
                "round half to even, as the bank does",
            )],
        );
        let plan = r.plan();
        let notes = ListNotes::new()
            .note(
                "app/models/cart.py::Cart.total",
                Note::new("Why parse twice", "the total is parsed twice").tagged("rule"),
            )
            .note(
                "app/models/cart.py::Cart",
                Note::new("Cart", "a cart is never empty").tagged("rule"),
            )
            .note(
                "app/models/cart.py",
                Note::new("File", "one model, one file").tagged("rule"),
            )
            .note(
                "app",
                Note::new("App", "tests beside the code").tagged("rule"),
            );
        let got = told(&plan, &leaf, &notes);
        let titles: Vec<&str> = got
            .code_rules
            .iter()
            .map(|r| r.title.as_deref().unwrap())
            .collect();
        assert_eq!(titles, vec!["App", "File", "Cart", "Why parse twice"]);
    }

    #[test]
    fn a_ripples_nodes_bring_their_rules_by_title_only() {
        let mut r = Rows::new();
        let top = r.top("Cart");
        let leaf = r.leaf(
            &top,
            "todo",
            &[T::changes(
                "app/models/cart.py::Cart.total",
                "the total now takes the tax",
            )],
        );
        r.ripple(
            &leaf,
            "with",
            "todo",
            &[
                T::changes("api/cart.py::show_cart", "shows the total with its tax").tie("caller"),
                T::changes(
                    "tests/test_cart.py::test_total",
                    "expects the tax in the total",
                )
                .tie("test"),
            ],
        );
        let plan = r.plan();
        let notes = ListNotes::new()
            .note(
                "app/models",
                Note::new("Models", "one model, one file").tagged("rule"),
            )
            .note(
                "api",
                Note::new("Api", "every route returns a model").tagged("rule"),
            )
            .note(
                "tests",
                Note::new("Tests", "no test reads the clock").tagged("rule"),
            );
        let got = told(&plan, &leaf, &notes);
        assert_eq!(
            got.code_rules
                .iter()
                .map(|r| r.title.clone().unwrap())
                .collect::<Vec<_>>(),
            vec!["Models"]
        );
        assert_eq!(
            got.ripple_rules
                .iter()
                .map(|t| (t.title.as_str(), t.node.to_string(), t.reaches.to_string()))
                .collect::<Vec<_>>(),
            vec![
                (
                    "Api",
                    "api".to_string(),
                    "api/cart.py::show_cart".to_string()
                ),
                (
                    "Tests",
                    "tests".to_string(),
                    "tests/test_cart.py::test_total".to_string()
                ),
            ],
            "titles, and the node each is a note on: the words are not printed"
        );
    }

    #[test]
    fn a_task_above_the_leaves_is_told_the_works_rules_and_nothing_of_the_code() {
        let (r, project, cart, _, _) = minicart();
        let plan = r.plan();
        let got = told(&plan, &cart, &notes(&project, &cart));
        assert!(got.code_rules.is_empty() && got.context.is_empty() && got.writes.is_empty());
        assert_eq!(got.work_rules.len(), 2);
        assert_eq!(
            got.work_rules[1].source,
            Source::Task {
                task: cart.clone(),
                level: Level::Own
            }
        );
        // the top of the plan is its own project
        let top = told(&plan, &project, &notes(&project, &cart));
        assert_eq!(
            top.work_rules[0].source,
            Source::Task {
                task: project.clone(),
                level: Level::Own
            }
        );
    }

    #[test]
    fn a_read_with_no_why_is_refused_by_the_check_of_a_why_with_the_reason() {
        let mut r = Rows::new();
        let top = r.top("Cart");
        let leaf = r.leaf(
            &top,
            "todo",
            &[T::creates("a.py::f", "the first of the two")],
        );
        let plan = r.plan();
        // a touch with no why, as a file may carry it (one problem is noted, the rest loads)
        let touch = &plan.touches(&leaf)[0];
        assert!(why::check(touch.why.as_deref(), Role::Creates, &touch.node).is_ok());
        let problem = why::check(None, Role::Reads, &a("app/models/base.py::Model")).unwrap_err();
        assert_eq!(problem.reasons, vec![why::Reason::Missing]);
        assert!(problem.to_string().contains("missing"), "{problem}");
        let _ = n(&plan, "1");
    }
}
