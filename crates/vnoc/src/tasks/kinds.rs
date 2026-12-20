//! The kinds (`docs/29-tasks/model/00-one-rule.md` §7, *A kind*; `build/06` FR6): a word on a task, and a table in the project's settings that says what the word brings.
//!
//! **The core has no kind of its own.** Every kind is read from `[tasks.kind.<name>]` in `.vnoc/vnoc.toml`, the default ones too: a kind that was edited or removed in
//! the file is edited or removed, with nothing behind it. What is in this file is the one place that knows the seven V-NOC starts a project with, as the text `vnoc init`
//! and `vnoc task kinds --defaults` write into that file ([`DEFAULTS`]): [`defaults`] reads them for the tests and for no walk.
//!
//! A kind has an `icon` (a codicon's name), a `description` (for whoever picks it) and an `instruction` (printed in the brief of the task and of everything under it); every other
//! key of the table is a line a task may have (`review`, `reviewer`, `experiment`, `no-code`, `assigned`, `children`, `check`, `commit`, `[when]`): the walk reads
//! `kind = "spike"` on a task as if those lines were written on that task, under the task's own (`tasks::told`). A word with no table is kept: it brings nothing and has a plain icon.

use std::path::Path;

use toml_edit::DocumentMut;

use super::task::TaskFile;

/// Where the kinds are read from, as it is said to a person.
pub const FILE: &str = ".vnoc/vnoc.toml";

/// The icon a kind with no `icon`, and a word with no table, is drawn with (a codicon's name).
pub const PLAIN_ICON: &str = "circle-outline";

/// The keys of a kind's table that are the kind's own and not a line of a task.
const OWN: [&str; 3] = ["icon", "description", "instruction"];

/// One kind: what its table says.
#[derive(Debug, Clone, PartialEq)]
pub struct KindDef {
    pub name: String,
    /// a codicon's name
    pub icon: Option<String>,
    /// for whoever picks it
    pub description: Option<String>,
    /// printed in the brief of a task of this kind and of everything under it
    pub instruction: Option<String>,
    /// the other keys of the table, read as the lines of a task
    pub lines: TaskFile,
}

impl KindDef {
    /// The icon it is drawn with: its own, else the plain one.
    pub fn icon(&self) -> &str {
        self.icon.as_deref().unwrap_or(PLAIN_ICON)
    }
}

/// The kinds of a project, in the order of its file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kinds {
    defs: Vec<KindDef>,
    /// what was wrong in the file's `[tasks.kind]`, one line each; the rest of it was read
    pub problems: Vec<String>,
}

impl Kinds {
    /// No kinds at all: a project whose `vnoc.toml` has none, and a plan made with no project.
    pub fn none() -> Kinds {
        Kinds::default()
    }

    /// The kinds a `vnoc.toml` holds. A text that is not TOML has none, and says so in `problems`.
    pub fn parse(text: &str) -> Kinds {
        let mut kinds = Kinds::default();
        let doc: DocumentMut = match text.parse() {
            Ok(doc) => doc,
            Err(e) => {
                kinds
                    .problems
                    .push(format!("{FILE} is not valid, so it has no kinds: {e}"));
                return kinds;
            }
        };
        let Some(table) = doc
            .get("tasks")
            .and_then(|t| t.get("kind"))
            .and_then(|k| k.as_table_like())
        else {
            return kinds;
        };
        for (name, item) in table.iter() {
            let Some(own) = item.as_table_like() else {
                kinds
                    .problems
                    .push(format!("`[tasks.kind.{name}]` is not a table"));
                continue;
            };
            let text_of = |key: &str| -> Option<String> {
                own.get(key)
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            };
            let mut rest = DocumentMut::new();
            for (key, value) in own.iter() {
                if !OWN.contains(&key) {
                    rest.insert(key, value.clone());
                }
            }
            let lines = match TaskFile::parse(&rest.to_string()) {
                Ok(lines) => lines,
                Err(e) => {
                    kinds
                        .problems
                        .push(format!("`[tasks.kind.{name}]` is left out: {e}"));
                    continue;
                }
            };
            for problem in &lines.problems {
                kinds
                    .problems
                    .push(format!("`[tasks.kind.{name}]`: {problem}"));
            }
            kinds.defs.push(KindDef {
                name: name.to_string(),
                icon: text_of("icon"),
                description: text_of("description"),
                instruction: text_of("instruction"),
                lines,
            });
        }
        kinds
    }

