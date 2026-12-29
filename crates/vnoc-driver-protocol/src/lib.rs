//! Rust types for the core ↔ driver wire. **The definition is the wire spec** (`plan_vs/07-drivers/01-driver-protocol.md`,
//! VS-D68); these types follow it and may lag it. A driver is free to use any language or transport library.
//!
//! Readers ignore fields they do not know, so every type here simply omits `deny_unknown_fields`.
//!
//! Positions are **0-based line, UTF-16 `character`**, as in LSP and VS Code.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Sent in `initialize`. A breaking change to the wire bumps it; additive changes do not.
pub const PROTOCOL_VERSION: u32 = 1;

/// Request names.
pub mod method {
    pub const OUTLINE: &str = "vnoc/outline";
    pub const PLAN_IDS: &str = "vnoc/planIds";
    pub const PLAN_FILE_ID: &str = "vnoc/planFileId";
    pub const CALL_TREE: &str = "vnoc/callTree";
    pub const EXPAND: &str = "vnoc/expand";
    pub const ENVIRONMENT_INPUTS: &str = "vnoc/environmentInputs";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    pub line: u32,
    pub character: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializeParams {
    pub protocol: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializeResult {
    pub protocol: u32,
    pub name: String,
    pub version: String,
    /// Which optional methods the driver implements (`"outline"`, `"ids.plan"`, …). Absent = false.
    #[serde(default)]
    pub capabilities: BTreeMap<String, bool>,
    /// The files this driver owns. Absent from a driver that does not say; additive, so an older driver's answer still parses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Files>,
    /// A call tree starts programs the opened folder can choose (docs/43 §4.2: `cargo` and `rustc`, which read its `.cargo/config.toml`). The core asks
    /// such a driver for no call tree in a folder that is not trusted. Absent = false; additive.
    #[serde(
        default,
        rename = "runsTools",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub runs_tools: bool,
    /// How long a call tree of this language may take, in seconds, when that is long: it loads the project first (docs/43 §4.3). The core waits the
    /// longer of this and its own 30 s; the editor asks for no tree of this language by itself. Absent from a driver that answers quickly; additive.
    #[serde(
        default,
        rename = "callTreeSeconds",
        skip_serializing_if = "Option::is_none"
    )]
    pub call_tree_seconds: Option<u32>,
}

/// Which files a driver is for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Files {
    /// file extensions without the dot (`"py"`)
    pub extensions: Vec<String>,
    /// Folder names the core's scan skips, for every language, because this driver's files are not in them (TypeScript: `"node_modules"`). One path
    /// component, compared exactly (case-sensitive), never a path or a pattern. Absent from an older driver; additive.
    #[serde(default, skip_serializing_if = "Vec::is_empty", rename = "skipDirs")]
    pub skip_dirs: Vec<String>,
}

/// Give `text` (an unsaved buffer) **or** `root` and `file` (a path the driver reads). `text` **with** `file` and `root` is "this text, of this
/// file, in this project": the buffer the editor holds, the name it has and where it lives, which a language may need to read it right
/// (TypeScript: `.tsx` and `.ts` parse differently; Rust: the edition is in the `Cargo.toml` above the file). `text` is what is read; the file on
/// disk is not. `file` is relative to `root`, with `/`. A driver that has no use for them ignores them. An older core sends no `root` with `text`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OutlineParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DefKind {
    Function,
    Class,
}

/// One def or class. `qualname` is the language's own name and **opaque to the core** (Python: `__qualname__`, with `<locals>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Def {
    pub qualname: String,
    pub name: String,
    pub kind: DefKind,
    /// the enclosing def's qualname, `""` at module level
    pub parent: String,
    #[serde(default)]
    pub parent_kind: Option<DefKind>,
    pub range: Range,
    #[serde(default)]
    pub params: Vec<String>,
    /// the ID text found in the code, as written (the core classifies it)
    #[serde(default)]
    pub id: Option<String>,
    /// a parse error inside this def's lines
    #[serde(default)]
    pub syntax_error: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntaxError {
    pub range: Range,
    pub message: String,
}

/// Defs are **flat, in source order, parents before children**.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OutlineResult {
    pub defs: Vec<Def>,
    /// the ID text found in the file's `# FileID:` comment, as written (the core classifies it)
    #[serde(default)]
    pub file_id: Option<String>,
    #[serde(default)]
    pub syntax_errors: Vec<SyntaxError>,
}

