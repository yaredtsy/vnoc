import type { Events } from "@vnoc/shared/messages";
import type { TaskAnswer, TasksTree, TasksTurn } from "@vnoc/shared/tasks.ts";

import { askUntilAnswered } from "./askAgain.ts";

// The host's part of the TASKS screens (docs/29-tasks/build/05 TK22, TK23, TK24). It asks the core for the tree, for one task's panel and for *Your turn*, tells the pages when the core says the
// store moved, holds which task is selected, and keeps the count in the status bar. It computes nothing about a task (P1): every row, mark, word and count is the core's answer. No `vscode` in this file: what the host gives it is in `TasksDeps`.

/** What the holder needs from the host. */
export interface TasksDeps {
  /** a request to the core */
  request(method: "vnoc/tasks" | "vnoc/task" | "vnoc/tasksTurn", params?: object): Promise<unknown>;
  /** to every open page */
  emit<E extends "tasksChanged" | "taskSelected" | "tasksShow">(name: E, data: Events[E]): void;
  /** the status bar's count of what waits for you: null with nothing (or no store), so that the item goes */
  statusBar(count: number | null): void;
  /** brings the sidebar's TASKS section into view: a click in the status bar */
  showSection(): void;
  /** brings the canvas up without taking the keyboard: the panel is in it */
  showCanvas(): void;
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

  /** A click in the status bar: the section comes up on *Your turn*. */
  showTurn(): void {
    this.deps.showSection();
    this.deps.emit("tasksShow", { filter: "turn" });
  }

  /** The task the panel shows: null for none. */
  selected(): string | null {
    return this.chosen;
  }

  /** A click on a row, or the panel's ✕. A task that is selected brings the canvas up: the panel is in it. The same task again says nothing new, but the canvas still comes up. */
  select(id: string | null): void {
    const was = this.chosen;
    this.chosen = id;
    if (id !== null) this.deps.showCanvas();
    if (id !== was) this.deps.emit("taskSelected", { id });
  }

  /** The core said the store moved (`vnoc/tasksChanged`), or it was started again: the pages ask for what they show. */
  changed(rev: number): void {
    this.deps.emit("tasksChanged", { rev });
    void this.refresh();
  }
}
