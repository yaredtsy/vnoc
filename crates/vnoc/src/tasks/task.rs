//! `task.toml` ⇄ [`TaskFile`] (`docs/29-tasks/storage/02-the-files.md` §2, `model/01-task-and-touch.md` §2 to §4). Pure: text in, text out.
//!
//! A file is read into typed fields **and kept as a `toml_edit` document**. [`TaskFile::print`] writes only what differs from what the document says
//! now: a key this version does not know, a comment, the white space of a line nobody changed, all stay (rule 1 of §2, the one that lets a newer
//! V-NOC and an older one share a store). A file nobody changed prints back byte for byte.
//!
//! Reading never fails on one bad key: a key that does not fit its type, a `[[touch]]` with a role this version does not know, a read with no
//! `why`, a `why` on a write (a write has none: the task's `description` says what it does), each is one line in [`TaskFile::problems`] and the rest
//! loads (rule 3 of §7). A thing that did not load is left in the document as it was. The one failure is a text that is not TOML at all.

use std::fmt;

use serde::de::{self, DeserializeOwned, MapAccess, SeqAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use toml_edit::{Array, ArrayOfTables, Datetime, DocumentMut, Item, Table, Value};
use vnoc_domain::{NodeId, RepoPath};

use super::address::{Address, Kind};
use super::day::{Day, NOT_A_DAY};
use super::id::TaskId;
use crate::tours::hash::Hash;
use crate::tours::record::Commit;

// ------------------------------------------------------------------------------------------------------------------ words

/// A word that may be one this version does not know: kept as it is, written back as it was.
macro_rules! open_words {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $word:literal),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant,)*
            /// a word this version does not know
            Other(String),
        }

        impl $name {
            pub fn parse(word: &str) -> $name {
                match word {
                    $($word => $name::$variant,)*
                    other => $name::Other(other.to_string()),
                }
            }

            pub fn as_str(&self) -> &str {
                match self {
                    $($name::$variant => $word,)*
                    $name::Other(word) => word,
                }
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                Ok($name::parse(&String::deserialize(d)?))
            }
        }
    };
}

open_words! {
    /// Who passes one stage of a review (`model/00` §3).
    ReviewBy { Command => "command", Agent => "agent", You => "you" }
}

/// What a touch does to its node. A role this version does not know makes the touch a problem, not a file that cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Creates,
    Changes,
    Adds,
    Removes,
    Reads,
    About,
}

impl Role {
    /// `creates`, `changes`, `adds`, `removes`: what a leaf writes.
    pub fn is_write(self) -> bool {
        matches!(
            self,
            Role::Creates | Role::Changes | Role::Adds | Role::Removes
        )
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Role::Creates => "creates",
            Role::Changes => "changes",
            Role::Adds => "adds",
            Role::Removes => "removes",
            Role::Reads => "reads",
            Role::About => "about",
        }
    }
}

/// The seven states a task stores (`model/01` §2). Ready, waiting, quiet and the rest are computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stored {
    Draft,
    Proposed,
    Todo,
    Doing,
    Review,
    Done,
    Dropped,
}

impl Stored {
    pub fn as_str(self) -> &'static str {
        match self {
            Stored::Draft => "draft",
            Stored::Proposed => "proposed",
            Stored::Todo => "todo",
            Stored::Doing => "doing",
            Stored::Review => "review",
            Stored::Done => "done",
            Stored::Dropped => "dropped",
        }
    }
}

impl fmt::Display for Stored {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// `commit`: the message, or `true` (the message is made from the title).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitMark {
    Auto,
    Message(String),
}

impl Serialize for CommitMark {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            CommitMark::Auto => s.serialize_bool(true),
            CommitMark::Message(m) => s.serialize_str(m),
        }
    }
}

impl<'de> Deserialize<'de> for CommitMark {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl Visitor<'_> for V {
            type Value = CommitMark;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a commit message, or `true`")
            }
            fn visit_bool<E: de::Error>(self, v: bool) -> Result<CommitMark, E> {
                if v {
                    Ok(CommitMark::Auto)
                } else {
                    Err(E::custom(
                        "`commit = false` says nothing: leave the key out",
                    ))
                }
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<CommitMark, E> {
                Ok(CommitMark::Message(v.to_string()))
            }
        }
        d.deserialize_any(V)
    }
}

/// `children`: how many children a parent has before `plan` says so (`model/00` §2). `"any"` is a plain list: no limit, and it says so for both sides. `{ min = 2, max = 5 }`,
/// **either alone**, is a limit: **a side it does not say is the next line's** (`tasks::told::children`, each side on its own, at last the settings' and what is built in).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Children {
    Any,
    Between { min: Option<usize>, max: Option<usize> },
}

impl Children {
    /// `{ min = 2, max = 5 }` as a value.
    pub const fn between(min: usize, max: usize) -> Children {
        Children::Between { min: Some(min), max: Some(max) }
    }

    /// Whether a parent with `count` children has too many: more than the most.
    pub fn is_wide(self, count: usize) -> bool {
        matches!(self, Children::Between { max: Some(max), .. } if count > max)
    }

    /// Whether it has fewer children than the least, and some: a parent with one child is not a split, and one with two is not yet where the limit asks for three. A parent with none
    /// (every child dropped) has nothing to say.
    pub fn is_single(self, count: usize) -> bool {
        count >= 1 && matches!(self, Children::Between { min: Some(min), .. } if count < min)
    }

    /// The least a limit asks for, when it asks.
    pub fn least(self) -> Option<usize> {
        match self {
            Children::Between { min, .. } => min,
            Children::Any => None,
        }
    }

    /// The most a limit allows, when it says.
    pub fn most(self) -> Option<usize> {
        match self {
            Children::Between { max, .. } => max,
            Children::Any => None,
        }
    }

    /// The limit in words: `2–5` · `at least 2` · `at most 9` · `any number`.
    pub fn words(self) -> String {
        match self {
            Children::Any => "any number".to_string(),
            Children::Between { min: Some(min), max: Some(max) } if min == max => format!("exactly {min}"),
            Children::Between { min: Some(min), max: Some(max) } => format!("{min}–{max}"),
            Children::Between { min: Some(min), max: None } => format!("at least {min}"),
            Children::Between { min: None, max: Some(max) } => format!("at most {max}"),
            Children::Between { min: None, max: None } => "any number".to_string(),
        }
    }
}

impl Serialize for Children {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Children::Any | Children::Between { min: None, max: None } => s.serialize_str("any"),
            Children::Between { min, max } => {
                let mut map = s.serialize_map(None)?;
                if let Some(min) = min {
                    map.serialize_entry("min", min)?;
                }
                if let Some(max) = max {
                    map.serialize_entry("max", max)?;
                }
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for Children {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Children;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("`\"any\"`, or a limit: `{ min = 2, max = 5 }`")
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Children, E> {
                if v == "any" {
                    Ok(Children::Any)
                } else {
                    Err(E::custom(format!("`\"{v}\"` is not a limit: write `\"any\"`, or `{{ min = 2, max = 5 }}`")))
                }
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Children, A::Error> {
                let (mut min, mut max): (Option<usize>, Option<usize>) = (None, None);
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "min" => min = Some(map.next_value()?),
                        "max" => max = Some(map.next_value()?),
                        other => {
                            return Err(de::Error::custom(format!(
                                "a limit has no key `{other}`: its keys are `min` and `max`"
                            )));
                        }
                    }
                }
                match (min, max) {
                    (None, None) => Err(de::Error::custom(
                        "a limit says `min`, `max` or both: `{ max = 9 }`; a plain list is `\"any\"`",
                    )),
                    (Some(min), Some(max)) if min > max => Err(de::Error::custom(format!(
                        "`min = {min}` is more than `max = {max}`"
                    ))),
                    _ => Ok(Children::Between { min, max }),
                }
            }
        }
        d.deserialize_any(V)
    }
}

/// Names and words, in the order they were written: `[labels]`, `[when]`, and `ok` (the answers a plan gives in advance: `ok = { similar = "…" }`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Words(pub Vec<(String, String)>);

/// What a plan answers in advance, name → why.
pub type Answers = Words;

impl Words {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, w)| w.as_str())
    }

    /// `Words::of(&[("similar", "a different table")])`.
    pub fn of(pairs: &[(&str, &str)]) -> Words {
        Words(
            pairs
                .iter()
                .map(|(n, w)| (n.to_string(), w.to_string()))
                .collect(),
        )
    }
}

impl Serialize for Words {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.0.len()))?;
        for (name, word) in &self.0 {
            map.serialize_entry(name, word)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for Words {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Words;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a table of words")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Words, A::Error> {
                let mut pairs = Vec::new();
                while let Some((name, word)) = map.next_entry::<String, String>()? {
                    pairs.push((name, word));
                }
                Ok(Words(pairs))
            }
        }
        d.deserialize_map(V)
    }
}