/// One ID the core wants written: **the core picks the ID, the driver picks the place**.
/// The def is named by `qualname` and which same-named definition it is (`occurrence`, 1-based), as in a location key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanId {
    pub qualname: String,
    pub occurrence: u32,
    /// the ID text to write
    pub id: String,
    /// replace an ID the def already has (the driver may refuse: protocol 1 drivers need not support it)
    #[serde(default)]
    pub replace_existing: bool,
}

/// `vnoc/planIds` (capability `ids.plan`): plan the edits that put these IDs into `text`, the editor's buffer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanIdsParams {
    pub text: String,
    /// the file the text is the buffer of, relative to the root with `/` (what a language needs to read it right: docs/30 §4.8). Absent from an older core.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// the project `file` is relative to (as `OutlineParams::root`): what a language needs to find the file's settings (docs/43 §4.5). Absent from
    /// an older core.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    /// echoed back; the editor drops a plan made for an older version of the document
    pub version: i64,
    pub ids: Vec<PlanId>,
}

/// An edit in the coordinates of the text the driver was given (all edits of one plan apply against that same text).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextEdit {
    pub range: Range,
    #[serde(rename = "newText")]
    pub new_text: String,
}

/// What was inserted for one ID. `span` is in the coordinates of the **new** text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Written {
    pub id: String,
    pub qualname: String,
    pub occurrence: u32,
    pub span: Range,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skipped {
    pub qualname: String,
    pub occurrence: u32,
    pub reason: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanIdsResult {
    pub version: i64,
    pub edits: Vec<TextEdit>,
    pub written: Vec<Written>,
    /// asked for, but no ID could go there (a syntax error inside the def, an ID already there)
    pub skipped: Vec<Skipped>,
    /// asked for, but no such def in this text
    pub unmatched: Vec<PlanId>,
    /// blake3 of the new text, lowercase hex: "this is exactly what I predicted"
    pub text_hash: String,
}

/// `vnoc/planFileId` (capability `ids.file`): plan the edit that puts a `FileID` comment at the top of `text`, the editor's buffer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanFileIdParams {
    pub text: String,
    /// the file the text is the buffer of, relative to the root with `/` (as `PlanIdsParams::file`). Absent from an older core.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// as `PlanIdsParams::root`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    /// echoed back; the editor drops a plan made for an older version of the document
    pub version: i64,
    /// the ID text to write
    pub id: String,
}

/// One edit (or none, when the file already has a `FileID`), in the coordinates of the text the driver was given.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanFileIdResult {
    pub version: i64,
    pub edits: Vec<TextEdit>,
    /// what was inserted; `span` is in the coordinates of the **new** text
    pub written: Option<Written>,
    /// why nothing was planned (the file already has a `FileID`)
    #[serde(default)]
    pub skipped: Option<String>,
    /// blake3 of the new text, lowercase hex
    pub text_hash: String,
}

/// The def a call tree starts at: named by `qualname` and which same-named definition it is (`occurrence`, 1-based), as in a location key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallEntry {
    pub qualname: String,
    pub occurrence: u32,
}

/// `vnoc/callTree` (capability `callTree`): the calls made by one function, or by a class's `__init__`. `root` is the project folder,
/// `file` the entry's file relative to it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallTreeParams {
    pub root: String,
    pub file: String,
    pub entry: CallEntry,
    /// shortens the tree only: nodes deeper than this are marked `cut`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<u32>,
    /// Nobody asked to see this tree: the core asks it to decorate what is on screen (how many calls a card has). A driver that has to load the project
    /// first answers from a project that is loaded already, else with an error that says it is not (docs/43 §4.3). Absent = false; additive, and a
    /// driver that does not know it ignores it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub background: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CallMark {
    /// the callee is already above it on this path: shown, not entered
    Recursive,
    /// its calls are not in the tree: the depth or the node budget ran out
    Cut,
    /// the analysis gave up on part of it (a limit, the deadline)
    Incomplete,
    /// the def is the engine's best guess for the one called, not a certainty (analyzer D28). Additive: a reader that does not know it drops the word.
    Likely,
}

