import type { Events, StructureResult } from "@vnoc/shared/messages";
import { graftGhosts } from "@vnoc/shared/ghosts.ts";
import type { TaskAnswer, TaskNodes, TasksBacklog, TasksBacklogParams, TasksBoard, TasksBoardParams, TasksList, TasksListParams, TasksOnCode, TasksOnCodeParams, TasksOrder, TasksOrderParams, TasksOverview, TasksOverviewParams, TasksTree, TasksTreeParams, TasksTurn, TasksTurnParams } from "@vnoc/shared/tasks.ts";

import { askUntilAnswered } from "./askAgain.ts";

// The host's part of the TASKS screens (docs/29-tasks/build/05 TK22, TK23, TK24). It asks the core for the tree, for one task's panel and for *Your turn*, tells the pages when the core says the
// store moved, holds which task is selected and which one the window is focused on, and keeps the count in the status bar. It computes nothing about a task (P1): every row, mark, word and count is the core's answer. No `vscode` in this file: what the host gives it is in `TasksDeps`.

/** What the holder needs from the host. */
export interface TasksDeps {
  /** a request to the core */
  request(method: "vnoc/tasks" | "vnoc/task" | "vnoc/tasksTurn" | "vnoc/tasksList" | "vnoc/tasksOverview" | "vnoc/tasksOrder" | "vnoc/tasksBacklog" | "vnoc/tasksBoard" | "vnoc/tasksOnCode" | "vnoc/taskNodes", params?: object): Promise<unknown>;
  /** to every open page */
  emit<E extends "tasksChanged" | "taskSelected" | "taskRevealed" | "taskFocused" | "tasksShow" | "onCodeChanged">(name: E, data: Events[E]): void;
  /** the window's one focus (`screens/02` §5), kept for the workspace with the Tasks page's state */
  focus: { get(): string | null; set(focus: string | null): void };
  /** **Show Planned Nodes**: off until it is switched on, kept for the workspace */
  plannedShown: { get(): boolean; set(on: boolean): void };
  /** the ghosts moved (or are shown or hidden): the structure the host holds is made again with them, and the pages ask for it */
  recompose(): void;
  /** the status bar's count of what waits for you: null with nothing (or no store), so that the item goes */
  statusBar(count: number | null): void;
  /** brings the sidebar's TASKS section into view: a click in the status bar */
  showSection(): void;
  /** brings the canvas up without taking the keyboard: the panel is in it */
  showCanvas(): void;
  /** brings the Tasks page up (an editor tab), told where to be */
  showPage(opts: { turn?: boolean }): void;
  /** waits `ms` (the host's timer) */
  sleep(ms: number): Promise<void>;
}

/** What the plan puts on the code when **Show Planned Nodes** is off: nothing, and no node of the code has a mark. */
function nothing(held: TasksOnCode | null): TasksOnCode {
  return { store: held?.store ?? false, rev: held?.rev ?? 0, ghosts: [], marks: [] };
}

export class Tasks {
  private chosen: string | null = null;
  /** what the core last said the plan puts on the code, whole; null: not asked since the store or the code moved */
  private held: TasksOnCode | null = null;
  private loading: Promise<TasksOnCode | null> | null = null;
  /** the ghosts the structure was last made with: where they stand, not what they say */
  private laid = "";
  private yours = 0;
  private asked = 0;
  private readonly deps: TasksDeps;

  constructor(deps: TasksDeps) {
    this.deps = deps;
  }