    /// The kinds of the project whose git root this is: its `.vnoc/vnoc.toml`, or none when there is no such file.
    pub fn read(git_root: &Path) -> Kinds {
        match std::fs::read_to_string(git_root.join(FILE)) {
            Ok(text) => Kinds::parse(&text),
            Err(_) => Kinds::none(),
        }
    }

    /// The kind with this name.
    pub fn get(&self, name: &str) -> Option<&KindDef> {
        self.defs.iter().find(|k| k.name == name)
    }

    /// Every kind, in the order of the file.
    pub fn all(&self) -> &[KindDef] {
        &self.defs
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// The icon a word is drawn with: its table's, else the plain one (a word with no table, and a task with no kind: `None` for no kind).
    pub fn icon_of(&self, word: &str) -> &str {
        self.get(word).map_or(PLAIN_ICON, KindDef::icon)
    }
}

/// What `vnoc init` writes above the kinds.
pub const HEADER: &str =
    "# the kinds this project uses: yours to edit, remove, or add to (docs: vnoc guide task)\n";

/// The seven kinds V-NOC starts a project with, each as the table that is written into `vnoc.toml` (`model/00` §7). The icons are VS Code's codicon names.
pub const DEFAULTS: [(&str, &str); 7] = [
    (
        "feature",
        r#"[tasks.kind.feature]
icon        = "sparkle"
description = "something new people can use"
review      = true
"#,
    ),
    (
        "bug",
        r#"[tasks.kind.bug]
icon        = "bug"
description = "something is wrong, and is put right"
instruction = "Write the failing test first. Say in your finish note what caused it."
review      = true
"#,
    ),
    (
        "spike",
        r#"[tasks.kind.spike]
icon        = "beaker"
description = "an experiment: find out whether something works"
instruction = "Answer the question in your finish note. The code may be thrown away."
experiment  = true
reviewer    = []
"#,
    ),
    (
        "question",
        r#"[tasks.kind.question]
icon        = "question"
description = "something to decide"
instruction = "Pick one of the options, and say why."
no-code     = true
assigned    = "you"
"#,
    ),
    (
        "research",
        r#"[tasks.kind.research]
icon        = "search"
description = "something to find out before building"
instruction = "Put the answer first in your finish note, then how you know."
no-code     = true
"#,
    ),
    (
        "by-hand",
        r#"[tasks.kind.by-hand]
icon        = "person"
description = "something a person does: a trial, a release"
instruction = "Say in one line what you did."
no-code     = true
assigned    = "you"
"#,
    ),
    (
        "list",
        r#"[tasks.kind.list]
icon        = "list-unordered"
description = "a plain list: update all callers, a backlog"
children    = "any"
"#,
    ),
];

/// The text to put at the end of a `vnoc.toml` for the seven (or for those of them in `names`), each table after a blank line, with the header above the first when
/// `header` says the file has no kinds yet.
pub fn defaults_text(names: &[&str], header: bool) -> String {
    let mut text = String::new();
    if header {
        text.push_str(HEADER);
    }
    for (_, table) in DEFAULTS.iter().filter(|(n, _)| names.contains(n)) {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(table);
    }
    text
}

/// The seven, read as a file holds them. For the tests, and for no walk: a project's kinds are what its file says (`Kinds::read`).
pub fn defaults() -> Kinds {
    let all: Vec<&str> = DEFAULTS.iter().map(|(n, _)| *n).collect();
    Kinds::parse(&defaults_text(&all, true))
}

/// What to add to a `vnoc.toml`'s text so that it has the seven: all of them when it has no kinds, else those of the seven it does not have. `None` when it has them all.
pub fn missing_from(text: &str) -> Option<String> {
    let have = Kinds::parse(text);
    let names: Vec<&str> = DEFAULTS
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| have.get(n).is_none())
        .collect();
    if names.is_empty() {
        return None;
    }
    let mut add = String::new();
    if !text.is_empty() && !text.ends_with('\n') {
        add.push('\n');
    }
    if !text.is_empty() {
        add.push('\n');
    }
    add.push_str(&defaults_text(&names, have.is_empty()));
    Some(add)
}