// ------------------------------------------------------------------------------------------------------------------ the pieces

fn is_false(b: &bool) -> bool {
    !*b
}

/// A line of a leaf: *this leaf creates / changes / removes / reads this node, because…* (`model/01` §3). The keys are written in this order, in the
/// file and in the log's `touch` record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Touch {
    pub role: Role,
    pub node: Address,
    /// the node's ID, when it has one: written by the core
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<NodeId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// the tours' hash of the node's lines when the touch was written
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<Hash>,
    /// added by the core from the code
    #[serde(default, skip_serializing_if = "is_false")]
    pub found: bool,
    /// on a read or a change of a node that is not in the code yet: the task that gives it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<TaskId>,
}

impl Touch {
    /// A touch with a role and a node and nothing else.
    pub fn new(role: Role, node: Address) -> Touch {
        Touch {
            role,
            node,
            id: None,
            kind: None,
            why: None,
            seen: None,
            found: false,
            from: None,
        }
    }

    /// `Touch::new(role, node)` with a why.
    pub fn with_why(role: Role, node: &str, why: &str) -> Touch {
        let mut touch = Touch::new(role, Address::parse(node).expect("an address"));
        touch.why = Some(why.to_string());
        touch
    }
}

/// `[claim]`: who has the task, and where (`storage/02` §2). `branch`, `base` and `main` only with git.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub who: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    pub worktree: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// UTC, as TOML writes a time
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// the worktree's commit when it was taken: 40 characters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<Commit>,
    /// the main branch's commit at that moment
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main: Option<Commit>,
}

/// `[lead]`: which agent, which model (`model/10` §4).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Agent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

pub type Lead = Agent;

/// `[[reviewer]]`: one stage of a review (`model/00` §3). Read and printed; the stages `command` and `you` are used from TK8, the stage `agent` after stop 2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reviewer {
    pub by: ReviewBy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// `[[need]]`: a need typed by hand or made by an answer (computed ones are never written).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Need {
    pub task: TaskId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// `you`, or `answer:f12`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

/// `[[doc]]`: a document of the task (`model/07` §4.4). It is **one of three**: a `file` in the task's own folder, a `path` in the repository, or a `url` outside it. It may have a
/// `name`, a `why` and `always`. A `.md` file in the folder is a document with no line at all; a line is for what a file needs said (`always`, a `name`, a `why`) and for a file
/// that is not `.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doc {
    /// a file in the task's own folder
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// what a task under this one calls it in its `docs` (`model/07` §4.4)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// every task under this one is told of it, named or not
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub always: bool,
}

// ------------------------------------------------------------------------------------------------------------------ a value, in order

