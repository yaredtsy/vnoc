//! The plan file: a whole tree in one write, or every reason why not (`docs/29-tasks/agents/02-commands.md` §4, `model/01` §3 and §4, `model/02` §2 and §5,
//! `model/03` §1, `build/03` TK5).
//!
//! - [`parse`] reads the flat TOML form (`[[task]]` tables with a `key` each, `under` naming the key of the task it hangs on). A TOML syntax error is one
//!   [`Refusal`] with its line, and reading stops there; an unknown key is a refusal with the nearest key. Reads and a ripple are read as tables or inline:
//!   the same tasks either way.
//! - [`check`] runs **every rule at once** over the tasks the file would make and the plan they join, with the code asked through [`Code`], and gives
//!   [`Checked`]: the refusals, the tasks to write, and the answer. It is one function for every change to a task (`model/08` §5): `plan`, `plan --under`,
//!   `edit` and `add` pass the changed tasks through it.
//! - [`Checked::write`] puts the change on a [`Change`]: ids made, places from the file's order, a state, a `made` record each, `plan.md` from `plan`.
//!
//! Pure: it reads no disk and starts nothing. What it needs of the world is given to it ([`Ctx`]).

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::Value;
use toml_edit::{DocumentMut, Item, Value as TomlValue};

use super::address::{Address, Kind};
use super::code::{Code, Found};
use super::day::{Day, NOT_A_DAY};
use super::id::TaskId;
use super::task::{Role, Stored};

pub mod answer;
mod build;
mod rules;

pub use build::{Checked, Ctx, Intent, NewTask, Pending, Rewritten, append, check, check_changed};
pub use rules::short_name;

// ------------------------------------------------------------------------------------------------------------------ what a refusal is

/// One reason the plan is not written, and what would work (`agents/02` §2: *a refusal names the command that would work*).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refusal {
    /// the task it is about: the file's key, or the id or number of a task of the plan
    pub task: Option<String>,
    pub why: String,
    pub fix: String,
}

impl Refusal {
    pub fn new(task: Option<&str>, why: impl Into<String>, fix: impl Into<String>) -> Refusal {
        Refusal {
            task: task.map(str::to_string),
            why: why.into(),
            fix: fix.into(),
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ the file

/// A read: *this leaf must look at this node first, because…*
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadSpec {
    pub node: String,
    pub why: Option<String>,
    /// the draft that will give it: a key of the file, or an id
    pub from: Option<String>,
}

/// A node of a ripple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RippleNodeSpec {
    pub role: Role,
    pub node: String,
    pub kind: Option<String>,
    pub tie: Option<String>,
    pub why: Option<String>,
    pub ok: Vec<(String, String)>,
}

/// A leaf's ripple: its mode, its one line for all its nodes, and the nodes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RippleSpec {
    pub mode: Option<String>,
    pub why: Option<String>,
    /// the word its nodes name, when the leaf's node's own name is not the one (`names = "body"`, or a list)
    pub names: Vec<String>,
    pub ok: Vec<(String, String)>,
    pub nodes: Vec<RippleNodeSpec>,
}

/// What a split answers for a node others read from its draft: it gives it under another name or place.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GiveSpec {
    pub expected: String,
    pub node: Option<String>,
    pub why: Option<String>,
}

/// One `[[task]]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanTask {
    pub key: String,
    pub under: Option<String>,
    pub title: String,
    /// one line: what the task does (`model/01` §3). A task with none has the one above it; a top has its own
    pub description: Option<String>,
    pub kind: Option<String>,
    /// `due = "YYYY-MM-DD"`: when it must be done (`storage/02` §2); always a day, as read
    pub due: Option<String>,
    pub check: Option<String>,
    pub plan: Option<String>,
    pub rules: Option<String>,
    /// the one write: its role, and its node as written. What the leaf does to it is its `description`: a write has no why
    pub write: Option<(Role, String)>,
    pub node_kind: Option<String>,
    pub reads: Vec<ReadSpec>,
    pub ripples: Vec<RippleSpec>,
    pub ok: Vec<(String, String)>,
    pub unit: bool,
    pub step: bool,
    pub commit: Option<super::task::CommitMark>,
    pub no_code: bool,
    pub options: Option<Vec<String>>,
    pub closes: Option<String>,
    pub needs: Vec<String>,
    /// a draft's scope
    pub about: Vec<(String, Option<String>)>,
    pub gives: Vec<GiveSpec>,
    /// `not-given`: the node expected, and why it will not exist
    pub not_given: Vec<(String, Option<String>)>,
    pub skills: Vec<String>,
    pub labels: Vec<(String, String)>,
    pub run: Option<(Option<String>, Option<String>)>,
    pub home: Option<String>,
    pub doc_names: Vec<String>,
    pub docs: Vec<super::task::Doc>,
}

