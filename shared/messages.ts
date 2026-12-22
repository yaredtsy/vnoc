// Everything that crosses between the extension host and a webview, declared once. A message that is not in this file does not exist
// (docs/10-ui-rework/01-state.md §4). Types only: nothing here runs, so any side can import it.

import type { DocFormat } from "./docFormat";
import type { ContextId, Intent, Session } from "./session";
import type { BacklogDrawn, BoardDrawn, OnCodeDrawn, OrderDrawn, OverviewDrawn, TaskAnswer, TaskButton, TaskDocChange, TaskNodes, TaskNodesParams, TaskPageRef, TaskPanelState, TasksList, TasksBacklog, TasksBacklogParams, TasksBoard, TasksBoardParams, TasksListParams, TasksOnCode, TasksOnCodeParams, TasksOrder, TasksOrderParams, TasksOverview, TasksOverviewParams, TasksPageState, TasksTree, TasksTreeParams, TasksTurn, TasksTurnParams } from "./tasks";
import type { AsWritten, Place, SettingChoice, StopId, TourAskAnswer, TourAskParams, TourCallsAnswer, TourHaltAnswer, TourId, TourMove, TourPinAnswer, TourPinParams, TourRow, TourSettingsAnswer, TourUnreadable, TourView } from "./tours";

export type Kind = "folder" | "file" | "class" | "function";

export interface Position {
  line: number;
  character: number;
}

export interface Range {
  start: Position;
  end: Position;
}

/** A node as the UI sees it (`crates/vnoc/src/index/tree.rs` is the Rust side of the same shape). */
export interface TreeNode {
  /** the location key: the repo path for a folder or file, `path::qualname` (or `#n`) for a class or function. Changes on rename. */
  id: string;
  kind: Kind;
  name: string;
  /** relative to the opened folder (not the git root); empty for the root */
  path: string;
  qualname: string | null;
  range: Range | null;
  syntax_error: boolean;
  /** the permanent 26-character ID, once a doc is attached */
  node_id: string | null;
  /** how many docs are attached */
  docs: number;
  /** how the node was found again: the ID is in the code ("marker"), or only the stored path and name matched ("name") */
  link: "marker" | "name" | null;
  children: TreeNode[];
  /** a node a plan will make, laid into the tree by the host (`ghosts.ts`): it is not code. It has no range, no docs, no calls, and `↗` on it says *not written yet*. The core never sends it */
  planned?: true;
}

/** A documented node nothing in the code matches any more (Needs Attention). The anchor is as `node.toml` says it. */
export interface MissingNode {
  /** the permanent ID */
  id: string;
  /** "function" | "class" | "file" | "folder", a value a newer V-NOC wrote, or null when `node.toml` does not say */
  kind: string | null;
  path: string;
  qualname: string;
  docs: number;
}

/**
 * A documented node whose `ID:` line was lost: `node.toml` says the ID is in the code and the code has none, so the node was found by its name. It is in the
 * tree, and *Write ID* puts the line back (`vnoc.writeId` takes `key`).
 */
export interface LostMarker {
  /** the permanent ID */
  id: string;
  /** the node's id in the tree: `path::qualname[#n]` for a def, the path for a file or a folder */
  key: string;
  kind: Kind;
  path: string;
  /** empty for a file or a folder */
  qualname: string;
}

/** Something to look at: where to go when it is clicked. */
export interface Problem {
  text: string;
  /** absolute path */
  file: string | null;
  /** 0-based */
  line: number | null;
}

/** One entry of `vnoc/languages`: a driver the core was given and what it said. The extension has no list of languages of its own: this is it. */
export interface LanguageInfo {
  /** the driver's own name; for one that never answered, the name of its file without `vnoc-driver-` */
  name: string;
  version: string;
  path: string;
  /** the file extensions it claimed, without the dot */
  extensions: string[];
  /** folder names the core's scan skips because of this driver (`node_modules`), one path component each, case-sensitive; absent when it names none */
  skipDirs?: string[];
  /** which optional methods it has (`callTree`, …) */
  capabilities: Record<string, boolean>;
  state: "running" | "failed";
  error?: string;
  warnings?: string[];
}

export interface StructureResult {
  /** which version of the index this answer is from. Compare two only when their `epoch` is the same: a restarted core counts from the start again */
  revision: number;
  /** which run of the core this answer is from (the host adds it); 1 for the first, one more after each restart */
  epoch?: number;
  git_root: string;
  /** which optional methods the driver has (`callTree`, …); the extension shows a command only when its method is there */
  capabilities: Record<string, boolean>;
  root: TreeNode;
  stats: { folders: number; files: number; classes: number; functions: number };
  truncated: boolean;
  failed: { path: string; error: string }[];
  /** documented nodes that are not in the code now, sorted by path */
  missing: MissingNode[];
  problems: Problem[];
  /** nodes found by name whose `ID:` line was lost, sorted by path. An older core sends none: read an absent field as `[]` */
  lost_markers?: LostMarker[];
}

/** `vnoc/search`: one node the query found. */
export interface SearchNode {
  /** the tree's id */
  id: string;
  kind: Kind;
  name: string;
  /** relative to the opened folder */
  path: string;
  /** 0-based; null for a file or a folder */
  line: number | null;
  /** a function inside a class: a method */
  in_class: boolean;
  /** how many docs are attached */
  docs: number;
  /** 0 to 5, smaller is better */
  tier: number;
  /** the node a pasted reference named */
  exact: boolean;
  /** the parts of `name` to draw bold: [start, end] in UTF-16 units, sorted and merged */
  match: [number, number][];
}

/** `vnoc/search`: one doc the query found. The core sends none until the doc text is searched (S6). */
export interface SearchDoc {
  /** the tree's node id; null for a Missing node */
  node: string | null;
  node_id: string;
  node_name: string;
  node_kind: Kind | null;
  node_path: string;
  missing: boolean;
  file: string;
  doc_path: string;
  title: string;
  /** `"md"` or `"html"`: the kind of doc this row is. Left out by an older core: absent is `md`. */
  format?: DocFormat;
  title_match: [number, number][];
  snippet: string;
  snippet_match: [number, number][];
  /** the doc's frontmatter `tags:`, lower case, in the order written. Left out by a core older than A8b, and empty when the doc has none. */
  tags?: string[];
  /** the doc's frontmatter `author:` */
  author?: string | null;
}

export interface SearchResult {
  /** the index revision this answer is from (the same one as `StructureResult.revision`) */
  revision: number;
  nodes: SearchNode[];
  /** how many nodes matched before the limit */
  nodes_total: number;
  docs: SearchDoc[];
  docs_total: number;
  /** what was wrong with a filter in the query */
  notes: string[];
}

/** `vnoc/trash` and `vnoc/restorePlan`: where a node folder moves from and to (absolute paths). The extension does the move. */
export interface MovePlan {
  from: string;
  to: string;
}

/** `vnoc/trashList`: one removed node that can be restored. */
export interface TrashItem {
  /** the entry's folder name in the trash */
  entry: string;
  /** the permanent ID */
  id: string;
  /** UTC, `2026-11-11T10:30:00Z` */
  removed_at: string;
  docs: number;
  /** where the node was: its qualname, or its path for a file or folder */
  name: string;
}

/** `vnoc/trashInfo`: what Empty Trash asks about and deletes. */
export interface TrashInfo {
  /** absolute path of the trash folder */
  folder: string;
  entries: number;
  bytes: number;
}

export interface DocInfo {
  file: string;
  /** a Markdown note's first `# heading`; a page's `<title>`, else its first `<h1>`; else the file name without its ending */
  title: string;
  /** `"md"` (a note) or `"html"` (a page). Left out by an older core, which lists notes only: absent is `md`. */
  format?: DocFormat;
  /** absolute path of the doc's file (`.md` or `.html`) */
  path: string;
  /** the doc's frontmatter `tags:`, lower case, in the order written. Left out by a core older than A8b, and empty when the doc has none. */
  tags?: string[];
  /** the doc's frontmatter `author:` */
  author?: string | null;
}

/** `likely`: the engine's best guess for the callee, not a certainty (the Python driver sends it from analyzer D28) */
export type CallMark = "recursive" | "cut" | "incomplete" | "likely";

/** One place a node is called: a range, and the file it is in. */
export interface CallSite extends Range {
  /** relative to the opened folder, as `CallTreeNode.path`; null when the file is not under it */
  path: string | null;
}

