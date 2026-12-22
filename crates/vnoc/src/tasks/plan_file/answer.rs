//! What `plan` answers (`agents/02` §4, *the answer*): for every task its id, its number, the ghosts it makes, the needs computed, `similar` to answer,
//! in how many other nodes a changed or removed node is named, **new folders and files**, what each leaf is told, and the
//! difference against what a `--replace` swaps. A value that serializes to the JSON shape; the text is made from it in `cli/task/plan.rs`.

use serde::Serialize;

/// A need, said: the task it waits for, and the nodes it is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NeedLine {
    pub on: String,
    pub number: Option<String>,
    pub nodes: Vec<String>,
}

/// One task of the plan that was written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnswerTask {
    pub id: String,
    /// the file's own key
    pub key: Option<String>,
    pub number: Option<String>,
    /// its words: the title, or what it writes
    pub line: String,
    pub state: String,
    /// the ghosts it makes: the addresses it creates
    pub ghosts: Vec<String>,
    pub needs: Vec<NeedLine>,
    /// `similar` to answer, and what was answered
    pub similar: Vec<String>,
    /// in how many other nodes the node it changes or removes is named, and how many of them a leaf of the plan writes
    pub named_in: Option<NamedIn>,
    /// what was answered in advance (`ok`), kept on the task
    pub answered: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NamedIn {
    pub node: String,
    pub others: usize,
    /// how many of them are written by a leaf of the plan
    pub changed: usize,
}

/// A node of NEW FOLDERS AND FILES.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NewNode {
    /// how deep it is in the new tree
    pub depth: usize,
    pub address: String,
    pub kind: String,
    /// its line: the creating leaf's description
    pub line: Option<String>,
    /// the leaf that creates it, with its number
    pub made_by: Option<String>,
    /// no leaf creates it: the first leaf that writes into it makes it (`model/02` §2)
    pub no_task: bool,
    /// when no leaf creates it: the leaves that write into it, in the order of the plan
    pub writers: Vec<String>,
    /// when a leaf creates it: the leaves that wait for it
    pub waiting: Vec<String>,
}

/// A parent outside its limit of children: `wide` or `single` (`model/00` §2, `model/05` §2). Said, and never refused; `ok = { wide = "<why>" }` on the parent answers it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutsideLine {
    pub id: String,
    pub number: Option<String>,
    pub title: String,
    /// `wide` · `single`
    pub situation: String,
    /// the tasks under it that are not dropped: a draft counts
    pub count: usize,
    /// the limit in words: `2–5`
    pub limit: String,
    /// where the limit is from, in words: `built in`, `.vnoc/vnoc.toml`, `the task`, `kind backlog`, `from 1 Add likes`
    pub from: String,
    /// *7 children under Miniblog: group them*
    pub says: String,
    /// what the parent answered in advance (`ok`)
    pub answered: Option<String>,
}

/// What a leaf is told of the rules and skills its nodes bring.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToldLeaf {
    pub number: Option<String>,
    pub id: String,
    /// `Layout (blog)` · `Stores (blog/store)`
    pub rules: Vec<String>,
    /// the documents it is told in full: its own files and the ones marked `always` above it: `rules.md of Miniblog`
    pub documents: Vec<String>,
    pub skills: Vec<String>,
    /// the lines of the rule notes
    pub lines: usize,
    /// the lines of the documents
    pub document_lines: usize,
    /// more lines of rules, or of documents, than a brief prints: past the limit each source is one line
    pub over_the_limit: bool,
}

/// One row of the difference a `--replace` makes, node by node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiffRow {
    /// `=` the same node · `+` new · `-` gone · `kept`
    pub mark: String,
    pub node: String,
    pub number: Option<String>,
    pub note: Option<String>,
}

/// The same plan sent twice: what is already there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Already {
    pub id: String,
    pub title: String,
    pub tasks: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct Answer {
    /// nothing was written
    pub dry_run: bool,
    pub tasks: Vec<AnswerTask>,
    pub new_files: Vec<NewNode>,
    /// a leaf another task waits for that has no commit point of its own
    pub waited_for: Vec<String>,
    pub told: Vec<ToldLeaf>,
    /// a folder that has no rule note beside one that has
    pub unnamed_folders: Vec<String>,
    pub difference: Vec<DiffRow>,
    /// the nodes of a draft's scope that nothing writes, a write outside it, a draft with no scope
    pub scope: Vec<String>,
    /// the parents this plan touches that are outside their limit of children, each said once
    pub outside: Vec<OutsideLine>,
    /// what else is said, one line each (a ghost of another task, …)
    pub notices: Vec<String>,
    /// the nodes the split was expected to give, and how each was answered
    pub expected: Vec<String>,
    /// what an agent's `edit` proposed and did not make, each word with what it says now: it waits for your yes
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub proposed: Vec<String>,
    /// the flags of that same `edit` that were made at once
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub made: Vec<String>,
}