impl PlanTask {
    /// A task with no write and no subtasks is a draft; `has_children` is what the file says.
    pub fn is_draft(&self, has_children: bool) -> bool {
        self.write.is_none() && !has_children && !self.no_code && self.ripples.is_empty()
    }
}

/// The whole file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanFile {
    pub tasks: Vec<PlanTask>,
}

// ------------------------------------------------------------------------------------------------------------------ reading

const TASK_KEYS: &[&str] = &[
    "key",
    "under",
    "title",
    "description",
    "kind",
    "due",
    "check",
    "plan",
    "rules",
    "node-kind",
    "creates",
    "changes",
    "adds",
    "removes",
    "why",
    "reads",
    "ripple",
    "ok",
    "unit",
    "step",
    "commit",
    "type",
    "options",
    "closes",
    "needs",
    "about",
    "gives",
    "not-given",
    "skills",
    "labels",
    "run",
    "home",
    "docs",
    "doc",
];
const READ_KEYS: &[&str] = &["node", "why", "from"];
const RIPPLE_KEYS: &[&str] = &["mode", "why", "names", "ok", "nodes"];
const RIPPLE_NODE_KEYS: &[&str] = &[
    "creates",
    "changes",
    "adds",
    "removes",
    "node-kind",
    "tie",
    "why",
    "ok",
];
const GIVE_KEYS: &[&str] = &["expected", "node", "why"];
const NOT_GIVEN_KEYS: &[&str] = &["expected", "why"];
const ABOUT_KEYS: &[&str] = &["node", "why"];
const RUN_KEYS: &[&str] = &["agent", "model"];
const DOC_KEYS: &[&str] = &["path", "url", "why", "name", "always"];
/// The names a plan can answer in advance (`ok = { <name> = "<why>" }`).
pub const OK_NAMES: &[&str] = &["similar", "wide-ripple", "untied", "still-used"];

/// How far two words are: letters that differ, with one inserted or dropped letter counted once.
pub fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let keep = row[j + 1];
            row[j + 1] = (prev + usize::from(x != y)).min(row[j] + 1).min(keep + 1);
            prev = keep;
        }
    }
    row[b.len()]
}

/// The nearest of `known` to `word`, when one is close.
pub fn nearest<'k>(word: &str, known: &[&'k str]) -> Option<&'k str> {
    known
        .iter()
        .map(|k| (distance(word, k), *k))
        .filter(|(d, k)| *d <= 2 || (*d <= 3 && k.len() > 6))
        .min_by_key(|(d, _)| *d)
        .map(|(_, k)| k)
}

fn json_of_value(value: &TomlValue) -> Value {
    match value {
        TomlValue::String(s) => Value::String(s.value().clone()),
        TomlValue::Integer(i) => Value::from(*i.value()),
        TomlValue::Float(f) => {
            serde_json::Number::from_f64(*f.value()).map_or(Value::Null, Value::Number)
        }
        TomlValue::Boolean(b) => Value::Bool(*b.value()),
        TomlValue::Datetime(d) => Value::String(d.value().to_string()),
        TomlValue::Array(a) => Value::Array(a.iter().map(json_of_value).collect()),
        TomlValue::InlineTable(t) => Value::Object(
            t.iter()
                .map(|(k, v)| (k.to_string(), json_of_value(v)))
                .collect(),
        ),
    }
}