/// A JSON-like value that keeps the order of an object's keys: the order a struct is written in, and the order a table was read in. (`serde_json::Value`
/// sorts its keys unless a feature is on that this crate does not turn on.) It is what typed values and the TOML document are both turned into, so
/// that what changed can be told key by key.
#[derive(Debug, Clone, PartialEq)]
enum J {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl Serialize for J {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            J::Null => s.serialize_unit(),
            J::Bool(b) => s.serialize_bool(*b),
            J::Int(i) => s.serialize_i64(*i),
            J::Float(f) => s.serialize_f64(*f),
            J::Str(t) => s.serialize_str(t),
            J::Arr(items) => items.serialize(s),
            J::Obj(pairs) => {
                let mut map = s.serialize_map(Some(pairs.len()))?;
                for (k, v) in pairs {
                    map.serialize_entry(k, v)?;
                }
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for J {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = J;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a value")
            }
            fn visit_bool<E>(self, v: bool) -> Result<J, E> {
                Ok(J::Bool(v))
            }
            fn visit_i64<E>(self, v: i64) -> Result<J, E> {
                Ok(J::Int(v))
            }
            fn visit_u64<E>(self, v: u64) -> Result<J, E> {
                Ok(i64::try_from(v).map_or(J::Float(v as f64), J::Int))
            }
            fn visit_f64<E>(self, v: f64) -> Result<J, E> {
                Ok(J::Float(v))
            }
            fn visit_str<E>(self, v: &str) -> Result<J, E> {
                Ok(J::Str(v.to_string()))
            }
            fn visit_unit<E>(self) -> Result<J, E> {
                Ok(J::Null)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<J, A::Error> {
                let mut items = Vec::new();
                while let Some(item) = seq.next_element()? {
                    items.push(item);
                }
                Ok(J::Arr(items))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<J, A::Error> {
                let mut pairs = Vec::new();
                while let Some(pair) = map.next_entry()? {
                    pairs.push(pair);
                }
                Ok(J::Obj(pairs))
            }
        }
        d.deserialize_any(V)
    }
}

/// A typed value as an ordered value.
fn to_j<T: Serialize>(value: &T) -> J {
    let text = serde_json::to_string(value).expect("a typed value is JSON");
    serde_json::from_str(&text).expect("JSON is a value")
}

/// An ordered value as a typed one; the error is a sentence, with no position in it.
fn from_j<T: DeserializeOwned>(j: &J) -> Result<T, String> {
    let text = serde_json::to_string(j).expect("a value is JSON");
    serde_json::from_str(&text).map_err(|e| {
        let sentence = e.to_string();
        match sentence.rfind(" at line ") {
            Some(at) => sentence[..at].to_string(),
            None => sentence,
        }
    })
}

fn find<'a>(object: &'a [(String, J)], key: &str) -> Option<&'a J> {
    object.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

// ------------------------------------------------------------------------------------------------------------------ TOML ⇄ ordered value

fn value_to_j(value: &Value) -> J {
    match value {
        Value::String(s) => J::Str(s.value().clone()),
        Value::Integer(i) => J::Int(*i.value()),
        Value::Float(f) => J::Float(*f.value()),
        Value::Boolean(b) => J::Bool(*b.value()),
        Value::Datetime(d) => J::Str(d.value().to_string()),
        Value::Array(a) => J::Arr(a.iter().map(value_to_j).collect()),
        Value::InlineTable(t) => J::Obj(
            t.iter()
                .map(|(k, v)| (k.to_string(), value_to_j(v)))
                .collect(),
        ),
    }
}

fn item_to_j(item: &Item) -> Option<J> {
    match item {
        Item::None => None,
        Item::Value(v) => Some(value_to_j(v)),
        Item::Table(t) => Some(table_to_j(t)),
        Item::ArrayOfTables(a) => Some(J::Arr(a.iter().map(table_to_j).collect())),
    }
}

fn table_to_j(table: &Table) -> J {
    J::Obj(
        table
            .iter()
            .filter_map(|(k, item)| Some((k.to_string(), item_to_j(item)?)))
            .collect(),
    )
}

/// The keys whose value is a time, which TOML writes with no quotes.
const TIMES: [&str; 2] = ["made", "since"];
/// The keys whose value is written as `key = { a = "…" }` and not as a table of its own.
const INLINE: [&str; 2] = ["ok", "children"];
/// The keys of a task that are `[[tables]]`.
const ARRAYS: [&str; 4] = ["need", "reviewer", "doc", "touch"];

fn j_to_value(key: &str, j: &J) -> Value {
    match j {
        J::Null => Value::from(""),
        J::Bool(b) => Value::from(*b),
        J::Int(i) => Value::from(*i),
        J::Float(f) => Value::from(*f),
        J::Str(s) => match s.parse::<Datetime>() {
            Ok(time) if TIMES.contains(&key) => Value::from(time),
            _ => Value::from(s.as_str()),
        },
        J::Arr(items) => Value::Array(items.iter().map(|i| j_to_value(key, i)).collect::<Array>()),
        J::Obj(pairs) => {
            let mut inline = toml_edit::InlineTable::new();
            for (k, v) in pairs {
                inline.insert(k, j_to_value(k, v));
            }
            Value::InlineTable(inline)
        }
    }
}

fn table_from(object: &[(String, J)]) -> Table {
    let mut table = Table::new();
    for (key, value) in object {
        set(&mut table, key, value, None);
    }
    table
}

/// Puts `value` at `key`. A value that is there keeps its place on its line and the comment after it.
fn set(table: &mut Table, key: &str, value: &J, base: Option<&J>) {
    match value {
        J::Obj(object) if !INLINE.contains(&key) => match table.get_mut(key) {
            Some(Item::Table(inner)) => {
                let before: &[(String, J)] = match base {
                    Some(J::Obj(before)) => before,
                    _ => &[],
                };
                sync_object(inner, before, object, None);
            }
            _ => {
                table.insert(key, Item::Table(table_from(object)));
            }
        },
        _ => {
            let mut new = j_to_value(key, value);
            match table.get_mut(key) {
                Some(item) => {
                    if let Item::Value(old) = item {
                        *new.decor_mut() = old.decor().clone();
                    }
                    *item = Item::Value(new);
                }
                None => {
                    table.insert(key, Item::Value(new));
                }
            }
        }
    }
}

/// Makes `table` say `new`, touching only the keys that differ from `base`. `slots` is given for a task's own table, whose `[[tables]]` are then done
/// element by element, each in the place it was read from.
fn sync_object(
    table: &mut Table,
    base: &[(String, J)],
    new: &[(String, J)],
    slots: Option<&Slots>,
) {
    let array_key = |key: &str| slots.is_some() && ARRAYS.contains(&key);
    for (key, _) in base {
        if find(new, key).is_none() && !array_key(key) {
            table.remove(key);
        }
    }
    for (key, value) in new {
        if array_key(key) || find(base, key) == Some(value) {
            continue;
        }
        set(table, key, value, find(base, key));
    }
    if let Some(slots) = slots {
        for key in ARRAYS {
            sync_array(table, key, find(base, key), find(new, key), slots.of(key));
        }
    }
}

fn sync_array(table: &mut Table, key: &str, base: Option<&J>, new: Option<&J>, slots: &[usize]) {
    if base == new {
        return;
    }
    let items_of = |j: Option<&J>| -> Vec<J> {
        match j {
            Some(J::Arr(items)) => items.clone(),
            _ => Vec::new(),
        }
    };
    let (before, after) = (items_of(base), items_of(new));
    let Some(_) = new else {
        remove_slots(table, key, slots);
        return;
    };
    if after.is_empty() {
        // `reviewer = []`: no review. It is a value, not a table
        table.insert(key, Item::Value(Value::Array(Array::new())));
        return;
    }
    if let Some(Item::ArrayOfTables(tables)) = table.get_mut(key) {
        let common = before.len().min(after.len());
        for i in 0..common {
            if before[i] == after[i] {
                continue;
            }
            if let (Some(t), J::Obj(b), J::Obj(n)) =
                (tables.get_mut(slots[i]), &before[i], &after[i])
            {
                sync_object(t, b, n, None);
            }
        }
        for item in &after[common..] {
            if let J::Obj(object) = item {
                tables.push(table_from(object));
            }
        }
        if before.len() > after.len() {
            for &slot in slots[after.len()..].iter().rev() {
                if slot < tables.len() {
                    tables.remove(slot);
                }
            }
        }
        return;
    }
    // absent, or written as one inline array: written whole, as tables
    let mut tables = ArrayOfTables::new();
    for item in &after {
        if let J::Obj(object) = item {
            tables.push(table_from(object));
        }
    }
    table.insert(key, Item::ArrayOfTables(tables));
}

fn remove_slots(table: &mut Table, key: &str, slots: &[usize]) {
    let emptied = match table.get_mut(key) {
        Some(Item::ArrayOfTables(tables)) => {
            for &slot in slots.iter().rev() {
                if slot < tables.len() {
                    tables.remove(slot);
                }
            }
            tables.is_empty()
        }
        Some(Item::Value(Value::Array(items))) => {
            for &slot in slots.iter().rev() {
                if slot < items.len() {
                    items.remove(slot);
                }
            }
            items.is_empty()
        }
        _ => false,
    };
    if emptied {
        table.remove(key);
    }
}

// ------------------------------------------------------------------------------------------------------------------ the file

/// Where each loaded `[[table]]` is in the document: an element that did not load (a role this version does not know) is not in the list, and is left
/// where it is.
#[derive(Debug, Clone, Default)]
struct Slots {
    need: Vec<usize>,
    reviewer: Vec<usize>,
    doc: Vec<usize>,
    touch: Vec<usize>,
}

impl Slots {
    fn of(&self, key: &str) -> &[usize] {
        match key {
            "need" => &self.need,
            "reviewer" => &self.reviewer,
            "doc" => &self.doc,
            _ => &self.touch,
        }
    }
}

/// A text that is not TOML.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ParseError(String);

/// One `task.toml`.
#[derive(Debug, Clone)]
pub struct TaskFile {
    /// `id`: repeats the folder's name, and the folder wins (the fold says so when they differ)
    pub id: Option<TaskId>,
    /// empty on a leaf: its main node's name is shown
    pub title: String,
    /// one line: what the task does. A task with none has the one of the nearest task above it (`model/00` §7, `tasks::told::described`)
    pub description: Option<String>,
    pub parent: Option<TaskId>,
    /// among its siblings; between two it is their middle
    pub place: Option<f64>,
    pub state: Option<Stored>,
    /// a stable name, shown in place of the number; unique under one top task
    pub key: Option<String>,
    /// your word for it: feature, bug
    pub kind: Option<String>,
    /// `due = "2026-12-20"`: when it must be done, a day with no time (`storage/02` §2). Always a day: a value that is not one is a problem of the file
    pub due: Option<String>,
    pub check: Option<String>,
    pub commit: Option<CommitMark>,
    /// `review = true`: when the task closes it is reviewed by its reviewers (`model/00` §4). The nearest line wins (`tasks::told::review`); `Some(false)` under a task that says `true` is work nobody is asked to pass
    pub review: Option<bool>,
    /// `branch = "<name>"`: the branch this work is meant for. Shown in the brief and nothing more: the core makes no branch and checks none. The nearest wins (`tasks::told::branch`)
    pub branch: Option<String>,
    /// `experiment`: the work is an experiment (`model/03` §5). The nearest line wins (`tasks::told::experiment`), so `Some(false)` under a task that says `true` is work that is not
    pub experiment: Option<bool>,
    /// `children`: how many children it may have before `plan` says so, for it and everything under it (`model/00` §2). Each side is the nearest line's that says it (`tasks::told::children`)
    pub children: Option<Children>,
    /// the answers a plan gives in advance, name → why: `ok = { similar = "…" }`
    pub ok: Answers,
    /// a task that mends something that has landed
    pub fixes: Option<TaskId>,
    /// a question: its options
    pub options: Option<Vec<String>>,
    /// `no-code`: the task writes no code (`model/07` §4.2). The nearest one wins (`tasks::told::no_code`), so `Some(false)` on a task under one that says `true` is a task that writes
    pub no_code: Option<bool>,
    /// `assigned`: who does it, `you` or an agent's name (`model/00` §2). The nearest one wins (`tasks::told::assigned`)
    pub assigned: Option<String>,
    pub skills: Vec<String>,
    /// a folder of the repository the task's documents' paths are read from (`model/07` §4.4)
    pub home: Option<String>,
    /// the names of the documents of the tasks above it that it points at; with none, it sees its own and those marked `always`
    pub doc_names: Vec<String>,
    /// UTC, as TOML writes a time
    pub made: Option<String>,
    pub by: Option<String>,
    pub claim: Option<Claim>,
    pub lead: Option<Lead>,
    pub when: Words,
    pub labels: Words,
    pub needs: Vec<Need>,
    /// `None`: none written, so one stage, you. `Some([])`: `reviewer = []`, no review
    pub reviewers: Option<Vec<Reviewer>>,
    pub docs: Vec<Doc>,
    pub touches: Vec<Touch>,
    /// what was wrong in the file, one line each; the rest of it loaded. Never written
    pub problems: Vec<String>,
    doc: DocumentMut,
    slots: Slots,
    /// the text had `\r\n` line ends: `toml_edit` reads them as `\n`, and they are written back
    crlf: bool,
}

impl PartialEq for TaskFile {
    /// The fields are equal; the document, the comments and the problems are not looked at.
    fn eq(&self, other: &TaskFile) -> bool {
        self.fields() == other.fields()
    }
}

impl Default for TaskFile {
    fn default() -> TaskFile {
        TaskFile::read(DocumentMut::new())
    }
}

/// One key, read as its type; a key that does not fit is a problem and is as if it was not there.
fn get<T: DeserializeOwned>(
    root: &[(String, J)],
    key: &str,
    problems: &mut Vec<String>,
) -> Option<T> {
    let value = find(root, key)?;
    match from_j(value) {
        Ok(v) => Some(v),
        Err(e) => {
            problems.push(format!("`{key}`: {e}"));
            None
        }
    }
}

/// Every element of the `[[key]]` tables that loads, with where it is; the rest is a problem each. `accept` may refuse an element that loaded
/// (a second write): it is then a problem too, and left where it is.
fn load_array<T: DeserializeOwned>(
    root: &[(String, J)],
    key: &str,
    problems: &mut Vec<String>,
    mut accept: impl FnMut(&T, &mut Vec<String>) -> bool,
) -> (Vec<T>, Vec<usize>) {
    let (mut items, mut slots) = (Vec::new(), Vec::new());
    match find(root, key) {
        None => {}
        Some(J::Arr(elements)) => {
            for (slot, element) in elements.iter().enumerate() {
                match from_j::<T>(element) {
                    Err(e) => problems.push(format!("`[[{key}]]` {}: {e}", slot + 1)),
                    Ok(item) => {
                        if accept(&item, problems) {
                            items.push(item);
                            slots.push(slot);
                        }
                    }
                }
            }
        }
        Some(_) => problems.push(format!("`{key}` is not a list of tables")),
    }
    (items, slots)
}

impl TaskFile {
    /// A file with nothing in it.
    pub fn new() -> TaskFile {
        TaskFile::default()
    }

