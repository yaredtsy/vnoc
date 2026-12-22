//! Editor ↔ core messages (plan_vs/06-core/02-editor-protocol.md). LSP-framed JSON-RPC; every method is a custom `vnoc/*` message.

use async_lsp::lsp_types::notification::Notification;
use async_lsp::lsp_types::request::Request;
use serde::{Deserialize, Serialize};
use vnoc_driver_protocol::{CallMark, DefKind, Range};

use crate::index::{Kind, Node};
use crate::userdata::DocFormat;

/// `vnoc/ping`: is the core alive, which one is it.
///
/// It takes no parameters, and clients send that three ways: absent, `null`, and `[]` (vscode-languageclient sends `[]`). So the
/// params type is "anything" and is ignored: a request that takes nothing must not fail on how a client says so.
pub enum Ping {}

#[derive(Debug, Serialize, Deserialize)]
pub struct PingResult {
    pub pong: bool,
    pub pid: u32,
    pub version: String,
}

impl Request for Ping {
    type Params = serde_json::Value;
    type Result = PingResult;
    const METHOD: &'static str = "vnoc/ping";
}

/// `vnoc/languages`: every language driver the core was given, and what each said about itself (docs/23 §5). Answers once the drivers have answered
/// their handshakes (the first build starts them all). Takes no parameters (see `Ping`). The editor builds its file watcher and its menus from this and
/// names no language itself.
pub enum Languages {}

#[derive(Debug, Serialize, Deserialize)]
pub struct LanguageInfo {
    /// the driver's own name (`"python"`); for one that never answered, the name of its file without `vnoc-driver-`
    pub name: String,
    pub version: String,
    /// where the driver is
    pub path: String,
    /// the file extensions it claimed, without the dot (`"py"`)
    pub extensions: Vec<String>,
    /// the folder names it asks the scan to skip (`"node_modules"`): one path component, case-sensitive. The editor's watcher ignores events under them.
    #[serde(default, skip_serializing_if = "Vec::is_empty", rename = "skipDirs")]
    pub skip_dirs: Vec<String>,
    /// which optional methods it has (`"callTree"`, …)
    pub capabilities: std::collections::BTreeMap<String, bool>,
    /// `running`, or `failed` (it did not start, or it stopped: `error` says why; it is started again by the next request for one of its files)
    pub state: LanguageState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// why part of what it said is not used (an extension an earlier driver, by name, owns)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LanguageState {
    Running,
    Failed,
}

impl Request for Languages {
    type Params = serde_json::Value;
    type Result = Vec<LanguageInfo>;
    const METHOD: &'static str = "vnoc/languages";
}

/// `vnoc/structure`: the folders, files, classes and functions under the opened folder (the one named in `initializationOptions.root`).
/// Answers once the first build is done. Takes no parameters (see `Ping`).
pub enum Structure {}

#[derive(Debug, Serialize, Deserialize)]
pub struct FailedFile {
    pub path: String,
    pub error: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Stats {
    pub folders: usize,
    pub files: usize,
    pub classes: usize,
    pub functions: usize,
}

/// A documented node nothing in the code matches any more: shown under Needs Attention. The anchor is as `node.toml` says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingNode {
    /// the permanent ID
    pub id: String,
    /// `function`, `class`, `file`, `folder`, a value a newer V-NOC wrote, or `null` when `node.toml` does not say
    pub kind: Option<String>,
    pub path: String,
    pub qualname: String,
    /// how many docs are attached
    pub docs: usize,
}

/// A documented node whose `ID:` line was lost: `node.toml` says the ID is in the code, and the code has none, so the node was found only by its name
/// and path. Writing the ID back (`vnoc.writeId` with `key`) makes the doc follow the code again. Not a problem of the files and not Missing: the
/// node is in the tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LostMarker {
    /// the permanent ID
    pub id: String,
    /// the node's id in the tree, which `vnoc/writeId` takes: `path::qualname[#n]` for a def, the path for a file or a folder
    pub key: String,
    pub kind: Kind,
    /// as `node.toml` says it, and so as the tree's ids start: at the git root
    pub path: String,
    /// empty for a file or a folder
    pub qualname: String,
}

/// Something the user should look at: where to go when they click it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    pub text: String,
    /// absolute path
    pub file: Option<String>,
    /// 0-based line in `file`
    pub line: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StructureResult {
    /// the index's revision this answer was made from
    pub revision: u64,
    /// absolute path of the git root. Ids and `Node::path` below it are explained in `index::Node`: a node's `id` starts at this root.
    pub git_root: String,
    pub root: Node,
    pub stats: Stats,
    /// more files than the cap: the rest were not read
    pub truncated: bool,
    /// files the driver could not outline (the rest of the structure is still there)
    pub failed: Vec<FailedFile>,
    /// which optional methods the driver that read the code has (`"callTree"`, …): the editor shows a command only when its method is there
    pub capabilities: std::collections::BTreeMap<String, bool>,
    /// documented nodes that are not in the code now, sorted by path
    pub missing: Vec<MissingNode>,
    /// broken `.vnoc/` files and `.vnoc-id` files, and an ID written in two places
    pub problems: Vec<Problem>,
    /// nodes found only by their name although `node.toml` says the ID is in the code, sorted by path. An addition: a client that does not know
    /// the field ignores it, and one reading an older core's answer gets `[]`.
    #[serde(default)]
    pub lost_markers: Vec<LostMarker>,
}

impl Request for Structure {
    type Params = serde_json::Value;
    type Result = StructureResult;
    const METHOD: &'static str = "vnoc/structure";
}

/// `vnoc/search`: which nodes a few typed words find, best first (`docs/20-search/04-core.md` §3). Waits for the first build. The words are
/// matched by `vnoc-search`; this file only says what goes over the wire.
pub enum Search {}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchParams {
    pub query: String,
    /// how many node rows at most; 200 when absent
    #[serde(default)]
    pub nodes: Option<usize>,
    /// how many doc rows at most; 50 when absent
    #[serde(default)]
    pub docs: Option<usize>,
}