/** One function or class in a call tree; calls to it from one place are merged into one node (`crates/vnoc/src/protocol.rs` has the Rust side). */
export interface CallTreeNode {
  /** the node's `id` in the structure; null for code the index does not know (a library, an ignored file) */
  key: string | null;
  name: string;
  qualname: string;
  /** relative to the opened folder; null when the code is not under it */
  path: string | null;
  kind: "function" | "class";
  /** how many calls were merged into this node; 1 for the root */
  call_count: number;
  /** where it is called, each with the file it is written in, by file and then in source order; empty for the root */
  call_sites: CallSite[];
  marks: CallMark[];
  children: CallTreeNode[];
}

/** `vnoc/callTree`: the tree of one entry, and the index revision its keys were mapped against. */
export interface CallTreeResult {
  revision: number;
  /** which run of the core made it (the host adds it): see `StructureResult.epoch` */
  epoch?: number;
  root: CallTreeNode;
}

/** The two pages that hold drafts: the canvas, and the docs tab beside an editor (docs/17-edit-in-canvas.md §8, 9.6). Both are the one bundle; `data-mode` says which. */
export type Page = "canvas" | "docs";

/** A draft's state (docs/17-edit-in-canvas.md §4): `editing`, `saving` (a Save is asking the host), `conflict` (the function changed in the editor), `gone` (it is not in the file any more). */
export type DraftState = "editing" | "saving" | "conflict" | "gone";

/**
 * One function's unsaved edit (§4, E6), as the page holds it and as the host keeps its copy (§7, 9.5c). `key` is the structure node's key (a call card's callee's), so two cards
 * on one function have one draft. `card` is the id of the card that started it: the only card that shows it editing. `path`, `range`, `version`, `base`, `prefix` and `eol` are
 * what the host said when it started: §6's checks compare against them at save time. `text` is what Monaco holds, the first line's indent taken off the others
 * (`dedent(base, prefix)` when nothing was typed).
 *
 * `kind: "doc"` (§8, 9.6): the draft of a doc's file (a note or a page), not of a function. Its `key` and `path` are the file's absolute path, its `range` is the whole file, its `prefix` is `""`, and
 * its `card` is the node the panel showed it for (what the page shows again to bring the draft back). Everything else is the same draft.
 */
export interface Draft {
  kind?: "doc";
  key: string;
  card: string;
  path: string;
  range: Range;
  version: number;
  base: string;
  prefix: string;
  /** the document's line ending, as the baseline said; a draft saved before it was there has `"\n"` */
  eol: "\n" | "\r\n";
  text: string;
  state: DraftState;
}

/**
 * What a card's code is, as the host reads it (docs/17-edit-in-canvas.md §4, §5): the text of the range, the document's `version`, the `prefix` (the first line's text before
 * `range.start`: the `def`'s own indentation, as written), `eol` (the document's line ending, which `reindent` joins the written lines with) and whether the file has unsaved
 * changes in a tab (`dirty`). The card keeps it as its **baseline**: the first keystroke that makes the text differ from it starts a draft from it.
 */
export interface CodeResult {
  text: string;
  version: number;
  prefix: string;
  eol: "\n" | "\r\n";
  dirty: boolean;
}

/**
 * What the doc panel's pencil answers (§8): the same baseline for a whole doc, with the whole file as the range as the host reads it now. Or that the doc's file has unsaved changes in
 * a tab (`dirty`), or that the other page has a draft of it (`busy`): one draft per doc, across the canvas and the docs tab.
 */
export type EditStartResult = { dirty: true } | { busy: true } | { text: string; version: number; prefix: string; eol: "\n" | "\r\n"; range: Range };

/** What the pencil sends: the doc file's absolute path (`DocInfo.path`, which the host checks lies in `<git root>/.vnoc/nodes/`), and the page that asks, so the host can say the other page has it. */
export type EditStartParams = { kind: "doc"; path: string; saveFirst?: boolean; page: Page };

/** What a draft sends to be written: where it was, what it started from (`version`, `base`), how to put the indent and the line endings back, and the text. */
export interface EditSaveParams {
  /** `"doc"`: `path` is a doc's absolute path and `range` is the whole file; Save runs the same rows with a `locate` that answers the whole document, and never asks about an ID (§8) */
  kind?: "doc";
  /** the draft's key: the structure node, which the core looks for when the document moved on */
  key: string;
  path: string;
  range: Range;
  version: number;
  base: string;
  prefix: string;
  eol: "\n" | "\r\n";
  text: string;
}
export type EditSaveResult = { saved: true } | { written: true } | { conflict: true } | { gone: true } | { cancelled: true };

/** What "Show Diff" needs: the draft, and what it started from, so the host can put the draft where the function is now. */
export interface EditDiffParams {
  kind?: "doc";
  key: string;
  path: string;
  range: Range;
  base: string;
  prefix: string;
  eol: "\n" | "\r\n";
  text: string;
}

