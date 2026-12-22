import * as vscode from "vscode";

import { languageExtensions } from "@vnoc/shared/languages.ts";
import type { Draft, EditSaveParams, EditStartParams, Events, LanguageInfo, Notes, Page, Range } from "@vnoc/shared/messages";
import type { ContextState, Intent } from "@vnoc/shared/session.ts";
import { AttentionView } from "./attentionView";
import { CallTrees } from "./callTree";
import { type AskToDropId, Commands, type Locate } from "./commands";
import { CliSetup } from "./cliSetup";
import { Core, watchFiles } from "./core";
import { DraftCopy, type Notify, showNotification } from "./draftCopy";
import { DirtyFiles } from "./dirtyWatch";
import { DRAFT_SCHEME, DraftDocs } from "./draftDocs";
import { Docs } from "./docs";
import { coreStopped, facts, helpAndFeedback, reportIssue } from "./help";
import { LogTee } from "./report";
import { CANVAS, DOCS, Surfaces, TASKS_PAGE } from "./surfaces";
import { callLookup } from "@vnoc/shared/calls.ts";
import { slowdown } from "@vnoc/shared/slowdown.ts";
import { createHandlers } from "./relay";
import { SessionStore } from "./session";
import type { TaskButton, TaskPanelState, TasksPageState } from "@vnoc/shared/tasks.ts";
import { TaskActions, insideRepo } from "./taskActions";
import { pickNode } from "./pickNode";
import { TASK_SCHEME, TaskPlanFiles, briefUri, docUri } from "./taskPlanFiles";
import { Tasks } from "./tasks";
import { Tours, tourContext, vnocIsAbove } from "./tours";
import { stoppable } from "@vnoc/shared/tourWriting.ts";
import { type Level, TourActions } from "./tourActions";
import * as path from "path";
import { readingStarts, readingTheCode } from "./progress";
import { registerSidebar } from "./sidebarView";
import { moveAllToTrash, moveToTrash, restoreEntry } from "./trash";

/** How long after the extension starts it checks for drafts a closed canvas left: the tabs of the window are read by then, and a canvas tab VS Code restores is not mistaken for a missing one. */
const START_CHECK_MS = 1500;

// Wires the pieces together: the core, the session, the webview tabs and the STRUCTURE view, NEEDS ATTENTION, the commands. Nothing here decides anything.

/** What the webview last said it drew (for the test suite). */
type Rendered = { context: string; visible: number; hidden: number; callCards: number; chevrons: number };
let rendered: Rendered | undefined;
/** Every drawing a webview reported, in order (for the test suite). */
const renderedPosts: Rendered[] = [];
const renderWaiters: ((r: Rendered) => void)[] = [];

/** What the STRUCTURE view last said it drew (for the test suite). */
type SidebarRendered = { context: string; rows: number; selected: string | null; inView: boolean; drawn: boolean; height: number };
const sidebarPosts: SidebarRendered[] = [];
/** The answers the STRUCTURE view drew for its search box (for the test suite). */
const searchDrawnPosts: { query: string; ids: string[]; docs: string[]; total: number; notes: string[]; ms: number; trip: number }[] = [];
/** What the canvas said it dimmed for the sidebar's search (for the test suite). */
const searchDimPosts: { query: string; dimmed: string[] }[] = [];
/** What the docs tab said it shows (for the test suite). */
const docPanelPosts: { open: boolean; node: string | null }[] = [];
const docsShownPosts: { pinned: string | null; node: string | null; doc: string | null }[] = [];
/** What the STRUCTURE view said when it handled `focusSearch`: whether the cursor is in the box, and what the box holds (for the test suite). */
const searchFocusedPosts: { focused: boolean; text: string }[] = [];
/** What the tour's stage drew, each time it changed (for the test suite). */
const stagePosts: Extract<Notes, { type: "stageDrawn" }>[] = [];
const stageWaitPosts: Extract<Notes, { type: "stageWaits" }>[] = [];
/** The tickets of the test api's stage actions: one counter for all of them, and who waits for the page's `handled` of each. */
let actionSeq = 0;
/** The last ticket SENT to a page: a ticket that was given and still waits (or was cancelled) is not one the page has been sent. */
let sentSeq = 0;
const handledWaiters = new Map<number, () => void>();
/** What happened to the tours' stage, in time order (`at` is `Date.now()`): the actions sent and handled, each `vnoc/tourGo`, each place the pages were told. For the suite's failed waits. */
const stageTrail: { at: number; tour: string | null; what: string }[] = [];
const actionTours = new Map<number, string | null>();
const trail = (tour: string | null, what: string) => {
  stageTrail.push({ at: Date.now(), tour, what });
  if (stageTrail.length > 400) stageTrail.splice(0, stageTrail.length - 400);
};
/** The tour whose stage listens to `viewCommand` (its page's `stageListens`); null: none. An event sent to a page before it listens is lost, so a stage action of the test api waits for this. */
let stageListening: string | null = null;
/** The stage actions that wait for their tour's stage to listen, oldest first: sent in this order, or cancelled (never sent). */
const waitingActions: { n: number; tour: string; send(): void; cancel(why: string): void }[] = [];
/** The stage of `tour` listens (`listening`) or stopped. A stage that listens sends the actions that waited for it, in order. */
const stageListens = (tour: string, listening: boolean) => {
  if (!listening) {
    if (stageListening !== tour) return trail(tour, "the stage stopped (it was not the one that listened)");
    stageListening = null;
    return trail(tour, "the stage stopped");
  }
  stageListening = tour;
  trail(tour, "the stage listens");
  for (const waiting of waitingActions.filter((w) => w.tour === tour)) {
    waitingActions.splice(waitingActions.indexOf(waiting), 1);
    waiting.send();
  }
};
/** What the stage actions that wait for a tour do when the tour is not the open one any more (its context closed, or another tour came), and `all` when the canvas closed: they are never sent. */
const cancelWaitingActions = (open: string | null, why: string, all = false) => {
  for (const waiting of waitingActions.filter((w) => all || w.tour !== open)) {
    waitingActions.splice(waitingActions.indexOf(waiting), 1);
    waiting.cancel(why);
  }
};
/** What the tour's map drew, each time it changed (for the test suite). */
const mapPosts: Extract<Notes, { type: "mapDrawn" }>[] = [];
/** What the bar said in a tour context (for the test suite). */
const barPosts: Extract<Notes, { type: "tourBar" }>[] = [];
/** The viewport each canvas last reported, by context (for the test suite). */
const viewports: Record<string, { x: number; y: number; zoom: number }> = {};
/** What the **Commit and Pin…** dialog was, each time it changed (for the test suite). */
const pinDialogPosts: Extract<Notes, { type: "pinDialog" }>[] = [];
/** What the **Ask for a Tour** dialog was, each time it changed (for the test suite). */
const askDialogPosts: Extract<Notes, { type: "askDialog" }>[] = [];
/** What the sidebar's TOURS section drew, each time it changed (for the test suite). */
const toursPosts: Extract<Notes, { type: "toursDrawn" }>[] = [];
/** What the sidebar's TASKS section drew, each time it changed (for the test suite). */
const tasksPosts: Extract<Notes, { type: "tasksDrawn" }>[] = [];
/** The key the Tasks page keeps its state under, for the workspace. */
const TASKS_PAGE_KEY = "vnoc.tasksPage.v1";
const TASK_PANEL_KEY = "vnoc.taskPanel.v1";
/** What the Tasks page drew, each time it changed (for the test suite). */
const tasksPagePosts: Extract<Notes, { type: "tasksPageDrawn" }>[] = [];
/** The key **Show Planned Nodes** is kept under, for the workspace: off until it is switched on. */
const PLANNED_KEY = "vnoc.showPlanned.v1";
/** How the canvas bar last drew the button of **Show Planned Nodes** (for the test suite). */
let plannedSwitch: Extract<Notes, { type: "plannedSwitch" }> | null = null;
/** What each surface drew of the plan on the code, each time it changed (for the test suite). */
const onCodePosts: Extract<Notes, { type: "onCodeDrawn" }>[] = [];
/** What the STRUCTURE rows were as laid out, each time it changed while the suite held a width or a row (for the test suite). */
const structurePosts: Extract<Notes, { type: "structureShown" }>[] = [];
/** What the canvas's task panel drew, each time it changed (for the test suite). */
const taskPosts: Extract<Notes, { type: "taskDrawn" }>[] = [];
/** The nodes that showed `▶ N`, by surface, as each page last said (for the test suite). */
const tourChipPosts: Extract<Notes, { type: "tourChips" }>[] = [];
/** What the cards drew of their code (for the test suite). */
const codeShownPosts: { key: string; dirty: boolean; text: string }[] = [];
/** What the cards said about their edit state (for the test suite). */
const editStatePosts: { key: string; state: string; elsewhere: boolean; mark: string | null }[] = [];
/** Each time an HTML doc's page loaded in its frame in a panel (for the test suite). */
const htmlDocStatePosts: { key: string; state: string }[] = [];
/** The answers of the pages to "check the keys of a code editor" (for the test suite). */
const keysCheckedPosts: { found: boolean; target: string; taken: string[]; hosts: number }[] = [];