fn json_of(item: &Item) -> Value {
    match item {
        Item::None => Value::Null,
        Item::Value(v) => json_of_value(v),
        Item::Table(t) => {
            Value::Object(t.iter().map(|(k, v)| (k.to_string(), json_of(v))).collect())
        }
        Item::ArrayOfTables(a) => Value::Array(
            a.iter()
                .map(|t| {
                    Value::Object(t.iter().map(|(k, v)| (k.to_string(), json_of(v))).collect())
                })
                .collect(),
        ),
    }
}

/// Reading one table of the file: each key checked against what it may be, every problem collected.
struct Reader<'a> {
    task: Option<&'a str>,
    refusals: &'a mut Vec<Refusal>,
}

impl Reader<'_> {
    fn refuse(&mut self, why: String, fix: String) {
        self.refusals.push(Refusal::new(self.task, why, fix));
    }

    /// The table's keys, each known; an unknown one is refused with the nearest.
    fn keys<'v>(
        &mut self,
        table: &'v serde_json::Map<String, Value>,
        known: &[&str],
        where_: &str,
    ) -> Vec<(&'v String, &'v Value)> {
        let mut out = Vec::new();
        for (k, v) in table {
            if known.contains(&k.as_str()) {
                out.push((k, v));
            } else {
                let fix = match nearest(k, known) {
                    Some(near) => format!(
                        "did you mean `{near}`? A key V-NOC does not know is refused: a misspelled key must not become a task that touches nothing"
                    ),
                    None => format!("the keys of {where_} are {}", known.join(" · ")),
                };
                self.refuse(format!("unknown key `{k}` in {where_}"), fix);
            }
        }
        out
    }

    fn text(&mut self, key: &str, v: &Value) -> Option<String> {
        match v.as_str() {
            Some(s) => Some(s.to_string()),
            None => {
                self.refuse(
                    format!("`{key}` must be text"),
                    format!("write `{key} = \"…\"`"),
                );
                None
            }
        }
    }

    fn flag(&mut self, key: &str, v: &Value) -> bool {
        match v.as_bool() {
            Some(b) => b,
            None => {
                self.refuse(
                    format!("`{key}` must be true or false"),
                    format!("write `{key} = true`"),
                );
                false
            }
        }
    }

    fn texts(&mut self, key: &str, v: &Value) -> Vec<String> {
        match v.as_array() {
            Some(list) if list.iter().all(Value::is_string) => list
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
            _ => {
                self.refuse(
                    format!("`{key}` must be a list of text"),
                    format!("write `{key} = [\"…\", \"…\"]`"),
                );
                Vec::new()
            }
        }
    }

    fn answers(&mut self, v: &Value) -> Vec<(String, String)> {
        let Some(table) = v.as_object() else {
            self.refuse(
                "`ok` must be a table".to_string(),
                "write `ok = { similar = \"why it is not the same\" }`".to_string(),
            );
            return Vec::new();
        };
        let mut out = Vec::new();
        for (name, why) in table {
            if !OK_NAMES.contains(&name.as_str()) {
                let fix = match nearest(name, OK_NAMES) {
                    Some(near) => format!("did you mean `{near}`?"),
                    None => format!(
                        "what a plan can answer in advance: {}",
                        OK_NAMES.join(" · ")
                    ),
                };
                self.refuse(format!("`ok` has no answer called `{name}`"), fix);
            } else if let Some(text) = why.as_str() {
                out.push((name.clone(), text.to_string()));
            } else {
                self.refuse(
                    format!("`ok.{name}` must say why, in text"),
                    format!("write `ok = {{ {name} = \"<why>\" }}`"),
                );
            }
        }
        out
    }

    fn tables<'v>(&mut self, key: &str, v: &'v Value) -> Vec<&'v serde_json::Map<String, Value>> {
        match v.as_array() {
            Some(list) if list.iter().all(Value::is_object) => {
                list.iter().filter_map(Value::as_object).collect()
            }
            _ => {
                self.refuse(
                    format!("`{key}` must be a list of tables"),
                    format!("write `[[task.{key}]]` under the task, or `{key} = [ {{ … }} ]`"),
                );
                Vec::new()
            }
        }
    }
}

fn role_of(key: &str) -> Role {
    match key {
        "creates" => Role::Creates,
        "adds" => Role::Adds,
        "removes" => Role::Removes,
        _ => Role::Changes,
    }
}

