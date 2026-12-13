// The TASKS tree as the host gave it (the core's rows, in the core's order), and which task is selected: asked once when the page starts, then again whenever the core says the store moved
// (`tasksChanged`). Nothing is sorted or counted here. Which rows are unfolded is the page's own (the core cannot know what you opened).

import { create } from "zustand";

import type { TasksTree } from "@vnoc/shared/tasks.ts";
import { on, request } from "../../host.ts";

interface Held {
  /** null until the first answer */
  tree: TasksTree | null;
  /** the task the panel shows; the host holds it */
  selected: string | null;
  /** the rows that are unfolded */
  open: ReadonlySet<string>;
}

export const useTasks = create<Held>(() => ({ tree: null, selected: null, open: new Set() }));

let asked = 0;

/** Asks the host for the rows again. Only the newest ask is taken: a slow answer to an older one never replaces a newer. A failed ask keeps what is drawn (the core is starting again, or stopped). */
export function loadTree(): void {
  const mine = ++asked;
  request("tasks").then(
    (tree) => mine === asked && useTasks.setState({ tree }),
    () => {},
  );
}

/** Unfolds or folds one row. */
export function setOpen(id: string, open: boolean): void {
  useTasks.setState(({ open: held }) => {
    const next = new Set(held);
    if (open) next.add(id);
    else next.delete(id);
    return { open: next };
  });
}

/** A click on a row, or Enter: the host selects the task, tells every page, and brings the panel up. */
export function selectTask(id: string | null): void {
  void request("taskSelect", { id }).catch(() => {});
}

loadTree();
request("taskSelected").then(
  ({ id }) => useTasks.setState({ selected: id }),
  () => {},
);
on("tasksChanged", loadTree);
on("taskSelected", ({ id }) => useTasks.setState({ selected: id }));