/** webview → extension, with an answer. One line per request: its parameters and its result. */
export interface Requests {
  structure: { params: void; result: StructureResult };
  /** the sidebar's box (docs/20-search): the core finds and ranks, the page draws. `nodes`: at most this many rows (the core says 200 when absent) */
  search: { params: { query: string; nodes?: number }; result: SearchResult };
  /** `vnoc/searchCards`: of these node ids (a structure card's id, a call card's target key), which the query finds, by name or by a doc of the node; `hits` is a subset, in the order given. The canvas dims the rest */
  searchCards: { params: { query: string; ids: string[] }; result: { revision: number; hits: string[] } };
  /** the permanent ID (`TreeNode.node_id`), not the location key; the relay renames it for the core */
  docs: { params: { nodeId: string }; result: DocInfo[] };
  docText: { params: { path: string }; result: string };
  /**
   * A card's code and its baseline (see `CodeResult`), from VS Code's document (so unsaved edits show). `saveFirst` saves a document with unsaved changes first (the card's **Save** in
   * "Save `<file>` to edit here"): the range is the one the card sent, which is stale until the index has read the save, so the card waits for it before it trusts the answer.
   */
  code: { params: { path: string; range: Range; saveFirst?: boolean }; result: CodeResult };
  /**
   * The doc panel's pencil (§8): the host opens the doc. Dirty (and no `saveFirst`): `{ dirty: true }`, nothing else; the other page has a draft of it: `{ busy: true }`. Otherwise
   * the baseline of the whole file. `saveFirst` saves a dirty document first ("Save and Edit"); there is no range to wait for, so it answers at once. A function's code has no such
   * request: its baseline is the answer to `code`.
   */
  editStart: { params: EditStartParams; result: EditStartResult };
  /**
   * Save on a draft (docs/17-edit-in-canvas.md §6): the host checks the document's version and the text at `range` against the draft's `version` and `base`, and
   * writes the draft re-indented into the range. `saved`: written and the file saved. `written`: written into the buffer, not saved (the file was dirty, E4).
   * `conflict`: nothing was written (the document moved on, or the function changed). `gone`: nothing was written (the text has no such function). A draft that was
   * saved already (a second Save) answers `saved` and writes nothing. `cancelled`: the draft takes the function's `ID:` away, the host asked, and the answer was Cancel:
   * nothing was written, and the draft stays as it was (§7).
   */
  editSave: { params: EditSaveParams; result: EditSaveResult };
  /** Show Diff on a conflict: the file beside the file with the draft in the function's place, in VS Code's diff editor */
  editDiff: { params: EditDiffParams; result: void };
  /** Copy Draft on a function that is gone: the webview's own clipboard may be blocked, the host's is not */
  copyText: { params: { text: string }; result: void };
  addDoc: { params: { key: string }; result: { added: boolean } };
  openDoc: { params: { path: string }; result: void };
  /**
   * A doc row of the search was picked (docs/20-search/05-on-screen.md §1). `node`: the tree's node id, null when the node is not in the tree; `nodeId`: the permanent ID; `missing`:
   * the node is Missing; `path`: the doc. A node in the tree: the page has revealed it, and the host shows the docs tab pinned to it with that doc chosen. Missing: the tab pinned to
   * the Missing node (`MISSING_PIN` + `nodeId`), that doc chosen. Neither (its code was not read): there is nothing to pin, so the doc's file opens in an editor tab.
   */
  showDoc: { params: { node: string | null; nodeId: string; missing: boolean; path: string }; result: void };
  /**
   * A click on a doc link of a tour's step (docs/39 §3): `path` is `.vnoc/nodes/<xx>/<ID>/<file>.md|.html` from the project root. The host checks it as it checks any doc path, finds the
   * node by the ID in the folder, and shows the doc as `showDoc` does (the node in the tree, a Missing node, or the file in an editor tab); a doc that is gone is a warning.
   */
  showDocLink: { params: { path: string }; result: void };
  openLink: { params: { href: string; from: string }; result: void };
  goToCode: { params: { key: string }; result: void };
  /** the files under the opened folder that have unsaved changes, as they are now; a canvas asks once when it starts, and after that it listens for the `dirtyFiles` event */
  dirtyFiles: { params: void; result: { paths: string[] } };
  /**
   * the host's copy of the drafts (§7, 9.5c), as the last `drafts` note left it; a canvas asks once when it starts, and takes them only when its own saved state has none (a
   * webview reload keeps its own). Reading them does not clear them: only the page's empty list, Discard and a Save All that handled them do
   */
  drafts: { params: { page: Page }; result: { drafts: Draft[] } };
  /** the call trees the host holds, by the key of their entry: a canvas that opens later asks once, then listens for the `callTree` event */
  callTrees: { params: void; result: Record<string, CallTreeResult> };
  /** open a file below the opened folder at a range (a call site) */
  openAt: { params: { path: string; range: Range }; result: void };
  /** the session as it is now; a webview asks once when it starts, and after that it listens for the `session` event */
  session: { params: void; result: Session };
  /** the last ticket the host gave a stage action (0 before any): a stage that mounts again counts on from it, never from 0, so a report after a remount is still newer than an action before it */
  stageTicket: { params: void; result: number };
  /** Go to Call Site with several sites: a list the host shows, with a preview of each site as it is moved through; the answer is when it closes */
  pickCallSite: { params: { sites: { path: string; range: Range }[] }; result: void };
  /** the bar's ⚠: show the NEEDS ATTENTION view (`vnoc.attention.focus`) */
  focusAttention: { params: void; result: void };
  /** Show Log next to Try Again: reveals the "V-NOC" output channel */
  showLog: { params: void; result: void };
  /** Report Issue next to Show Log, in the sidebar's error state: the host runs `vnoc.reportIssue` */
  reportIssue: { params: void; result: void };
  /** ask the host to fetch an entry's call tree again, after it failed (the footer's Retry) */
  retryCalls: { params: { key: string }; result: void };
  /** a click on a sidebar row (07 §4): the host applies the click rule: the canvas is open → reveal the card there (never a code tab over it); closed → the code as a preview tab */
  rowClick: { params: { context: ContextId; id: string; pick?: boolean }; result: void };
  // `pick`: the click is a pick from the search: with the canvas open the host only asks it (`reveal` with `pick`), and the canvas selects the call card it draws for the node, or reveals the node by structure
  /** the buttons of the sidebar's states (06 §8): Open Folder, and Try Again (the core reads the project again) */
  command: { params: { name: "openFolder" | "refreshStructure" }; result: void };
  /**
   * The list of tours (`vnoc/tours`), in the core's order. With `on`, a structure key: the tours that pass through that node, each row with its `on`. The host holds the
   * plain list and sends it again as the `tours` event when the core says a tour changed; a page that starts asks once.
   */
  tours: { params: { on?: string; check?: TourId[] } | void; result: TourRow[] };
  /** A tour as the stage plays it (`vnoc/tour`), with the place as the core has it now. The host holds the open tour's and answers from it; `tour` events follow. */
  tour: { params: { id: TourId }; result: TourView | TourUnreadable };
  /** A move in a tour (`vnoc tour go`'s words: `next`, `prev`, `next-stop`, `prev-stop`, `back`, `s4`, `s3.b2`, `cover`, `end`): the core makes it and answers the new place, which the host takes */
  tourGo: { params: { id: TourId; move: TourMove }; result: Place };
  /** One stop of a pinned tour as it was written (`vnoc/tourCode`): its code at the pinned commit, and the lines of each of its steps there. `null` when the tour is not pinned, the commit is not in this repository, or the stop has no code. The page keeps it per (tour, stop) until the next `tour` event */
  tourCode: { params: { id: TourId; stop: StopId }; result: AsWritten | null };
  /** How many tours pass through each node, by the structure's key (`vnoc/tourCounts`): the `▶ N` on a card and a row. The host holds it and sends the `tourCounts` event when it changes; a page asks once when it starts */
  tourCounts: { params: void; result: { counts: Record<string, number> } };
  /** `▣ n` and **Tasks on This Node** (docs/29-tasks/screens/02 §8): select the node (in `context`), switch the TASKS section to **On the selected node**, show the section. The host does it, as it does for the tours */
  showTasks: { params: { key: string; context: ContextId }; result: void };
  /** **New Task Here…** (docs/29-tasks/screens/02 §8), from the TASKS section where *nothing planned here* says it: the host asks *an idea about this node* or *a leaf on it*, as the node's menu does */
  newTaskHere: { params: { key: string }; result: void };
  /** `▶ N` and **Show Tours**: select the node (in `context`), switch the TOURS section to **On the selected node**, show the section. The host does it: the card is on the canvas and the section is in the sidebar */
  showTours: { params: { key: string; context: ContextId }; result: void };
  /** The rows of the TASKS tree (`vnoc/tasks`): the tasks, each with what is under it, as the core made them. A page asks once when it starts, and again on each `tasksChanged` */
  tasks: { params: TasksTreeParams | void; result: TasksTree };
  /** One task's panel (`vnoc/task`): its row, its brief as lines, its children, its log; `task: null` when the store has no such task. Asked for the selected task, and again on each `tasksChanged` */
  task: { params: { id: string }; result: TaskAnswer };
  /** *Your turn* (`vnoc/tasksTurn`): everything that waits for you, the longest waiting first, each row with its button, and the count. A page asks once when it starts, again on each `tasksChanged`, and once a minute while it draws the list (how long a row has waited moves) */
  tasksTurn: { params: TasksTurnParams | void; result: TasksTurn };
  /** The List of the Tasks page (`vnoc/tasksList`): the rows under a focus, searched, grouped and sorted by the core, ready to draw. The page asks again on each `tasksChanged` */
  tasksList: { params: TasksListParams; result: TasksList };
  /** The Overview of the Tasks page (`vnoc/tasksOverview`): where the project, or the task in focus, stands, every part ready to draw. The page asks again on each `tasksChanged`, and once a minute while it draws it (how long a row has waited moves) */
  tasksOverview: { params: TasksOverviewParams; result: TasksOverview };
  /** The Order of the Tasks page (`vnoc/tasksOrder`): what comes after what under a focus: lanes, columns, the needs between leaves as arrows with their reasons, the longest chain. The page asks again on each `tasksChanged` */
  tasksOrder: { params: TasksOrderParams; result: TasksOrder };
  /** The Backlog of the Tasks page (`vnoc/tasksBacklog`): one ranked list for each top task: the plans in work and waiting for your yes above the line, the ideas below it in the order you want them, the dropped. A drag sends `tasksDo` `move`. The page asks again on each `tasksChanged` */
  tasksBacklog: { params: TasksBacklogParams; result: TasksBacklog };
  /** The Board of the Tasks page (`vnoc/tasksBoard`): where the work is, read only: the columns *Todo · Doing · Needs you · Review · Done*, a card for each task one level under the focus (or each leaf, in rows by the focus's children), the proposed line, and the cards each one meets. The page asks again on each `tasksChanged` */
  tasksBoard: { params: TasksBoardParams; result: TasksBoard };
  /** What the plan puts on the code (`vnoc/tasksOnCode`): the ghosts, placed, and the marks on the nodes of the code. With **Show Planned Nodes** off the host answers none. A page asks once when it starts, and again on each `tasksChanged` and `onCodeChanged` */
  tasksOnCode: { params: TasksOnCodeParams | void; result: TasksOnCode };
  /** The nodes a task lights on the canvas (`vnoc/taskNodes`): the lens. Asked for the selected task, and again on each `tasksChanged` */
  taskNodes: { params: TaskNodesParams; result: TaskNodes };
  /** A page outside the project (`http` or `https`) opens in the browser: a document of a task that is a `url` */
  openUrl: { params: { url: string }; result: void };
  /** The Tasks page, as the page keeps it for the workspace (the view, the focus, the group, the sort, the hidden columns, what is unfolded): with `set`, keeps it; without, gives what was kept (null: nothing yet). It is the extension's own state, never the store's */
  tasksPageState: { params: { set?: TasksPageState }; result: TasksPageState | null };
  /** What the task panel keeps for the workspace (how its waits are drawn: grouped or in a line), in the extension's own state, for the dock's panel and the page's alike: with `set`, keeps it; without, gives what was kept (null: nothing yet) */
  taskPanelState: { params: { set?: TaskPanelState }; result: TaskPanelState | null };
  /** **Show Planned Nodes** (`docs/29-tasks/screens/02` §7), the window's one switch: with `set`, switches it (the structure comes again, and every page hears `onCodeChanged`); without, gives it. Kept for the workspace, off until it is switched on */
  plannedNodes: { params: { set?: boolean }; result: { shown: boolean } };
  /** `⊞` on the title of TASKS, and a double-click on a row: the Tasks page comes up (an editor tab beside the canvas), on the window's focus, with *Your turn* open over it when `turn` */
  tasksPageOpen: { params: { turn?: boolean }; result: void };
  /** The window's one focus, the TASKS tree's and the Tasks page's (`docs/29-tasks/screens/02` §5): with `set` (null: *All tasks*), sets it and tells every page (`taskFocused`); without, gives it. Kept for the workspace */
  taskFocus: { params: { set?: string | null }; result: { focus: string | null } };
  /** A button of a task, or of a row of *Your turn*, was clicked: the host asks what the button says to ask (a line in VS Code's input box, a pick, one yes), sends the verb to the core (`vnoc/tasksDo`, by you) and shows the answer or the refusal as a message. `look` only selects the task. The page then hears `tasksChanged` */
  taskDo: { params: { id: string; button: TaskButton }; result: void };
  /** `+` on a row (docs/29-tasks/build/05 TK24a): a task is added under it. The host asks, one question at a time (a part or a leaf, what it does to its node, the node, its description or the title), and sends the core's `add`, by you. Escape cancels at any step */
  taskAdd: { params: { id: string }; result: void };
  /** *+ Add an idea…* on the Backlog: the host asks for the idea in one line and adds a draft under the top task `id` (`vnoc/tasksDo` `add`, by you) */
  taskAddIdea: { params: { id: string }; result: void };
  /** The panel's title, description or the why of a read was edited in place (Enter keeps): the host sends the core's `edit`, by you, and says what came back. `touch`: the node of the read whose why it is; none for the title and the description */
  taskEdit: { params: { id: string; field: "title" | "description" | "why"; text: string; touch?: string }; result: void };
  /** `✎` on one of a task's own documents: its file opens in an editor tab, saved through the core (`edit --doc`) */
  taskEditDoc: { params: { id: string; file: string }; result: void };
  /** The viewer of a task's documents changed one of its own (`TaskDocRow.doc` names it): marked `always` or not, put at a place (a drag: the core's `edit --doc <name> --at <n>`), or taken away (🗑: the host asks first). The host sends the core's `edit`, by you, and says what came back */
  taskDoc: { params: { id: string; doc: string; change: TaskDocChange }; result: void };
  /** **Open** on a page for people (`.html`, docs/29-tasks/build/06 FR9): it opens in an editor tab of its own (*likes-flow.html · Add likes*), in the sandboxed viewer of the docs (`docs/36` §4). One tab for each page: opened again, it is shown again */
  taskOpenPage: { params: TaskPageRef; result: void };
  /** The page a tab shows (`TaskPageRef`): its text as the core's panel has it (a file of the folder of task `id`) or as the editor has it (a `path` of the repository: unsaved typing shows), and the tab's title. `text: null`: the page is not there any more. The tab asks again on each `tasksChanged` */
  taskPage: { params: TaskPageRef; result: { title: string; text: string | null } };
  /** *As the agent reads it* (docs/29-tasks/build/05 TK38): the text `vnoc task show <id>` prints, whole, opens in a read-only editor tab (`vnoc-task:/<id>/brief.txt`), read again from the core each time */
  taskOpenBrief: { params: { id: string }; result: void };
  /** `+ document`: asks a name, makes the file through the core, and opens it by the same flow */
  taskAddDoc: { params: { id: string }; result: void };
  /** A row was dropped (docs/29-tasks/build/05 TK24a): onto a row (`under`) or beside one (`before`, `after`). The host sends the core's `move`, by you; the core says the numbers and any refusal */
  taskMove: { params: { id: string; under?: string; before?: string; after?: string }; result: void };
  /** *Move to…* in a row's menu: the host asks for the row, then where beside it, and sends the core's `move` */
  taskMoveTo: { params: { id: string }; result: void };
  /** *Restore a deleted plan…* in the TASKS menu: the host lists the trash (`vnoc/tasksTrash`), newest first, and restores the entry picked */
  taskRestore: { params: void; result: void };
  /** The task the host holds as selected, or null: a page asks once when it starts, then listens for the `taskSelected` event */
  taskSelected: { params: void; result: { id: string | null } };
  /** Selects a task (a click on its row), or none (`null`: the task went; the ✕ of a panel does not send it, each panel closes on its own). The host holds it, tells every page, and brings the canvas up when a task is selected: the panel is in it, unless the click was on the Tasks page (`from: "page"`): that one stays there */
  taskSelect: { params: { id: string | null; from?: "page" }; result: void };
  /** The calls of a tour's written stops that are not on the tour (`vnoc/tourCalls`): the card's `+N`. The core keeps it until the tour's file or a stop's file changes; the page asks when the tour's map is drawn and on each `tour` event */
  tourCalls: { params: { id: TourId }; result: TourCallsAnswer };
  /** ■ Stop (`vnoc tour halt`'s act): the core writes the halt; the agent answers it at its next command. The host asks for the tour again, and the state says `stopping`, then `stopped` */
  tourHalt: { params: { id: TourId }; result: TourHaltAnswer };
  /** `vnoc/tourPin`, as the core answers it: the cover asks it `dry` (why the tour is not pinned, nothing written), and **Commit and Pin** asks it with `commit`. A refusal of the core is the request failing, with its words */
  tourPin: { params: TourPinParams; result: TourPinAnswer };
  /** `vnoc/tourSettings`: the project's two settings (`[tours] ids` and `commit`), read with no params, written with one. The dialog's *Always commit and pin without asking in this project* and the message's **Always Write IDs in This Project** write them */
  tourSettings: { params: { ids?: SettingChoice; commit?: SettingChoice }; result: TourSettingsAnswer };
  /** **Write IDs** on the cover: the host does what the row's **Write IDs for Its Stops** does (it asks to save the stops' files first, writes, and says what it wrote in a message). Answers when it is over */
  tourWriteIds: { params: { id: TourId }; result: void };
  /** the tour that **Commit and Pin…** was chosen for in the host (the row's menu, the **Pin** message): the one the page has not been told of yet, and `null` for none. Taken once: the page asks when it starts, and when `tourDialog` says so */
  tourDialogTake: { params: void; result: { id: TourId; title: string | null } | null };
  /** **Ask for a Tour…** from the TOURS section (`＋`, the empty states): the host brings the canvas page up and tells it to open the ask dialog, filled in from `key` (a node) or `tour` (a row's tour) */
  tourAskOpen: { params: { key?: string; tour?: TourId }; result: void };
  /** where the ask dialog was opened in the host (the node's menu, a row's **Ask for a New Tour**) and no page has been told: the page asks when it starts and when `tourAskDialog` says so; taken once, `null` for none */
  tourAskTake: { params: void; result: { key?: string; tour?: TourId } | null };
  /** a file's diff against HEAD (`git.openChange`): a link of the **Commit and Pin…** dialog. `path` is relative to the opened folder */
  openChange: { params: { path: string }; result: void };
  /** the TOURS section's `⋯` → **Tour Settings…**: the host's two QuickPicks */
  tourSettingsPick: { params: void; result: void };
  /** the row's `🗑` and the `Delete` key, as the row's menu **Delete**: the host asks the core (`vnoc/tourDelete`), closes the tour if it is the open one, and tells the pages with `tourDeleted`. A refusal (a tour being written) is a message in the core's words */
  tourDelete: { params: { id: TourId }; result: void };
  /** **Undo** on a deleted row: the host restores each token (`vnoc/tourRestore`) and asks the list again */
  tourUndo: { params: { tokens: string[] }; result: void };
  /** the TOURS section's `⋯` → **Delete Finished Tours** (private finished tours only): the host asks the core, and tells the pages with one `tourDeleted` for all */
  tourDeleteFinished: { params: void; result: void };
  /** the dialog's **Copy Prompt** (and the host's own **Ask for a Tour…** with no dialog): the host asks the core for the sentence (`vnoc/tourAsk`: `key` the node's, `question`, `depth`, `detail`; with `tour`, that tour's fills the rest), copies it and says the core's words */
  tourAsk: { params: TourAskParams | void; result: void };
  /** the form's prompt, live: the core's sentence for the same parts, with nothing copied and nothing said. `filled` is what a `tour` gave the form */
  tourAskText: { params: TourAskParams | void; result: TourAskAnswer };
  /** the TOURS section's `⋯` → **Import a Tour from JSON…**: the host asks for a file, and the core imports it */
  tourImportFile: { params: void; result: void };
  /** the TOURS section's `⋯` → **Check All Tours**: the host asks the core to check every tour anew, with progress; the rows say what it found */
  tourCheckAll: { params: void; result: void };
  /** the bar's `⋯` → **Open Tour…**: the host's command `vnoc.openTour` (the QuickPick, the selected node's tours first) */
  openTour: { params: void; result: void };
  /** the end card's **Share…**, as the row's menu **Share with the Project**: the host asks the core (`vnoc/tourShare`) and says its words, with **Pin** when the tour is not pinned */
  tourShare: { params: { id: TourId }; result: void };
}