/** What the bar's ⚠ last said (for the test suite). */
type Warned = { level: "none" | "warning" | "error"; text: string };
let warned: Warned | undefined;
/** The context chips the bar last drew (for the test suite). */
let chips: { id: string; label: string; active: boolean; dot?: "pulsing" | "still" }[] = [];
const warnedWaiters: (() => void)[] = [];
/** What the bar's "unsaved drafts" chip last said (for the test suite): the canvas page's last post, and `count` 0 (no chip) while no canvas page is open. */
let draftsChip = { count: 0, label: "" };

let core: Core | undefined;
/** Pages that crashed while drawing (for the test suite). */
const webviewErrors: string[] = [];

export function activate(ctx: vscode.ExtensionContext) {
  // the channel is wrapped so the last lines of the log can be copied into a bug report (the API cannot read a channel back)
  const output = new LogTee(vscode.window.createOutputChannel("V-NOC"));
  let panels: Surfaces;
  const attention = new AttentionView();
  let commands: Commands;

  /** The core has a new index: every open page (the tabs and the STRUCTURE view) asks for the new structure. */
  const indexChanged = (revision: number) => {
    callTrees.indexChanged(revision); // stale trees are fetched again 800 ms after the last change
    panels.emit("indexChanged", { revision });
    tours.indexChanged(); // `▶ N` is by the structure's keys
  };
  /** What the session has open or selected, or a tree that arrived, changes which call trees are wanted. */
  const wantCalls = () => {
    if (c.tree) callTrees.update(store.get(), c.tree);
  };
  const c = new Core(ctx, output, indexChanged, (reason, canRestart) => void coreStopped(reason, canRestart ? () => c.restart() : undefined));
  const help = { ctx, log: output, coreVersion: () => c.version() };
  core = c;
  // the call trees first: the session's lookup of what a call id points at reads them
  const callTrees = new CallTrees(c, {
    tree: (key, result) => {
      panels.emit("callTree", { key, result });
      store.dispatch({ type: "callsChanged", owner: key }); // what no longer resolves in the new tree is dropped from the session
      wantCalls(); // a cut call node may now want its callee's tree
    },
    probe: (key, count, revision, epoch) => panels.emit("callProbe", { key, count, revision, epoch }),
    probeDropped: (key) => panels.emit("callProbeDropped", { key }),
    state: (key, state, message) => panels.emit("callTreeState", { key, state, message }),
    dropped: (key) => panels.emit("callTreeDropped", { key }),
    reset: () => panels.emit("callTreesReset", {}),
  });
  const draftDocs = new DraftDocs();
  // the host's copy of the canvas's drafts: fed by the page, acted on only when the canvas is closed or at start (docs/17 E6, §7)
  const tabOf = (viewType: string) => vscode.window.tabGroups.all.flatMap((g) => g.tabs).some((t) => t.input instanceof vscode.TabInputWebview && t.input.viewType.endsWith(viewType));
  const draftCopy = new DraftCopy(ctx.workspaceState, {
    save: (params) => commands.editSaveOf(params),
    reopen: (page) => void (page === "canvas" ? panels.showCanvas() : panels.showDocs()),
    pageOpen: (page) => (page === "canvas" ? panels.canvas !== undefined || tabOf(CANVAS) : panels.docs !== undefined || tabOf(DOCS)),
  });
  // the doc panel's pencil (§8): a doc the other page has a draft of is `busy`, and the host is the only one that can say so
  const editStart = (p: EditStartParams) => (draftCopy.busy(p.path, p.page) ? Promise.resolve({ busy: true as const }) : commands.editStartDocOf(p.path, p.saveFirst === true));
  const store = new SessionStore(ctx.workspaceState, () => c.tree, (call) => callLookup(callTrees.all())(call));
  // the tours: the host asks the core, holds the open tour with its place, and sets the tour context's selection from it (`tours.ts`)
  // the status bar item (design 04 §6): `▶ Tour 3/10` while a tour is open, and a click shows the canvas with the tour active
  const tourItem = vscode.window.createStatusBarItem("vnoc.tour", vscode.StatusBarAlignment.Left, 50);
  tourItem.name = "V-NOC Tour";
  tourItem.command = "vnoc.tourStatus";
  tourItem.tooltip = "The tour: show it, stop writing it, or stop playing it";
  // the status bar item of *Your turn* (TK24): `$(checklist) 3`, hidden when nothing waits for you; a click shows the TASKS section on *Your turn*
  const tasksItem = vscode.window.createStatusBarItem("vnoc.tasks", vscode.StatusBarAlignment.Left, 49);
  tasksItem.name = "V-NOC Your turn";
  tasksItem.command = "vnoc.tasksStatus";
  let tasksStatus: string | null = null;
  let tasksAsked = false;
  // the one notification (W11): a tour started being written and the canvas is not showing a tour. Nothing opens by itself. The suite cannot click a button of a notification
  const noticed: { id: string; open: () => Promise<void> }[] = [];
  let statusText: string | null = null;
  const tours = new Tours({
    request: (method, params) => c.request(method, params as object | undefined),
    statusBar: (text) => {
      statusText = text;
      if (text === null) tourItem.hide();
      else {
        tourItem.text = text;
        tourItem.show();
      }
    },
    announce: (row) => {
      const open = () => commands.openTourById(row.id, row.title);
      noticed.push({ id: row.id, open });
      void vscode.window.showInformationMessage(`A tour is being written: “${row.title ?? row.id}”.`, "Open Tour").then((pick) => (pick === "Open Tour" ? open() : undefined));
    },
    canvasVisible: () => panels.canvas?.visible === true,
    // W11: the canvas is visible and no tour is open: the tour opens at its cover. The suite sees it in the session
    open: (row) => void commands.openTourById(row.id, row.title),
    session: () => store.get(),
    dispatch: (intent, context) => store.dispatch(intent, context),
    emit: (name, data) => panels.emit(name, data),
    vnocAbove: () => vnocIsAbove(vscode.workspace.workspaceFolders?.[0]?.uri.fsPath, c.gitRoot),
    sleep: (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
    every: (ms, run) => {
      const timer = setInterval(run, ms);
      return { stop: () => clearInterval(timer) };
    },
    log: (text) => output.appendLine(text),
    trail: (tour, what) => trail(tour, what),
  });
  // the tasks: the host asks the core for the tree and for one task's panel, holds which task is selected, and tells the pages when the core says the store moved (`tasks.ts`)
  const tasks = new Tasks({
    request: (method, params) => c.request(method, params),
    emit: (name, data) => panels.emit(name, data),
    showCanvas: () => void panels.showCanvas({ preserveFocus: true }),
    showPage: (opts) => void panels.showTasksPage(opts),
    // the window's one focus, the tree's and the page's: kept with the page's state
    focus: {
      get: () => ctx.workspaceState.get<TasksPageState>(TASKS_PAGE_KEY)?.focus ?? null,
      set: (focus) => void ctx.workspaceState.update(TASKS_PAGE_KEY, { ...ctx.workspaceState.get<TasksPageState>(TASKS_PAGE_KEY), focus }),
    },
    sleep: (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
    // the count of what waits for you, in the status bar (TK24): the core's number, hidden when it is none; a click shows the TASKS section on *Your turn*
    statusBar: (count) => {
      tasksStatus = count === null ? null : `$(checklist) ${count}`;
      if (count === null) tasksItem.hide();
      else {
        tasksItem.text = tasksStatus!;
        tasksItem.tooltip = `${count} ${count === 1 ? "thing waits" : "things wait"} for you: open Tasks on Your turn`;
        tasksItem.show();
      }
    },
    showSection: () => void vscode.commands.executeCommand("vnoc.structure.focus"),
    // **Show Planned Nodes** (`screens/02` §7): off until it is switched on; the structure the host holds is made again with the ghosts, and the pages read it again
    plannedShown: {
      get: () => ctx.workspaceState.get<boolean>(PLANNED_KEY, false),
      set: (on) => {
        void ctx.workspaceState.update(PLANNED_KEY, on);
        void vscode.commands.executeCommand("setContext", "vnoc.plannedShown", on);
      },
    },
    recompose: () =>
      void c.recompose().then((structure) => {
        if (structure) panels.emit("indexChanged", { revision: 0 });
      }),
  });
  // every structure the core sends has the plan's ghosts laid into it, after the real children of what they stand in (the session's tree and the pages' are this one)
  c.compose = (structure) => tasks.compose(structure);
  void vscode.commands.executeCommand("setContext", "vnoc.plannedShown", ctx.workspaceState.get<boolean>(PLANNED_KEY, false));
  // what a click on a button of a task does: the host asks what the button says to ask (the input box at the top of the window), sends the verb to the core and says what came back (`taskActions.ts`).
  // The suite cannot click a message's button or type in an input box: it queues the answers (`answerTaskMessages`, `answerTaskInputs`, `answerTaskPicks`), and reads what was said
  const taskSaid: { level: Level; text: string; buttons: string[] }[] = [];
  let taskMessageAnswers: (string | undefined)[] | null = null;
  let taskInputAnswers: (string | undefined)[] | null = null;
  let taskPickAnswers: (string[] | undefined)[] | null = null;
  let taskChoiceAnswers: (string | undefined)[] | null = null;
  const taskFiles = new TaskPlanFiles({ read: (id, name) => taskActions.readDoc(id, name), save: (id, name, text) => taskActions.saveDoc(id, name, text), brief: (id) => taskActions.readBrief(id) });
  const taskActions: TaskActions = new TaskActions({
    request: (method, params) => c.request(method, params),
    rows: async () => (await tasks.tree()).rows,
    // one question of the quick pick (TK24a): the suite queues what it answers (`answerTaskChoices`), and it answers the node too, with its address
    choose: async (items, options) => {
      if (taskChoiceAnswers !== null) return taskChoiceAnswers.shift();
      const picked = await vscode.window.showQuickPick(
        items.map((i) => ({ label: i.label, description: i.description, detail: i.detail, id: i.id })),
        { title: options.title, placeHolder: options.prompt, ignoreFocusOut: true },
      );
      return picked?.id;
    },
    node: async (options) => {
      if (taskChoiceAnswers !== null) return taskChoiceAnswers.shift();
      return pickNode(c, options);
    },
    openDoc: (id, name) => void vscode.window.showTextDocument(docUri(id, name)),
    // a page for people (`.html`): a tab of its own, in the docs' sandboxed viewer; the page's own words are read by the tab (`taskPage`)
    openPage: (ref, title) => void panels.showTaskPage(ref, title),
    // a page that is a file of the repository is read as the editor has it, and never from outside the repository
    repoText: async (file) => {
      const root = c.gitRoot;
      if (!root) return null;
      const target = insideRepo(root, file);
      if (target === null) return null;
      try {
        return (await vscode.workspace.openTextDocument(vscode.Uri.file(target))).getText();
      } catch {
        return null;
      }
    },
    // read again from the core each time it is opened: what an open tab had is what the core said then
    openBrief: (id) => {
      taskFiles.refreshBrief(id);
      void vscode.window.showTextDocument(briefUri(id), { preview: false });
    },
    say: async (level, text, buttons) => {
      taskSaid.push({ level, text, buttons });
      if (taskMessageAnswers !== null) return taskMessageAnswers.shift();
      const show = level === "info" ? vscode.window.showInformationMessage : level === "warn" ? vscode.window.showWarningMessage : vscode.window.showErrorMessage;
      return level === "warn" ? vscode.window.showWarningMessage(text, { modal: true }, ...buttons) : show(text, ...buttons);
    },
    input: async (options) => (taskInputAnswers !== null ? taskInputAnswers.shift() : vscode.window.showInputBox({ title: options.title, prompt: options.prompt, value: options.value, ignoreFocusOut: true })),
    pick: async (items, options) => {
      if (taskPickAnswers !== null) return taskPickAnswers.shift();
      const picked = await vscode.window.showQuickPick(
        items.map((i) => ({ label: i.label, id: i.id })),
        { title: options.title, placeHolder: options.prompt, canPickMany: true, ignoreFocusOut: true },
      );
      return picked?.map((p) => p.id);
    },
    select: (id) => tasks.select(id),
  });
  // what the user does to a tour from a menu or a button: the messages say what the core answered (`tourActions.ts`). The suite cannot click a message's button or a QuickPick: it queues
  // the answers (`answerTourMessages`, `answerTourPicks`), and reads what was said
  const messagesSaid: { level: Level; text: string; buttons: string[] }[] = [];
  let messageAnswers: (string | undefined)[] | null = null;
  let pickAnswers: string[] | null = null;
  let inputAnswers: (string | undefined)[] | null = null;
  let fileAnswers: (string | undefined)[] | null = null;
  const tourActions = new TourActions({
    request: (method, params) => c.request(method, params as object | undefined),
    view: (id) => tours.get(id),
    dirtyFiles: () => dirty.paths,
    save: async (paths) => {
      const folder = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath ?? "";
      for (const p of paths) {
        const doc = vscode.workspace.textDocuments.find((d) => d.uri.fsPath === path.join(folder, p));
        // a save that did not happen (the file changed on disk meanwhile) stops it: the IDs are written into the file on disk, and the buffer would then disagree with it
        if (doc && !(await doc.save())) throw new Error(`${p} could not be saved, so no ID was written. Save it (or revert it), then write the IDs.`);
      }
    },
    say: async (level, text, buttons) => {
      messagesSaid.push({ level, text, buttons });
      if (messageAnswers !== null) return messageAnswers.shift();
      const show = level === "info" ? vscode.window.showInformationMessage : level === "warn" ? vscode.window.showWarningMessage : vscode.window.showErrorMessage;
      return show(text, ...buttons);
    },
    pick: async (items, options) => {
      if (pickAnswers !== null) {
        const want = pickAnswers.shift();
        return items.find((i) => i.label === want);
      }
      return vscode.window.showQuickPick(items, { title: options.title, placeHolder: options.placeHolder, ignoreFocusOut: true });
    },
    // the dialog is the canvas page's: the host tells it, and the canvas comes up if it was not open
    openDialog: (id, title) => {
      tours.askDialog(id, title);
      void panels.showCanvas();
    },
    showChanges: () => void vscode.commands.executeCommand("workbench.view.scm"),
    input: async (options) => (inputAnswers !== null ? inputAnswers.shift() : vscode.window.showInputBox({ title: options.title, prompt: options.prompt, value: options.value, ignoreFocusOut: true })),
    // a tour that went to the trash cannot stay open: its context closes
    closeIfOpen: (id) => {
      const open = tourContext(store.get());
      if (open && open.tour === id) store.dispatch({ type: "closeContext", id: open.id }, open.id);
    },
    deleted: (ids, tokens, words) => panels.emit("tourDeleted", { ids, tokens, words }),
    refreshList: () => void tours.list().catch((e) => output.appendLine(`vnoc/tours: ${String((e as Error).message ?? e)}`)),
    // the files of **Export as JSON…** and **Import a Tour from JSON…**: the suite cannot answer a native dialog, it queues the path (`answerTourFiles`: undefined is a dismissed dialog)
    saveJson: async (suggested, text) => {
      const folder = vscode.workspace.workspaceFolders?.[0]?.uri;
      const chosen = fileAnswers !== null ? fileAnswers.shift() : (await vscode.window.showSaveDialog({ title: "Export the Tour as JSON", defaultUri: folder && vscode.Uri.joinPath(folder, suggested), filters: { JSON: ["json"] } }))?.fsPath;
      if (chosen === undefined) return undefined;
      await vscode.workspace.fs.writeFile(vscode.Uri.file(chosen), new TextEncoder().encode(text));
      return chosen;
    },
    openJson: async (id, text) => {
      const doc = await vscode.workspace.openTextDocument({ language: "json", content: text });
      jsonTabs.set(doc.uri.toString(), { id, doc });
      await vscode.window.showTextDocument(doc, { preview: false, ...(panels.canvas?.active ? { viewColumn: vscode.ViewColumn.Beside } : {}) });
      void markJsonTab();
    },
    pickJson: async () => {
      const chosen = fileAnswers !== null ? fileAnswers.shift() : (await vscode.window.showOpenDialog({ title: "Import a Tour from JSON", canSelectMany: false, filters: { JSON: ["json"] } }))?.[0]?.fsPath;
      if (chosen === undefined) return undefined;
      const uri = vscode.Uri.file(chosen);
      return { target: uri.toString(), text: new TextDecoder().decode(await vscode.workspace.fs.readFile(uri)) };
    },
    showRefusals: async (target, refusals) => {
      const doc = jsonTabs.get(target)?.doc ?? (await vscode.workspace.openTextDocument(vscode.Uri.parse(target)));
      await vscode.window.showTextDocument(doc, { preview: false, ...(panels.canvas?.active ? { viewColumn: vscode.ViewColumn.Beside } : {}) });
      refusalMarks.set(
        doc.uri,
        refusals.map((r) => {
          // the line's own text, not its indentation
          const line = doc.lineAt(Math.max(0, Math.min((r.line ?? 1) - 1, doc.lineCount - 1)));
          const diagnostic = new vscode.Diagnostic(new vscode.Range(line.lineNumber, line.firstNonWhitespaceCharacterIndex, line.lineNumber, line.text.length), r.words, vscode.DiagnosticSeverity.Error);
          diagnostic.source = "V-NOC";
          diagnostic.code = r.place;
          return diagnostic;
        }),
      );
    },
    clearRefusals: (target) => refusalMarks.delete(vscode.Uri.parse(target)),
    checkAll: async () => (await vscode.window.withProgress({ location: vscode.ProgressLocation.Notification, title: "Checking tours…" }, () => tours.checkAll())).words,
    copy: (text) => Promise.resolve(vscode.env.clipboard.writeText(text)),
  });
  /** the untitled tabs **Open as JSON** made: each is the document of one tour, which **Import into This Tour** (on the tab's title bar) imports back into it */
  const jsonTabs = new Map<string, { id: string; doc: vscode.TextDocument }>();
  const refusalMarks = vscode.languages.createDiagnosticCollection("V-NOC tour");
  ctx.subscriptions.push(refusalMarks);
  /** the title bar's **Import into This Tour** is on the tabs of `jsonTabs` only: `vnoc.tourJson` says whether the active editor is one */
  const markJsonTab = () => vscode.commands.executeCommand("setContext", "vnoc.tourJson", jsonTabs.has(vscode.window.activeTextEditor?.document.uri.toString() ?? ""));
  ctx.subscriptions.push(
    vscode.window.onDidChangeActiveTextEditor(() => void markJsonTab()),
    vscode.workspace.onDidCloseTextDocument((doc) => {
      jsonTabs.delete(doc.uri.toString());
      refusalMarks.delete(doc.uri);
    }),
    // a refusal points at a line of the text as it was imported: an edit makes the marks stale, so they go
    vscode.workspace.onDidChangeTextDocument((e) => e.contentChanges.length > 0 && refusalMarks.delete(e.document.uri)),
  );
  /** The tour a row's menu was opened on (`tour` of what the row said), or a stop's tour */
  const tourOfArg = (arg: unknown): string => {
    const id = (arg as { tour?: unknown } | null)?.tour;
    if (typeof id !== "string") throw new Error("Pick a tour first.");
    return id;
  };
  const docs = new Docs(() => c.gitRoot, (name, data) => panels.emit(name, data));
  // the files with unsaved changes: the cards that show their code mark it (docs/17-edit-in-canvas.md step 9.1)
  const dirty = new DirtyFiles((paths) => panels.emit("dirtyFiles", { paths }));
  // **Ask for a Tour…** is a dialog of the canvas page: the host tells it where it was chosen, and the canvas comes up if it was not open
  const openAsk = (from: { key?: string; tour?: string }) => {
    tours.askForm(from);
    void panels.showCanvas();
  };
  // what a webview may ask of the extension (`shared/messages.ts` lists it, `relay.ts` serves it)
  const handlers = createHandlers({
    openAsk,
    // the first read has the progress line on the STRUCTURE view; a read after rows are drawn (the index changed) is quiet
    structure: () => {
      const read = async () => ({ ...(await c.loadStructure()), epoch: c.epoch });
      return c.tree === undefined ? readingTheCode(read) : read();
    },
    core: (method, params) => c.request(method, params),
    addDoc: (key) => commands.addDocTo(key),
    docs,
    code: (path, range, saveFirst) => commands.codeOf(path, range, saveFirst),
    editStart,
    editSave: (params) => commands.editSaveOf(params),
    editDiff: (params) => commands.editDiffOf(params),
    copyText: async (text) => void (await vscode.env.clipboard.writeText(text)),
    goToCode: (key) => commands.goToCodeOf(key),
    dirtyFiles: () => dirty.paths,
    drafts: (page) => draftCopy.drafts(page),
    callTrees: () => callTrees.all(),
    openAt: (path, range) => commands.openAt(path, range),
    openUrl: async (url) => {
      // only a page: a link in a plan is not a command
      if (/^https?:\/\//i.test(url)) await vscode.env.openExternal(vscode.Uri.parse(url));
    },
    session: () => store.get(),
    stageTicket: () => sentSeq,
    pickCallSite: (sites) => commands.pickCallSite(sites),
    focusAttention: async () => void (await vscode.commands.executeCommand("vnoc.attention.focus")),
    showLog: async () => output.show(),
    reportIssue: async () => void (await vscode.commands.executeCommand("vnoc.reportIssue")),
    retryCalls: async (key) => callTrees.retry(key),
    rowClick: (context, id, pick) => commands.rowClick(context, id, pick),
    showTours: (key, context) => commands.showToursOf(key, context),
    showTasks: (key, context) => commands.showTasksOf(key, context),
    newTaskHere: (key) => taskActions.newHere(key),
    tourActions,
    openTour: async () => void (await vscode.commands.executeCommand("vnoc.openTour")),
    openChange: async (file) => {
      const root = c.gitRoot ?? (await c.loadStructure()).git_root;
      const uri = vscode.Uri.file(path.join(root, file));
      // the diff against HEAD, as the source control view's own click opens it; where the git extension is not there, the file itself
      if ((await vscode.commands.getCommands()).includes("git.openChange")) await vscode.commands.executeCommand("git.openChange", uri);
      else await vscode.commands.executeCommand("vscode.open", uri);
    },
    showDoc: (params) => commands.showDoc(params),
    showDocLink: (params) => commands.showDocLink(params),
    command: async (name) => void (await (name === "openFolder" ? vscode.commands.executeCommand("workbench.action.files.openFolder") : vscode.commands.executeCommand("vnoc.refreshStructure"))),
    tours,
    tasks,
    tasksPageState: {
      get: () => ctx.workspaceState.get<TasksPageState>(TASKS_PAGE_KEY) ?? null,
      // the focus is the window's, moved by `taskFocus` only: what a page keeps a moment later never moves it back
      set: (state) => void ctx.workspaceState.update(TASKS_PAGE_KEY, { ...state, focus: tasks.focus() }),
    },
    taskPanelState: {
      get: () => ctx.workspaceState.get<TaskPanelState>(TASK_PANEL_KEY) ?? null,
      set: (state) => void ctx.workspaceState.update(TASK_PANEL_KEY, state),
    },
    taskActions,
  });
  panels = new Surfaces(
    ctx,
    handlers,
    (note) =>
      onNote(note, store, output, (keys, onScreen) => {
        callTrees.setDrawn(keys, onScreen); // what is on screen is probed, and the selected one is prefetched
        wantCalls();
      }, (page, drafts) => draftCopy.replace(page, drafts), () => void panels.showCanvas()),
    (page) => {
      if (page === "canvas") {
        draftsChip = { count: 0, label: "" }; // the chip it drew is gone with the page, which posts nothing on its way out
        // nor does its stage say it stopped
        if (stageListening !== null) trail(stageListening, "the canvas closed: the stage is gone");
        stageListening = null;
        cancelWaitingActions(null, "the canvas closed before the stage listened", true);
      }
      void draftCopy.onPageClosed(page);
    },
    () => {
      // the box's page is gone and cannot say its box is empty: the canvas undims and nothing is pointed at
      store.dispatch({ type: "search", query: null });
      store.dispatch({ type: "highlight", id: null });
    },
  );
  const cli = new CliSetup(ctx, c, output);
  commands = new Commands(c, store, panels, async () => void (await vscode.commands.executeCommand("vnoc.structure.focus")), callTrees, draftDocs, docs, cli);

  // drafts a canvas left in a window that was reloaded or closed (§7): asked once, a moment after the start
  const startCheck = setTimeout(() => void draftCopy.atStart(), START_CHECK_MS);

  const attentionTree = vscode.window.createTreeView("vnoc.attention", { treeDataProvider: attention });

  // Registered synchronously, before anything is awaited: on restart VS Code waits for these serializers (S1).
  ctx.subscriptions.push(
    tourItem,
    tasksItem,
    // the status bar's item opens the Tasks page with *Your turn* over the List; `Show Your Turn` shows the TASKS section's own list
    vscode.commands.registerCommand("vnoc.tasksTurn", () => tasks.showTurn()),
    vscode.commands.registerCommand("vnoc.tasksStatus", () => tasks.showTurnOnPage()),
    // a node's menu (card, row, editor): the tasks on it, and a new one with the node filled in (`screens/02` §8)
    vscode.commands.registerCommand("vnoc.tasksOnNode", async (arg?: unknown, selected?: unknown) => commands.showTasksOf((await commands.nodeFor(arg, selected)).id, commands.contextOf(arg))),
    vscode.commands.registerCommand("vnoc.newTaskHere", async (arg?: unknown, selected?: unknown) => taskActions.newHere((await commands.nodeFor(arg, selected)).id)),
    // one switch under four commands: VS Code draws no check for an extension's item and one title for each command, so the menu item with its ✓ and the two faces of the button are each their own
    ...["vnoc.togglePlanned", "vnoc.togglePlannedOn", "vnoc.plannedHiddenButton", "vnoc.plannedShownButton"].map((command) => vscode.commands.registerCommand(command, () => tasks.setShown(!tasks.plannedShown()))),
    vscode.commands.registerCommand("vnoc.openTasks", (focus?: unknown) => tasks.openPage(typeof focus === "string" ? { focus } : {})),
    // a click on the status bar item: the canvas, with the tour that is open active
    // a click on the status bar item (TR23a): what can be done to the open tour; **Show Tour** is the click it was
    vscode.commands.registerCommand("vnoc.tourStatus", async () => {
      const open = tourContext(store.get());
      if (!open) return;
      const held = tours.heldTour();
      const writing = held !== null && "stops" in held && stoppable(held);
      const chosen = await tourActions.statusPick(writing);
      if (chosen === "show") await vscode.commands.executeCommand("vnoc.showTour");
      else if (chosen === "stopWriting" && open.tour) await tours.halt(open.tour).catch((e) => output.appendLine(`vnoc/tourHalt: ${String((e as Error).message ?? e)}`));
      else if (chosen === "stopPlaying") store.dispatch({ type: "closeContext", id: open.id }, open.id);
    }),
    vscode.commands.registerCommand("vnoc.showTour", async () => {
      const open = tourContext(store.get());
      if (open) store.dispatch({ type: "activate", id: open.id }, open.id);
      await panels.showCanvas();
    }),
    vscode.window.registerWebviewPanelSerializer(CANVAS, { deserializeWebviewPanel: async (panel) => panels.restore("canvas", panel) }),
    vscode.window.registerWebviewPanelSerializer(DOCS, { deserializeWebviewPanel: async (panel) => panels.restore("docs", panel) }),
    vscode.window.registerWebviewPanelSerializer(TASKS_PAGE, { deserializeWebviewPanel: async (panel) => panels.restoreTasksPage(panel) }),
    // the STRUCTURE view: a webview view (registered here, synchronously, so a restored side bar finds its provider)
    registerSidebar(panels),
    attentionTree,
    ...commands.register(),
    // the tour row's menu (`tourRow`): the arg is what the row said, `{ tour }`; a refusal is shown in the core's words by the action itself
    // the row's first three entries (05 §3): the click, the cover again, and MAIN on the tour's root
    vscode.commands.registerCommand("vnoc.tourOpen", (arg) => commands.openTourById(tourOfArg(arg), (arg as { title?: string | null }).title ?? undefined)),
    vscode.commands.registerCommand("vnoc.tourStartAgain", async (arg) => {
      const id = tourOfArg(arg);
      await tours.go(id, "cover");
      await commands.openTourById(id, (arg as { title?: string | null }).title ?? undefined);
    }),
    vscode.commands.registerCommand("vnoc.tourRevealRoot", async (arg) => {
      const view = await tours.get(tourOfArg(arg));
      await commands.revealTourRoot("stops" in view ? (view.stops[0]?.key ?? null) : null);
    }),
    vscode.commands.registerCommand("vnoc.tourPin", (arg) => tourActions.pin(tourOfArg(arg))),
    vscode.commands.registerCommand("vnoc.tourCommitAndPin", (arg) => tourActions.commitAndPin(tourOfArg(arg))),
    vscode.commands.registerCommand("vnoc.tourWriteIds", (arg) => tourActions.writeIds(tourOfArg(arg))),
    vscode.commands.registerCommand("vnoc.tourRename", (arg) => tourActions.rename(tourOfArg(arg))),
    vscode.commands.registerCommand("vnoc.tourShare", (arg) => tourActions.share(tourOfArg(arg), true)),
    vscode.commands.registerCommand("vnoc.tourMakePrivate", (arg) => tourActions.share(tourOfArg(arg), false)),
    vscode.commands.registerCommand("vnoc.tourDelete", (arg) => tourActions.delete(tourOfArg(arg))),
    vscode.commands.registerCommand("vnoc.tourSettings", () => tourActions.settings()),
    vscode.commands.registerCommand("vnoc.tourExportJson", (arg) => tourActions.exportJson(tourOfArg(arg))),
    vscode.commands.registerCommand("vnoc.tourOpenJson", (arg) => tourActions.openJson(tourOfArg(arg))),
    vscode.commands.registerCommand("vnoc.tourCopyId", (arg) => tourActions.copyId(tourOfArg(arg))),
    vscode.commands.registerCommand("vnoc.tourImportInto", () => {
      const doc = vscode.window.activeTextEditor?.document;
      const tab = doc && jsonTabs.get(doc.uri.toString());
      if (!doc || !tab) throw new Error("Open a tour as JSON first: its title bar has Import into This Tour.");
      return tourActions.importInto(tab.id, doc.getText(), doc.uri.toString());
    }),
    vscode.commands.registerCommand("vnoc.tourImportFile", () => tourActions.importFile()),
    vscode.commands.registerCommand("vnoc.tourCheckAll", () => tourActions.checkAll()),
    // **Ask for a Tour…**: the node it was chosen on (a menu names it; the palette and the buttons mean the selected one), else none; a row's **Ask for a New Tour** names the tour
    vscode.commands.registerCommand("vnoc.tourAsk", async (arg, selected) => openAsk({ key: await commands.askKeyOf(arg, selected) })),
    vscode.commands.registerCommand("vnoc.tourAskAgain", (arg) => openAsk({ tour: tourOfArg(arg) })),
    // **Show Docs** in a stop's menu: the docs panel, as the bar's `ⓘ` opens it
    // the card's menu names its stop's node (`nodeKey`): the docs are that stop's, not the current one's, so the node is selected in the tour's context first
    vscode.commands.registerCommand("vnoc.tourShowDocs", async (arg) => {
      const key = (arg as { nodeKey?: unknown } | null)?.nodeKey;
      const context = tourContext(store.get());
      if (typeof key === "string" && context) {
        store.dispatch({ type: "select", id: key }, context.id);
        store.dispatch({ type: "activate", id: context.id }, context.id);
      }
      await panels.showCanvas();
      panels.emit("viewCommand", { name: "showDocPanel" });
    }),
    vscode.commands.registerCommand("vnoc.reportIssue", () => reportIssue(help)),
    vscode.commands.registerCommand("vnoc.help", () => helpAndFeedback(help)),
    watchFiles(c, (fsPath) => docs.changed(fsPath)),
    docs.watchEditors(),
    dirty.watch(),
    vscode.workspace.registerTextDocumentContentProvider(DRAFT_SCHEME, draftDocs),
    // the plan of a task in an editor tab, saved through the core (TK24a)
    vscode.workspace.registerFileSystemProvider(TASK_SCHEME, taskFiles, { isCaseSensitive: true }),
    // every change of the session goes to the open webviews, whole: the canvas, the docs tab and the STRUCTURE view each draw what they need of it
    store.onChange(({ next }) => {
      panels.emit("session", next);
      wantCalls();
      tours.sync(); // a tour became this window's tour context, or its context closed
      cancelWaitingActions(tours.openId(), "the tour's context closed before its stage listened");
    }),
    // a tour's file changed, or another process moved a place: the open tour and the list are asked for again, or the place is taken
    c.onToursChanged(({ ids }) => tours.toursChanged(ids)),
    c.onTourPlaceChanged(({ id, place }) => tours.placeChanged(id, place)),
    // the tasks' store moved (or the code under the rows): the pages ask again
    c.onTasksChanged(({ rev }) => tasks.changed(rev)),
    // what the session points at may be gone (a focused node you deleted: you are one step back, not looking at nothing)
    c.onStructure((structure) => {
      // the count of *Your turn* for the status bar: asked once the core has read the project (until then it said to ask again)
      if (!tasksAsked) {
        tasksAsked = true;
        void tasks.refresh();
      }
      if (attention.update(structure)) {
        void vscode.commands.executeCommand("setContext", "vnoc.hasAttention", attention.hasAttention);
        void vscode.commands.executeCommand("setContext", "vnoc.hasMissing", attention.hasMissing);
      }
      store.dispatch({ type: "treeChanged" });
      wantCalls();
      commands.syncCursor();
      tours.recheck(); // the git root is known now: is `.vnoc/` above the opened folder?
    }),
    // every call tree came from the old core, and its revisions mean nothing against the new one: drop them all, fetch what is open again
    c.onRestarted(() => {
      callTrees.restarted();
      tours.restarted(); // the new core does not know a window shows a tour
      tasks.changed(0); // nor what the pages were last given of tasks
    }),
    { dispose: () => tours.dispose() }, // the core is told the tour is not shown any more, before it is stopped
    { dispose: () => void c.stop() },
    { dispose: () => clearTimeout(startCheck) },
  );
  tours.sync(); // a tour context the session was restored with
  tours.start(); // the list, so that a tour that appears later is known as new

  // the command in PATH follows this version, and `vnoc.cliInstalled` and `vnoc.agentsSetUp` are set (they wait for the core: they never hold up the start)
  void cli.activate();

  // The files whose menus carry the V-NOC submenu, and those whose drivers have call trees (Show Calls is offered only there): both come from the core,
  // which says them once it has read its drivers' handshakes, and again after a restart. No file is a V-NOC file until then.
  let contexts = { extensions: [] as string[], callTreeExtensions: [] as string[] };
  const setExtensions = (languages: LanguageInfo[]) => {
    const { all, callTree } = languageExtensions(languages);
    contexts = { extensions: all, callTreeExtensions: callTree };
    void vscode.commands.executeCommand("setContext", "vnoc.extensions", all);
    void vscode.commands.executeCommand("setContext", "vnoc.callTreeExtensions", callTree);
  };
  setExtensions([]);
  ctx.subscriptions.push(c.onLanguages(setExtensions));

  // A stage action of the test api: numbered, sent, and its promise kept (with the number) when the page says `handled`. The limit is the suite's (`util.ts`: 10 s times its slowdown).
  // With a tour open it is sent when that tour's stage listens (`stageListens`): an event sent to a page before it listens is lost. Until then it waits, in order, inside the limit;
  // it is cancelled, never sent, when the tour's context closes, the canvas closes or the limit passes (most callers do not await it, and it must not land in a later test).
  const stageAction = (name: "stageKey" | "stageClick", key: string): Promise<number> => {
    const n = ++actionSeq;
    const tour = tours.openId();
    actionTours.set(n, tour);
    const limit = 10_000 * slowdown(process.env);
    const ticket = new Promise<number>((resolve, reject) => {
      const forget = () => {
        const at = waitingActions.findIndex((w) => w.n === n);
        if (at >= 0) waitingActions.splice(at, 1);
        return at >= 0;
      };
      const timer = setTimeout(() => {
        handledWaiters.delete(n);
        const neverSent = forget();
        if (neverSent) trail(tour, `cancelled ticket ${n} ${name} ${key}: the limit passed and the stage never listened`);
        const now = Date.now();
        const said = stageTrail
          .filter((t) => t.tour === tour)
          .slice(-15)
          .map((t) => `-${now - t.at} ms ${t.what}`)
          .join("\n  ");
        const what = neverSent ? "was never sent: the stage of the tour never said it listens" : "was sent and never handled: no page listens, or it threw";
        reject(new Error(`the page never handled ${name} ${key} (seq ${n}): it ${what}; the trail of the tour ${tour ?? "(none open)"} (ms before now):\n  ${said || "(nothing)"}`));
      }, limit);
      handledWaiters.set(n, () => {
        clearTimeout(timer);
        handledWaiters.delete(n);
        resolve(n);
      });
      const send = () => {
        trail(tour, `sent ${name} ${key} (ticket ${n})`);
        sentSeq = Math.max(sentSeq, n);
        panels.emit("viewCommand", { name, key, seq: n });
      };
      // a later action never overtakes an earlier one that waits for the same stage
      if (tour === null || (stageListening === tour && !waitingActions.some((w) => w.tour === tour))) return send();
      trail(tour, `ticket ${n} ${name} ${key} waits for the stage to listen`);
      waitingActions.push({
        n,
        tour,
        send,
        cancel: (why) => {
          clearTimeout(timer);
          handledWaiters.delete(n);
          trail(tour, `cancelled ticket ${n} ${name} ${key}: ${why}`);
          reject(new Error(`${name} ${key} (ticket ${n}) was never sent: ${why}`));
        },
      });
    });
    ticket.catch(() => {}); // a caller that does not await (a click that closes the page it was sent to) must not leave an unhandled rejection; one that awaits still gets it
    return ticket;
  };

  // What the test suite drives.
  return {
    session: () => store.get(),
    webviewErrors: () => webviewErrors,
    /** what the next window restart would read back */
    saved: () => ctx.workspaceState.get<{ contexts: Record<string, ContextState> }>("vnoc.session.v1"),
    /** the rows of NEEDS ATTENTION: the Missing IDs and the Problems */
    attention: () => attention.snapshot(),
    /** the call trees the host holds, by entry key */
    callTrees: () => callTrees.all(),
    /** the probes held (how many call cards opening each function would show), by key */
    callProbes: () => callTrees.probes(),
    /** what happened to the call trees, newest last: states, trees, drops, resets */
    callTreeLog: () => callTrees.log,
    /** makes every call tree answer at least this slowly, so a test can cancel a request before it is made */
    holdCallTrees: (ms: number) => callTrees.hold(ms),
    /** what Report Issue fills the form with, and the log it would copy */
    reportFacts: () => facts(help),
    logTail: () => output.tail(),
    /** the command line's setup: the core binary the extension runs, the context keys it set, and the one-time offer (the suite asks without showing it) */
    cli: {
      binaryPath: () => c.binaryPath,
      driverPaths: () => c.driverPaths,
      context: (key: string) => cli.context(key),
      decideOffer: () => cli.decideOffer(),
      resetOffer: () => cli.resetOffer(),
      offerAfterFirstAttach: () => cli.offerAfterFirstAttach(),
    },
    /** the extensions the menus' context keys `vnoc.extensions` and `vnoc.callTreeExtensions` hold now */
    languageContexts: () => contexts,
    /** the run of the core: one more after each restart */
    coreEpoch: () => c.epoch,
    /** what the tour holder holds: the open tour's view as the pages were last sent it (null: none open), and the plain list */
    tours: { open: () => tours.heldTour(), list: () => tours.list() },
    /** the status bar item's text (null: hidden), the tours the notification was shown for, and a click on its **Open Tour** */
    tourStatus: () => statusText,
    toursNoticed: () => noticed.map((n) => n.id),
    toursNoticeOpen: (id: string) => noticed.find((n) => n.id === id)?.open(),
    /** every drawing of the tour's stage, in order: the step it shows, its words and its code, which lines are lit */
    stageDrawn: () => stagePosts,
    /** what the stage said it waits for, each time it changed (the view, the code, the stop as written, the drawing, the ticket): the suite's failed waits quote the last */
    stageWaits: () => stageWaitPosts,
    /** what happened to the stage, in time order: each action sent (name, ticket), the page's `handled`, each `vnoc/tourGo`, each place the pages were told */
    stageTrail: () => stageTrail,
    /** a key pressed in the tour's stage, and a click on one of its buttons (`next`, `prev`, `goToCode`, `start`, `closeTour`), as the page handles them: the suite cannot press keys or click in a webview */
    /** both return a ticket: a promise of the action's number, kept when the page says it handled it (a `stageDrawn` with `seq >= ticket` is a drawing made after) */
    stageKey: (key: string) => stageAction("stageKey", key),
    stageClick: (button: string) => stageAction("stageClick", button),
    canvasWidth: (px: number | null) => panels.emit("viewCommand", { name: "canvasWidth", key: px === null ? undefined : String(px) }),
    /** every drawing of the tour's map, in order: its cards (badge, ring, call line) and its heavy edges */
    mapDrawn: () => mapPosts,
    /** what the bar said in a tour context each time it changed: the crumbs, `moved by the agent`, whether `←` is enabled */
    tourBar: () => barPosts,
    /** the viewport each canvas last reported, by context id */
    viewports: () => viewports,
    /** a click on a stop's card of the tour's map */
    mapClick: (stop: string) => panels.emit("viewCommand", { name: "mapClick", key: stop }),
    /** sets the pan and zoom of the canvas that is on screen, as a drag and the wheel would: `x,y,zoom` */
    setView: (text: string) => panels.emit("viewCommand", { name: "setView", text }),
    /** every state of the **Ask for a Tour** dialog, in order (`dialog: null`: closed) */
    askDialog: () => askDialogPosts,
    /** a control of the ask dialog, as the page handles it: `question` (with `text`), `agent` (the box), `depth` (with `text`), `detail` (with `text`), `about:remove`, `copy` (⌘Enter), `cancel` (Esc) */
    askDialogClick: (key: string, text?: string) => panels.emit("viewCommand", { name: "askDialog", key, text }),
    /** every state of the **Commit and Pin…** dialog, in order (`dialog: null`: closed) */
    pinDialog: () => pinDialogPosts,
    /** a button of the dialog, as the page handles it: `commit`, `cancel`, `always`, `message` (with `text`), `file:<path>` */
    pinDialogClick: (key: string, text?: string) => panels.emit("viewCommand", { name: "pinDialog", key, text }),
    /** every message the tour actions said (`level`, its `text`, its `buttons`), in order; with answers queued the message is not shown, and each is answered with the next one (`undefined`: dismissed) */
    tourMessages: () => messagesSaid,
    answerTourMessages: (answers: (string | undefined)[] | null) => void (messageAnswers = answers),
    /** the QuickPicks of Tour Settings…, answered by the label of the item to pick; `null`: VS Code's own */
    answerTourPicks: (labels: string[] | null) => void (pickAnswers = labels),
    answerTourInputs: (answers: (string | undefined)[] | null) => void (inputAnswers = answers),
    /** the files of the two JSON dialogs, by their path (`undefined`: a dismissed dialog); `null`: VS Code's own */
    answerTourFiles: (paths: (string | undefined)[] | null) => void (fileAnswers = paths),
    /** **Open Tour…**'s QuickPick: the label to pick (`null`: VS Code's own), and every list it showed (a line that starts with `— ` is a separator) */
    answerOpenTour: (labels: string[] | null) => void (commands.tourPick.pickAnswers = labels),
    openTourPicks: () => commands.tourPick.picksShown,
    openTourPickWords: () => commands.tourPick.picksDescribed,
    /** every state of the canvas's doc panel (the bar's `ⓘ`), in order */
    docPanel: () => docPanelPosts,
    /** the status bar's text for *Your turn* (`$(checklist) 3`), or null when it is hidden */
    tasksStatus: () => tasksStatus,
    /** what a click on the status bar item does */
    tasksStatusClick: () => tasks.showTurnOnPage(),
    /** the command `Show Your Turn`: the TASKS section's own list */
    tasksShowTurn: () => tasks.showTurn(),
    /** every message a button's act said (`level`, its `text`, its `buttons`), in time order; with answers queued the message is not shown, and each is answered with the next one (`undefined`: dismissed) */
    taskMessages: () => taskSaid,
    answerTaskMessages: (answers: (string | undefined)[] | null) => void (taskMessageAnswers = answers),
    /** the input box of a send-back and of a drop: the line typed (`undefined`: Escape); `null`: VS Code's own */
    answerTaskInputs: (answers: (string | undefined)[] | null) => void (taskInputAnswers = answers),
    /** the pick of **Approve without…**: the ids of the tasks picked (`undefined`: Escape); `null`: VS Code's own */
    answerTaskPicks: (answers: (string[] | undefined)[] | null) => void (taskPickAnswers = answers),
    /** the answers to the quick pick of `+` and *Move to…*, one question each (a part or a leaf, a role, a node's address, a kind, a row, a place, a trash entry); undefined: Escape; `null`: VS Code's own */
    answerTaskChoices: (answers: (string | undefined)[] | null) => void (taskChoiceAnswers = answers),
    /** a button of a task, as a click on it does (the verb and what it asks, as the core gave them); the suite sends one the core did not offer, to see the refusal */
    taskDo: (id: string, button: TaskButton) => taskActions.act(id, button),
    /** every drawing of the sidebar's TASKS section, in order */
    tasksDrawn: () => tasksPosts,
    /** every drawing of the canvas's task panel, in order */
    taskDrawn: () => taskPosts,
    /** every drawing of the Tasks page, in order */
    tasksPageDrawn: () => tasksPagePosts,
    /** opens the Tasks page as the command does (`focus`: a task; `turn`: with *Your turn* open) */
    tasksPageOpen: (opts?: { focus?: string; turn?: boolean }) => tasks.openPage(opts ?? {}),
    /** the titles of the tabs of the pages for people that are open (`build/06` FR9) */
    taskPageTabs: () => panels.taskPages.map((p) => p.title),
    /** closes the tabs of the pages for people, as their ✕ does */
    taskPageClose: () => panels.taskPages.forEach((p) => p.dispose()),
    /** whether the Tasks page is open */
    tasksPageIsOpen: () => panels.tasksPage !== undefined,
    /** closes the Tasks page, as its tab's ✕ does */
    tasksPageClose: () => panels.tasksPage?.dispose(),
    /** a click on the Tasks page (`row:<id>`, `sort:<column>`, `group:<by>`, `show:<all|leaves>`, `search:<text>`, `focus:<id>`, `up`, `turn`, `look:<id>`, `hide:<column>`, `legend`, `fold:<id>`, `key:<Key>`, `panel:close`, `scroll:<px>`, `width:<px>`), as the page handles it */
    tasksPageClick: (what: string) => panels.tasksPage?.webview.postMessage({ type: "event", name: "viewCommand", data: { name: "tasksPageClick", key: what } }),
    /** what the Tasks page kept for the workspace */
    tasksPageKept: () => ctx.workspaceState.get<TasksPageState>(TASKS_PAGE_KEY) ?? null,
    /** forgets what the Tasks page kept (the suite starts each test from the same page) */
    tasksPageForget: () => {
      tasks.setFocus(null);
      return ctx.workspaceState.update(TASKS_PAGE_KEY, undefined);
    },
    /** the task the host holds as selected (a click on a row), or null */
    taskSelected: () => tasks.selected(),
    /** a click in the TASKS section (`fold`, `unfold`, `row:<id>`, `open:<id>`, `shut:<id>`, `key:<Key>`; the panel's `tab:brief`, `tab:log`, `handover`, `close`), as the page handles it */
    tasksClick: (what: string) => panels.emit("viewCommand", { name: "tasksClick", key: what }),
    /** what each surface last drew of the plan on the code (`surface`: `sidebar` or `canvas`) */
    onCodeDrawn: (surface: "sidebar" | "canvas") => onCodePosts.filter((p) => p.surface === surface).at(-1) ?? null,
    /** what the STRUCTURE rows last were as laid out (while a width or a row is held: `tasksClick("structure:width:<px>")`, `("structure:hover:<id>")`, `("structure:hover:")`) */
    structureShown: () => structurePosts.at(-1) ?? null,
    /** every drawing of the plan on the code, in order */
    onCodeDrawings: () => onCodePosts,
    /** **Show Planned Nodes**, switched on or off as the command does */
    plannedShown: () => ctx.workspaceState.get<boolean>(PLANNED_KEY, false),
    setPlannedShown: (on: boolean) => tasks.setShown(on),
    /** the canvas bar's button: how it was last drawn, and a click on it */
    plannedSwitch: () => plannedSwitch,
    plannedClick: () => panels.emit("viewCommand", { name: "plannedClick" }),
    /** a click on the canvas's card with this id */
    clickCard: (key: string) => panels.emit("viewCommand", { name: "clickCard", key }),
    /** a click on `▣ n` of the card with this id: the lines of its tasks open or close */
    openMarks: (key: string) => panels.emit("viewCommand", { name: "openMarks", key }),
    /** selects a task, as a click on its row does; null closes the panel */
    taskSelect: (id: string | null) => tasks.select(id),
    /** selects a task as a click on the Tasks page does: nothing else comes up */
    taskSelectOnPage: (id: string | null) => tasks.select(id, "page"),
    /** every drawing of the sidebar's TOURS section, in order */
    toursDrawn: () => toursPosts,
    /** every report of the nodes that show `▶ N` (the cards of the canvas, the rows of the structure that are drawn): the node's id, its count and the chip's tooltip */
    tourChips: () => tourChipPosts,
    /** a click on a node's `▣ n`, as the page's request makes it (the same function as the node menu's **Tasks on This Node**) */
    showTasks: (key: string, context: string) => commands.showTasksOf(key, context),
    /** **New Task Here…** on a node, as the node menu makes it (the quick picks are answered by `answerTaskChoices` and the input by `answerTaskInputs`) */
    newTaskHere: (key: string) => taskActions.newHere(key),
    /** a click on a node's `▶ N`, as the page's request makes it (the same function as the node menu's **Show Tours**) */
    showTours: (key: string, context: string) => commands.showToursOf(key, context),
    /** a click in the TOURS section (`fold`, `view:all`, `view:on`, `viewkey:<Arrow>`, `showAll`, `unfold`, `row:<tour>`, `stop:<id>`, `step:<id>`, `back`, `close`, `key:<Key>`), as the page handles it */
    toursClick: (what: string) => panels.emit("viewCommand", { name: "toursClick", key: what }),
    /** an intent, as a click on a card would send it */
    dispatch: (intent: Intent, context?: string) => store.dispatch(intent, context),
    /** a request to the core (the suite attaches docs through it, without the input boxes) */
    request: <T>(method: string, params?: object) => c.request<T>(method, params),
    /** Remove and Restore without the questions (the commands add those) */
    moveToTrash: (id: string) => moveToTrash(c, id),
    moveAllToTrash: (ids: string[]) => moveAllToTrash(c, ids),
    restoreEntry: (entry: string) => restoreEntry(c, entry),
    ping: () => c.request<{ pong: boolean; pid: number; version: string }>("vnoc/ping"),
    structure: () => c.request<any>("vnoc/structure"),
    /** a click on a sidebar row, as the page sends it (the click rule of 07 §4) */
    rowClick: (context: string, id: string, pick?: boolean) => commands.rowClick(context, id, pick),
    /** every drawing the STRUCTURE view reported, in order; empty until the view was shown */
    sidebarPosts: () => sidebarPosts,
    /** how many times the view's progress line was started: once, for the first read of the code */
    readingStarts: () => readingStarts(),
    /** whether the STRUCTURE view has been shown (its page exists) */
    sidebarOpen: () => panels.sidebar !== undefined,
    /** whether VS Code says the STRUCTURE view is on screen now (a page that is not is throttled: its timers and drawing wait) */
    sidebarVisible: () => panels.sidebar?.visible === true,
    /** the context chips the bar draws now: empty with one context */
    chips: () => chips,
    /** the bar's "N unsaved drafts" chip as the canvas page last drew it: `count` 0 and `label` "" when there is none, and while no canvas page is open */
    draftsChip: () => draftsChip,
    /** every drawing the pages reported, in order */
    renderedPosts: () => renderedPosts,
    /** the host's copy of the canvas's drafts now (what the page's `drafts` notes left, and the flows on close and at start changed) */
    draftCopy: () => draftCopy.all,
    /** one page's part of the copy */
    draftCopyOf: (page: Page) => draftCopy.drafts(page),
    /** what a page's `drafts` note does: that page's list in the copy is replaced */
    feedDrafts: (page: Page, drafts: Draft[]) => draftCopy.replace(page, drafts),
    /** the request the doc panel's pencil makes, with the busy rule */
    editStartRequest: (params: EditStartParams) => editStart(params),
    /** how the copy shows its notifications; a test answers them. No argument: VS Code's own */
    setDraftNotify: (notify?: Notify) => void (draftCopy.notify = notify ?? showNotification),
    /** the check made when the extension starts, run now */
    draftsAtStart: () => draftCopy.atStart(),
    /** the files with unsaved changes the host holds now (what the `dirtyFiles` event carries) */
    dirtyFiles: () => dirty.paths,
    /** a card's edit state each time it changed, in order: which card, the state, whether it says it is being edited elsewhere, and which line is above its code */
    editStates: () => editStatePosts,
    /** a doc row of the search was picked (`Requests.showDoc`): the docs tab pinned to the node with that doc chosen */
    showDoc: (params: Parameters<typeof commands.showDoc>[0]) => commands.showDoc(params),
    /** a click on a doc link of a tour's step (`Requests.showDocLink`) */
    showDocLink: (params: Parameters<typeof commands.showDocLink>[0]) => commands.showDocLink(params),
    /** an HTML doc's page loaded in its frame, each time, in order: the doc's path and the state (`ready`) */
    htmlDocStates: () => htmlDocStatePosts,
    /** a command for the canvas page that only the test suite sends: set a draft's text, press Save on a card (the suite cannot type or press keys in a webview) */
    viewCommand: (data: Events["viewCommand"]) => panels.emit("viewCommand", data),
    /** asks the canvas to dispatch keys at a code editor and say which the canvas took (`keysChecked` answers, with the number of code areas it had: `hosts`), and what it has said so far */
    checkKeys: () => panels.emit("viewCommand", { name: "checkKeys" }),
    keysChecked: () => keysCheckedPosts,
    /** the host's answer to a card's code (the request a card makes): the text and the baseline of a range */
    codeOf: (path: string, range: Range, saveFirst = false) => commands.codeOf(path, range, saveFirst),
    /** the host's answer to Save on a draft; `locate` stands in for the core's `vnoc/locate`, so a test can edit the document before it answers, and `ask` for the modal about a draft that takes the ID away */
    editSave: (params: EditSaveParams, locate?: Locate, ask?: AskToDropId) => commands.editSaveOf(params, locate, ask),
    /** every answer the STRUCTURE view drew for its search box, in order: the text it answers, the rows' ids, how many matched, and the time from the change of the box (`ms`) and from the request (`trip`) to the draw */
    searchDrawn: () => searchDrawnPosts,
    /** puts text in the STRUCTURE view's search box as typing would (the view command reaches the sidebar through `panels.emit`, like every other page) */
    setSearch: (text: string) => panels.emit("viewCommand", { name: "setSearch", text }),
    /** every answer the canvas applied for the sidebar's search, in order: the text, and the ids of the cards it dimmed; `dimmed: []` (and no text) when the search ended */
    searchDim: () => searchDimPosts,
    /** what the docs tab showed each time it changed, in order: the node it is pinned to, the node it draws, and the doc's path */
    docsShown: () => docsShownPosts,
    /** every `focusSearch` the STRUCTURE view handled (*V-NOC: Search…*), in order: was the cursor in the box, and what did it hold */
    searchFocused: () => searchFocusedPosts,
    /** a key pressed in the STRUCTURE view's search box (`ArrowDown`, `Enter`, `Escape`), as the page handles it: the suite cannot press keys in a webview */
    searchKey: (key: string) => panels.emit("viewCommand", { name: "searchKey", key }),
    /** every time a card drew the code it read, in order: which card, whether it showed the unsaved mark, and the text */
    codeShown: () => codeShownPosts,
    /** how many checks the running core has made since it started (`vnoc/debugCounts`, a request that is not part of the protocol: only this test API asks it) */
    coreChecks: async () => (await c.request<{ checks: number; codeReads: number }>("vnoc/debugCounts")).checks,
    /** removes the tours' state files and makes the core forget what it remembers of them (`vnoc/debugResetTours`: not part of the protocol, and refused unless the core is a debug build with VNOC_TEST_RESET=1); resolves with how many files went */
    resetTours: async () => (await c.request<{ removed: number }>("vnoc/debugResetTours")).removed,
    /** stops the core process, as a crash would: the next request to it fails. `restartCore` brings it back. */
    breakCore: () => c.stop(),
    /** starts it again, so the suites after the one that broke it still have a core; resolves only when the new core has answered `vnoc/ping` (the client's restart alone waits for the handshake) */
    restartCore: async () => {
      await c.restart();
      await c.request("vnoc/ping");
    },
    /** tells the open pages the index changed, so each reads the structure again (what a save does) */
    emitIndexChanged: () => panels.emit("indexChanged", { revision: 0 }),
    /** resolves when the bar's ⚠ says something that satisfies `ready` (immediately if it already does) */
    waitWarned: (ready: (w: Warned) => boolean, timeoutMs: number) =>
      new Promise<Warned>((resolve, reject) => {
        const t = setTimeout(() => reject(new Error(`the bar's warning never said the expected thing (last: ${JSON.stringify(warned)})`)), timeoutMs);
        const check = () => {
          if (warned !== undefined && ready(warned)) return clearTimeout(t), resolve(warned);
          warnedWaiters.push(check);
        };
        check();
      }),
    /** Resolves when a webview reports that it drew the structure (immediately if one already has). */
    waitRendered: (timeoutMs: number) =>
      new Promise<Rendered>((resolve, reject) => {
        if (rendered) return resolve(rendered);
        const t = setTimeout(() => reject(new Error("the webview did not report a drawing")), timeoutMs);
        renderWaiters.push((r) => (clearTimeout(t), resolve(r)));
      }),
  };
}

/** What a webview says that needs no answer. */
function onNote(note: Notes, store: SessionStore, output: vscode.OutputChannel, cardsDrawn: (keys: string[], onScreen: string[]) => void, drafts: (page: Page, drafts: Draft[]) => void, showCanvas: () => void) {
  switch (note.type) {
    case "intent":
      store.dispatch(note.intent, note.context);
      if (note.intent.type === "tourOpen") showCanvas(); // a click on a tour's row is the request to read it: the canvas comes up beside the editor
      break;
    case "rendered":
      rendered = { context: note.context, visible: note.visible, hidden: note.hidden, callCards: note.callCards, chevrons: note.chevrons };
      renderedPosts.push(rendered);
      output.appendLine(`webview drew ${note.visible} nodes (${note.hidden} hidden, ${note.callCards} call cards)`);
      renderWaiters.splice(0).forEach((w) => w(rendered!));
      break;
    case "cardsDrawn":
      cardsDrawn(note.keys, note.onScreen);
      break;
    case "mapDrawn":
      mapPosts.push(note);
      break;
    case "tourBar":
      barPosts.push(note);
      break;
    case "viewport":
      viewports[note.context] = { x: note.x, y: note.y, zoom: note.zoom };
      break;
    case "toursDrawn":
      toursPosts.push(note);
      break;
    case "tasksDrawn":
      tasksPosts.push(note);
      break;
    case "tasksPageDrawn":
      tasksPagePosts.push(note);
      break;
    case "onCodeDrawn":
      onCodePosts.push(note);
      break;
    case "plannedSwitch":
      plannedSwitch = note;
      break;
    case "structureShown":
      structurePosts.push(note);
      break;
    case "taskDrawn":
      taskPosts.push(note);
      break;
    case "tourChips":
      tourChipPosts.push(note);
      break;
    case "stageDrawn":
      stagePosts.push(note);
      break;
    case "stageWaits":
      stageWaitPosts.push(note);
      break;
    case "stageListens":
      stageListens(note.tour, note.listening);
      break;
    case "handled":
      trail(actionTours.get(note.seq) ?? null, `the page handled ticket ${note.seq}`);
      handledWaiters.get(note.seq)?.();
      break;
    case "pinDialog":
      pinDialogPosts.push(note);
      break;
    case "askDialog":
      askDialogPosts.push(note);
      break;
    case "keysChecked":
      keysCheckedPosts.push({ found: note.found, target: note.target, taken: note.taken, hosts: note.hosts });
      break;
    case "editState":
      editStatePosts.push({ key: note.key, state: note.state, elsewhere: note.elsewhere, mark: note.mark });
      break;
    case "htmlDocState":
      htmlDocStatePosts.push({ key: note.key, state: note.state });
      break;
    case "codeShown":
      codeShownPosts.push({ key: note.key, dirty: note.dirty, text: note.text });
      break;
    case "searchDrawn":
      searchDrawnPosts.push({ query: note.query, ids: note.ids, docs: note.docs, total: note.total, notes: note.notes, ms: note.ms, trip: note.trip });
      break;
    case "searchDim":
      searchDimPosts.push({ query: note.query, dimmed: note.dimmed });
      break;
    case "docPanel":
      docPanelPosts.push({ open: note.open, node: note.node });
      break;
    case "docsShown":
      docsShownPosts.push({ pinned: note.pinned, node: note.node, doc: note.doc });
      break;
    case "searchFocused":
      searchFocusedPosts.push({ focused: note.focused, text: note.text });
      break;
    case "sidebarRendered":
      sidebarPosts.push({ context: note.context, rows: note.rows, selected: note.selected, inView: note.inView, drawn: note.drawn, height: note.height });
      break;
    case "chipsDrawn":
      chips = note.chips;
      break;
    case "drafts":
      drafts(note.page, note.drafts);
      break;
    case "draftsDrawn":
      draftsChip = { count: note.count, label: note.label };
      break;
    case "warned":
      warned = { level: note.level, text: note.text };
      warnedWaiters.splice(0).forEach((w) => w());
      break;
    case "error":
      webviewErrors.push(note.message);
      output.appendLine(`a V-NOC page crashed while drawing: ${note.message}`);
      break;
    case "close":
      break; // the panel closes itself (panels.ts)
  }
}

export async function deactivate() {
  await core?.stop();
}