  /** The rows of the tree, as the core made them; with `node`, only the open tasks that touch it; with `focus`, only what is under it. The core says to ask again while the first build is not done: asked again until it answers. */
  tree(params: TasksTreeParams = {}): Promise<TasksTree> {
    const ask: TasksTreeParams = { ...(params.node ? { node: params.node } : {}), ...(params.focus ? { focus: params.focus } : {}) };
    return askUntilAnswered(() => this.deps.request("vnoc/tasks", ask.node || ask.focus ? ask : undefined) as Promise<TasksTree>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** One task's panel, as the core made it. */
  panel(id: string): Promise<TaskAnswer> {
    return askUntilAnswered(() => this.deps.request("vnoc/task", { id }) as Promise<TaskAnswer>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** *Your turn*, as the core made it: the rows, the longest waiting first (with `focus`, those at or under it), and the count of all of them. */
  turn(params: TasksTurnParams = {}): Promise<TasksTurn> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasksTurn", params.focus ? { focus: params.focus } : undefined) as Promise<TasksTurn>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** The List of the Tasks page, as the core made it for this ask: its rows are searched, grouped and sorted by the core. */
  list(params: TasksListParams): Promise<TasksList> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasksList", params) as Promise<TasksList>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** The Overview of the Tasks page, as the core made it for this focus: every part ready to draw. */
  overview(params: TasksOverviewParams): Promise<TasksOverview> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasksOverview", params) as Promise<TasksOverview>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** The Order of the Tasks page, as the core made it for this focus: lanes, columns, arrows with their reasons, the longest chain. */
  order(params: TasksOrderParams): Promise<TasksOrder> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasksOrder", params) as Promise<TasksOrder>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** The Backlog of the Tasks page, as the core made it for this focus: the plans above the line, the ideas ranked below it. */
  backlog(params: TasksBacklogParams): Promise<TasksBacklog> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasksBacklog", params) as Promise<TasksBacklog>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** The Board of the Tasks page, as the core made it for this ask: the columns, the cards, the proposed line. */
  board(params: TasksBoardParams): Promise<TasksBoard> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasksBoard", params) as Promise<TasksBoard>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** What the plan puts on the code, as the core made it; none of it when **Show Planned Nodes** is off. With `under`, only what is in that node. */
  async onCode(params: TasksOnCodeParams = {}): Promise<TasksOnCode> {
    const whole = await this.wholeOnCode();
    if (!this.plannedShown()) return nothing(whole);
    if (params.under) return askUntilAnswered(() => this.deps.request("vnoc/tasksOnCode", params) as Promise<TasksOnCode>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
    return whole ?? nothing(null);
  }

  /** The nodes a task lights on the canvas, as the core made them. */
  taskNodes(id: string): Promise<TaskNodes> {
    return askUntilAnswered(() => this.deps.request("vnoc/taskNodes", { id }) as Promise<TaskNodes>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** Whether **Show Planned Nodes** is on. */
  plannedShown(): boolean {
    return this.deps.plannedShown.get();
  }

  /** What the core says the plan puts on the code, asked once and held until the store or the code moves; null when the core cannot say (not running, or too old). */
  private wholeOnCode(): Promise<TasksOnCode | null> {
    if (this.held) return Promise.resolve(this.held);
    this.loading ??= askUntilAnswered(() => this.deps.request("vnoc/tasksOnCode", {}) as Promise<TasksOnCode>, () => true, { sleep: (ms) => this.deps.sleep(ms) }).then(
      (view) => (this.held = view),
      () => null,
    ).finally(() => {
      this.loading = null;
    });
    return this.loading;
  }

  /** Where the held ghosts stand, as one text: the structure is made again only when it moves. */
  private layout(): string {
    return JSON.stringify(this.held?.ghosts.map((g) => [g.id, g.parent, g.kind, g.name, g.path]) ?? []);
  }

  /** A structure the core sent, with the plan's ghosts laid into it, after the real children of what they stand in. Its code is not changed. */
  async compose(structure: StructureResult): Promise<StructureResult> {
    if (!this.plannedShown()) {
      this.laid = "";
      return structure;
    }
    const view = await this.wholeOnCode();
    this.laid = this.layout();
    return view && view.ghosts.length > 0 ? { ...structure, root: graftGhosts(structure.root, view.ghosts) } : structure;
  }

  /** **Show Planned Nodes**, on or off: the structure is made again, and the pages ask for what they draw over it. */
  setShown(on: boolean): void {
    this.deps.plannedShown.set(on);
    this.laid = "";
    this.deps.recompose();
    this.deps.emit("onCodeChanged", { shown: on });
  }

  /** What was last told of the count of *Your turn*: the number on the status bar's item. */
  count(): number {
    return this.yours;
  }

  /** Asks the core for the count and puts it in the status bar. Only the newest ask counts; a core that is not there leaves the bar as it was. */
  async refresh(): Promise<void> {
    const mine = ++this.asked;
    try {
      const turn = await this.turn();
      if (mine !== this.asked) return;
      this.yours = turn.count;
      this.deps.statusBar(turn.store && turn.count > 0 ? turn.count : null);
    } catch {
      // the core is starting again, or stopped: the bar stays as it was, and the next `tasksChanged` asks again
    }
  }

  /** A click in the status bar: the Tasks page comes up with *Your turn* open over the List (`screens/02` §3). */
  showTurnOnPage(): void {
    this.deps.showPage({ turn: true });
  }

  /** `⊞` on the title of TASKS, a double-click on a row, `V-NOC: Open Tasks`: the Tasks page comes up on the window's focus (`focus`: moved there first). */
  openPage(opts: { focus?: string; turn?: boolean } = {}): void {
    if (opts.focus !== undefined) this.setFocus(opts.focus);
    this.deps.showPage(opts.turn ? { turn: true } : {});
  }

  /** The window's one focus: the TASKS tree's and the Tasks page's. Null: *All tasks*. */
  focus(): string | null {
    return this.deps.focus.get();
  }

  /** Moves the focus, and tells every page. */
  setFocus(focus: string | null): void {
    if (focus === this.focus()) return;
    this.deps.focus.set(focus);
    this.deps.emit("taskFocused", { focus });
  }

  /** The TASKS section comes up on *Your turn* (the command `Show Your Turn`). */
  showTurn(): void {
    this.deps.showSection();
    this.deps.emit("tasksShow", { filter: "turn" });
  }

  /** The task the panel shows: null for none. */
  selected(): string | null {
    return this.chosen;
  }

  /**
   * A click on a row (or the task going, `null`). A task that is selected brings the canvas up: the panel is in it. Each panel closes on its own ✕ and the task stays selected (`screens/02` §3), so the same task
   * clicked again is news to a panel that was closed: it is told again, with where the click was, and opens where it was not on the page.
   */
  select(id: string | null, from: "page" | "elsewhere" = "elsewhere"): void {
    const was = this.chosen;
    this.chosen = id;
    // a click on the Tasks page stays on the page: it selects, and brings nothing else up (screens/02 §3: *nothing opens by itself*)
    if (id !== null && from !== "page") this.deps.showCanvas();
    if (id !== was || (id !== null && from !== "page")) this.deps.emit("taskSelected", from === "page" ? { id, from } : { id });
    if (id !== null) void this.reveal(id);
  }

  /**
   * **One selection, shown in the tree** (build/06 LOOK1): a task outside the window's focus moves the focus to the top, and then the pages are told to show its row. Where the task is, is the core's (`path`). The focused
   * task itself is not outside. A core that cannot say leaves the focus as it is, and a later selection takes this one's place.
   */
  private async reveal(id: string): Promise<void> {
    const focus = this.focus();
    if (focus !== null && focus !== id) {
      try {
        const where = await this.taskNodes(id);
        if (this.chosen !== id) return;
        if (where.task !== null && this.focus() === focus && !where.path.includes(focus)) this.setFocus(null);
      } catch {
        if (this.chosen !== id) return;
      }
    }
    this.deps.emit("taskRevealed", { id });
  }

  /** The core said the store moved (`vnoc/tasksChanged`), or it was started again: the pages ask for what they show. */
  changed(rev: number): void {
    this.held = null;
    this.deps.emit("tasksChanged", { rev });
    void this.refresh();
    void this.moved();
  }

  /** The store or the code moved: if the ghosts now stand elsewhere than the structure was made with, it is made again. */
  private async moved(): Promise<void> {
    if (!this.plannedShown()) return;
    const was = this.laid;
    await this.wholeOnCode();
    if (this.layout() !== was && (was !== "" || this.layout() !== "[]")) {
      this.deps.recompose();
      this.deps.emit("onCodeChanged", { shown: true });
    }
  }
}