/// A node the query found. `id` is the tree's.
#[derive(Debug, Serialize, Deserialize)]
pub struct SearchNode {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// relative to the opened folder
    pub path: String,
    /// 0-based; `null` for a file or a folder
    pub line: Option<u32>,
    /// a function inside a class: a method
    pub in_class: bool,
    /// how many docs are attached
    pub docs: usize,
    /// 0 to 5, smaller is better (`docs/20-search/02-names.md`)
    pub tier: u8,
    /// the node a pasted reference named
    pub exact: bool,
    /// the parts of `name` to draw bold: `[start, end]` in UTF-16 units, sorted and merged
    #[serde(rename = "match")]
    pub ranges: Vec<(u32, u32)>,
}

/// A doc the query found (`docs/20-search/04-core.md` §3). A doc whose code is not in the tree has `node: null`; `missing` says whether its node is in the Missing list.
#[derive(Debug, Serialize, Deserialize)]
pub struct SearchDoc {
    /// the tree's node id; `null` for a Missing node
    pub node: Option<String>,
    pub node_id: String,
    pub node_name: String,
    pub node_kind: Option<Kind>,
    pub node_path: String,
    pub missing: bool,
    pub file: String,
    /// `"md"` or `"html"`; an older core says nothing and it is `md`
    #[serde(default)]
    pub format: DocFormat,
    pub doc_path: String,
    pub title: String,
    pub title_match: Vec<(u32, u32)>,
    pub snippet: String,
    pub snippet_match: Vec<(u32, u32)>,
    /// the frontmatter's `tags:`, lower case, in the order written; empty when the doc has none
    #[serde(default)]
    pub tags: Vec<String>,
    /// the frontmatter's `author:`
    #[serde(default)]
    pub author: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    /// the index's revision this answer was made from
    pub revision: u64,
    pub nodes: Vec<SearchNode>,
    /// how many nodes matched before the limit
    pub nodes_total: usize,
    pub docs: Vec<SearchDoc>,
    pub docs_total: usize,
    /// what was wrong with a filter in the query
    pub notes: Vec<String>,
}

impl Request for Search {
    type Params = SearchParams;
    type Result = SearchResult;
    const METHOD: &'static str = "vnoc/search";
}

