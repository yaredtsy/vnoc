//! Plans written as tables, for the tests of TK3 (`docs/29-tasks/build/01-order.md` §4, *for task tests*): a builder of `(id, task.toml)` rows. No disk.
//!
//! A touch is written with the words it was given: for a read they are its `why`; for the write of a task they are the
//! task's `description` (a write has no why, `build/06` FR1), put at the top of the file.

use super::id::TaskId;
use std::sync::Arc;

use super::plan::{Plan, fold_with};
use super::task::TaskFile;

/// One touch, as the file writes it.
pub struct T {
    role: &'static str,
    node: String,
    kind: Option<&'static str>,
    why: String,
    from: Option<TaskId>,
}

impl T {
    fn new(role: &'static str, node: &str, kind: Option<&'static str>, why: &str) -> T {
        T {
            role,
            node: node.to_string(),
            kind,
            why: why.to_string(),
            from: None,
        }
    }

    /// `+`: creates a function
    pub fn creates(node: &str, why: &str) -> T {
        T::new("creates", node, Some("function"), why)
    }
    pub fn creates_class(node: &str, why: &str) -> T {
        T::new("creates", node, Some("class"), why)
    }
    pub fn creates_file(node: &str, why: &str) -> T {
        T::new("creates", node, Some("file"), why)
    }
    pub fn creates_folder(node: &str, why: &str) -> T {
        T::new("creates", node, Some("folder"), why)
    }
    /// `✎`
    pub fn changes(node: &str, why: &str) -> T {
        T::new("changes", node, None, why)
    }
    /// `⊕`
    pub fn adds(node: &str, why: &str) -> T {
        T::new("adds", node, None, why)
    }
    /// `−`
    pub fn removes(node: &str, why: &str) -> T {
        T::new("removes", node, None, why)
    }
    /// `·`
    pub fn reads(node: &str, why: &str) -> T {
        T::new("reads", node, None, why)
    }
    /// a node a draft is about
    pub fn about(node: &str, why: &str) -> T {
        T::new("about", node, None, why)
    }
    /// the task that gives what is read, until a leaf creates it
    pub fn from(mut self, task: &TaskId) -> T {
        self.from = Some(task.clone());
        self
    }

    fn is_write(&self) -> bool {
        matches!(self.role, "creates" | "changes" | "adds" | "removes")
    }

    fn text(&self) -> String {
        let mut s = format!(
            "\n[[touch]]\nrole = \"{}\"\nnode = \"{}\"\n",
            self.role, self.node
        );
        if let Some(kind) = self.kind {
            s += &format!("kind = \"{kind}\"\n");
        }
        if !self.is_write() {
            s += &format!("why = \"{}\"\n", self.why);
        }
        if let Some(from) = &self.from {
            s += &format!("from = \"{from}\"\n");
        }
        s
    }
}

/// The rows of a plan, in the order they were made; the place of a task is that order, unless one is given.
#[derive(Default)]
pub struct Rows {
    files: Vec<(TaskId, String)>,
    made: u32,
}

impl Rows {
    pub fn new() -> Rows {
        Rows::default()
    }

    fn next_id(&mut self) -> TaskId {
        self.made += 1;
        // `a001`, `a002`, … : four characters that are an id
        TaskId::parse(&format!("a{:03}", self.made)).expect("an id")
    }

    /// Any task, with its keys as TOML.
    pub fn raw(
        &mut self,
        parent: Option<&TaskId>,
        place: Option<f64>,
        rest: &str,
        touches: &[T],
    ) -> TaskId {
        let id = self.next_id();
        let parent = parent
            .map(|p| format!("parent = \"{p}\"\n"))
            .unwrap_or_default();
        let place = place.unwrap_or(f64::from(self.made));
        // the words of the task's write are its description, unless the file says its own
        let description = match touches.iter().find(|t| t.is_write()) {
            Some(write) if !rest.contains("description = ") => {
                format!("description = \"{}\"\n", write.why.replace('"', "\\\""))
            }
            _ => String::new(),
        };
        let mut text = format!("{parent}place = {place:?}\n{description}{rest}\n");
        for t in touches {
            text += &t.text();
        }
        self.files.push((id.clone(), text));
        id
    }

    /// A top task.
    pub fn top(&mut self, title: &str) -> TaskId {
        self.raw(None, None, &format!("title = \"{title}\"\n"), &[])
    }