fn read_ripple_node(r: &mut Reader, t: &serde_json::Map<String, Value>) -> Option<RippleNodeSpec> {
    let mut role: Option<(Role, String)> = None;
    let mut node = RippleNodeSpec {
        role: Role::Changes,
        node: String::new(),
        kind: None,
        tie: None,
        why: None,
        ok: Vec::new(),
    };
    let mut writes = 0;
    for (k, v) in r.keys(t, RIPPLE_NODE_KEYS, "a node of a ripple") {
        match k.as_str() {
            "creates" | "changes" | "adds" | "removes" => {
                writes += 1;
                if let Some(text) = r.text(k, v) {
                    role = Some((role_of(k), text));
                }
            }
            "node-kind" => node.kind = r.text(k, v),
            "tie" => node.tie = r.text(k, v),
            "why" => node.why = r.text(k, v),
            "ok" => node.ok = r.answers(v),
            _ => {}
        }
    }
    if writes > 1 {
        r.refuse(
            "a node of a ripple has one write".to_string(),
            "one node, one line: `changes`, `adds` or `removes`".to_string(),
        );
    }
    match role {
        Some((role, text)) if writes == 1 => {
            node.role = role;
            node.node = text;
            Some(node)
        }
        _ => {
            if writes == 0 {
                r.refuse(
                    "a node of a ripple names no node".to_string(),
                    "write `changes = \"<node>\"`, `adds` or `removes`, and a `tie`".to_string(),
                );
            }
            None
        }
    }
}

fn read_ripple(r: &mut Reader, v: &Value) -> Option<RippleSpec> {
    let Some(t) = v.as_object() else {
        r.refuse(
            "`ripple` must be a table".to_string(),
            "write `[task.ripple]` with `mode`, `why`, and `[[task.ripple.nodes]]`".to_string(),
        );
        return None;
    };
    let mut ripple = RippleSpec::default();
    for (k, v) in r.keys(t, RIPPLE_KEYS, "a ripple") {
        match k.as_str() {
            "mode" => ripple.mode = r.text(k, v),
            "why" => ripple.why = r.text(k, v),
            // a word, or a list of them
            "names" => match v {
                Value::String(word) => ripple.names = vec![word.clone()],
                _ => ripple.names = r.texts(k, v),
            },
            "ok" => ripple.ok = r.answers(v),
            "nodes" => {
                for table in r.tables("nodes", v) {
                    if let Some(node) = read_ripple_node(r, table) {
                        ripple.nodes.push(node);
                    }
                }
            }
            _ => {}
        }
    }
    Some(ripple)
}

