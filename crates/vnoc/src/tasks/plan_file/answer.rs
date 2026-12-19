//! What `plan` answers (`agents/02` §4, *the answer*): for every task its id, its number, the ghosts it makes, the needs computed, `similar` to answer,
//! in how many other nodes a changed or removed node is named, the widest ripples on top, **new folders and files**, what each leaf is told, and the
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
    /// a leaf the core appended for a new file or folder
    pub appended: bool,
    /// the ghosts it makes: the addresses it creates
    pub ghosts: Vec<String>,
    pub needs: Vec<NeedLine>,
    /// `similar` to answer, and what was answered
    pub similar: Vec<String>,
    /// in how many other nodes the node it changes or removes is named, and how many the ripples list
    pub named_in: Option<NamedIn>,
    /// what was answered in advance (`ok`), kept on the task
    pub answered: Vec<String>,
    /// a ripple node with no tie that was answered, with the line kept on the node
    pub untied: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NamedIn {
    pub node: String,
    pub others: usize,
    pub ripple: usize,
    /// the words searched, when a ripple says them (`names`); empty: the node's own name
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<String>,
}

/// One ripple, for the *widest ripples* on top.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Widest {
    pub number: Option<String>,
    pub mode: String,
    pub count: usize,
    pub why: String,
    /// `callers 9 · tests 2 · lists 1`
    pub groups: Vec<(String, usize)>,
    /// answered with `wide-ripple`
    pub answered: Option<String>,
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
    /// the core appended the leaf, and its line is made up until someone gives it a real one
    pub appended: bool,
    /// the leaves that wait for it
    pub waiting: Vec<String>,
}

/// What a leaf is told of the rules and skills its nodes bring.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToldLeaf {
    pub number: Option<String>,
    pub id: String,
    /// `Layout (blog)` · `Stores (blog/store)`
    pub rules: Vec<String>,
    pub skills: Vec<String>,
    pub lines: usize,
    /// more lines of rules than a brief prints: past the limit each source is one line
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
    pub widest: Vec<Widest>,
    pub new_files: Vec<NewNode>,
    /// the steps the core made, which have no commit point (the core never places one)
    pub steps_without_commit: Vec<String>,
    /// a leaf another unit waits for that has no commit point of its own
    pub waited_for: Vec<String>,
    pub told: Vec<ToldLeaf>,
    /// a folder that has no rule note beside one that has
    pub unnamed_folders: Vec<String>,
    pub difference: Vec<DiffRow>,
    /// the nodes of a draft's scope that nothing writes, a write outside it, a draft with no scope
    pub scope: Vec<String>,
    /// what else is said, one line each (a ghost of another unit, …)
    pub notices: Vec<String>,
    /// the nodes the split was expected to give, and how each was answered
    pub expected: Vec<String>,
}
