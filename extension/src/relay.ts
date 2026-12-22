import type { CallTreeResult, CodeResult, Draft, EditDiffParams, EditSaveParams, EditSaveResult, EditStartParams, EditStartResult, Page, Events, EventMessage, Range, RequestMessage, Requests, ResponseMessage, StructureResult } from "@vnoc/shared/messages";
import type { ContextId, Session } from "@vnoc/shared/session.ts";
import type { AsWritten, Place, StopId, TourAskParams, TourCallsAnswer, TourHaltAnswer, TourId, TourMove, TourPinAnswer, TourPinParams, TourRow, TourUnreadable, TourView } from "@vnoc/shared/tours.ts";

import type { TaskAnswer, TaskButton, TaskDocChange, TaskNodes, TaskPageRef, TaskPanelState, TasksBacklog, TasksBacklogParams, TasksBoard, TasksBoardParams, TasksList, TasksListParams, TasksOnCode, TasksOnCodeParams, TasksOrder, TasksOrderParams, TasksOverview, TasksOverviewParams, TasksPageState, TasksTree, TasksTreeParams, TasksTurn, TasksTurnParams } from "@vnoc/shared/tasks.ts";

import { asksAgain } from "./askAgain.ts";
import type { Docs } from "./docs";

// What a webview may ask of the extension: one handler per request in `shared/messages.ts`. Leave one out and TypeScript says which.

export type Handlers = { [M in keyof Requests]: (params: Requests[M]["params"]) => Promise<Requests[M]["result"]> };