/// The def a node stands for, named the way the outline names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallTarget {
    /// relative to `root`, `/` separators; `null` when the def is outside `root`
    pub file: Option<String>,
    pub qualname: String,
    pub occurrence: u32,
    pub kind: DefKind,
    /// the ID text as written in the docstring, without a `FunctionSchema/` / `ClassSchema/` prefix; `null` when it has none
    pub id: Option<String>,
}

/// One call site: the tree is not merged, so one node per call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallNode {
    pub target: CallTarget,
    /// where the call is written; `null` on the root
    pub call_site: Option<Range>,
    /// the file `call_site` is in: relative to `root`, `/` separators. Absent: the parent node's `target.file` (a driver from before 7.7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call_site_file: Option<String>,
    #[serde(default)]
    pub marks: Vec<CallMark>,
    #[serde(default)]
    pub children: Vec<CallNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallTreeResult {
    pub root: CallNode,
    /// Why the tree may be missing calls although it looks whole (docs/43 §4.4: a component that is not installed), a sentence each, for a person.
    /// Absent when there is nothing to say; additive.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// `vnoc/environmentInputs` (capability `environmentInputs`): the files of `root` whose change means "call trees may differ now".
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentInputsParams {
    pub root: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentInputsResult {
    /// paths and globs (`requirements*.txt`) relative to `root`, or an absolute path when the environment lives outside it. `/` separators on
    /// every OS, the absolute ones too (`C:/envs/x/pyvenv.cfg`); the core hashes what they name and never rewrites an entry
    pub files: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_initialize_result_without_files_still_parses() {
        let result: InitializeResult = serde_json::from_str(
            r#"{ "protocol": 1, "name": "python", "version": "0.3.0", "capabilities": { "outline": true } }"#,
        )
        .unwrap();
        assert_eq!(result.files, None);
        assert!(
            serde_json::to_value(&result)
                .unwrap()
                .get("files")
                .is_none(),
            "None adds no key"
        );
    }

    #[test]
    fn what_a_slow_language_says_is_optional_both_ways() {
        // a driver from before: none of the new keys, and none is added
        let old: InitializeResult =
            serde_json::from_str(r#"{ "protocol": 1, "name": "python", "version": "0" }"#).unwrap();
        assert!(!old.runs_tools);
        assert_eq!(old.call_tree_seconds, None);
        let wire = serde_json::to_value(&old).unwrap();
        assert!(wire.get("runsTools").is_none() && wire.get("callTreeSeconds").is_none());
        let new: InitializeResult = serde_json::from_str(
            r#"{ "protocol": 1, "name": "rust", "version": "0", "runsTools": true, "callTreeSeconds": 120 }"#,
        )
        .unwrap();
        assert!(new.runs_tools);
        assert_eq!(new.call_tree_seconds, Some(120));
        let asked: CallTreeParams = serde_json::from_str(
            r#"{ "root": "/p", "file": "a.rs", "entry": { "qualname": "f", "occurrence": 1 } }"#,
        )
        .unwrap();
        assert!(!asked.background);
        assert!(
            serde_json::to_value(&asked)
                .unwrap()
                .get("background")
                .is_none()
        );
        let answer: CallTreeResult = serde_json::from_str(
            r#"{ "root": { "target": { "file": null, "qualname": "f", "occurrence": 1, "kind": "function", "id": null }, "call_site": null } }"#,
        )
        .unwrap();
        assert!(answer.warnings.is_empty());
        assert!(
            serde_json::to_value(&answer)
                .unwrap()
                .get("warnings")
                .is_none()
        );
    }

    #[test]
    fn the_extensions_a_driver_owns_round_trip() {
        let text = r#"{ "protocol": 1, "name": "python", "version": "0.3.0", "files": { "extensions": ["py", "pyi"] } }"#;
        let result: InitializeResult = serde_json::from_str(text).unwrap();
        assert_eq!(
            result.files,
            Some(Files {
                extensions: vec!["py".into(), "pyi".into()],
                skip_dirs: vec![],
            })
        );
        let again: InitializeResult =
            serde_json::from_value(serde_json::to_value(&result).unwrap()).unwrap();
        assert_eq!(again.files, result.files);
    }

    #[test]
    fn a_handshake_without_skip_dirs_parses_and_one_with_it_keeps_it() {
        // an older driver: no `skipDirs`
        let old: Files = serde_json::from_str(r#"{ "extensions": ["py"] }"#).unwrap();
        assert!(old.skip_dirs.is_empty());
        // and says nothing when it has none, so an older core sees what it always saw
        assert!(
            serde_json::to_value(&old)
                .unwrap()
                .get("skipDirs")
                .is_none()
        );
        let new: InitializeResult = serde_json::from_str(
            r#"{ "protocol": 1, "name": "typescript", "version": "0", "files": { "extensions": ["ts"], "skipDirs": ["node_modules"] } }"#,
        )
        .unwrap();
        assert_eq!(new.files.as_ref().unwrap().skip_dirs, ["node_modules"]);
        let wire = serde_json::to_value(&new).unwrap();
        assert_eq!(
            wire["files"]["skipDirs"],
            serde_json::json!(["node_modules"])
        );
    }

    #[test]
    fn a_text_request_from_an_older_core_has_no_file_and_one_with_a_file_keeps_it() {
        let old_ids: PlanIdsParams =
            serde_json::from_str(r#"{ "text": "x", "version": 3, "ids": [] }"#).unwrap();
        assert_eq!(
            (old_ids.file.as_deref(), old_ids.root.as_deref()),
            (None, None)
        );
        let old_file: PlanFileIdParams =
            serde_json::from_str(r#"{ "text": "x", "version": 3, "id": "a" }"#).unwrap();
        assert_eq!(
            (old_file.file.as_deref(), old_file.root.as_deref()),
            (None, None)
        );
        // `None` adds no key, so a driver built before the field sees what it always saw
        assert!(
            serde_json::to_value(&old_ids)
                .unwrap()
                .get("file")
                .is_none()
        );
        assert!(
            serde_json::to_value(&old_file)
                .unwrap()
                .get("file")
                .is_none()
        );
        for wire in [
            serde_json::to_value(&old_ids).unwrap(),
            serde_json::to_value(&old_file).unwrap(),
        ] {
            assert!(wire.get("root").is_none(), "{wire}");
        }
        let named: PlanIdsParams = serde_json::from_str(
            r#"{ "text": "x", "file": "src/a.tsx", "version": 3, "ids": [] }"#,
        )
        .unwrap();
        assert_eq!(named.file.as_deref(), Some("src/a.tsx"));
        assert_eq!(serde_json::to_value(&named).unwrap()["file"], "src/a.tsx");
        let rooted: PlanFileIdParams = serde_json::from_str(
            r#"{ "text": "x", "file": "src/a.rs", "root": "/p", "version": 3, "id": "a" }"#,
        )
        .unwrap();
        assert_eq!(serde_json::to_value(&rooted).unwrap()["root"], "/p");
        let outline: OutlineParams =
            serde_json::from_str(r#"{ "text": "x", "file": "src/a.tsx" }"#).unwrap();
        assert_eq!((outline.text.as_deref(), outline.root), (Some("x"), None));
        assert_eq!(outline.file.as_deref(), Some("src/a.tsx"));
    }

    const TARGET: &str =
        r#"{ "file": "a.py", "qualname": "f", "occurrence": 1, "kind": "function", "id": null }"#;

    #[test]
    fn the_likely_mark_is_a_word_of_its_own() {
        assert_eq!(
            serde_json::to_string(&CallMark::Likely).unwrap(),
            "\"likely\""
        );
        assert_eq!(
            serde_json::from_str::<Vec<CallMark>>(r#"["recursive","likely"]"#).unwrap(),
            [CallMark::Recursive, CallMark::Likely]
        );
    }

    #[test]
    fn a_call_node_from_a_driver_before_7_7_has_no_site_file() {
        let node: CallNode =
            serde_json::from_str(&format!(r#"{{ "target": {TARGET}, "call_site": null }}"#))
                .unwrap();
        assert_eq!(node.call_site_file, None);
    }

    #[test]
    fn a_site_file_is_written_when_there_is_one_and_left_out_when_there_is_not() {
        let node: CallNode =
            serde_json::from_str(&format!(r#"{{ "target": {TARGET}, "call_site": null }}"#))
                .unwrap();
        assert!(
            serde_json::to_value(&node)
                .unwrap()
                .get("call_site_file")
                .is_none(),
            "None adds no key"
        );
        let named = CallNode {
            call_site_file: Some("pkg/base.py".to_string()),
            ..node
        };
        assert_eq!(
            serde_json::to_value(&named).unwrap()["call_site_file"],
            "pkg/base.py"
        );
    }
}
