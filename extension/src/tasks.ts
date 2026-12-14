import type { Events } from "@vnoc/shared/messages";
import type { TaskAnswer, TasksList, TasksListParams, TasksOverview, TasksOverviewParams, TasksTree, TasksTurn } from "@vnoc/shared/tasks.ts";

import { askUntilAnswered } from "./askAgain.ts";

// The host's part of the TASKS screens (docs/29-tasks/build/05 TK22, TK23, TK24). It asks the core for the tree, for one task's panel and for *Your turn*, tells the pages when the core says the
// store moved, holds which task is selected, and keeps the count in the status bar. It computes nothing about a task (P1): every row, mark, word and count is the core's answer. No `vscode` in this file: what the host gives it is in `TasksDeps`.

/** What the holder needs from the host. */
export interface TasksDeps {
  /** a request to the core */
  request(method: "vnoc/tasks" | "vnoc/task" | "vnoc/tasksTurn" | "vnoc/tasksList" | "vnoc/tasksOverview", params?: object): Promise<unknown>;
  /** to every open page */
  emit<E extends "tasksChanged" | "taskSelected" | "tasksShow">(name: E, data: Events[E]): void;
  /** the status bar's count of what waits for you: null with nothing (or no store), so that the item goes */
  statusBar(count: number | null): void;
  /** brings the sidebar's TASKS section into view: a click in the status bar */
  showSection(): void;
  /** brings the canvas up without taking the keyboard: the panel is in it */
  showCanvas(): void;
  /** brings the Tasks page up (an editor tab), told where to be */
  showPage(opts: { focus?: string; turn?: boolean }): void;
  /** waits `ms` (the host's timer) */
  sleep(ms: number): Promise<void>;
}

export class Tasks {
  private chosen: string | null = null;
  private yours = 0;
  private asked = 0;
  private readonly deps: TasksDeps;

  constructor(deps: TasksDeps) {
    this.deps = deps;
  }

  /** The rows of the tree, as the core made them. The core says to ask again while the first build is not done: asked again until it answers. */
  tree(): Promise<TasksTree> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasks") as Promise<TasksTree>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** One task's panel, as the core made it. */
  panel(id: string): Promise<TaskAnswer> {
    return askUntilAnswered(() => this.deps.request("vnoc/task", { id }) as Promise<TaskAnswer>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** *Your turn*, as the core made it: the rows, the longest waiting first, and their count. */
  turn(): Promise<TasksTurn> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasksTurn") as Promise<TasksTurn>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** The List of the Tasks page, as the core made it for this ask: its rows are searched, grouped and sorted by the core. */
  list(params: TasksListParams): Promise<TasksList> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasksList", params) as Promise<TasksList>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
  }

  /** The Overview of the Tasks page, as the core made it for this focus: every part ready to draw. */
  overview(params: TasksOverviewParams): Promise<TasksOverview> {
    return askUntilAnswered(() => this.deps.request("vnoc/tasksOverview", params) as Promise<TasksOverview>, () => true, { sleep: (ms) => this.deps.sleep(ms) });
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

  /** `⊞` on the title of TASKS, `⌖` on a row, `V-NOC: Open Tasks`: the Tasks page comes up, focused where it was asked to be. */
  openPage(opts: { focus?: string; turn?: boolean } = {}): void {
    this.deps.showPage(opts);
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
  }

  /** The core said the store moved (`vnoc/tasksChanged`), or it was started again: the pages ask for what they show. */
  changed(rev: number): void {
    this.deps.emit("tasksChanged", { rev });
    void this.refresh();
  }
}