    /// Reads a `task.toml`. A text that is not TOML is the only error: anything else wrong with the file is in [`TaskFile::problems`].
    pub fn parse(text: &str) -> Result<TaskFile, ParseError> {
        let doc = text
            .parse::<DocumentMut>()
            .map_err(|e| ParseError(e.to_string()))?;
        let mut file = TaskFile::read(doc);
        file.crlf = text.contains("\r\n");
        Ok(file)
    }

    fn read(doc: DocumentMut) -> TaskFile {
        let root = match table_to_j(doc.as_table()) {
            J::Obj(pairs) => pairs,
            _ => Vec::new(),
        };
        let mut problems = Vec::new();
        let p = &mut problems;
        let mut file = TaskFile {
            id: get(&root, "id", p),
            title: get(&root, "title", p).unwrap_or_default(),
            description: get(&root, "description", p),
            parent: get(&root, "parent", p),
            place: get(&root, "place", p),
            state: get(&root, "state", p),
            key: get(&root, "key", p),
            kind: get(&root, "kind", p),
            due: get(&root, "due", p),
            check: get(&root, "check", p),
            commit: get(&root, "commit", p),
            experiment: get(&root, "experiment", p),
            children: get(&root, "children", p),
            review: get(&root, "review", p),
            branch: get(&root, "branch", p),
            ok: get(&root, "ok", p).unwrap_or_default(),
            fixes: get(&root, "fixes", p),
            options: get(&root, "options", p),
            no_code: get(&root, "no-code", p),
            assigned: get(&root, "assigned", p),
            skills: get(&root, "skills", p).unwrap_or_default(),
            home: get(&root, "home", p),
            doc_names: get(&root, "docs", p).unwrap_or_default(),
            made: get(&root, "made", p),
            by: get(&root, "by", p),
            claim: get(&root, "claim", p),
            lead: get(&root, "lead", p),
            when: get(&root, "when", p).unwrap_or_default(),
            labels: get(&root, "labels", p).unwrap_or_default(),
            needs: Vec::new(),
            reviewers: None,
            docs: Vec::new(),
            touches: Vec::new(),
            problems: Vec::new(),
            doc: DocumentMut::new(),
            slots: Slots::default(),
            crlf: false,
        };
        if let Some(due) = &file.due
            && Day::parse(due).is_none()
        {
            p.push(format!("`due = \"{due}\"` {NOT_A_DAY}"));
            file.due = None;
        }

        // the lists of tables
        (file.needs, file.slots.need) = load_array(&root, "need", p, |_: &Need, _| true);
        (file.docs, file.slots.doc) = load_array(&root, "doc", p, check_doc);
        if find(&root, "reviewer").is_some() {
            let (reviewers, slots) = load_array(&root, "reviewer", p, |_: &Reviewer, _| true);
            file.reviewers = Some(reviewers);
            file.slots.reviewer = slots;
        }
        let mut has_write = false;
        (file.touches, file.slots.touch) = load_array(&root, "touch", p, |touch: &Touch, p| {
            check_touch(touch, p);
            if touch.role.is_write() && !touch.found {
                if has_write {
                    p.push(format!(
                        "a leaf has one write: `{}` is a second, and is not read (the first is kept)",
                        touch.node
                    ));
                    return false;
                }
                has_write = true;
            }
            true
        });
        file.problems = problems;
        file.doc = doc;
        file
    }

    /// The text of the file: what was read, with the fields that differ from it written in. A file nobody changed is printed byte for byte; a key this
    /// version does not know and a comment are never lost.
    pub fn print(&self) -> String {
        let mut doc = self.doc.clone();
        let base = TaskFile::read(self.doc.clone());
        sync_object(
            doc.as_table_mut(),
            &base.fields(),
            &self.fields(),
            Some(&base.slots),
        );
        let text = doc.to_string();
        if self.crlf {
            text.replace('\n', "\r\n")
        } else {
            text
        }
    }

    /// The first write that is the task's own: `creates`, `changes`, `adds` or `removes`, and not one the core found.
    pub fn write(&self) -> Option<&Touch> {
        self.touches.iter().find(|t| t.role.is_write() && !t.found)
    }

    /// Whether the task has a write of its own.
    pub fn has_write(&self) -> bool {
        self.write().is_some()
    }

    /// Its own `due`, as a day.
    pub fn due_day(&self) -> Option<Day> {
        self.due.as_deref().and_then(Day::parse)
    }