fn read_task(r: &mut Reader, t: &serde_json::Map<String, Value>, order: usize) -> PlanTask {
    let mut task = PlanTask::default();
    let mut writes: Vec<String> = Vec::new();
    for (k, v) in r.keys(t, TASK_KEYS, "a task") {
        match k.as_str() {
            "key" => task.key = r.text(k, v).unwrap_or_default(),
            "under" => task.under = r.text(k, v),
            "title" => task.title = r.text(k, v).unwrap_or_default(),
            "description" => task.description = r.text(k, v),
            "kind" => task.kind = r.text(k, v),
            "due" => {
                if let Some(text) = r.text(k, v) {
                    if Day::parse(&text).is_some() {
                        task.due = Some(text);
                    } else {
                        r.refuse(
                            format!("`due = \"{text}\"` {NOT_A_DAY}"),
                            "write `due = \"2026-12-20\"`: the day it must be done".to_string(),
                        );
                    }
                }
            }
            "check" => task.check = r.text(k, v),
            "plan" => task.plan = r.text(k, v),
            "rules" => task.rules = r.text(k, v),
            "node-kind" => task.node_kind = r.text(k, v),
            "creates" | "changes" | "adds" | "removes" => {
                writes.push(k.clone());
                if let Some(text) = r.text(k, v) {
                    task.write = Some((role_of(k), text));
                }
            }
            // known, so that the refusal can say the fix: a write has no why
            "why" => r.refuse(
                "`why` is not a key of a task: a write has no why".to_string(),
                "say it as the task's `description = \"…\"`; only a read has a `why`, in `[[task.reads]]`".to_string(),
            ),
            "reads" => {
                for table in r.tables("reads", v) {
                    let mut read = ReadSpec::default();
                    for (rk, rv) in r.keys(table, READ_KEYS, "a read") {
                        match rk.as_str() {
                            "node" => read.node = r.text(rk, rv).unwrap_or_default(),
                            "why" => read.why = r.text(rk, rv),
                            "from" => read.from = r.text(rk, rv),
                            _ => {}
                        }
                    }
                    if read.node.is_empty() {
                        r.refuse(
                            "a read names no node".to_string(),
                            "write `node = \"<address>\"` and a `why`".to_string(),
                        );
                    }
                    task.reads.push(read);
                }
            }
            "ripple" => {
                // one table, or a list of them (two at most are allowed: one of each mode)
                let list: Vec<&Value> = match v {
                    Value::Array(list) => list.iter().collect(),
                    other => vec![other],
                };
                for one in list {
                    if let Some(ripple) = read_ripple(r, one) {
                        task.ripples.push(ripple);
                    }
                }
            }
            "ok" => task.ok = r.answers(v),
            "unit" => task.unit = r.flag(k, v),
            "step" => task.step = r.flag(k, v),
            "commit" => match v {
                Value::Bool(true) => task.commit = Some(super::task::CommitMark::Auto),
                Value::String(s) => {
                    task.commit = Some(super::task::CommitMark::Message(s.clone()));
                }
                _ => r.refuse(
                    "`commit` is a message, or `true`".to_string(),
                    "write `commit = \"likes: store them\"`".to_string(),
                ),
            },
            "type" => match v.as_str() {
                Some("no-code") => task.no_code = true,
                Some(other) => r.refuse(
                    format!("`type = \"{other}\"` is not a type a plan file can give"),
                    "the only one is `type = \"no-code\"` (a question, a finding, a thing done by hand); a ripple is a `[task.ripple]`".to_string(),
                ),
                None => r.refuse("`type` must be text".to_string(), "write `type = \"no-code\"`".to_string()),
            },
            "options" => task.options = Some(r.texts(k, v)),
            "closes" => task.closes = r.text(k, v),
            "needs" => task.needs = r.texts(k, v),
            "about" => match v.as_array() {
                Some(list) => {
                    for one in list {
                        match one {
                            Value::String(s) => task.about.push((s.clone(), None)),
                            Value::Object(o) => {
                                let (mut node, mut why) = (String::new(), None);
                                for (ak, av) in r.keys(o, ABOUT_KEYS, "an `about`") {
                                    match ak.as_str() {
                                        "node" => node = r.text(ak, av).unwrap_or_default(),
                                        "why" => why = r.text(ak, av),
                                        _ => {}
                                    }
                                }
                                task.about.push((node, why));
                            }
                            _ => r.refuse(
                                "`about` is a list of nodes".to_string(),
                                "write `about = [\"blog/store/likes.py\"]`".to_string(),
                            ),
                        }
                    }
                }
                None => r.refuse(
                    "`about` is a list of nodes".to_string(),
                    "write `about = [\"blog/store/likes.py\"]`".to_string(),
                ),
            },
            "gives" => {
                for table in r.tables("gives", v) {
                    let mut give = GiveSpec::default();
                    for (gk, gv) in r.keys(table, GIVE_KEYS, "a `gives`") {
                        match gk.as_str() {
                            "expected" => give.expected = r.text(gk, gv).unwrap_or_default(),
                            "node" => give.node = r.text(gk, gv),
                            "why" => give.why = r.text(gk, gv),
                            _ => {}
                        }
                    }
                    task.gives.push(give);
                }
            }
            "not-given" => {
                for table in r.tables("not-given", v) {
                    let (mut expected, mut why) = (String::new(), None);
                    for (gk, gv) in r.keys(table, NOT_GIVEN_KEYS, "a `not-given`") {
                        match gk.as_str() {
                            "expected" => expected = r.text(gk, gv).unwrap_or_default(),
                            "why" => why = r.text(gk, gv),
                            _ => {}
                        }
                    }
                    task.not_given.push((expected, why));
                }
            }
            "skills" => task.skills = r.texts(k, v),
            "labels" => match v.as_object() {
                Some(o) => {
                    for (lk, lv) in o {
                        match lv.as_str() {
                            Some(s) => task.labels.push((lk.clone(), s.to_string())),
                            None => r.refuse(format!("label `{lk}` must be text"), "write `[task.labels]` with `area = \"checkout\"`".to_string()),
                        }
                    }
                }
                None => r.refuse("`labels` must be a table".to_string(), "write `[task.labels]` with `area = \"checkout\"`".to_string()),
            },
            "run" => match v.as_object() {
                Some(o) => {
                    let (mut agent, mut model) = (None, None);
                    for (rk, rv) in r.keys(o, RUN_KEYS, "`run`") {
                        match rk.as_str() {
                            "agent" => agent = r.text(rk, rv),
                            "model" => model = r.text(rk, rv),
                            _ => {}
                        }
                    }
                    task.run = Some((agent, model));
                }
                None => r.refuse("`run` must be a table".to_string(), "write `[task.run]` with `agent` and `model`".to_string()),
            },
            "home" => task.home = r.text(k, v),
            "docs" => task.doc_names = r.texts(k, v),
            "doc" => {
                for table in r.tables("doc", v) {
                    let mut doc = super::task::Doc {
                        path: None,
                        url: None,
                        why: None,
                        name: None,
                        always: false,
                    };
                    for (dk, dv) in r.keys(table, DOC_KEYS, "a `[[doc]]`") {
                        match dk.as_str() {
                            "path" => doc.path = r.text(dk, dv),
                            "url" => doc.url = r.text(dk, dv),
                            "why" => doc.why = r.text(dk, dv),
                            "name" => doc.name = r.text(dk, dv),
                            "always" => doc.always = r.flag(dk, dv),
                            _ => {}
                        }
                    }
                    task.docs.push(doc);
                }
            }
            _ => {}
        }
    }
    if writes.len() > 1 {
        r.refuse(
            format!("has {} writes ({})", writes.len(), writes.join(", ")),
            "one write; the rest is its ripple, or another leaf".to_string(),
        );
    }
    if task.key.is_empty() {
        task.key = format!("#{}", order + 1);
    }
    task
}