/** extension → webview. No answer. */
export interface Events {
  indexChanged: { revision: number };
  docText: { path: string; text: string };
  /** the whole session, every time it changes: whole snapshots cannot get out of step, and `seq` drops one that arrives late */
  session: Session;
  /** a menu entry that changes only what the canvas draws (not the session): show a card's code, fit the view, start an edit of a card (it shows its code first). `checkKeys`, `setDraft` and `save` are for the extension's test suite: it cannot press keys in a webview. `saveFile` is the Save button of "Save `<file>` to edit here" on a card; `showDocPanel` opens the canvas's doc panel; `docEdit`, `docSetDraft` and `docSave` (`key`: the doc's path) are Edit, typing and Save in a doc panel, on whichever page shows that doc */
  viewCommand: { name: "showCode" | "hideCode" | "fitView" | "edit" | "checkKeys" | "setDraft" | "save" | "showDocPanel" | "docEdit" | "docSetDraft" | "docSave" | "saveFile" | "setSearch" | "focusSearch" | "searchKey" | "stageKey" | "stageClick" | "canvasWidth" | "pinDialog" | "askDialog" | "toursClick" | "setView" | "mapClick" | "showTours" | "tasksClick" | "tasksPageClick" | "openMarks" | "plannedClick" | "clickCard"; key?: string; text?: string; seq?: number };
  /** a call tree arrived: the entry's card shows it in its "Calls" section */
  callTree: { key: string; result: CallTreeResult };
  /** what the host is doing about the call tree of this entry: the canvas draws a spinner for `loading` and a retry for `failed`; `idle` is "nothing in flight" */
  callTreeState: { key: string; state: "loading" | "failed" | "idle"; message?: string };
  /** a probe answered: opening this function would show `count` call cards (0: it calls nothing). `revision` and `epoch` say which index and run of the core */
  callProbe: { key: string; count: number; revision: number; epoch?: number };
  /** the host dropped its probe of this function (a new revision, or nothing draws it any more) */
  callProbeDropped: { key: string };
  /** the host dropped a call tree (stale and nothing wants it, or the oldest unwanted one): the page drops its copy and what it knew of its state */
  callTreeDropped: { key: string };
  /** the core was restarted: every call tree the host held is gone, and so must be the page's (revisions before and after cannot be compared) */
  callTreesReset: Record<string, never>;
  /** the docs tab beside an editor is already open: show this node and stay on it (pinned); `path`: and show this doc of it (a search pick) */
  showNode: { id: string; path?: string };
  /** the set of files with unsaved changes changed: `paths` are all of them, relative to the opened folder, sorted (the whole set, as the session is: nothing to get out of step). A card marks its code while its file is in it */
  dirtyFiles: { paths: string[] };
  /** the list of tours, again (the core said a tour changed, and a page asked for the list before): the whole list, in the core's order */
  tours: { tours: TourRow[] };
  /** the host is asking the core again because it said to (the first build is still running): the core's own words, drawn as a quiet line; `null` when that ended. Sent at each ask */
  toursWaiting: { words: string | null };
  /** the counts of tours through each node, again (a tour changed, or the index did): the whole answer of `vnoc/tourCounts` */
  tourCounts: { counts: Record<string, number> };
  /** **Commit and Pin…** was chosen in the host for this tour (a page that has not started asks `tourDialogTake`): the canvas page shows the dialog. `title` is for the message it proposes */
  tourDialog: { id: TourId; title: string | null };
  /** **Ask for a Tour…** was chosen in the host (a node's menu, a row's **Ask for a New Tour**, `＋`): the canvas page shows the ask dialog, filled in from `key` (a node) or `tour` (a row's tour) */
  tourAskDialog: { key?: string; tour?: TourId };
  /** these tours went to the trash (a delete, or **Delete Finished Tours**): the list shows one row in their place for six seconds, with the core's `words` and **Undo**, which restores every `token` */
  tourDeleted: { ids: TourId[]; tokens: string[]; words: string };
  /** the open tour, again: it changed, or its place did (the host took the core's answer). The whole view, with the place in it; `unreadable` when the file cannot be read now. `null`: no tour is open */
  tour: { id: TourId; view: TourView | TourUnreadable } | { id: null; view: null };
  /** the tasks' store moved, or the code the rows were made against did (`vnoc/tasksChanged`): ask again for what is shown */
  tasksChanged: { rev: number };
  /** the selected task, again (a click, or the task went); null: none. A click that is not on the Tasks page says it again for the task that is selected already: a panel whose ✕ closed it opens again. `from: "page"`: the click was on the page, which opens its own panel */
  taskSelected: { id: string | null; from?: "page" };
  /** the Tasks page was told to open *Your turn* over the List (a page that is being opened learns it from its own element, as the docs tab learns its node) */
  tasksPage: { turn?: boolean };
  /** the window's focus moved (from the tree, the page, or a command); null: *All tasks* */
  taskFocused: { focus: string | null };
  /** the status bar's count was clicked: the TASKS section shows *Your turn* (the page unfolds it and sets the filter) */
  tasksShow: { filter: "turn" | "node" };
  /** **Show Planned Nodes** was switched, or the ghosts the host holds changed: ask `tasksOnCode` again (the structure itself comes again as `indexChanged`: the host lays the ghosts into it) */
  onCodeChanged: { shown: boolean };
  /** A task was selected, wherever it was (again too): the TASKS tree shows its row. The window's focus, when the task is outside it, has been moved to the top first */
  taskRevealed: { id: string };
}