/// Writes the seven into the `vnoc.toml` of the project whose git root this is, at the end of the file: all of them when it has no kinds, else (`only_when_none`
/// false) those it does not have. The names that were written; none when there was nothing to write. A file that does not exist is not made here, and one that is
/// not TOML is not touched. Writing into the repository is a person's act (`model/00` §7): no plan, and no read, ever comes here.
pub fn write_defaults(git_root: &Path, only_when_none: bool) -> Result<Vec<String>, String> {
    let file = git_root.join(FILE);
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{FILE} cannot be read: {e}"))?;
    let have = Kinds::parse(&text);
    if let Some(problem) = have.problems.first().filter(|_| have.is_empty()) {
        return Err(problem.clone());
    }
    if only_when_none && !have.is_empty() {
        return Ok(Vec::new());
    }
    let Some(add) = missing_from(&text) else {
        return Ok(Vec::new());
    };
    let names: Vec<String> = DEFAULTS
        .iter()
        .map(|(n, _)| (*n).to_string())
        .filter(|n| have.get(n).is_none())
        .collect();
    crate::userdata::atomic::write_atomic(&file, format!("{text}{add}").as_bytes())
        .map_err(|e| format!("{FILE} cannot be written: {e}"))?;
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seven_are_read_from_the_text_that_is_written_and_each_has_its_lines() {
        let kinds = defaults();
        assert_eq!(kinds.problems, Vec::<String>::new());
        let names: Vec<&str> = kinds.all().iter().map(|k| k.name.as_str()).collect();
        assert_eq!(
            names,
            ["feature", "bug", "spike", "question", "research", "by-hand", "list"]
        );
        let spike = kinds.get("spike").unwrap();
        assert_eq!(spike.icon(), "beaker");
        assert_eq!(spike.lines.experiment, Some(true));
        assert_eq!(spike.lines.reviewers, Some(vec![]));
        let question = kinds.get("question").unwrap();
        assert_eq!(question.lines.no_code, Some(true));
        assert_eq!(question.lines.assigned.as_deref(), Some("you"));
        assert_eq!(
            kinds.get("research").unwrap().lines.assigned,
            None,
            "research is no-code and assigned to nobody"
        );
        assert_eq!(kinds.get("bug").unwrap().instruction.as_deref(), Some("Write the failing test first. Say in your finish note what caused it."));
    }

    #[test]
    fn a_word_with_no_table_has_the_plain_icon_and_a_project_with_none_has_no_kinds() {
        let kinds = defaults();
        assert_eq!(kinds.icon_of("refactor"), PLAIN_ICON);
        assert_eq!(kinds.icon_of("bug"), "bug");
        assert!(Kinds::parse("format = 1\n").is_empty());
        assert!(Kinds::none().is_empty());
    }

    #[test]
    fn a_kind_of_the_projects_own_is_read_with_its_icon_and_its_instruction() {
        let kinds = Kinds::parse(
            "format = 1\n\n[tasks.kind.spec]\nicon = \"book\"\ndescription = \"a written spec\"\ninstruction = \"Write it before the code.\"\n",
        );
        let spec = kinds.get("spec").unwrap();
        assert_eq!(spec.icon(), "book");
        assert_eq!(spec.instruction.as_deref(), Some("Write it before the code."));
    }

    #[test]
    fn what_is_missing_is_the_whole_seven_with_the_header_or_only_the_ones_the_file_does_not_have() {
        let all = missing_from("format = 1\n").expect("all seven");
        assert!(all.starts_with("\n# the kinds this project uses"), "{all}");
        assert_eq!(Kinds::parse(&format!("format = 1\n{all}")).all().len(), 7);
        // nothing is missing from a file that has them
        let full = format!("format = 1\n{all}");
        assert_eq!(missing_from(&full), None);
        // a file with `bug` only is given the other six, with no second header
        let some = "format = 1\n\n[tasks.kind.bug]\nicon = \"bug\"\n";
        let add = missing_from(some).expect("six");
        assert!(!add.contains("# the kinds"), "{add}");
        assert!(!add.contains("[tasks.kind.bug]"), "{add}");
        let kinds = Kinds::parse(&format!("{some}{add}"));
        assert_eq!(kinds.all().len(), 7);
        assert_eq!(kinds.get("bug").unwrap().icon.as_deref(), Some("bug"), "the file's own is not touched");
    }

    #[test]
    fn a_text_that_is_not_toml_has_no_kinds_and_says_so() {
        let kinds = Kinds::parse("format = [");
        assert!(kinds.is_empty());
        assert_eq!(kinds.problems.len(), 1, "{:?}", kinds.problems);
    }
}