    /// Every key that is written, in the order it is written in a new file.
    fn fields(&self) -> Vec<(String, J)> {
        let mut m: Vec<(String, J)> = Vec::new();
        fn some<T: Serialize>(m: &mut Vec<(String, J)>, key: &str, value: &Option<T>) {
            if let Some(v) = value {
                m.push((key.to_string(), to_j(v)));
            }
        }
        fn list<T: Serialize>(m: &mut Vec<(String, J)>, key: &str, items: &[T]) {
            if !items.is_empty() {
                m.push((key.to_string(), J::Arr(items.iter().map(to_j).collect())));
            }
        }
        some(&mut m, "id", &self.id);
        if !self.title.is_empty() {
            m.push(("title".to_string(), J::Str(self.title.clone())));
        }
        some(&mut m, "description", &self.description);
        some(&mut m, "parent", &self.parent);
        some(&mut m, "place", &self.place);
        some(&mut m, "state", &self.state);
        some(&mut m, "key", &self.key);
        some(&mut m, "kind", &self.kind);
        some(&mut m, "due", &self.due);
        some(&mut m, "check", &self.check);
        some(&mut m, "commit", &self.commit);
        some(&mut m, "review", &self.review);
        some(&mut m, "branch", &self.branch);
        some(&mut m, "experiment", &self.experiment);
        some(&mut m, "children", &self.children);
        if !self.ok.is_empty() {
            m.push(("ok".to_string(), to_j(&self.ok)));
        }
        some(&mut m, "fixes", &self.fixes);
        some(&mut m, "options", &self.options);
        some(&mut m, "no-code", &self.no_code);
        some(&mut m, "assigned", &self.assigned);
        list(&mut m, "skills", &self.skills);
        some(&mut m, "home", &self.home);
        list(&mut m, "docs", &self.doc_names);
        some(&mut m, "made", &self.made);
        some(&mut m, "by", &self.by);
        some(&mut m, "claim", &self.claim);
        some(&mut m, "lead", &self.lead);
        if !self.when.is_empty() {
            m.push(("when".to_string(), to_j(&self.when)));
        }
        if !self.labels.is_empty() {
            m.push(("labels".to_string(), to_j(&self.labels)));
        }
        list(&mut m, "need", &self.needs);
        if let Some(reviewers) = &self.reviewers {
            m.push((
                "reviewer".to_string(),
                J::Arr(reviewers.iter().map(to_j).collect()),
            ));
        }
        list(&mut m, "doc", &self.docs);
        list(&mut m, "touch", &self.touches);
        m
    }
}

/// What is wrong with one touch of a task that was read. The touch is kept: what is wrong with it is said once.
fn check_touch(touch: &Touch, problems: &mut Vec<String>) {
    let node = &touch.node;
    let role = touch.role.as_str();
    if touch.role == Role::Reads && !touch.found && touch.why.is_none() {
        problems.push(format!(
            "`{role} {node}` has no `why`: a read says why its node is needed, in one line"
        ));
    }
    if touch.from.is_some() && touch.role == Role::Creates {
        problems.push(format!(
            "`creates {node}` has a `from`: a node that is made here is given by nobody"
        ));
    }
}

/// What is wrong with one `[[doc]]`: it is one of a `file` in the task's folder, a `path` in the project, or a `url`.
fn check_doc(doc: &Doc, problems: &mut Vec<String>) -> bool {
    match (&doc.file, &doc.path, &doc.url) {
        (None, None, None) => problems.push(
            "a `[[doc]]` has a `file` in the task's folder, a `path` in the project, or a `url`"
                .to_string(),
        ),
        (Some(file), None, None) => {
            if let Err(e) = super::docs::check_name(file) {
                problems.push(format!("the `file` of a `[[doc]]`: {e}"));
            }
        }
        (None, Some(path), None) => {
            let slashed = path.replace('\\', "/");
            if let Err(e) = RepoPath::new(slashed.strip_suffix('/').unwrap_or(&slashed)) {
                problems.push(format!(
                    "the `path` of a `[[doc]]` is not in the project: {e}"
                ));
            }
        }
        (None, None, Some(_)) => {}
        _ => problems.push("a `[[doc]]` has one of `file`, `path` and `url`, not two".to_string()),
    }
    true
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    // ---- the examples of storage/02 §2, taken from the document itself, so that the two cannot drift apart

    const STORAGE_02: &str = include_str!("../../../../docs/29-tasks/storage/02-the-files.md");

    /// The fenced blocks of a language between two `## ` headings of storage/02.
    pub(crate) fn fences(from: &str, to: &str, language: &str) -> Vec<String> {
        let start = STORAGE_02.find(from).expect("the heading is there");
        let end = STORAGE_02[start..]
            .find(to)
            .map_or(STORAGE_02.len(), |e| start + e);
        let (mut blocks, mut current) = (Vec::new(), None::<String>);
        for line in STORAGE_02[start..end].lines() {
            match &mut current {
                None if line == format!("```{language}") => current = Some(String::new()),
                None => {}
                Some(_) if line == "```" => blocks.push(current.take().unwrap()),
                Some(block) => {
                    block.push_str(line);
                    block.push('\n');
                }
            }
        }
        blocks
    }

    fn file(text: &str) -> TaskFile {
        TaskFile::parse(text).unwrap_or_else(|e| panic!("{e}\n{text}"))
    }

    #[test]
    fn every_example_of_storage_02_section_2_parses_with_no_problem_and_prints_back_byte_for_byte()
    {
        let blocks = fences("## 2. `task.toml`", "## 3. Documents", "toml");
        assert_eq!(blocks.len(), 5, "the five examples are found");
        for text in blocks {
            let parsed = file(&text);
            assert_eq!(parsed.problems, Vec::<String>::new(), "{text}");
            assert_eq!(parsed.print(), text, "prints back as it was written");
            assert_eq!(file(&parsed.print()), parsed);
        }
    }

    #[test]
    fn the_keys_of_a_document_and_of_a_task_that_points_at_them_are_read_and_written_back() {
        let text = "title = \"Minicart\"\nhome = \"docs/29-tasks\"\ndocs = [\"storage\", \"research\"]\n\n[[doc]]\npath = \"storage/01.md\"\nname = \"storage\"\nalways = true\nwhy = \"where the store is\"\n";
        let f = file(text);
        assert_eq!(f.problems, Vec::<String>::new());
        assert_eq!(f.home.as_deref(), Some("docs/29-tasks"));
        assert_eq!(f.doc_names, vec!["storage", "research"]);
        assert_eq!(f.docs[0].name.as_deref(), Some("storage"));
        assert!(f.docs[0].always);
        assert_eq!(f.print(), text, "as it was written");
        let mut g = file(text);
        g.docs[0].always = false;
        g.docs[0].name = None;
        g.home = None;
        let after = g.print();
        assert!(
            !after.contains("always") && !after.contains("name =") && !after.contains("home"),
            "{after}"
        );
        assert!(
            after.contains("docs = [\"storage\", \"research\"]"),
            "{after}"
        );
    }

    #[test]
    fn the_leaf_of_the_first_example_is_read_into_its_fields() {
        let blocks = fences("## 2. `task.toml`", "## 3. Documents", "toml");
        let leaf = file(&blocks[0]);
        assert_eq!(leaf.id, Some(TaskId::parse("k7f3").unwrap()));
        assert_eq!(leaf.title, "");
        assert_eq!(leaf.parent, Some(TaskId::parse("k2b0").unwrap()));
        assert_eq!(leaf.place, Some(1.0));
        assert_eq!(leaf.state, Some(Stored::Doing));
        assert_eq!(leaf.check.as_deref(), Some("pytest tests/test_checkout.py"));
        assert_eq!(leaf.commit, None, "it is in a comment");
        assert_eq!(leaf.made.as_deref(), Some("2026-12-01T09:02:00Z"));
        assert_eq!(leaf.by.as_deref(), Some("you"));
        let claim = leaf.claim.as_ref().unwrap();
        assert_eq!(
            (claim.who.as_str(), claim.via.as_deref()),
            ("claude-D", Some("yared"))
        );
        assert_eq!(claim.branch.as_deref(), Some("fix-stock-leak"));
        assert_eq!(claim.since.as_deref(), Some("2026-12-01T10:40:00Z"));
        assert_eq!(claim.base.as_ref().unwrap().as_str().len(), 40);
        assert_eq!(leaf.touches.len(), 4);
        let write = leaf.write().unwrap();
        assert_eq!(
            (write.role, write.node.to_string().as_str()),
            (Role::Changes, "app/checkout.py::checkout_order")
        );
        assert_eq!(write.id.unwrap().to_string(), "0Q8V5W4T2F7KX9M3B6D1RZ4H7K");
        assert_eq!(write.seen.unwrap().to_string(), "5d20a1c47be093f2");
        assert_eq!(leaf.touches[2].from, Some(TaskId::parse("k3d8").unwrap()));
        assert!(leaf.touches[3].found);
        assert!(
            leaf.touches[3].why.is_none(),
            "a found touch needs no why, and it is not a second write"
        );
    }

    #[test]
    fn the_scope_the_documents_the_question_and_the_marks_of_the_examples_are_read() {
        let blocks = fences("## 2. `task.toml`", "## 3. Documents", "toml");
        let about = file(&blocks[1]);
        assert_eq!(about.touches[0].role, Role::About);
        assert_eq!(about.touches.len(), 1);

        let docs = file(&blocks[2]);
        assert_eq!(docs.docs.len(), 6);
        assert_eq!(docs.docs[0].file.as_deref(), Some("spec.md"));
        assert_eq!(
            (docs.docs[1].file.as_deref(), docs.docs[1].always),
            (Some("conventions.md"), true)
        );
        // a page for people, and a file that is neither `.md` nor `.html`: each is a document by its line
        assert_eq!(docs.docs[2].file.as_deref(), Some("likes-flow.html"));
        assert!(crate::tasks::docs::is_page(docs.docs[2].file.as_deref().unwrap()));
        assert_eq!(docs.docs[3].file.as_deref(), Some("scratch.txt"));
        assert!(!crate::tasks::docs::is_document("scratch.txt"));
        assert_eq!(
            docs.docs[4].path.as_deref(),
            Some("docs/payments/webhooks.md")
        );
        assert_eq!(
            docs.docs[5].url.as_deref(),
            Some("https://docs.example.com/api/webhooks")
        );

        let question = file(&blocks[3]);
        assert_eq!(question.no_code, Some(true));
        assert_eq!(question.assigned.as_deref(), Some("you"));
        assert_eq!(question.options.as_ref().map(Vec::len), Some(2));
        assert!(!question.has_write(), "a question writes nothing");

        let whole = file(&blocks[4]);
        assert_eq!(whole.kind.as_deref(), Some("bug"));
        assert_eq!(whole.assigned.as_deref(), Some("claude"));
        assert_eq!(whole.due.as_deref(), Some("2026-12-20"));
        assert_eq!(
            whole.due_day().map(|d| d.to_string()).as_deref(),
            Some("2026-12-20")
        );
        assert_eq!(whole.lead.as_ref().unwrap().model.as_deref(), Some("opus"));
        let stages: Vec<&ReviewBy> = whole
            .reviewers
            .as_ref()
            .unwrap()
            .iter()
            .map(|r| &r.by)
            .collect();
        assert_eq!(
            stages,
            [&ReviewBy::Command, &ReviewBy::Agent, &ReviewBy::You]
        );
        assert_eq!(whole.labels.get("area"), Some("checkout"));
        assert_eq!(whole.when.get("gone"), Some("you"));
        assert_eq!(whole.needs[0].task.as_str(), "k1a2");
        assert_eq!(whole.needs[0].from.as_deref(), Some("you"));
    }

    // ---- unknown keys and comments

    const WITH_EXTRAS: &str = r#"# a comment above everything
id     = "k7f3"        # the id
title  = ""
description = "one line that says what this does"
parent = "k2b0"
place  = 1.0
state  = "todo"        # not started
future = "a key a newer V-NOC wrote"
check  = "pytest -q"

# before the claim
[claim]
who      = "claude-D"
worktree = "/w"
shape    = "unknown inside a known table"

[[touch]]
role = "changes"       # the write
node = "app/a.py::f"
mood = "unknown inside a touch"

[[touch]]
role = "reads"
node = "app/b.py::g"
why  = "to see what it returns"

[future-table]
a = 1
"#;

    #[test]
    fn a_file_with_an_unknown_key_and_a_comment_keeps_both_after_one_field_is_changed() {
        let mut f = file(WITH_EXTRAS);
        assert_eq!(f.problems, Vec::<String>::new());
        assert_eq!(f.print(), WITH_EXTRAS, "unchanged: byte for byte");
        f.state = Some(Stored::Doing);
        let after = f.print();
        assert_eq!(
            after,
            WITH_EXTRAS.replace(
                "state  = \"todo\"        # not started",
                "state  = \"doing\"        # not started"
            )
        );
        // a field in a known table, and a field in a touch
        f.claim.as_mut().unwrap().branch = Some("fix".to_string());
        f.description = Some("another line that says it too".to_string());
        let after = f.print();
        for kept in [
            "# a comment above everything",
            "# the id",
            "future = \"a key a newer V-NOC wrote\"",
            "# before the claim",
            "shape    = \"unknown inside a known table\"",
            "# the write",
            "mood = \"unknown inside a touch\"",
            "[future-table]\na = 1",
        ] {
            assert!(after.contains(kept), "{kept} is kept:\n{after}");
        }
        assert!(after.contains("branch = \"fix\""), "{after}");
        assert!(
            after.contains("description = \"another line that says it too\""),
            "{after}"
        );
        let again = file(&after);
        assert_eq!(again.state, Some(Stored::Doing));
        assert_eq!(
            again.description.as_deref(),
            Some("another line that says it too")
        );
        assert_eq!(again.claim.unwrap().branch.as_deref(), Some("fix"));
    }

    #[test]
    fn a_key_taken_away_goes_and_a_touch_taken_away_goes_with_what_it_had() {
        let mut f = file(WITH_EXTRAS);
        f.check = None;
        f.claim = None;
        f.touches.remove(1);
        let after = f.print();
        assert!(!after.contains("check"), "{after}");
        assert!(!after.contains("[claim]"), "{after}");
        assert!(!after.contains("app/b.py"), "{after}");
        assert!(after.contains("future = "), "{after}");
        assert!(
            after.contains("mood = "),
            "the touch that stays keeps its unknown key:\n{after}"
        );
        assert!(after.contains("[future-table]"), "{after}");
        let again = file(&after);
        assert_eq!(
            (again.check, again.claim, again.touches.len()),
            (None, None, 1)
        );
    }

    #[test]
    fn a_touch_added_a_doc_added_and_a_need_added_are_written_as_tables_after_the_others() {
        let mut f = file(WITH_EXTRAS);
        f.touches.push(Touch::with_why(
            Role::Reads,
            "app/c.py::h",
            "what it raises when declined",
        ));
        f.docs.push(Doc {
            file: None,
            path: Some("docs/a.md".into()),
            url: None,
            why: Some("the design".into()),
            name: None,
            always: false,
        });
        f.needs.push(Need {
            task: TaskId::parse("k1a2").unwrap(),
            why: Some("legal".into()),
            from: Some("you".into()),
        });
        f.reviewers = Some(vec![]);
        f.labels = Words::of(&[("area", "checkout")]);
        f.ok = Words::of(&[("similar", "a different table")]);
        let after = f.print();
        let again = file(&after);
        assert_eq!(again.problems, Vec::<String>::new(), "{after}");
        assert_eq!(again, f, "{after}");
        assert!(after.contains("reviewer = []"), "{after}");
        assert!(
            after.contains("ok = { similar = \"a different table\" }"),
            "{after}"
        );
        assert!(after.contains("[labels]\narea = \"checkout\""), "{after}");
        assert_eq!(after.matches("[[touch]]").count(), 3);
        assert!(after.contains("future = "), "{after}");
    }

    #[test]
    fn a_new_file_is_written_key_by_key_in_the_order_of_the_examples() {
        let mut f = TaskFile::new();
        f.id = Some(TaskId::parse("k7f3").unwrap());
        f.parent = Some(TaskId::parse("k2b0").unwrap());
        f.place = Some(1.0);
        f.state = Some(Stored::Proposed);
        f.check = Some("pytest -q".into());
        f.made = Some("2026-12-01T09:02:00Z".into());
        f.by = Some("you".into());
        f.description = Some("catch every error from the charge".into());
        f.touches.push(Touch::new(
            Role::Changes,
            Address::parse("app/a.py::f").unwrap(),
        ));
        let text = f.print();
        assert_eq!(
            text,
            "id = \"k7f3\"\ndescription = \"catch every error from the charge\"\nparent = \"k2b0\"\nplace = 1.0\nstate = \"proposed\"\ncheck = \"pytest -q\"\nmade = 2026-12-01T09:02:00Z\nby = \"you\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"app/a.py::f\"\n"
        );
        assert_eq!(file(&text), f);
    }

    // ---- every field prints and parses back

    fn everything() -> TaskFile {
        let id = |s: &str| TaskId::parse(s).unwrap();
        let mut f = TaskFile::new();
        f.id = Some(id("k7f3"));
        f.title = "Add discount codes".into();
        f.parent = Some(id("k2b0"));
        f.place = Some(1.5);
        f.state = Some(Stored::Todo);
        f.key = Some("TK17a".into());
        f.kind = Some("feature".into());
        f.check = Some("pytest -q".into());
        f.commit = Some(CommitMark::Message("tasks TK1: the records".into()));
        f.experiment = Some(true);
        f.review = Some(true);
        f.branch = Some("fix-stock-leak".into());
        f.ok = Words::of(&[("similar", "a different table"), ("renamed", "a rename")]);
        f.fixes = Some(id("k9d1"));
        f.options = Some(vec!["TOML".into(), "JSON".into()]);
        f.no_code = Some(true);
        f.assigned = Some("claude".into());
        f.skills = vec!["db-migrations".into(), "python".into()];
        f.made = Some("2026-12-01T09:02:00Z".into());
        f.by = Some("claude-A via you".into());
        f.claim = Some(Claim {
            who: "claude-D".into(),
            via: Some("yared".into()),
            worktree: "/w".into(),
            branch: Some("b".into()),
            machine: Some("m".into()),
            since: Some("2026-12-01T10:40:00Z".into()),
            base: Some(Commit::parse("3fa9c1e5b2d40f6a8c0e1d3b5a7f9e2c4d6b8a0f").unwrap()),
            main: Some(Commit::parse("9b21d04c7e3a5f1b8d2c6e0a4f9b3d7c1e5a8f20").unwrap()),
        });
        f.lead = Some(Agent {
            agent: Some("claude".into()),
            model: Some("opus".into()),
        });
        f.when = Words::of(&[("gone", "you")]);
        f.labels = Words::of(&[("area", "checkout")]);
        f.needs = vec![Need {
            task: id("k1a2"),
            why: Some("legal".into()),
            from: Some("answer:f12".into()),
        }];
        f.reviewers = Some(vec![
            Reviewer {
                by: ReviewBy::Command,
                run: Some("ruff check".into()),
                agent: None,
                model: None,
            },
            Reviewer {
                by: ReviewBy::Agent,
                run: None,
                agent: Some("claude".into()),
                model: Some("opus".into()),
            },
            Reviewer {
                by: ReviewBy::You,
                run: None,
                agent: None,
                model: None,
            },
        ]);
        f.docs = vec![
            Doc {
                file: None,
                path: Some("docs/a.md".into()),
                url: None,
                why: Some("the design".into()),
                name: None,
                always: false,
            },
            Doc {
                file: None,
                path: None,
                url: Some("https://example.com/x".into()),
                why: Some("their list".into()),
                name: None,
                always: false,
            },
        ];
        let mut write = Touch::with_why(
            Role::Creates,
            "app/discounts.py::Discount",
            "the class that holds one code",
        );
        write.kind = Some(Kind::Class);
        write.id = Some(NodeId::parse("0Q8V5W4T2F7KX9M3B6D1RZ4H7K").unwrap());
        write.seen = Some(Hash::parse("5d20a1c47be093f2").unwrap());
        let mut read = Touch::with_why(Role::Reads, "app/payments.py::charge", "what it raises");
        read.from = Some(id("k3d8"));
        let about = Touch::new(
            Role::About,
            Address::parse("app/api.py::create_app").unwrap(),
        );
        let mut found = Touch::new(Role::Changes, Address::parse("app/c.py::g").unwrap());
        found.found = true;
        f.touches = vec![write, read, about, found];
        f
    }

    #[test]
    fn each_field_prints_and_parses_back() {
        let f = everything();
        let text = f.print();
        let back = file(&text);
        assert_eq!(back, f, "{text}");
        assert_eq!(back.print(), text, "and it prints the same again");
        // a file that was read and not changed prints as it was read, however it is written
        let loud = text.replace("\"k7f3\"", "'k7f3'");
        assert_eq!(file(&loud).print(), loud);
    }

    #[test]
    fn commit_true_and_a_commit_message_are_both_kept() {
        let auto = file("commit = true\n");
        assert_eq!(auto.commit, Some(CommitMark::Auto));
        assert_eq!(auto.print(), "commit = true\n");
        let said = file("commit = \"tasks TK1\"\n");
        assert_eq!(said.commit, Some(CommitMark::Message("tasks TK1".into())));
        let nothing = file("commit = false\n");
        assert_eq!(nothing.commit, None);
        assert_eq!(nothing.problems.len(), 1, "{:?}", nothing.problems);
    }

    #[test]
    fn a_place_may_be_written_as_a_whole_number_and_a_middle_is_written_with_its_point() {
        let mut f = file("place = 2\n");
        assert_eq!(f.place, Some(2.0));
        f.place = Some(1.5);
        assert_eq!(f.print(), "place = 1.5\n");
        f.place = Some(0.0);
        assert_eq!(f.print(), "place = 0.0\n");
    }

    // ---- problems

    #[test]
    fn a_text_that_is_not_toml_is_the_one_error() {
        assert!(TaskFile::parse("id = \"k7f3\"\n[[touch\n").is_err());
        assert!(TaskFile::parse("id = = 3").is_err());
        let empty = file("");
        assert_eq!(empty, TaskFile::new());
        assert_eq!(empty.print(), "");
    }

    #[test]
    fn a_touch_with_an_unknown_role_is_one_problem_and_the_other_touches_load() {
        let text = r#"id = "k7f3"

[[touch]]
role = "changes"
node = "a.py::f"

[[touch]]
role = "teleports"
node = "a.py::g"
why  = "a role this version does not know"

[[touch]]
role = "reads"
node = "a.py::h"
why  = "to see what it returns"
"#;
        let f = file(text);
        assert_eq!(f.problems.len(), 1, "{:?}", f.problems);
        assert!(
            f.problems[0].contains("[[touch]]") && f.problems[0].contains("teleports"),
            "{:?}",
            f.problems
        );
        assert_eq!(f.touches.len(), 2);
        assert_eq!(f.touches[1].node.to_string(), "a.py::h");
        // what did not load stays in the file when another touch is changed
        let mut g = f.clone();
        g.touches[1].why = Some("to see what the call returns".into());
        let after = g.print();
        assert!(after.contains("teleports"), "{after}");
        assert!(after.contains("to see what the call returns"), "{after}");
        assert_eq!(file(&after).touches.len(), 2);
        // and it stays when the touch after it is taken away
        g.touches.pop();
        assert!(g.print().contains("teleports"));
    }

    #[test]
    fn a_touch_that_is_not_an_address_or_has_a_bad_id_or_hash_is_one_problem() {
        for (what, line) in [
            ("a path with ..", "node = \"../a.py::f\""),
            ("a name with nothing", "node = \"a.py::\""),
            ("a node that is a number", "node = 3"),
            ("an id that is not one", "node = \"a.py::f\"\nid = \"nope\""),
            (
                "a hash that is not one",
                "node = \"a.py::f\"\nseen = \"abc\"",
            ),
            (
                "a from that is not an id",
                "node = \"a.py::f\"\nfrom = \"NO!\"",
            ),
            ("no node", "x = 1"),
        ] {
            let f = file(&format!(
                "[[touch]]\nrole = \"changes\"\nwhy = \"catch every error\"\n{line}\n"
            ));
            assert_eq!(f.problems.len(), 1, "{what}: {:?}", f.problems);
            assert!(f.touches.is_empty(), "{what}");
        }
    }

    fn leaf(touches: &str) -> String {
        format!("id = \"k7f3\"\n{touches}")
    }

    fn touch(role: &str, extra: &str) -> String {
        format!("\n[[touch]]\nrole = \"{role}\"\nnode = \"a.py::f\"\n{extra}")
    }

    #[test]
    fn a_read_with_no_why_is_one_problem_and_a_write_with_none_is_not() {
        // a read says why: with none it is one problem, and the touch is kept
        let f = file(&leaf(&touch("reads", "")));
        assert_eq!(f.problems.len(), 1, "{:?}", f.problems);
        assert!(f.problems[0].contains("no `why`"), "{:?}", f.problems);
        assert_eq!(
            f.touches.len(),
            1,
            "the touch is kept: what is wrong with it is said once"
        );
        let f = file(&leaf(&touch("reads", "why = \"says what it does\"\n")));
        assert_eq!(f.problems, Vec::<String>::new());
        for role in ["creates", "changes", "adds", "removes"] {
            // a write has no why: with none, nothing is wrong
            let f = file(&leaf(&touch(role, "")));
            assert_eq!(f.problems, Vec::<String>::new(), "{role}");
            // with one, nothing is looked for: it is a key of the touch like any other that is kept, and the rest loads
            let f = file(&leaf(&touch(role, "why = \"says what it does\"\n")));
            assert_eq!(f.problems, Vec::<String>::new(), "{role}");
            assert_eq!(f.touches.len(), 1, "{role}: the rest loads");
        }
        // a found touch and an about touch need none
        let f = file(&leaf(&format!(
            "{}{}",
            touch("about", ""),
            touch("changes", "found = true\n")
        )));
        assert_eq!(f.problems, Vec::<String>::new());
    }

    #[test]
    fn a_leaf_with_two_writes_is_one_problem_and_the_first_is_kept() {
        let text = leaf(&format!(
            "{}{}{}",
            touch("changes", ""),
            touch("creates", ""),
            touch("reads", "why = \"a read beside them\"\n"),
        ));
        let f = file(&text);
        assert_eq!(f.problems.len(), 1, "{:?}", f.problems);
        assert!(f.problems[0].contains("one write"), "{:?}", f.problems);
        assert_eq!(f.touches.len(), 2);
        assert_eq!(f.write().unwrap().role, Role::Changes);
        assert_eq!(f.touches[1].role, Role::Reads);
        // an `adds` and a `removes` are writes too; a found one is not counted
        let f = file(&leaf(&format!(
            "{}{}",
            touch("adds", ""),
            touch("removes", "")
        )));
        assert_eq!(f.problems.len(), 1, "{:?}", f.problems);
        // a draft's `about` touches are not writes: any number
        let f = file(&leaf(&format!(
            "{}{}",
            touch("about", ""),
            touch("about", "")
        )));
        assert_eq!(f.problems, Vec::<String>::new());
    }

    #[test]
    fn a_creates_with_a_from_is_a_problem_and_a_read_with_one_is_not() {
        let f = file(&leaf(&touch("creates", "from = \"k3d8\"\n")));
        assert_eq!(f.problems.len(), 1, "{:?}", f.problems);
        let f = file(&leaf(&touch(
            "reads",
            "why = \"to look the code up\"\nfrom = \"k3d8\"\n",
        )));
        assert_eq!(f.problems, Vec::<String>::new());
        assert_eq!(f.touches[0].from, Some(TaskId::parse("k3d8").unwrap()));
    }

    #[test]
    fn a_key_that_does_not_fit_is_one_problem_and_the_rest_of_the_file_loads() {
        let f = file(
            "id = \"k7f3\"\nstate = \"bogus\"\nplace = \"first\"\nparent = \"NO!\"\ncheck = \"pytest -q\"\nexperiment = \"yes\"\n",
        );
        assert_eq!(f.problems.len(), 4, "{:?}", f.problems);
        assert_eq!(f.check.as_deref(), Some("pytest -q"));
        assert_eq!(
            (f.state, f.place, f.parent.clone(), f.experiment),
            (None, None, None, None)
        );
        // and what did not fit is still in the file
        let mut g = f.clone();
        g.check = None;
        let after = g.print();
        assert!(
            after.contains("state = \"bogus\"") && after.contains("place = \"first\""),
            "{after}"
        );
    }

    #[test]
    fn a_doc_with_no_target_two_targets_a_path_outside_the_project_or_a_file_with_a_folder_in_its_name_is_one_problem_each()
     {
        for (what, doc) in [
            ("no file, path or url", "why = \"the design\""),
            (
                "a path and a url",
                "path = \"docs/a.md\"\nurl = \"https://x\"\nwhy = \"the design\"",
            ),
            (
                "a file and a path",
                "file = \"spec.md\"\npath = \"docs/a.md\"",
            ),
            (
                "a path outside the project",
                "path = \"../secret.md\"\nwhy = \"the design\"",
            ),
            (
                "an absolute path",
                "path = \"/etc/passwd\"\nwhy = \"the design\"",
            ),
            ("a file with a folder in its name", "file = \"../spec.md\""),
            ("a file the store keeps", "file = \"task.toml\""),
        ] {
            let f = file(&format!("[[doc]]\n{doc}\n"));
            assert_eq!(f.problems.len(), 1, "{what}: {:?}", f.problems);
        }
        // a why is for whoever wants to say it: none is no problem
        for ok in [
            "file = \"spec.md\"",
            "file = \"design.html\"\nname = \"design\"\nalways = true",
            "path = \"docs/\"",
            "path = \"docs/a.md\"",
            "url = \"https://example.com\"",
            "url = \"https://example.com\"\nwhy = \"the design\"",
        ] {
            let f = file(&format!("[[doc]]\n{ok}\n"));
            assert_eq!(f.problems, Vec::<String>::new(), "{ok}");
            assert_eq!(
                f.print(),
                format!("[[doc]]\n{ok}\n"),
                "it prints back as it was written"
            );
        }
    }

    #[test]
    fn no_code_and_assigned_are_read_and_printed_and_the_keys_that_were_are_keys_like_any_other() {
        let question = "id = \"k5q1\"\ntitle = \"the plan file: TOML or JSON\"\nno-code = true\nassigned = \"you\"\noptions = [\"TOML\", \"JSON\"]\n";
        let f = file(question);
        assert_eq!(f.problems, Vec::<String>::new());
        assert_eq!(f.no_code, Some(true));
        assert_eq!(f.assigned.as_deref(), Some("you"));
        assert_eq!(f.options.as_deref().unwrap(), ["TOML", "JSON"]);
        assert_eq!(f.print(), question);
        // `false` is a line too: a task under one that is `no-code` says it writes
        let writes = file("no-code = false\n");
        assert_eq!(writes.no_code, Some(false));
        assert_eq!(writes.print(), "no-code = false\n");
        // a line of the wrong kind is one problem and is as if it was not there
        for bad in ["no-code = \"yes\"\n", "assigned = 3\n"] {
            let f = file(bad);
            assert_eq!(f.problems.len(), 1, "{bad}: {:?}", f.problems);
            assert_eq!((f.no_code, f.assigned), (None, None), "{bad}");
        }
        // a key a task once had is a key this version does not know: no problem, no field, and the file keeps it as it keeps any other
        let gone = format!(
            "type = \"no-code\"\n{} = \"agent\"\nfor = [\"f31\"]\n[run]\nagent = \"claude\"\n",
            ["clo", "ses"].concat()
        );
        let f = file(&gone);
        assert_eq!(f.problems, Vec::<String>::new());
        assert_eq!((f.no_code, f.assigned.as_deref()), (None, None));
        assert_eq!(f.print(), gone);
        let mut g = f.clone();
        g.assigned = Some("claude".into());
        let after = g.print();
        assert!(
            after.contains("assigned = \"claude\"") && after.contains("[run]\nagent = \"claude\""),
            "{after}"
        );
    }

    #[test]
    fn reviewer_none_is_not_reviewer_empty() {
        assert_eq!(file("id = \"k7f3\"\n").reviewers, None);
        assert_eq!(file("reviewer = []\n").reviewers, Some(vec![]));
        let mut f = file("reviewer = []\n");
        f.reviewers = None;
        assert_eq!(f.print(), "");
        let mut g = file("id = \"k7f3\"\n");
        g.reviewers = Some(vec![]);
        assert_eq!(g.print(), "id = \"k7f3\"\nreviewer = []\n");
        let mut h = file("reviewer = []\n");
        h.reviewers = Some(vec![Reviewer {
            by: ReviewBy::You,
            run: None,
            agent: None,
            model: None,
        }]);
        assert_eq!(h.print(), "[[reviewer]]\nby = \"you\"\n");
    }

    #[test]
    fn crlf_files_are_read_and_kept_as_they_are() {
        let text = "id = \"k7f3\"\r\nstate = \"todo\"\r\n\r\n[[touch]]\r\nrole = \"reads\"\r\nnode = \"a.py::f\"\r\nwhy = \"to see what it returns\"\r\n";
        let f = file(text);
        assert_eq!(f.problems, Vec::<String>::new());
        assert_eq!(f.print(), text);
        let mut g = f.clone();
        g.state = Some(Stored::Doing);
        assert_eq!(g.print(), text.replace("\"todo\"", "\"doing\""));
    }

    // ---- `due`

    #[test]
    fn a_date_is_read_and_printed_back_byte_for_byte_and_set_and_taken_off() {
        let text = "id = \"k2b0\"\ndue = \"2026-12-20\"   # the release\nstate = \"todo\"\n";
        let f = file(text);
        assert_eq!(f.problems, Vec::<String>::new());
        assert_eq!(f.due.as_deref(), Some("2026-12-20"));
        assert_eq!(f.print(), text, "as it was written, with its comment");
        let mut g = f.clone();
        g.due = Some("2027-01-05".to_string());
        assert_eq!(
            g.print(),
            "id = \"k2b0\"\ndue = \"2027-01-05\"   # the release\nstate = \"todo\"\n"
        );
        g.due = None;
        assert_eq!(g.print(), "id = \"k2b0\"\nstate = \"todo\"\n");
        // a task with no date keeps no key, and a new file writes it after `kind`
        let mut h = file("kind = \"bug\"\ncheck = \"pytest\"\n");
        h.due = Some("2026-12-20".to_string());
        assert_eq!(
            h.print(),
            "kind = \"bug\"\ncheck = \"pytest\"\ndue = \"2026-12-20\"\n"
        );
    }

    #[test]
    fn a_value_that_is_not_a_day_is_a_problem_of_the_file_and_is_kept() {
        for bad in ["2026-13-01", "2026-02-30", "soon", "2026-12-20T09:00:00Z"] {
            let text = format!("id = \"k2b0\"\ndue = \"{bad}\"\n");
            let f = file(&text);
            assert_eq!(f.due, None, "{bad}");
            assert_eq!(f.problems.len(), 1, "{bad}: {:?}", f.problems);
            assert!(
                f.problems[0].contains(&format!("`due = \"{bad}\"` is not a day")),
                "{:?}",
                f.problems
            );
            assert_eq!(f.print(), text, "the file is not rewritten by reading it");
        }
        // a number is not a day either
        let f = file("due = 20261220\n");
        assert_eq!(f.due, None);
        assert_eq!(f.problems.len(), 1, "{:?}", f.problems);
        // a date TOML knows (no quotes) is a day, and stays as it was written
        let g = file("due = 2026-12-20\n");
        assert_eq!(g.problems, Vec::<String>::new());
        assert_eq!(g.due.as_deref(), Some("2026-12-20"));
        assert_eq!(g.print(), "due = 2026-12-20\n");
    }

    #[test]
    fn children_is_any_or_a_limit_with_either_side_alone_and_is_printed_as_it_was_written() {
        for (text, want) in [
            ("children = \"any\"\n", Children::Any),
            ("children = { max = 9 }\n", Children::Between { min: None, max: Some(9) }),
            ("children = { min = 3 }\n", Children::Between { min: Some(3), max: None }),
            ("children = { min = 2, max = 5 }\n", Children::between(2, 5)),
        ] {
            let f = file(text);
            assert!(f.problems.is_empty(), "{text}: {:?}", f.problems);
            assert_eq!(f.children, Some(want), "{text}");
            assert_eq!(f.print(), text, "a file nobody changed is printed back");
        }
        // a value set on a task is written inline, as `ok` is
        let mut f = file("title = \"Likes\"\n");
        f.children = Some(Children::Between { min: None, max: Some(9) });
        assert_eq!(f.print(), "title = \"Likes\"\nchildren = { max = 9 }\n");
        f.children = Some(Children::Any);
        assert_eq!(f.print(), "title = \"Likes\"\nchildren = \"any\"\n");
        // what is not a limit is one problem, and the rest loads
        for (text, said) in [
            ("children = \"many\"\n", "is not a limit"),
            ("children = {}\n", "says `min`, `max` or both"),
            ("children = { min = 6, max = 5 }\n", "`min = 6` is more than `max = 5`"),
            ("children = { least = 2 }\n", "has no key `least`"),
            ("children = -1\n", "children"),
        ] {
            let f = file(&format!("{text}check = \"pytest -q\"\n"));
            assert_eq!(f.children, None, "{text}");
            assert_eq!(f.problems.len(), 1, "{text}: {:?}", f.problems);
            assert!(f.problems[0].contains(said), "{text}: {:?}", f.problems);
            assert_eq!(f.check.as_deref(), Some("pytest -q"));
        }
        assert_eq!(Children::between(2, 5).words(), "2–5");
        assert_eq!(Children::Between { min: Some(3), max: None }.words(), "at least 3");
        assert_eq!(Children::Between { min: None, max: Some(9) }.words(), "at most 9");
        assert_eq!(Children::Any.words(), "any number");
    }
}