    /// A task that is split further, and proposed: what an agent's plan makes of the tasks that have tasks under them.
    pub fn proposed(&mut self, parent: &TaskId, title: &str) -> TaskId {
        self.raw(
            Some(parent),
            None,
            &format!("title = \"{title}\"\nstate = \"proposed\"\n"),
            &[],
        )
    }

    /// A task that is split further.
    pub fn group(&mut self, parent: &TaskId, title: &str) -> TaskId {
        self.raw(Some(parent), None, &format!("title = \"{title}\"\n"), &[])
    }

    /// A leaf in the state `state`, with its touches (the first write is its own).
    pub fn leaf(&mut self, parent: &TaskId, state: &str, touches: &[T]) -> TaskId {
        self.raw(
            Some(parent),
            None,
            &format!("state = \"{state}\"\n"),
            touches,
        )
    }

    /// A leaf with more keys.
    pub fn leaf_with(&mut self, parent: &TaskId, state: &str, rest: &str, touches: &[T]) -> TaskId {
        self.raw(
            Some(parent),
            None,
            &format!("state = \"{state}\"\n{rest}"),
            touches,
        )
    }

    /// A draft: words and no write.
    pub fn draft(&mut self, parent: &TaskId, title: &str) -> TaskId {
        self.raw(
            Some(parent),
            None,
            &format!("title = \"{title}\"\nstate = \"draft\"\n"),
            &[],
        )
    }

    /// A leaf that is a question, with a key (`A9`) in place of its number.
    pub fn question(&mut self, parent: &TaskId, key: &str, state: &str) -> TaskId {
        self.raw(
            Some(parent),
            None,
            &format!(
                "title = \"which store?\"\nno-code = true\nassigned = \"you\"\nkey = \"{key}\"\nstate = \"{state}\"\noptions = [\"a dictionary\", \"a file\"]\n"
            ),
            &[],
        )
    }

    /// Appends text to a task's file (a `[[need]]`, a key).
    pub fn also(&mut self, id: &TaskId, text: &str) {
        let (_, file) = self
            .files
            .iter_mut()
            .find(|(i, _)| i == id)
            .expect("a task of the rows");
        file.push('\n');
        file.push_str(text);
        file.push('\n');
    }

    /// Gives a task already in the rows a date (`due = "2026-12-20"`), at the top of its file, before any table.
    pub fn due(&mut self, id: &TaskId, day: &str) {
        let (_, file) = self
            .files
            .iter_mut()
            .find(|(i, _)| i == id)
            .expect("a task of the rows");
        file.insert_str(0, &format!("due = \"{day}\"\n"));
    }

    /// Sets the stored state of a task already in the rows.
    pub fn restate(&mut self, id: &TaskId, state: &str) {
        let (_, file) = self
            .files
            .iter_mut()
            .find(|(i, _)| i == id)
            .expect("a task of the rows");
        let lines: Vec<String> = file
            .lines()
            .map(|l| {
                if l.starts_with("state = ") {
                    format!("state = \"{state}\"")
                } else {
                    l.to_string()
                }
            })
            .collect();
        *file = lines.join("\n") + "\n";
    }

    /// A typed need: `id` needs `on`.
    pub fn needs(&mut self, id: &TaskId, on: &TaskId) {
        self.also(id, &format!("[[need]]\ntask = \"{on}\"\nwhy = \"by hand\""));
    }

    /// The plan, in a project that has these kinds (`.vnoc/vnoc.toml`).
    pub fn plan_with(&self, kinds: super::kinds::Kinds) -> Plan {
        self.build(Arc::new(kinds))
    }

    /// The plan, in a project that has these kinds and these files of settings.
    pub fn plan_in(&self, kinds: super::kinds::Kinds, settings: super::when::Settings) -> Plan {
        self.build(Arc::new(kinds)).with_settings(Arc::new(settings))
    }

    pub fn plan(&self) -> Plan {
        self.build(Arc::new(super::kinds::Kinds::none()))
    }

    fn build(&self, kinds: Arc<super::kinds::Kinds>) -> Plan {
        fold_with(
            self.files
                .iter()
                .map(|(id, text)| {
                    (
                        id.clone(),
                        TaskFile::parse(text).unwrap_or_else(|e| panic!("{id}: {e}\n{text}")),
                    )
                })
                .collect(),
            kinds,
        )
    }
}

/// The task that has this number in the plan (`1.2`).
pub fn n(plan: &Plan, number: &str) -> TaskId {
    plan.depth_first()
        .into_iter()
        .find(|t| plan.number(t) == Some(number))
        .unwrap_or_else(|| panic!("no task numbered {number}"))
}