/** webview → extension, no answer. */
/** The documents viewer of a task's panel as laid out (what the extension's test suite reads): the document it shows, and the body's height against the most it may be. */
export interface ViewerDrawn {
  /** the file or path of the document shown */
  at: string;
  /** its place among the task's own, null for one from above */
  n: number | null;
  /** the title of the task above it is from, null when it is the task's own */
  from: string | null;
  page: boolean;
  /** the page is in a frame */
  framed: boolean;
  /** the body's height in px, and the most the viewer may be (the panel's visible height) */
  height: number;
  max: number | null;
  /** the words are longer than the body and scroll inside it */
  scrolls: boolean;
  /** the dropdown's rows while it is open; 0 shut */
  options: number;
}

export type Notes =
  | { type: "intent"; context: ContextId; intent: Intent } // the one way a webview changes the session
  | { type: "rendered"; context: string; visible: number; hidden: number; callCards: number; chevrons: number } // the extension's test suite uses it; `context`: the context the canvas drew; `callCards`: call cards drawn; `chevrons`: function and class cards that show a chevron for their calls
  | { type: "cardsDrawn"; keys: string[]; onScreen: string[] } // `keys`: the function and class cards on the canvas's screen that show nothing of their calls yet, the one to look at first first: the host probes those. `onScreen`: every function and class card on screen, with or without structure children: the host's prefetch of the selected one is for those
  | { type: "chipsDrawn"; chips: { id: string; label: string; active: boolean; dot?: "pulsing" | "still" }[] } // the bar's context chips changed (none: one context); a tour's chip has a writing dot while it is being written (`pulsing`, or `still` with no news): the extension's test suite uses it
  | { type: "drafts"; page: Page; drafts: Draft[] } // a page's drafts (`page`: the canvas, or the docs tab: the host merges both into one copy), the whole list: the host keeps a copy so a closed canvas does not lose them (§7, 9.5c). At once when a draft starts, changes state or goes; 500 ms after the last keystroke for typing; at once when the page is hidden
  | { type: "draftsDrawn"; count: number; label: string } // the bar's "N unsaved drafts" chip changed (`count` 0, `label` "": no chip): the extension's test suite uses it
  | { type: "warned"; level: "none" | "warning" | "error"; text: string } // the bar's ⚠ changed: the extension's test suite uses it
  | { type: "sidebarRendered"; context: string; rows: number; selected: string | null; inView: boolean; drawn: boolean; height: number } // one panel of the STRUCTURE view drew (`context`: whose panel): how many rows, which one is selected (the active context's, or null), whether the list is scrolled to it (`inView`: read from the element), whether its row is in the page (`drawn`: the virtualizer put it there; a different fact), and how high the list is in px (0: the view is hidden or not laid out, and nothing can be in view). The extension's test suite uses it
  | { type: "structureShown"; context: string; width: number; rows: { id: string; name: string; boxes: { description: [number, number] | null; marks: [number, number] | null; state: [number, number] | null; tours: [number, number] | null; cursor: [number, number] | null; actions: { at: [number, number]; shown: boolean } | null } }[] } // the STRUCTURE view's rows as laid out, while the suite holds a width or a row hovered (`width:` and `hover:` of `tasksClick`, prefixed `structure:`): `width` is the list's, in px; `name` the characters of the row's name that show; `boxes` where each part stands across the row in px from its left edge, and the column kept for the buttons with whether they show in it (TK25c): the extension's test suite uses it
  | { type: "plannedSwitch"; pressed: boolean; label: string } // the canvas bar drew the button of **Show Planned Nodes** (`label`: its tooltip): the extension's test suite uses it
  | ({ type: "onCodeDrawn" } & OnCodeDrawn) // a surface drew the plan on the code: its ghosts, its marks, and on the canvas the lens (the extension's test suite uses it)
  | { type: "codeShown"; key: string; dirty: boolean; text: string } // a card drew the code it read (`key`: the card's id; `text`: as Monaco shows it, the first line's indent taken off the others; `dirty`: whether the card showed its "unsaved in editor" mark when it drew): the extension's test suite uses it
  | { type: "editState"; key: string; state: "closed" | "reading" | "editing" | "saving" | "conflict" | "gone"; elsewhere: boolean; mark: string | null } // a card's code is in this state (`key`: the card's id; posted when it shows its code and whenever the state or `elsewhere` changes; `elsewhere`: the card says "Being edited in another card", or the doc panel "Already being edited in the canvas"; `mark`: which line is above the code, `saveFirst`, `saving`, `elsewhere`, `state`, `notice`, `refusal`, `busy`, or null): the extension's test suite uses it
  | { type: "htmlDocState"; key: string; state: "ready" } // an HTML doc's page (`key`: the doc's path) loaded in its frame and the viewer's runtime inside it said so (`ready`), each time it loads, a new text included: the extension's test suite uses it
  | { type: "keysChecked"; found: boolean; target: string; taken: string[]; hosts: number } // the answer to the viewCommand `checkKeys`: the page dispatched keys at the editor of a code card (`found`: there was one, `target`: its tag, `hosts`: how many code areas the page had, editor made or not), and these were taken by something other than the editor (React Flow's Space, say): the extension's test suite uses it
  | { type: "searchDrawn"; query: string; ids: string[]; docs: string[]; total: number; notes: string[]; ms: number; trip: number } // the STRUCTURE view drew the rows of an answer (`query`: the box's text it answers, `ids`: the node rows in order, `docs`: the doc rows' `doc_path`s in order, `total`: how many matched before the limit, `notes`: the lines drawn under the box about its filters, `ms`: from the change of the box to the draw, `trip`: from sending the request to the draw): the extension's test suite uses it
  | { type: "docsShown"; pinned: string | null; node: string | null; doc: string | null } // the docs tab shows this: `pinned`: the node it is held on (a Missing node's carries `MISSING_PIN`), `node`: the node it draws, `doc`: the doc's path (null: none yet): the extension's test suite uses it
  | {
      type: "tasksPageDrawn";
      /** the view on screen */
      view: "overview" | "list" | "board" | "order" | "backlog";
      /** the Overview as drawn: null while another view shows, or before the core has answered */
      overview: OverviewDrawn | null;
      /** the Order as drawn: null while another view shows */
      order: OrderDrawn | null;
      /** the Backlog as drawn: null while another view shows */
      backlog: BacklogDrawn | null;
      /** the Board as drawn: null while another view shows */
      board: BoardDrawn | null;
      /** the focus as drawn: its id, null at *All tasks* */
      focus: string | null;
      /** `code ▾` as drawn: `all` · `focus` · `node` */
      code: "all" | "focus" | "node";
      /** what the code filter says it filters by, as the core said it (`On blog/store`); null when none is on */
      on: string | null;
      /** the head's words: the project's name, then each task above the focus and the focus: `Miniblog`, `1 Add likes`. At the top it is the name alone, a title and not a link */
      crumbs: string[];
      /** the `[←]` is drawn: only when there is a focus */
      back: boolean;
      /** the line over the rows: `6 leaves · 1 doing · …` */
      summary: string;
      group: string;
      show: string;
      /** `number`, `-changed`: as the core says it; null: the plan's order */
      sort: string | null;
      search: string;
      /** with a search: how many rows it found */
      found: number | null;
      total: number;
      /** the columns drawn, by their head's word, in order */
      columns: string[];
      /** the columns the page was told to hide */
      hidden: string[];
      /** *Your turn* is open over the List, and the count on its button */
      turnOpen: boolean;
      turnCount: number | null;
      selected: string | null;
      /** the page's panel is showing this task (null: closed) */
      panel: string | null;
      /** the page's panel's width in px as laid out; null while it is closed or under the rows */
      panelWidth: number | null;
      /** the page's panel's documents viewer as laid out (null: closed, or the task has no document) */
      panelViewer: ViewerDrawn | null;
      /** the blocks of the page's panel, as drawn, in order: each one's name and count (empty while the panel is closed) */
      panelBlocks: { name: string; count: number | null; waits?: { mode: string; items: { number: string | null; group: boolean; open: boolean; depth: number; words: string | null }[] } | null }[];
      /** the one line instead of rows: no store, no plan */
      message: string | null;
      /** the two lines of what a plan is, and the line to copy; null when it is not drawn */
      hint: { lines: string[]; copy: string } | null;
      /** the quiet line over the rows: `2 tasks could not be read` */
      problems: string | null;
      /** the heads of the groups, with their counts */
      groups: { title: string; count: number }[];
      /** how many rows there are to draw, and how many were drawn (a plan of a thousand draws what is on screen) */
      rowsTotal: number;
      rowsDrawn: number;
      /** the rows that were drawn, in order (not the ones below the screen) */
      rows: { id: string; number: string | null; line: string; state: string; size: string; due: string | null; kind: string | null; changed: string | null; depth: number; open: boolean | null; selected: boolean; matched: boolean; touch: string | null; children: { count: number; words: string } | null }[];
      /** the names in the head (the project's, each task above the focus and the focus) that carry the dim count of a parent outside its limit of children, with its tooltip */
      headChildren: { name: string; count: number; words: string }[];
      /** the page is narrower than the width at which its panel goes under the rows */
      narrow: boolean;
      /** the legend (`?`) is open */
      legend: boolean;
      /** the panel's head, when it is open: the number and the line of the task */
      panelHead: string | null;
    } // the Tasks page drew this: the extension's test suite uses it
  | { type: "tasksDrawn"; crumbs: string[]; folded: boolean; filter: "all" | "node" | "turn"; on: string | null; yourTurn: number | null; turn: { id: string; number: string | null; mark: string; line: string; about: string; waited: string | null; button: string }[]; count: number; empty: string | null; selected: string | null; /** whether the selected row is wholly inside the list as scrolled; null with no such row on screen */ inView: boolean | null; dropped: string | null; legend: { marks: { mark: string; state: string; words: string }[]; roles: { mark: string; role: string; words: string }[] } | null; rows: { id: string; number: string | null; mark: string; role: string | null; line: string; node: string | null; bar: string[]; chips: string[]; children: { count: number; words: string } | null; right: string | null; count: string | null; dropped: string | null; depth: number; open: boolean | null; selected: boolean; controls: string[]; touch: string | null; shown: { name: string; bar: boolean; right: string | null; boxes: { bar: [number, number] | null; count: [number, number] | null; chips: [number, number] | null; right: [number, number] | null; actions: { at: [number, number]; shown: boolean } | null } } | null }[]; width: number } // the sidebar's TASKS section drew this (`crumbs`: the focus bar's path, the project first; empty with no bar; `legend`: what `?` lists while it is open, the core's words; `node`: the address a leaf's node name is drawn from, `bar`: a parent's bar as `n state`, `chips`: `↩ 1`) (`children`: the dim count after the name of a parent outside its limit of children, with its tooltip) (`width`: the tree as wide as drawn, in px; `shown` of a row: the characters of its name that show, whether its bar is drawn, the text of its right side that shows, `boxes`: where each part of its right side stands across the row in px from its left edge, and the column kept for the buttons with whether they show in it, read from the page as laid out) (`filter`: the list it shows, `on`: what the **On the selected node** list says it is filtered by (`On blog/store`), `touch`: how a row touches that node as drawn (`· reads 1.2.1`), `yourTurn`: the count on its title, `turn`: *Your turn*'s rows as drawn when that is the filter, `count`: the tasks it names in its header, `empty`: the sentence of an empty tree, `rows`: each row drawn, the core's words as they were drawn (`count`: `1/7`, `dropped`: `2 dropped`, `open`: null for a row nothing is under, `controls`: what the row draws on its hover, from the core's `allows`: `add` (the `+`) and `move` (the menu and the drag)), `dropped`: the line that counts dropped tasks): the extension's test suite uses it
  | {
      type: "taskDrawn";
      id: string | null;
      tab: "brief" | "log";
      gone: string | null;
      head: { number: string | null; mark: string; role: string | null; line: string; state: string; held: string | null; node: string | null } | null;
      under: string | null;
      /** the size at *As the agent reads it* */
      agentSize: string | null;
      holder: string | null;
      sections: {
        proposed: string[];
        started: string | null;
        sentBack: { by: string; when: string; text: string } | null;
        handoff: { by: string; next: string | null; tried: string | null; watchOut: string | null } | null;
        changedSince: string[];
        /** the task's description, its own or the one above it, and the title of the task above that says it (null when it is the task's own) */
        description: string | null;
        descriptionFrom: string | null;
        write: { role: string; word: string; mark: string; node: string; name: string; kind: string; file: string | null; why: string | null; place: string; implied: { path: string; says: string }[]; edit: boolean }[];
        reads: { role: string; word: string; mark: string; node: string; name: string; kind: string; file: string | null; why: string | null; place: string; implied: { path: string; says: string }[]; edit: boolean }[];
        about: { role: string; word: string; mark: string; node: string; name: string; kind: string; file: string | null; why: string | null; place: string; implied: { path: string; says: string }[]; edit: boolean }[];
        waitsFor: { number: string | null; line: string; mark: string; named: string | null; reason: string; node: string | null; more: number }[];
        waitedForBy: { number: string | null; line: string; mark: string; named: string | null; reason: string; node: string | null; more: number }[];
        /** what the leaves under the task meet outside it: the leaf outside, the one under the task (null when it is that leaf), the node, the situation's name */
        meets: { number: string | null; line: string; mine: string | null; node: string; name: string }[];
        check: string | null;
        rules: { lines: string[]; from: string; source: string }[];
        /** its documents in their order (`n`: the place among its own, null for one from a task above; `from`: the title of the task above, null when it is its own) */
        documents: { docs: { n: number | null; kind: string; name: string; at: string; doc: string | null; lines: number; always: boolean; why: string | null; from: string | null; missing: boolean; page: boolean }[]; unknown: string[] };
        fields: { id: string; kind: string | null; kindIcon: string | null; labels: string[]; made: string | null; skills: string[]; assigned: string | null; assignedFrom: string | null; assignedKind: string | null; noCode: boolean; noCodeFrom: string | null; noCodeKind: string | null; lines: { name: string; text: string; from: string | null; kind: string | null }[]; instructions: { text: string; kind: string; from: string | null }[] };
      } | null;
      children: { id: string; number: string | null; mark: string; line: string; state: string; count: string | null; right: string | null; bar: string[] }[];
      dropped: { id: string; number: string | null; mark: string; line: string; state: string; count: string | null; right: string | null; bar: string[] }[];
      plan: string | null;
      buttons: { verb: string; label: string; primary: boolean }[];
      log: { when: string; by: string; kind: string; text: string }[];
      handover: string | null;
      copied: boolean;
      title: string;
      controls: string[];
      mono: string[];
      /** the blocks of the Brief tab as drawn, in order: each block's name and the count at it (null: a block with none) */
      blocks: { name: string; count: number | null; waits?: { mode: string; items: { number: string | null; group: boolean; open: boolean; depth: number; words: string | null }[] } | null }[];
      /** each document of the Documents block whose words are drawn: its file and how many lines of it */
      docsShown: { file: string; lines: number }[];
      /** the documents viewer as laid out: the document it shows and how tall its body is (null: the task has no document) */
      viewer: ViewerDrawn | null;
      /** the addresses of the rows that say *planned: not shown* */
      notShown: string[];
    } // the canvas's task panel drew this (`blocks`: each block of the Brief tab, read from the page as drawn; `docsShown`: the lines of each document drawn; `sections`: what the Brief tab drew from the core's sections, in its words; `mono`: the text of the panel that is set in the editor's font, read from the page as drawn: addresses, commands and ids and nothing else; `plan`: a proposed task's summary line, `buttons`: the verbs it has, in the order drawn; `id`: the selected task, null: no panel; `gone`: the core's words when the task is not in the store any more; `head`: its row's words; `under`: the line above it, `holder`: who has it; `children` and `dropped`: a parent's rows, each with its bar as `n state`; `log`: the entries, oldest first; `handover`: what `▶` copies, `copied`: it was just copied, `title`: its own title as written, `controls`: what the panel draws to edit it, from the core's `allows`: `title`, `description`, `why` (on each touch) and `documents` (`✎` on a file, `+ document`)): the extension's test suite uses it
  | { type: "docPanel"; open: boolean; node: string | null } // the canvas's doc panel (the bar's ⓘ) opened or closed, and the node it shows: the extension's test suite uses it
  | { type: "searchDim"; query: string; dimmed: string[] } // the canvas applied an answer of `searchCards` (`query`: the text it answers, `dimmed`: the ids of the cards it dimmed, the selected one never among them; a call card with no key is dimmed), and once with `dimmed: []` when the search ended: the extension's test suite uses it
  | { type: "searchFocused"; focused: boolean; text: string } // the STRUCTURE view handled the view command `focusSearch` (*V-NOC: Search…*): `focused`: the cursor is in the box now, `text`: what the box holds: the extension's test suite uses it
  | { type: "stageListens"; tour: string; listening: boolean } // the tour's stage subscribed to the host's viewCommand (`listening: true`), or stopped (`false`): the extension's test suite sends a stage action only when the stage of the open tour listens (a page that is gone cannot say it stopped: the host clears it when the canvas closes)
  | { type: "handled"; seq: number } // the stage handled the viewCommand `stageKey` or `stageClick` that carried this `seq`: the extension's test suite uses it (the ticket of an action)
  | { type: "stageDrawn"; seq: number; reducedMotion: boolean; tour: string; mode: "cover" | "step" | "end"; stop: string | null; step: string | null; kind: string | null; header: string; title: string | null; text: string | null; position: string; next: string; unseen: number; firstUnseen: string | null; calls: number[]; code: { first: number; text: string } | null; lit: number[]; thin: number[]; scrolledTo: number; coloured: number; asWritten: { commit: string; lit: number[] } | null; switch: "now" | "written" | null; checkFrom: string | null; checkAt: string | null; stopChecks: Record<string, string | null>; markdown: { lists: number; tables: number; fences: number; diagrams: number; drawn: number; failed: number }; textLarge: { button: boolean; open: boolean; text: string | null; position: string | null }; beat: string; nextState: string; nextLabel: string; sentence: string | null; adding: string | null; fade: boolean; segments: { total: number; planned: number; filled: number }; pin: string | null; reason: string | null; offers: string[]; layout: StageLayout } // the tour's stage drew this (`header`: the header's words, `position`: "stop 3 of 10 · 2 of 5", `next`: the primary button's word, `unseen`: the core's count the end card says, `calls`: the file lines of the code that lead to a later stop (a jump), `code`: the pane's text and the file line it starts at, `lit` and `thin`: the file lines drawn lit and with the thin mark, `scrolledTo`: the line at the top of the pane, from 0, `coloured`: the tokens of the code pane drawn in a syntax colour, `asWritten`: the pane shows the pinned commit's code (its short commit, and the file lines lit), `switch`: which of Now / As Written is chosen when the switch is offered, `checkFrom`: where the view's freshness came from (`memory`, `record` or `check`), `checkAt`: when that check was made (the state file's `check.at`), `stopChecks`: each stop's word from the check (`changed`, `gone`, `moved`, or null), `textLarge`: the `⤢` button is on the stage, the large text is open, the text it shows (its rendered words) and the position its bar says, `markdown`: what the step's text drew: its lists, tables, code fences, diagrams, and how many diagrams were drawn or failed to be, `beat`: finished / writing / stopping / stopped / quiet, `nextState`: ready / planned / adding (the last two are dim), `nextLabel`: the primary button's words, `sentence`: what a step that is not written says in place of its text, `adding`: the line under the last written step of a tour with no plan, `fade`: the text is fading in where the grey bars were, `segments`: the foot's segments, all of them, the dotted ones, the filled ones, `pin`: the cover's pin line (`pinned at f4d6e15`, `not pinned`; null elsewhere and while the tour is written), `reason`: the line under `not pinned`, in the core's words, `offers`: the lines the cover offers, each with its button's words after ` | `, `layout`: how the dock is laid out and whether anything is cut): the extension's test suite uses it
  | { type: "stageWaits"; tour: string; step: string | null; view: Wait; code: Wait; written: Wait; codeDrawn: boolean; ticketKnown: boolean; place: string | null } // what the tour's stage is waiting for, sent when any of it changes (the extension's test suite puts it in the message of a wait that failed): `view`: the tour's view (the host's answer), `code`: the code of the stop as it is now, `written`: the stop as it was written (`tourCode`), each asking / answered / error, or `none` when the step needs none; `codeDrawn`: the page counts the code as drawn (the drawing is held back until it is); `ticketKnown`: the host's last ticket has come; `place`: where the page holds the tour to be (`cover`, `end` or a step id; null before the view)
  | { type: "toursDrawn"; folded: boolean; mode: "list" | "route"; count: number; header: string; view: "all" | "on"; buttons: string[]; empty: string | null; asks: string[]; list: { id: string; title: string; words: string; line2: string; stateWord: string | null; question: string | null; active: boolean; clickable: boolean; mark: "writing" | "playing" | null; stop: boolean; stopPlaying: boolean }[]; route: { id: string; kind: "stop" | "step"; text: string; mark: string | null; current: boolean; number: number | null; description: string | null; struck: boolean; depth: number }[]; deleted: { ids: string[]; words: string; after: string | null }[]; foot: { text: string; stop: boolean } | null; more: boolean; waiting: string | null; strip: { writing: string | null; stop: boolean; playing: string | null; stopPlaying: boolean } | null; routeHeader: { writing: string | null; stop: boolean; stopPlaying: boolean } | null} // the sidebar's TOURS section drew this (`view`: which list, `buttons`: the two view buttons' words, `empty`: the empty state's sentence when the second view has no tour, `asks`: the texts of the buttons of an empty state that ask for a tour (**Ask for One**, **Copy a Request for `name`**), `line2` of a row: its second line in this view (the core's `on.words` in the second view), `mode`: the list or the open tour's route, `count`: the rows it has, `header`: the route header's words, `list`: each row's title and the core's `words`, `deleted`: the rows that say a tour was deleted (the core's words, with Undo; `after`: the row above it), `route`: each stop and step with its mark, `foot`: the route's foot line and whether the ■ Stop is on it, `strip`: the line under the section's header (`writing`: `● writing`, or `● 2 writing`, and `stop`: its Stop button; `playing`: `▶ title` of the open tour while the list is shown, and `stopPlaying`: its button), `routeHeader`: the route header's `● writing` and its Stop, and whether its labelled **Stop Playing** is there, a row's `mark`: `writing` or `playing`, `stop` and `stopPlaying`: its always-shown buttons, `more`: the `◌ …` row under the last stop of a tour with no plan, `waiting`: the core's words while the host asks again for the list, null otherwise): the extension's test suite uses it
  | { type: "mapDrawn"; tour: string; cards: { id: string; number: number; mark: string; here: boolean; callLine: number | null; description: string | null; struck: boolean; planned: boolean; writing: boolean; off: number }[]; heavy: string[]; edges: string[] } // the tour's map drew these cards (`off`: the card's `+N`, the calls not on the tour, 0 for none, `mark`: seen / here / ahead / planned, `here`: the ring, `callLine`: a call card's line), the ids of the heavy edges, and every edge as `source->target:call|node`: the extension's test suite uses it
  | { type: "askDialog"; dialog: { about: string | null; question: string; agentDepth: boolean; depth: number; size: string | null; detail: string; prompt: string } | null } // the **Ask for a Tour** dialog changed (null: it is closed): the node's chip, the question, the *Let the agent decide* box, the depth, the core's size of that depth, the detail, and the prompt as the core gave it: the extension's test suite uses it
  | { type: "pinDialog"; dialog: { tour: string; files: string[]; message: string; always: boolean; error: string | null } | null } // the **Commit and Pin…** dialog changed (null: it is closed): the files it lists, the message in its box, the check box, and the line it shows when a commit failed: the extension's test suite uses it
  | { type: "tourChips"; surface: "canvas" | "sidebar"; chips: { id: string; tours: number; tip: string }[] } // the nodes on `surface` (cards on the canvas, rows of the structure that are drawn) that show `▶ N`, and the chip's tooltip: the extension's test suite uses it
  | { type: "tourBar"; crumbs: string[]; moved: boolean; back: boolean; agent: string | null; stop: boolean } // the bar in a tour context drew these crumbs (the stops from the first to the current one), says `moved by the agent` (`moved`), and its `←` is enabled (`back`); `agent` is its words about the agent (`writing 6/10`, `stopping`, `stopped`, `no news`; null when the tour is finished) and `stop` is whether the ■ is on it: the extension's test suite uses it
  | { type: "viewport"; context: string; x: number; y: number; zoom: number } // a canvas was panned or zoomed (the view `context` now has): the extension's test suite uses it
  | { type: "close" } // the docs tab
  | { type: "error"; message: string }; // a page crashed while drawing: the host logs it, and the test suite fails on it