/** What the handlers need from the rest of the extension. */
export interface Deps {
  structure(): Promise<StructureResult>;
  /** a request to the core */
  core<T>(method: string, params?: object): Promise<T>;
  /** the "Add doc" flow for a node; resolves to whether a doc was added */
  addDoc(key: string): Promise<boolean>;
  docs: Docs;
  /** a definition's text and its baseline, from VS Code's document; `saveFirst` saves a document with unsaved changes first */
  code(path: string, range: Range, saveFirst: boolean): Promise<CodeResult>;
  /** The doc panel's pencil: the baseline of the whole file, that the file has unsaved changes, or that the other page has the doc */
  editStart(params: EditStartParams): Promise<EditStartResult>;
  /** Save on a draft: checks the document against what the draft started from, writes it re-indented into the range */
  editSave(params: EditSaveParams): Promise<EditSaveResult>;
  /** Show Diff: opens the file beside the file with the draft in place */
  editDiff(params: EditDiffParams): Promise<void>;
  /** Copy Draft: puts text on the clipboard */
  copyText(text: string): Promise<void>;
  goToCode(key: string): Promise<void>;
  /** the files with unsaved changes, relative to the opened folder */
  dirtyFiles(): string[];
  /** the host's copy of a page's drafts */
  drafts(page: Page): Draft[];
  /** the call trees held, by entry key */
  callTrees(): Record<string, CallTreeResult>;
  /** opens a file below the opened folder at a range */
  openAt(path: string, range: Range): Promise<void>;
  /** opens a page outside the project in the browser */
  openUrl(url: string): Promise<void>;
  session(): Session;
  /** the last ticket the test api gave a stage action (0 before any) */
  stageTicket(): number;
  /** the list of call sites, with a preview as it is moved through */
  pickCallSite(sites: { path: string; range: Range }[]): Promise<void>;
  /** shows the NEEDS ATTENTION view */
  focusAttention(): Promise<void>;
  /** reveals the output channel */
  showLog(): Promise<void>;
  /** the sidebar's error state: Report Issue… (the command asks first, then opens the form) */
  reportIssue(): Promise<void>;
  /** fetches a call tree again after it failed */
  retryCalls(key: string): Promise<void>;
  /** a click on a sidebar row: the click rule (07 §4) */
  rowClick(context: ContextId, id: string, pick?: boolean): Promise<void>;
  /** a doc row of the search was picked: see `Requests.showDoc` */
  showDoc(params: Requests["showDoc"]["params"]): Promise<void>;
  /** a click on a doc link of a tour's step: see `Requests.showDocLink` */
  showDocLink(params: Requests["showDocLink"]["params"]): Promise<void>;
  /** a button of the sidebar's states */
  command(name: "openFolder" | "refreshStructure"): Promise<void>;
  /** the host's holder of tours (`extension/src/tours.ts`): the core's list, the open tour as the host holds it, a move */
  tours: {
    list(params?: { on?: string; check?: TourId[] }): Promise<TourRow[]>;
    get(id: TourId): Promise<TourView | TourUnreadable>;
    go(id: TourId, move: TourMove): Promise<Place>;
    halt(id: TourId): Promise<TourHaltAnswer>;
    code(id: TourId, stop: StopId): Promise<AsWritten | null>;
    calls(id: TourId): Promise<TourCallsAnswer>;
    countsOf(): Promise<{ counts: Record<string, number> }>;
    /** `vnoc/tourPin`: a dry one is asked again while the core says to; one with `commit` is asked once */
    pin(params: TourPinParams): Promise<TourPinAnswer>;
    /** the tour **Commit and Pin…** was chosen for in the host, once (see `Requests.tourDialogTake`) */
    takeDialog(): { id: TourId; title: string | null } | null;
    /** where **Ask for a Tour…** was chosen in the host, once (see `Requests.tourAskTake`) */
    takeAsk(): { key?: string; tour?: TourId } | null;
  };
  /** the host's holder of tasks (`extension/src/tasks.ts`): the core's tree and one task's panel, and the task that is selected */
  tasks: {
    tree(params?: TasksTreeParams): Promise<TasksTree>;
    panel(id: string): Promise<TaskAnswer>;
    turn(params?: TasksTurnParams): Promise<TasksTurn>;
    /** the window's one focus, and moving it */
    focus(): string | null;
    setFocus(focus: string | null): void;
    selected(): string | null;
    select(id: string | null, from?: "page" | "elsewhere"): void;
    /** the List of the Tasks page, as the core made it for this ask */
    list(params: TasksListParams): Promise<TasksList>;
    /** the Overview of the Tasks page, as the core made it for this focus */
    overview(params: TasksOverviewParams): Promise<TasksOverview>;
    /** the Order of the Tasks page, as the core made it for this focus */
    order(params: TasksOrderParams): Promise<TasksOrder>;
    /** the Backlog of the Tasks page, as the core made it for this focus */
    backlog(params: TasksBacklogParams): Promise<TasksBacklog>;
    /** the Board of the Tasks page, as the core made it for this ask */
    board(params: TasksBoardParams): Promise<TasksBoard>;
    /** the Tasks page comes up */
    openPage(opts: { focus?: string; turn?: boolean }): void;
    /** **Show Planned Nodes**, and switching it */
    plannedShown(): boolean;
    setShown(on: boolean): void;
    /** what the plan puts on the code: the ghosts and the marks, none while **Show Planned Nodes** is off */
    onCode(params?: TasksOnCodeParams): Promise<TasksOnCode>;
    /** the nodes a task lights on the canvas */
    taskNodes(id: string): Promise<TaskNodes>;
  };
  /** what the task panel keeps for the workspace, for the dock's and the page's alike: how its waits are drawn */
  taskPanelState: {
    get(): TaskPanelState | null;
    set(state: TaskPanelState): void;
  };
  /** what the Tasks page keeps for the workspace (the extension's own state): the focus, the group, the sort, the columns hidden, the rows unfolded */
  tasksPageState: {
    get(): TasksPageState | null;
    set(state: TasksPageState): void;
  };
  /** what a click on a button of a task does (`taskActions.ts`): the host asks what the button says to ask, sends the verb to the core, and says what came back */
  taskActions: {
    act(id: string, button: TaskButton): Promise<void>;
    add(parent: string): Promise<void>;
    /** *+ Add an idea…* on the Backlog: the idea in one line, a draft under the top task `owner` */
    addIdea(owner: string): Promise<void>;
    edit(id: string, field: "title" | "description" | "why", text: string, touch?: string): Promise<void>;
    editDoc(id: string, name: string): void;
    doc(id: string, doc: string, change: TaskDocChange): Promise<void>;
    addDoc(id: string): Promise<void>;
    openPage(ref: TaskPageRef): Promise<void>;
    readPage(ref: TaskPageRef): Promise<{ title: string; text: string | null }>;
    openBrief(id: string): void;
    move(id: string, to: { under?: string; before?: string; after?: string }): Promise<void>;
    moveTo(id: string): Promise<void>;
    restore(): Promise<void>;
  };
  /** **Ask for a Tour…**: the canvas page comes up with the ask dialog, filled in from a node or a row's tour */
  openAsk(from: { key?: string; tour?: TourId }): void;
  /** what the user does to a tour from a button (`tourActions.ts`): the host asks, saves, writes and says what happened */
  tourActions: {
    writeIds(id: TourId): Promise<unknown>;
    settings(): Promise<unknown>;
    delete(id: TourId): Promise<unknown>;
    undo(tokens: readonly string[]): Promise<unknown>;
    deleteFinished(): Promise<unknown>;
    share(id: TourId, share: boolean): Promise<unknown>;
    importFile(): Promise<unknown>;
    checkAll(): Promise<unknown>;
    ask(params?: TourAskParams): Promise<unknown>;
  };
  /** the bar's **Open Tour…**: the command `vnoc.openTour`, which asks which tour */
  openTour(): Promise<void>;
  /** a file's diff against HEAD (`git.openChange`), a link of the **Commit and Pin…** dialog */
  openChange(path: string): Promise<void>;
  /** `▶ N` and **Show Tours**: the node is selected in its context, the TOURS section shows its tours */
  showTours(key: string, context: ContextId): Promise<void>;
  /** `▣ n` and **Tasks on This Node**: the node is selected in its context, the TASKS section shows the tasks on it */
  showTasks(key: string, context: ContextId): Promise<void>;
  /** **New Task Here…** on a node: the host asks an idea or a leaf, and sends the core's `add` */
  newTaskHere(key: string): Promise<void>;
}

