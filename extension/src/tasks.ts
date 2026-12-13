import type { Events } from "@vnoc/shared/messages";
import type { TaskAnswer, TasksTree } from "@vnoc/shared/tasks.ts";

import { askUntilAnswered } from "./askAgain.ts";

// The host's part of the TASKS screens (docs/29-tasks/build/05 TK22, TK23). It asks the core for the tree and for one task's panel, tells the pages when the core says the store moved, and holds
// which task is selected. It computes nothing about a task (P1): every row, mark, word and count is the core's answer. No `vscode` in this file: what the host gives it is in `TasksDeps`.

/** What the holder needs from the host. */
export interface TasksDeps {
  /** a request to the core */
  request(method: "vnoc/tasks" | "vnoc/task", params?: object): Promise<unknown>;
  /** to every open page */
  emit<E extends "tasksChanged" | "taskSelected">(name: E, data: Events[E]): void;
  /** brings the canvas up without taking the keyboard: the panel is in it */
  showCanvas(): void;
  /** waits `ms` (the host's timer) */
  sleep(ms: number): Promise<void>;
}

export class Tasks {
  private chosen: string | null = null;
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
  }
}