/// Where in the text a TOML error is: its line, from 1.
fn line_of(text: &str, at: usize) -> usize {
    text[..at.min(text.len())].matches('\n').count() + 1
}

/// Reads a plan file. A TOML syntax error is one refusal with its line, and reading stops there. Everything else that is wrong with the file's
/// own form (an unknown key, a key of the wrong type, two writes, the same `key` twice) is collected, every reason at once.
pub fn parse(text: &str) -> Result<PlanFile, Vec<Refusal>> {
    let (file, refusals) = parse_all(text)?;
    if refusals.is_empty() {
        Ok(file)
    } else {
        Err(refusals)
    }
}

/// [`parse`], but a file with a wrong key is still read, as far as it goes, so that [`check`] can say every other reason too: the answer of `plan` has the
/// reasons of the form and the reasons of the rules together. Only a TOML syntax error stops here.
pub fn parse_all(text: &str) -> Result<(PlanFile, Vec<Refusal>), Vec<Refusal>> {
    let doc: DocumentMut = match text.parse() {
        Ok(doc) => doc,
        Err(e) => {
            let line = e.span().map(|s| line_of(text, s.start));
            let where_ = line.map_or(String::new(), |l| format!(" at line {l}"));
            let fix =
                "fix that line and send the file again; nothing was read after it".to_string();
            return Err(vec![Refusal::new(
                None,
                format!("the file is not TOML{where_}: {}", e.message()),
                fix,
            )]);
        }
    };
    let mut refusals = Vec::new();
    let mut file = PlanFile::default();
    let root = Reader {
        task: None,
        refusals: &mut refusals,
    };
    let mut root = root;
    for (k, _) in doc.iter() {
        if k != "task" {
            let fix = match nearest(k, &["task"]) {
                Some(near) => format!("did you mean `{near}`? A plan file is `[[task]]` tables"),
                None => "a plan file is `[[task]]` tables".to_string(),
            };
            root.refuse(format!("unknown key `{k}` at the top of the file"), fix);
        }
    }
    let tasks = doc.get("task").map(json_of);
    match tasks {
        None => root.refuse(
            "the file has no `[[task]]`".to_string(),
            "a plan is a list of `[[task]]` tables: see `vnoc guide task`".to_string(),
        ),
        Some(Value::Array(list)) => {
            for (i, one) in list.iter().enumerate() {
                let Some(table) = one.as_object() else {
                    root.refuse(
                        format!("task {} is not a table", i + 1),
                        "write `[[task]]`".to_string(),
                    );
                    continue;
                };
                let name = table
                    .get("key")
                    .and_then(Value::as_str)
                    .map_or_else(|| format!("#{}", i + 1), str::to_string);
                let mut reader = Reader {
                    task: Some(&name),
                    refusals: root.refusals,
                };
                file.tasks.push(read_task(&mut reader, table, i));
            }
        }
        Some(_) => root.refuse(
            "`task` must be a list of tables".to_string(),
            "write `[[task]]`, one for each task".to_string(),
        ),
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for task in &file.tasks {
        if !seen.insert(task.key.as_str()) {
            refusals.push(Refusal::new(
                Some(&task.key),
                format!("the key `{}` is used twice", task.key),
                "a key names one task of the file: `under` and `from` use it",
            ));
        }
    }
    Ok((file, refusals))
}

// ------------------------------------------------------------------------------------------------------------------ small things

/// The address of a text, or a refusal for it.
pub(crate) fn address_of(
    task: &str,
    text: &str,
    what: &str,
    refusals: &mut Vec<Refusal>,
) -> Option<Address> {
    match Address::parse(text) {
        Ok(a) => Some(a),
        Err(e) => {
            refusals.push(Refusal::new(
                Some(task),
                format!("{what}: {e}"),
                "an address is `path::name`, or a path for a file or a folder",
            ));
            None
        }
    }
}

/// What a `node-kind` says, as a kind.
pub(crate) fn kind_of(word: &str) -> Option<Kind> {
    match word {
        "function" | "class" | "file" | "folder" => Some(Kind::parse(word)),
        _ => None,
    }
}

/// The nodes near an address that are in the code, as a short sentence.
pub(crate) fn near_text(found: &Found) -> String {
    match found {
        Found::Near(list) if !list.is_empty() => format!(
            " Near it in the code: {}.",
            list.iter()
                .take(3)
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" · ")
        ),
        _ => String::new(),
    }
}