/// `vnoc/searchCards`: of these node ids, which the query finds (`docs/20-search/04-core.md` §5): by name, or because a doc of the node is a doc hit, as the
/// unlimited `vnoc/search` would say. The canvas asks it for the cards it shows, to dim the rest. Waits for the first build.
pub enum SearchCards {}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchCardsParams {
    pub query: String,
    /// the tree's node ids (a structure card's id, a call card's target key)
    pub ids: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchCardsResult {
    /// the index's revision this answer was made from (the same one `vnoc/search` says)
    pub revision: u64,
    /// the ids the query finds: a subset of the asked ones, in the order given
    pub hits: Vec<String>,
}

impl Request for SearchCards {
    type Params = SearchCardsParams;
    type Result = SearchCardsResult;
    const METHOD: &'static str = "vnoc/searchCards";
}

/// `vnoc/filesChanged` (editor → core): these files were created, changed or deleted. Absolute paths. The core finds out what
/// is new or gone by itself; the list says which existing files changed content.
pub enum FilesChanged {}

#[derive(Debug, Serialize, Deserialize)]
pub struct FilesChangedParams {
    pub paths: Vec<String>,
}

impl Notification for FilesChanged {
    type Params = FilesChangedParams;
    const METHOD: &'static str = "vnoc/filesChanged";
}

/// `vnoc/rebuild` (editor → core): read every file again. The escape hatch behind the sidebar's Refresh button.
pub enum Rebuild {}

impl Notification for Rebuild {
    type Params = serde_json::Value;
    const METHOD: &'static str = "vnoc/rebuild";
}

/// `vnoc/indexChanged` (core → editor): the index has a new revision (or its first one); ask for `vnoc/structure` again.
pub enum IndexChanged {}

#[derive(Debug, Serialize, Deserialize)]
pub struct IndexChangedParams {
    pub revision: u64,
}

impl Notification for IndexChanged {
    type Params = IndexChangedParams;
    const METHOD: &'static str = "vnoc/indexChanged";
}

/// `vnoc/projectInfo`: what the editor needs to know before asking the user about a first attach. Takes no parameters (see `Ping`).
pub enum ProjectInfo {}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectInfoResult {
    /// the project already has a `.vnoc/` (something was attached before): the first-attach question was asked
    pub initialized: bool,
    /// attaching writes an ID into the code (`[ids] default` in `vnoc.toml`)
    pub markers: bool,
}

impl Request for ProjectInfo {
    type Params = serde_json::Value;
    type Result = ProjectInfoResult;
    const METHOD: &'static str = "vnoc/projectInfo";
}

/// `vnoc/attach`: attach a new doc to a function, class, file or folder (`04-storage/03-writing-safely.md` §3).
///
/// For a function, class or file the editor sends the document as it is now (`version` and `text`, unsaved changes included): the ID
/// is planned on that text. The core asks the editor to apply the edit (`workspace/applyEdit`, refused if the document changed
/// meanwhile), then writes `.vnoc/`. A folder has no document: its ID goes into a `.vnoc-id` file, which the core writes itself.
pub enum Attach {}

#[derive(Debug, Serialize, Deserialize)]
pub struct AttachParams {
    /// the node's `id` from `vnoc/structure`: `path::qualname` or `path::qualname#n` for a function or class, the repo path for a file or folder
    pub key: String,
    pub title: String,
    /// the answer to the once-per-project question: write an ID into the code? Only used for the first attach in a project.
    #[serde(default)]
    pub markers: Option<bool>,
    /// required for a function, class or file; a folder has none
    #[serde(default)]
    pub document: Option<Document>,
    /// `"md"` (a note, the default when it is absent) or `"html"` (a page, which starts from the starter page)
    #[serde(default)]
    pub format: DocFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub uri: async_lsp::lsp_types::Url,
    pub version: i32,
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AttachResult {
    /// the node's permanent ID
    pub id: String,
    /// absolute path of the new doc
    pub doc: String,
    /// there is an ID line in the code: the doc follows the function through renames and moves
    pub id_in_code: bool,
    /// something the user should hear (the ID could not be written, so the doc is attached by name)
    pub notice: Option<String>,
    /// the body began with its own `# <title>` line and it was left out (the heading is V-NOC's); absent otherwise
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub title_line_dropped: bool,
}

impl Request for Attach {
    type Params = AttachParams;
    type Result = AttachResult;
    const METHOD: &'static str = "vnoc/attach";
}

/// `vnoc/docs`: the docs attached to a node, for the doc picker.
pub enum Docs {}

#[derive(Debug, Serialize, Deserialize)]
pub struct DocsParams {
    /// the node's permanent ID (`Node::node_id`)
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DocInfo {
    pub file: String,
    pub title: String,
    /// `"md"` or `"html"`; an older core says nothing and it is `md`
    #[serde(default)]
    pub format: DocFormat,
    /// absolute path of the doc's file
    pub path: String,
    /// the frontmatter's `tags:`, lower case, in the order written; empty when the doc has none
    #[serde(default)]
    pub tags: Vec<String>,
    /// the frontmatter's `author:`
    #[serde(default)]
    pub author: Option<String>,
}

impl Request for Docs {
    type Params = DocsParams;
    type Result = Vec<DocInfo>;
    const METHOD: &'static str = "vnoc/docs";
}

/// `vnoc/relink`: a Missing node's docs go to another place in the code (`docs/11` §3). The ID is written there first (as attach does),
/// then `node.toml` is moved. Refused, with the reason, when the place has another node's ID, another node resolves there, or the kind differs.
pub enum Relink {}

#[derive(Debug, Serialize, Deserialize)]
pub struct RelinkParams {
    /// the permanent ID of the Missing node
    pub id: String,
    /// the new place: a node's `id` from `vnoc/structure` (`path::qualname[#n]` for a function or class, the repo path for a file or folder)
    pub to: String,
    /// the open document of the new place, as for `vnoc/attach`: needed for a function, class or file when the ID is to be written
    #[serde(default)]
    pub document: Option<Document>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Written {
    /// the ID is in the code at the new place: the docs follow the code from now on
    Id,
    /// only the stored place was moved (IDs are off, or the ID could not be written)
    AnchorOnly,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RelinkResult {
    pub written: Written,
    /// something the user should hear (the ID could not be written)
    pub notice: Option<String>,
}

impl Request for Relink {
    type Params = RelinkParams;
    type Result = RelinkResult;
    const METHOD: &'static str = "vnoc/relink";
}

/// `vnoc/writeId`: a node found by name gets its ID written into the code again (`docs/11` §4): a deleted `ID:` line, or an ID that could not be written
/// at attach. Refused, with the reason, when the node has no docs, already has its ID in the code, or the project does not write IDs.
pub enum WriteId {}

#[derive(Debug, Serialize, Deserialize)]
pub struct WriteIdParams {
    /// the node's `id` from `vnoc/structure` (`path::qualname[#n]` for a function or class, the repo path for a file or folder)
    pub key: String,
    /// the open document of the node, as for `vnoc/attach`: needed for a function, class or file
    #[serde(default)]
    pub document: Option<Document>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WriteIdResult {
    /// the ID is in the code now
    pub written: bool,
    /// something the user should hear (the ID could not be written)
    pub notice: Option<String>,
}

impl Request for WriteId {
    type Params = WriteIdParams;
    type Result = WriteIdResult;
    const METHOD: &'static str = "vnoc/writeId";
}

/// `vnoc/locate`: where a function or class is in a document's current text (`docs/17-edit-in-canvas.md` §6). The editor asks it when a draft saves and the
/// document has changed since the draft started: the function may have moved. The core outlines the text it is given (the driver's `vnoc/outline` takes `text`),
/// and finds the node by its ID first, then by its qualname, as `identity::resolve` does. Nothing is cached. `null` when the text has no such node.
pub enum Locate {}

#[derive(Debug, Serialize, Deserialize)]
pub struct LocateParams {
    /// the node's `id` from `vnoc/structure`: `path::qualname[#n]` of a function or class
    pub key: String,
    /// the open document of the node's file, as for `vnoc/attach`; its `text` is what is outlined
    pub document: Document,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Located {
    pub range: Range,
}

impl Request for Locate {
    type Params = LocateParams;
    type Result = Option<Located>;
    const METHOD: &'static str = "vnoc/locate";
}

/// `vnoc/trash`: Remove, step 1 (`docs/11` §5). Writes the entry's `trashed.toml` and says where the node folder moves; the editor moves it.
/// Refused unless the node is in the index's Missing list now: the core holds the rule, not only the menu.
pub enum Trash {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TrashParams {
    /// the permanent ID of the Missing node
    pub id: String,
}

/// Where a node folder moves from and to (absolute paths): the editor does the move.
#[derive(Debug, Serialize, Deserialize)]
pub struct MovePlan {
    pub from: String,
    pub to: String,
}

impl Request for Trash {
    type Params = TrashParams;
    type Result = MovePlan;
    const METHOD: &'static str = "vnoc/trash";
}

/// `vnoc/trashList`: the removed nodes that can be restored, newest first. Empty entries are removed by the call.
pub enum TrashList {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TrashItem {
    pub entry: String,
    /// the permanent ID
    pub id: String,
    /// UTC, `2026-11-11T10:30:00Z`
    pub removed_at: String,
    pub docs: usize,
    /// where the node was (its qualname, or its path for a file or folder): what the user recognises it by
    pub name: String,
}

impl Request for TrashList {
    type Params = serde_json::Value;
    type Result = Vec<TrashItem>;
    const METHOD: &'static str = "vnoc/trashList";
}

/// `vnoc/trashInfo`: what Empty Trash needs to ask and to delete: where the trash is, how many removed nodes it holds and how big it is. Empty entries
/// are removed by the call, so they are not counted.
pub enum TrashInfo {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TrashInfoResult {
    /// absolute path of the trash folder
    pub folder: String,
    pub entries: usize,
    pub bytes: u64,
}

impl Request for TrashInfo {
    type Params = serde_json::Value;
    type Result = TrashInfoResult;
    const METHOD: &'static str = "vnoc/trashInfo";
}

/// `vnoc/restorePlan`: Restore, step 2. Where the entry's node folder goes back to, worked out from its ID; refused when a node folder is there.
pub enum RestorePlan {}

#[derive(Debug, Serialize, Deserialize)]
pub struct RestorePlanParams {
    pub entry: String,
}

impl Request for RestorePlan {
    type Params = RestorePlanParams;
    type Result = MovePlan;
    const METHOD: &'static str = "vnoc/restorePlan";
}

/// `vnoc/callTree`: what a function calls (or what a class's `__init__` calls), as a tree, with calls to one function merged (`docs/14` §6).
/// Waits for the first build. A request that is cancelled (`$/cancelRequest`) cancels the driver's work too.
pub enum CallTree {}

#[derive(Debug, Serialize, Deserialize)]
pub struct CallTreeParams {
    /// the node's `id` from `vnoc/structure`: `path::qualname[#n]`, as `vnoc/attach` takes it. A function or a class.
    pub key: String,
}

/// `vnoc/hasCalls`: how many call cards opening this function would show, without sending the tree (`docs/16-ui-redesign/05-calls-as-nodes.md` §3.1).
/// One key per request, so each is scheduled and cancelled on its own. The driver is asked for a tree one level deep and the answer goes through the
/// same merge as `vnoc/callTree`; its marks never leave the core. Waits for the first build.
pub enum HasCalls {}

#[derive(Debug, Serialize, Deserialize)]
pub struct HasCallsParams {
    /// as in `vnoc/callTree`
    pub key: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HasCallsResult {
    /// the index's revision the answer is from (the editor compares it with the structure's, within one run of the core)
    pub revision: u64,
    /// how many nodes opening the function would show: the children of its merged tree
    pub count: u32,
}

impl Request for HasCalls {
    type Params = HasCallsParams;
    type Result = HasCallsResult;
    const METHOD: &'static str = "vnoc/hasCalls";
}

/// One place a node is called.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CallSite {
    /// relative to the opened folder, as `CallTreeNode.path`; `null` when the file is not under it
    pub path: Option<String>,
    /// the range's fields sit beside `path`, so a site still reads as a range (`site.start.line`)
    #[serde(flatten)]
    pub range: Range,
}

/// One function or class in the tree; calls to it from one place are merged into one node.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CallTreeNode {
    /// the node's `id` from `vnoc/structure`, when the index has it; `null` for code the index does not know (a library, an ignored file)
    pub key: Option<String>,
    /// the last part of `qualname`
    pub name: String,
    pub qualname: String,
    /// relative to the opened folder, as in `vnoc/structure`; `null` when the code is not under it
    pub path: Option<String>,
    pub kind: DefKind,
    /// the calls that reach this node, once per copy of a merged parent; not the number of places it is written (that is `call_sites`); 1 for the root
    pub call_count: u32,
    /// where it is called, each with the file it is written in, by file and then in source order; empty for the root
    pub call_sites: Vec<CallSite>,
    pub marks: Vec<CallMark>,
    pub children: Vec<CallTreeNode>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CallTreeResult {
    /// the index's revision the keys were mapped against; an answer older than the structure the editor shows is dropped
    pub revision: u64,
    pub root: CallTreeNode,
}

impl Request for CallTree {
    type Params = CallTreeParams;
    type Result = CallTreeResult;
    const METHOD: &'static str = "vnoc/callTree";
}

// ---------------------------------------------------------------------------------------------------------------------------------- tours
//
// 03 §8 of docs/26-tours. The wire is snake_case. What a request answers is the Rust type the commands' `--json` prints (`tours::view`, `tours::place`): one
// type for each answer. A page computes none of it. A tour request takes the tours lock and never the project's write lock, and a tour never moves the index's
// revision.

/// `vnoc/tours`: every tour, newest first, as the list draws it. `check` is the ids of the rows being drawn: each is asked for its freshness (the core's
/// memory, the recorded check, a check: 03 §3), and a row not named says what the core already knows of it, or nothing.
///
/// `on` is a node: the tree's key for it (`Node::id`, what `vnoc/structure` gives), or any reference `vnoc tour list --on` takes that names it as plainly
/// (`path::qualname`, a path, an ID; not relative to a current folder, a request has none). The answer is then only the tours that pass through that node, in the
/// same order, each row with its `on` (`how`, `stops`, `inside`, `first`, `of`, `words`: line 2 of the row).
pub enum Tours {}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ToursParams {
    #[serde(default)]
    pub check: Vec<String>,
    #[serde(default)]
    pub on: Option<String>,
    /// **Check All Tours**: every tour is checked anew (`vnoc tour check --again`), through the same rungs and the same wait (a request that cannot be answered
    /// in a moment says `askAgain`). The rows say what the check found.
    #[serde(default)]
    pub check_all: bool,
    /// a node, as `on` names one: every tour is listed, those on the node first (each with its `on`), the others after them in their order. The picker of **Open Tour…**
    #[serde(default)]
    pub first_on: Option<String>,
}

impl Request for Tours {
    type Params = Option<ToursParams>;
    /// `{ "tours": [ListRowView] }`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tours";
}

/// `vnoc/tour`: one tour as the stage plays it (`TourView`, with the place, the steps and a check), or `{ "unreadable": why }`.
pub enum Tour {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourParams {
    pub id: String,
}

impl Request for Tour {
    type Params = TourParams;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tour";
}

/// `vnoc/tourGo`: a move, in the words of `vnoc tour go` (`next`, `prev`, `next-stop`, `prev-stop`, `back`, or a jump to `s4`, `s3.b2`, `cover`, `end`). The
/// core makes it, writes the state file, and answers with the new place.
pub enum TourGo {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourGoParams {
    pub id: String,
    #[serde(rename = "move")]
    pub r#move: String,
}

impl Request for TourGo {
    type Params = TourGoParams;
    type Result = crate::tours::view::PlaceView;
    const METHOD: &'static str = "vnoc/tourGo";
}

/// `vnoc/tourOpen`: a window shows this tour (`open`), or closed it. Sets `place.open`; answers with the place.
pub enum TourOpen {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourOpenParams {
    pub id: String,
    pub open: bool,
}

impl Request for TourOpen {
    type Params = TourOpenParams;
    type Result = crate::tours::view::PlaceView;
    const METHOD: &'static str = "vnoc/tourOpen";
}

/// `vnoc/tourCode`: one stop's code as it was written, for a pinned tour whose commit this repository has: `{ commit, path, lines, code, lit }` (what
/// `vnoc tour show --as-written` gives a stop), for any stop of it, changed or not. `null` when the tour is not pinned, the commit is missing, or the stop
/// is planned. A stop the tour does not have is an `INVALID_PARAMS` answer with the sentence `vnoc tour go` says.
pub enum TourCode {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourCodeParams {
    pub id: String,
    /// `s3`
    pub stop: String,
}

impl Request for TourCode {
    type Params = TourCodeParams;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourCode";
}

/// `vnoc/debugCounts`: `{ "checks": n, "codeReads": n }`, what this core has done since it started. **Not part of the protocol**: a request for the extension's test API only; no page,
/// command or client may rely on it.
pub enum DebugCounts {}

impl Request for DebugCounts {
    type Params = serde_json::Value;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/debugCounts";
}

/// `vnoc/debugResetTours`: removes the tours' state files (the places and the recorded checks) and makes the core forget what it remembers of them: `{ "removed": n }`. **Not part of the
/// protocol**: a request for the extension's test API only; no page, command or client may rely on it. Refused unless the build has `debug_assertions` and `VNOC_TEST_RESET=1` is set in the
/// core's environment (the editor's test runner sets it): a release build never removes a state this way.
pub enum DebugResetTours {}

impl Request for DebugResetTours {
    type Params = serde_json::Value;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/debugResetTours";
}

/// `vnoc/tourCounts`: how many tours (not stops) pass through each node that any does: `{ "counts": { "<node key>": n } }`. The key is the tree's own, the
/// `id` `vnoc/structure` gives the node, so a page looks a node up without computing anything. A class, a file or a folder with stops inside counts when
/// `vnoc tour list --on` lists the tour for it. It is a request of its own and not a field of `Node`: a tour write must not need a new revision of the structure
/// (D12). Waits for the first build. Asked again after `vnoc/toursChanged`.
pub enum TourCounts {}

impl Request for TourCounts {
    type Params = serde_json::Value;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourCounts";
}

/// `vnoc/tourCalls`: for each written function or class stop of the tour, how many of the functions it calls (one level down, as `vnoc tour route` finds them, each counted
/// once) are not a stop of this tour: `{ "off": { "<stop id>": n } }`. A stop with none, or of another kind, is left out. Kept in the core per tour until the tour's file or a
/// stop's file changes, as the answers are; waits for the first build. The page draws it as `+N` on the stop's card.
pub enum TourCalls {}

impl Request for TourCalls {
    type Params = TourParams;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourCalls";
}

/// `vnoc/tourHalt`: the reader pressed Stop. Writes `halt` (what `vnoc tour halt` writes); the agent's next write is refused.
pub enum TourHalt {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourHaltParams {
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourHaltResult {
    /// `written`, `already` (stopping or stopped before), or `finished` (nothing to stop)
    pub halt: String,
    /// the tour's state now: `writing`, `stopping`, `stopped` or `finished`
    pub state: String,
}

impl Request for TourHalt {
    type Params = TourHaltParams;
    type Result = TourHaltResult;
    const METHOD: &'static str = "vnoc/tourHalt";
}

/// `vnoc/tourPin`: the pin of one tour (`vnoc tour pin`): `{ state: "pinned", commit }`, or `{ state: "not_pinned", reasons: [..] }` with the stale stops, the
/// files that are not committed (`reasons[].files`), git's own words. With `commit`, the files that are the one thing in the way are committed first, exactly those
/// files and the `node.toml` of the tour's IDs, with `message` (`Code for the tour "<title>"` by default); the answer then has `committed`. A tour that is
/// pinned at a commit HEAD has behind it answers `already: true` and does nothing. With `dry` the answer is the same and nothing is written: `pinned` means it would be.
/// Each reason in the answer has `words`, the core's sentence for it (the pages make none).
pub enum TourPin {}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TourPinCommit {
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourPinParams {
    pub id: String,
    #[serde(default)]
    pub commit: Option<TourPinCommit>,
    /// answer as a pin would and write nothing (no pin record, no file, no commit): `pinned` says it would be pinned now, and the reasons say why not. Not with `commit`
    #[serde(default)]
    pub dry: bool,
}

impl Request for TourPin {
    type Params = TourPinParams;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourPin";
}

/// `vnoc/tourIds`: gives the nodes of the tour's stops an ID (`vnoc tour ids`): the ID lines are written into the code through the editor, `node.toml` beside
/// them, and the tour is told where its lines went, so it stays fresh. Answers `{ stops, changed, recorded }`: `changed` is the files that were changed.
pub enum TourIds {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourIdsParams {
    pub id: String,
}

impl Request for TourIds {
    type Params = TourIdsParams;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourIds";
}

/// `vnoc/tourEdit`: the tour's title and question (`vnoc tour edit`), in the command's words when one is refused. Answers what was set, with `words`: the core's sentence for it.
pub enum TourEdit {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourEditParams {
    pub id: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub question: Option<String>,
}

impl Request for TourEdit {
    type Params = TourEditParams;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourEdit";
}

/// `vnoc/tourShare`: moves the tour's file to the project's folder (`share: true`) or back to the private one. Answers `{ tour, folder, path, pinned, words }`: `words` is the
/// core's sentence (*"Moved to `.vnoc/tours/`. Commit it to share it."*, and when the tour is not pinned, what teammates will see), `pinned` says whether the page offers **Pin**.
pub enum TourShare {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourShareParams {
    pub id: String,
    pub share: bool,
}

impl Request for TourShare {
    type Params = TourShareParams;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourShare";
}

/// `vnoc/tourDelete`: the tour's file and state go to the trash (`vnoc tour delete`). Answers `{ token, words }`: the trash entry `vnoc/tourRestore` takes, and the core's
/// sentence (*"Deleted the tour of checkout_order."*), which the page shows with **Undo** after it. A tour being written is refused, in words.
pub enum TourDelete {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourDeleteParams {
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourDeleteResult {
    pub token: String,
    pub words: String,
}

impl Request for TourDelete {
    type Params = TourDeleteParams;
    type Result = TourDeleteResult;
    const METHOD: &'static str = "vnoc/tourDelete";
}

/// `vnoc/tourDeleteFinished`: **Delete Finished Tours**: every tour that is private, finished and readable goes to the trash, as `vnoc/tourDelete` does one. Answers
/// `{ deleted: [{ id, token }], words }`: one `token` for each (the page restores them all with one Undo), and the core's sentence (*"Deleted 3 finished tours."*). A tour that is
/// being written or stopped, and a shared one, is left.
pub enum TourDeleteFinished {}

impl Request for TourDeleteFinished {
    type Params = serde_json::Value;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourDeleteFinished";
}

/// `vnoc/tourRestore`: Undo of a delete: the file and the state come back as they were. Answers `{ tour, folder }`.
pub enum TourRestore {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourRestoreParams {
    pub token: String,
}

impl Request for TourRestore {
    type Params = TourRestoreParams;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourRestore";
}

/// `vnoc/tourSettings`: the two settings of `[tours]` in `.vnoc/vnoc.toml` (`vnoc tour settings`): `ids` and `commit`, each `always`, `ask` or `never`. With a
/// param, that key is changed first and nothing else in the file moves. Answers both, with where each comes from.
pub enum TourSettings {}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TourSettingsParams {
    #[serde(default)]
    pub ids: Option<String>,
    #[serde(default)]
    pub commit: Option<String>,
}

impl Request for TourSettings {
    type Params = Option<TourSettingsParams>;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourSettings";
}

/// `vnoc/tourExport`: the tour as one nested document (`vnoc tour export`, 02 §10), as text: exactly what the command prints.
pub enum TourExport {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourExportParams {
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourExportResult {
    pub text: String,
}

impl Request for TourExport {
    type Params = TourExportParams;
    type Result = TourExportResult;
    const METHOD: &'static str = "vnoc/tourExport";
}

/// `vnoc/tourImport`: a document as a new tour, or (`replace`) as that tour made anew (`vnoc tour import [--replace]`, 02 §10). Answers `{ id, words }`.
/// A document that is refused is **data**, not an error: `{ refused: [{ place, words, line? }], words }` with every refusal of the whole document (nothing was
/// written): `place` is the JSON path in the text (`stops[0].blocks[0].text`), `words` the core's sentence, `line` the line of the text it is on when it is known.
/// A tour that is being written, one that does not exist and the like are errors, in the command's words.
pub enum TourImport {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourImportParams {
    pub text: String,
    #[serde(default)]
    pub replace: Option<String>,
}

impl Request for TourImport {
    type Params = TourImportParams;
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tourImport";
}

/// `vnoc/tourAsk`: the sentence to paste to an agent to ask for a tour, and the line that says so (**Ask for a Tour…**, design/07 §7), built from the form's
/// parts. `key` is the node (as `vnoc/tours`' `on` names one); `question` is what the person wants to understand; `depth` is how many levels from the node, 0
/// (only that) to 6, absent when the agent decides; `detail` is `agent` (says nothing), `quick`, `normal` or `detailed`. With no node and no question the
/// sentence is `Walk me through ` and the words say to add what is wanted. `tour` is a row's **Ask for a New Tour**: that tour's root, question and detail fill
/// what the other keys do not give (a `question` of `""` takes the tour's away), and `filled` answers with them, for the form to show. Answers
/// `{ text, words, filled?, sizes? }`; `sizes` (when `key` is a node the route can start at) is, for each depth 0 to 6, the stops and minutes `vnoc tour route`
/// counts, with the words for them. A node whose size is not known in about a second is `askAgain`.
pub enum TourAsk {}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TourAskParams {
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub question: Option<String>,
    #[serde(default)]
    pub depth: Option<u32>,
    #[serde(default)]
    pub detail: Option<crate::tours::document::AskDetail>,
    #[serde(default)]
    pub tour: Option<String>,
}

/// What a tour gave the form: the address of its root (none when no stop is written), its question, its detail as a choice.
#[derive(Debug, Serialize, Deserialize)]
pub struct TourAskFilled {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    pub detail: crate::tours::document::AskDetail,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourAskResult {
    pub text: String,
    pub words: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filled: Option<TourAskFilled>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sizes: Option<Vec<TourAskSize>>,
}

/// What one depth of the route is: its stops and minutes, and the words for them (`9 stops · about 6 min`).
#[derive(Debug, Serialize, Deserialize)]
pub struct TourAskSize {
    pub depth: u32,
    pub stops: usize,
    pub minutes: usize,
    pub words: String,
}

impl Request for TourAsk {
    type Params = Option<TourAskParams>;
    type Result = TourAskResult;
    const METHOD: &'static str = "vnoc/tourAsk";
}

/// `vnoc/toursChanged` (core → editor): these tours changed (a file of the tours store appeared, changed or went), or the answer the core gave about their
/// freshness no longer holds. Ask again for what is shown.
pub enum ToursChanged {}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToursChangedParams {
    pub ids: Vec<String>,
}

impl Notification for ToursChanged {
    type Params = ToursChangedParams;
    const METHOD: &'static str = "vnoc/toursChanged";
}

/// `vnoc/tourPlaceChanged` (core → editor): the place of a tour was moved by another process (`vnoc tour go`). Not sent for the core's own `vnoc/tourGo`.
pub enum TourPlaceChanged {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TourPlaceChangedParams {
    pub id: String,
    pub place: crate::tours::view::PlaceView,
}

impl Notification for TourPlaceChanged {
    type Params = TourPlaceChangedParams;
    const METHOD: &'static str = "vnoc/tourPlaceChanged";
}

// ---------------------------------------------------------------------------------------------------------------------------------- tasks

// `docs/29-tasks/build/05` TK21. What a request answers is a view that is ready to draw (`tasks::serve`): a page computes none of it. A task request takes no
// lock of the project, and a task never moves the index's revision.

/// `vnoc/tasks`: the rows of the TASKS tree (`tasks::serve::TreeView`): the units, each with what is under it, depth first. With no store: `store: false`, no
/// row, and the words to say; nothing is made. Waits for the first build (a row says whether a node is there). Asked again after `vnoc/tasksChanged`.
pub enum Tasks {}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TasksParams {
    /// only the open tasks that touch this node (a tree id: a file or a folder counts everything in it, a class its methods), each with its parents and how it touches; none is the whole tree
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    /// only what is under this task (its id); none is the whole tree
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
}

impl Request for Tasks {
    /// `TasksParams`, or nothing: a client that asks for the whole tree sends no params
    type Params = serde_json::Value;
    /// `TreeView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasks";
}

/// `vnoc/task`: one task's panel (`tasks::serve::TaskAnswer`): its row, its brief as data and as lines, its children and the ones dropped under it, its log.
/// `task` is `null` when the store has no task with this id.
pub enum Task {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskParams {
    pub id: String,
}

impl Request for Task {
    type Params = TaskParams;
    /// `TaskAnswer`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/task";
}

/// `vnoc/tasksList`: the List of the Tasks page (`tasks::list::ListView`), ready to draw: the rows under the focus, searched, grouped and sorted by the core. Asked again after
/// `vnoc/tasksChanged`. With no store: `store: false`, no row, and the words to say.
pub enum TasksList {}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TasksListParams {
    /// only what is under this task; none is *All tasks*
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
    /// title, number, id, node name, label
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// `plan` · `state` · `file` · `who` · `kind` · `label:<key>` · `due`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// sorted by a column: `number` · `task` · `state` · `who` · `size` · `due` · `kind` · `changed`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<TasksListSort>,
    /// `all` (every level, as a tree) or `leaves`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
    /// only the open tasks that touch this node (a tree id), each saying how; none is every task
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TasksListSort {
    pub by: String,
    #[serde(default)]
    pub desc: bool,
}

impl Request for TasksList {
    type Params = TasksListParams;
    /// `ListView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasksList";
}

/// `vnoc/tasksOverview`: the Overview of the Tasks page (`tasks::overview::OverviewView`), ready to draw: where the project, or the task in focus, stands: the head, *your turn*, what is late or due
/// soon, the work, next up, stuck, busy nodes, lately and the documents. Asked again after `vnoc/tasksChanged`, and once a minute while it is drawn. With no store: `store: false` and the words to say.
pub enum TasksOverview {}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TasksOverviewParams {
    /// only what is under this task; none is the project
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
}

impl Request for TasksOverview {
    type Params = TasksOverviewParams;
    /// `OverviewView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasksOverview";
}

/// `vnoc/tasksOrder`: the Order of the Tasks page (`tasks::order::OrderView`), ready to draw: what comes after what. A lane for each task one level under the focus, its leaves in columns (*now*, *then*,
/// *after that* …), the needs between them as arrows with their reasons, the longest chain, how many wait for each leaf, a lane's commit points and its date. **A lane folds**: the first time, a lane of more than
/// 6 leaves is folded (a band of counts and a summary, no cards); `open`, `folded` and `all` say what the page changed. Between two cards an arrow is drawn only where no other way gives the same order.
/// Asked again after `vnoc/tasksChanged`. With no store: `store: false` and the words to say.
pub enum TasksOrder {}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TasksOrderParams {
    /// only what is under this task; none is the project
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
    /// the leaf the page picked: the answer has its chain (`selection`): everything it waits for, what those wait for, and everything that waits for it, and the arrows between them
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaf: Option<String>,
    /// the arrow the page picked: the chain before its start and after its end. Not with a `leaf`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrow: Option<TasksOrderArrow>,
    /// the lanes (task ids) the page opened by hand. A lane in neither list is as the core first draws it: open when it has 6 leaves or fewer (TK34d)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<Vec<String>>,
    /// the lanes the page folded by hand
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folded: Option<Vec<String>>,
    /// `open` or `fold`: *open all* and *fold all*: every lane, at every level, but the ones listed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all: Option<String>,
}

/// An arrow of the Order, by its two ends (task ids, or, for a folded lane's band, the lane's task id).
#[derive(Debug, Serialize, Deserialize)]
pub struct TasksOrderArrow {
    pub from: String,
    pub to: String,
}

impl Request for TasksOrder {
    type Params = TasksOrderParams;
    /// `OrderView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasksOrder";
}

/// `vnoc/tasksBoard`: the Board of the Tasks page (`tasks::board::BoardView`), ready to draw, **read only**: where the work is. The columns *Todo · Doing · Needs you · Review · Done* with their counts; a card for each
/// task one level under the focus (`show: cards`, the default) or for each leaf under it in rows by the focus's children (`show: leaves`), in the column of its state (a parent's: the state it rolls up to); in *Todo* the
/// ready cards first, the waiting ones after them and dim, with what they wait for; the proposed line under the columns, each with the core's *Approve*; and on each card the other cards that write a node it writes
/// (`meets`). Nothing here moves a card. Asked again after `vnoc/tasksChanged`. With no store: `store: false` and the words to say.
pub enum TasksBoard {}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TasksBoardParams {
    /// only what is under this task; none is the project
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
    /// `cards` (a task one level under the focus) or `leaves` (every leaf under it, in rows by the focus's children)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
}

impl Request for TasksBoard {
    type Params = TasksBoardParams;
    /// `BoardView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasksBoard";
}

/// `vnoc/tasksBacklog`: the Backlog of the Tasks page (`tasks::backlog::BacklogView`), ready to draw: one ranked list for each top task. Above the line the plans in work and those that wait for your yes; below it the ideas, in
/// the order you want them, each with the line that hands it to an agent to plan; the dropped, with why. A drag sends `vnoc/tasksDo` `move`. Asked again after `vnoc/tasksChanged`. With no store: `store: false` and the words to say.
pub enum TasksBacklog {}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TasksBacklogParams {
    /// only the list of this task, when it is above units; none is the project
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
}

impl Request for TasksBacklog {
    type Params = TasksBacklogParams;
    /// `BacklogView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasksBacklog";
}

/// `vnoc/tasksOnCode`: what the plan puts on the code (`tasks::ghosts::OnCodeView`), ready to draw: the ghosts, each placed under its parent in the structure's own tree, and the marks
/// on the nodes of the code (`▣ n` and its lines, `✎` `⊕` `−`, `+2 planned`). Asked again after `vnoc/tasksChanged`. A task never moves the index's revision, and a ghost is never counted as
/// code. With no store: `store: false` and nothing else.
pub enum TasksOnCode {}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TasksOnCodeParams {
    /// only what is in this node (a tree id) and the node itself; none is the whole project
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under: Option<String>,
}

impl Request for TasksOnCode {
    type Params = TasksOnCodeParams;
    /// `OnCodeView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasksOnCode";
}

/// `vnoc/taskNodes`: the nodes one task lights on the canvas (`tasks::ghosts::TaskNodesView`): what it writes, for a parent everything under it; not what it only reads.
pub enum TaskNodes {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskNodesParams {
    pub id: String,
}

impl Request for TaskNodes {
    type Params = TaskNodesParams;
    /// `TaskNodesView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/taskNodes";
}

/// `vnoc/tasksTurn`: *Your turn* (`tasks::serve::TurnView`): everything that waits for you, the longest waiting first, each row with its mark, its line, how long it has
/// waited and its button; and the count that is on the TASKS title and in the status bar. Asked again after `vnoc/tasksChanged`, and once a minute while it is drawn.
pub enum TasksTurn {}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TasksTurnParams {
    /// only what waits at or under this task (its id); none is everything that waits
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
}

impl Request for TasksTurn {
    /// `TasksTurnParams`, or nothing: a client that asks for everything sends no params
    type Params = serde_json::Value;
    /// `TurnView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasksTurn";
}

/// `vnoc/tasksDo`: one verb of yours, from a button (`approve` · `send-back` · `drop` · `delete`; `approve-without` is `approve` with `without`): the same function as the
/// command of that name (`tasks::act`), **by you** (an act on screen is yours: an agent cannot click). The answer is the command's own text, or every reason it was refused
/// (`tasks::serve::DoAnswer`); a refusal writes nothing. The store moving is told as ever, by `vnoc/tasksChanged`.
pub enum TasksDo {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TasksDoParams {
    pub verb: String,
    pub id: String,
    /// `send-back`: the line; `drop`: the why; `refuse-<of>`: why not
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    /// `approve`: the tasks to leave out
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub without: Option<Vec<String>>,
    /// `add`: the title of the new task (a leaf may have none); `edit`: its new title
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `add`: what the new task does, in one line (a leaf: what it does to its node); `edit`: its new description, and an empty one takes it away (`tasks::edit`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `edit`: the new why of the read named by `touch` (a write has none)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// `edit`: one document of the task, a file of its folder with any name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// `edit` of a document: its whole new text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// `edit` of a document: it is taken away
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove: Option<bool>,
    /// `edit` of a document: it reaches everything under the task, or no longer does
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub always: Option<bool>,
    /// `edit` of a document: its place among the task's own documents (`1` is first)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<usize>,
    /// `edit` of a why: the node of the read it is on
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touch: Option<String>,
    /// `add`: what the new leaf does to its node: `creates` · `changes` · `adds` · `removes`; none for a part
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// `add`: the node of the new leaf (an address: `path::name`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    /// `add` of a `creates`: what it makes: `function` · `class` · `file` · `folder`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node_kind: Option<String>,
    /// `add` of an idea about a node (`New Task Here…`): the node (an address). With no `id` the idea is a draft under the plan's top task; the core finds it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// `move`: the task it goes under; `before` and `after`: the sibling it goes beside
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

impl Request for TasksDo {
    type Params = TasksDoParams;
    /// `DoAnswer`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasksDo";
}

/// `vnoc/tasksTrash`: what the trash holds, the newest first: the entries *Restore a deleted plan…* offers (`docs/29-tasks/build/05` TK24a). A read: it writes nothing.
pub enum TasksTrash {}

impl Request for TasksTrash {
    type Params = serde_json::Value;
    /// `TrashView`
    type Result = serde_json::Value;
    const METHOD: &'static str = "vnoc/tasksTrash";
}

/// `vnoc/tasksChanged` (core → editor): the tasks' store moved (a plan, a verb, a hand-made file with a new `rev`), or the code the rows were made against did.
/// The core looks once a second while a client has asked for tasks. Ask again for what is shown. Never sent with `vnoc/indexChanged` for a write of the store.
pub enum TasksChanged {}

#[derive(Debug, Serialize, Deserialize)]
pub struct TasksChangedParams {
    /// the store's `rev` now; `0` when there is no store
    pub rev: u64,
}

impl Notification for TasksChanged {
    type Params = TasksChangedParams;
    const METHOD: &'static str = "vnoc/tasksChanged";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attach_without_a_format_is_a_note_and_one_with_it_is_a_page() {
        let old: AttachParams = serde_json::from_str(r#"{"key":"a.py::f","title":"T"}"#).unwrap();
        assert_eq!(old.format, DocFormat::Md);
        let page: AttachParams =
            serde_json::from_str(r#"{"key":"a.py::f","title":"T","format":"html"}"#).unwrap();
        assert_eq!(page.format, DocFormat::Html);
        let md: AttachParams =
            serde_json::from_str(r#"{"key":"a.py::f","title":"T","format":"md"}"#).unwrap();
        assert_eq!(md.format, DocFormat::Md);
        assert!(
            serde_json::from_str::<AttachParams>(r#"{"key":"a.py::f","title":"T","format":"pdf"}"#)
                .is_err()
        );
    }

    #[test]
    fn a_doc_info_without_a_format_is_markdown_and_one_with_it_round_trips() {
        let old: DocInfo =
            serde_json::from_str(r#"{"file":"a.md","title":"A","path":"/p/a.md"}"#).unwrap();
        assert_eq!(old.format, DocFormat::Md);
        let html = DocInfo {
            file: "flow.html".into(),
            title: "Flow".into(),
            format: DocFormat::Html,
            path: "/p/flow.html".into(),
            tags: vec![],
            author: None,
        };
        let json = serde_json::to_value(&html).unwrap();
        assert_eq!(json["format"], "html");
        let back: DocInfo = serde_json::from_value(json).unwrap();
        assert_eq!(back.format, DocFormat::Html);
        let md = serde_json::to_value(DocFormat::Md).unwrap();
        assert_eq!(md, "md");
        assert!(serde_json::from_str::<DocFormat>("\"pdf\"").is_err());
    }

    #[test]
    fn a_search_doc_without_a_format_is_markdown_and_one_with_it_round_trips() {
        let doc = |format: &str| {
            format!(
                r#"{{"node":null,"node_id":"X","node_name":"","node_kind":null,"node_path":"","missing":false,"file":"f","doc_path":"/f","title":"T","title_match":[],"snippet":"","snippet_match":[]{format}}}"#
            )
        };
        let old: SearchDoc = serde_json::from_str(&doc("")).unwrap();
        assert_eq!(old.format, DocFormat::Md);
        let html: SearchDoc = serde_json::from_str(&doc(r#","format":"html""#)).unwrap();
        assert_eq!(html.format, DocFormat::Html);
        assert_eq!(serde_json::to_value(&html).unwrap()["format"], "html");
    }
}