// What actually travels. `postMessage` carries one of these:
export type RequestMessage = { [M in keyof Requests]: { type: "req"; id: number; method: M; params: Requests[M]["params"] } }[keyof Requests];
export type ResponseMessage = { type: "res"; id: number; result: unknown } | { type: "res"; id: number; error: string; /** the core said to ask again (`data.askAgain`): a page asks again, it does not show an error */ askAgain?: true };
export type EventMessage = { [E in keyof Events]: { type: "event"; name: E; data: Events[E] } }[keyof Events];

/** Where one of the stage's answers is: not needed by the step, asked and not come, come, or failed. */
export type Wait = "none" | "asking" | "answered" | "error";

/** How the stage is laid out, measured in the page after it drew (`stageDrawn.layout`): the suite checks a narrow canvas with it. */
export interface StageLayout {
  /** the canvas the stage is in is under 640 px wide */
  narrow: boolean;
  /** the stage is folded to the mini bar */
  folded: boolean;
  /** the code and the text are one above the other */
  stacked: boolean;
  /** the height of the canvas the stage is in (the grip's limit is a share of it) */
  canvasHeight: number;
  /** the stage's width and height */
  width: number;
  height: number;
  /** the code pane's height, and how many lines of code are whole in it */
  codeHeight: number;
  codeRows: number;
  /** lines of the code that are wrapped onto more than one row */
  wrapped: number;
  /** the code pane scrolls sideways: a line is cut at its edge */
  codeCut: boolean;
  /** the foot's primary button and every icon of the header are inside the stage's box (nothing is clipped, `Next` is reachable); the names of those that are not */
  outside: string[];
  /** the `▾ N more lit lines` chip's box overlaps a row of code that is in view (it must never: null when there is no chip) */
  chipOverCode: boolean | null;
  /** the cover's parts, top to bottom, by their `data-part` (empty off the cover) */
  coverParts: string[];
}