export function createHandlers(d: Deps): Handlers {
  return {
    structure: () => d.structure(),
    search: (params) => d.core("vnoc/search", params),
    searchCards: (params) => d.core("vnoc/searchCards", params),
    docs: ({ nodeId }) => d.core("vnoc/docs", { id: nodeId }), // the core calls the permanent ID `id`; every other id in the UI is the location key
    docText: ({ path }) => d.docs.text(path),
    code: ({ path, range, saveFirst }) => d.code(path, range, saveFirst === true),
    editStart: (params) => d.editStart(params),
    editSave: (params) => d.editSave(params),
    editDiff: (params) => d.editDiff(params),
    copyText: ({ text }) => d.copyText(text),
    addDoc: async ({ key }) => ({ added: await d.addDoc(key) }),
    openDoc: ({ path }) => d.docs.open(path),
    showDoc: (params) => d.showDoc(params),
    showDocLink: (params) => d.showDocLink(params),
    openLink: ({ href, from }) => d.docs.openLink(href, from),
    goToCode: ({ key }) => d.goToCode(key),
    dirtyFiles: async () => ({ paths: d.dirtyFiles() }),
    drafts: async ({ page }) => ({ drafts: d.drafts(page) }),
    callTrees: async () => d.callTrees(),
    openAt: ({ path, range }) => d.openAt(path, range),
    openUrl: ({ url }) => d.openUrl(url),
    session: async () => d.session(),
    stageTicket: async () => d.stageTicket(),
    pickCallSite: ({ sites }) => d.pickCallSite(sites),
    focusAttention: () => d.focusAttention(),
    showLog: () => d.showLog(),
    reportIssue: () => d.reportIssue(),
    retryCalls: ({ key }) => d.retryCalls(key),
    rowClick: ({ context, id, pick }) => d.rowClick(context, id, pick),
    command: ({ name }) => d.command(name),
    tours: (params) => d.tours.list(params ?? undefined),
    tour: ({ id }) => d.tours.get(id),
    tourGo: ({ id, move }) => d.tours.go(id, move),
    tourHalt: ({ id }) => d.tours.halt(id),
    tourCode: ({ id, stop }) => d.tours.code(id, stop),
    tourCalls: ({ id }) => d.tours.calls(id),
    tourCounts: () => d.tours.countsOf(),
    tourPin: (params) => d.tours.pin(params),
    tourSettings: (params) => d.core("vnoc/tourSettings", params),
    tourWriteIds: async ({ id }) => void (await d.tourActions.writeIds(id)),
    tourDialogTake: async () => d.tours.takeDialog(),
    tourAskOpen: async (from) => d.openAsk(from),
    tourAskTake: async () => d.tours.takeAsk(),
    openChange: ({ path }) => d.openChange(path),
    tourSettingsPick: async () => void (await d.tourActions.settings()),
    tourDelete: async ({ id }) => void (await d.tourActions.delete(id)),
    tourUndo: async ({ tokens }) => void (await d.tourActions.undo(tokens)),
    tourDeleteFinished: async () => void (await d.tourActions.deleteFinished()),
    tourShare: async ({ id }) => void (await d.tourActions.share(id, true)),
    tourAsk: async (params) => void (await d.tourActions.ask(params ?? undefined)),
    tourAskText: (params) => d.core("vnoc/tourAsk", params ?? undefined),
    tourImportFile: async () => void (await d.tourActions.importFile()),
    tourCheckAll: async () => void (await d.tourActions.checkAll()),
    openTour: () => d.openTour(),
    showTours: ({ key, context }) => d.showTours(key, context),
    showTasks: ({ key, context }) => d.showTasks(key, context),
    newTaskHere: ({ key }) => d.newTaskHere(key),
    tasks: (params) => d.tasks.tree(params ?? {}),
    task: ({ id }) => d.tasks.panel(id),
    tasksTurn: (params) => d.tasks.turn(params ?? {}),
    taskDo: async ({ id, button }) => d.taskActions.act(id, button),
    taskAdd: async ({ id }) => d.taskActions.add(id),
    taskAddIdea: async ({ id }) => d.taskActions.addIdea(id),
    taskEdit: async ({ id, field, text, touch }) => d.taskActions.edit(id, field, text, touch),
    taskEditDoc: async ({ id, file }) => d.taskActions.editDoc(id, file),
    taskDoc: async ({ id, doc, change }) => d.taskActions.doc(id, doc, change),
    taskOpenPage: async (ref) => d.taskActions.openPage(ref),
    taskPage: async (ref) => d.taskActions.readPage(ref),
    taskOpenBrief: async ({ id }) => d.taskActions.openBrief(id),
    taskAddDoc: async ({ id }) => d.taskActions.addDoc(id),
    taskMove: async ({ id, ...to }) => d.taskActions.move(id, to),
    taskMoveTo: async ({ id }) => d.taskActions.moveTo(id),
    taskRestore: async () => d.taskActions.restore(),
    taskSelected: async () => ({ id: d.tasks.selected() }),
    taskSelect: async ({ id, from }) => d.tasks.select(id, from),
    tasksList: (params) => d.tasks.list(params ?? {}),
    tasksOverview: (params) => d.tasks.overview(params ?? {}),
    tasksOrder: (params) => d.tasks.order(params ?? {}),
    tasksBacklog: (params) => d.tasks.backlog(params ?? {}),
    tasksBoard: (params) => d.tasks.board(params ?? {}),
    tasksOnCode: (params) => d.tasks.onCode(params ?? {}),
    taskNodes: ({ id }) => d.tasks.taskNodes(id),
    tasksPageState: async ({ set } = {}) => {
      if (set) d.tasksPageState.set(set);
      return d.tasksPageState.get();
    },
    taskPanelState: async ({ set } = {}) => {
      if (set) d.taskPanelState.set(set);
      return d.taskPanelState.get();
    },
    tasksPageOpen: async (opts) => d.tasks.openPage(opts ?? {}),
    plannedNodes: async ({ set } = {}) => {
      if (set !== undefined) d.tasks.setShown(set);
      return { shown: d.tasks.plannedShown() };
    },
    taskFocus: async ({ set } = {}) => {
      if (set !== undefined) d.tasks.setFocus(set);
      return { focus: d.tasks.focus() };
    },
  };
}

/** Serves one request message: the handler for its method, and the answer (or the error) as the message to post back. */
export async function serve(handlers: Handlers, message: RequestMessage): Promise<ResponseMessage> {
  const handler = handlers[message.method] as ((params: unknown) => Promise<unknown>) | undefined;
  try {
    if (!handler) throw new Error(`unknown request ${String(message.method)}`);
    return { type: "res", id: message.id, result: await handler(message.params) };
  } catch (e) {
    const error = String((e as Error).message ?? e);
    return asksAgain(e) ? { type: "res", id: message.id, error, askAgain: true } : { type: "res", id: message.id, error };
  }
}

/** The message that carries an event to a webview. */
export function event<E extends keyof Events>(name: E, data: Events[E]): EventMessage {
  return { type: "event", name, data } as EventMessage;
}