/// Every id a set of tasks has, as the text of a number: used to say a task in a sentence.
pub(crate) fn said(plan: &super::plan::Plan, id: &TaskId) -> String {
    match plan.number(id) {
        Some(n) => format!("{n} ({id})"),
        None => id.to_string(),
    }
}

/// The states a task of a new plan starts in: a draft is a draft; the rest is `todo` when you wrote it (your act is your approval) and `proposed` when
/// an agent, or a writer that is not known, did.
pub(crate) fn start_state(is_draft: bool, by_you: bool) -> Stored {
    if is_draft {
        Stored::Draft
    } else if by_you {
        Stored::Todo
    } else {
        Stored::Proposed
    }
}

/// `1 node`, `4 nodes`.
pub(crate) fn plural_nodes(n: usize) -> String {
    format!("{n} node{}", if n == 1 { "" } else { "s" })
}

/// Group counts by name, in the order of first appearance.
pub(crate) fn group<'a>(words: impl Iterator<Item = &'a str>) -> Vec<(String, usize)> {
    let mut out: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (i, w) in words.enumerate() {
        let slot = out.entry(w.to_string()).or_insert((i, 0));
        slot.1 += 1;
    }
    let mut v: Vec<(String, (usize, usize))> = out.into_iter().collect();
    v.sort_by_key(|(_, (first, _))| *first);
    v.into_iter().map(|(k, (_, n))| (k, n)).collect()
}

#[allow(dead_code)]
fn _uses(_: &dyn Code) {}

#[cfg(test)]
mod tests;
