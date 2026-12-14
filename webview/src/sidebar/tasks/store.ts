// The TASKS tree as the host gave it (the core's rows, in the core's order), and which task is selected: asked once when the page starts, then again whenever the core says the store moved
// (`tasksChanged`). *Your turn* is asked the same way, and once a minute (how long a row has waited moves). Nothing is sorted or counted here. Which rows are unfolded is the page's own (the core cannot know what you opened).

import { create } from "zustand";

import type { TaskButton, TasksTree, TasksTurn } from "@vnoc/shared/tasks.ts";
import { on, request } from "../../host.ts";
import { ON_PAGE } from "../../task/where.ts";

/** Which list the section shows: every unit (`all`), or what waits for you (`turn`). */
export type Filter = "all" | "turn";

interface Held {
  /** null until the first answer */
  tree: TasksTree | null;
  /** *Your turn* as the core made it; null until the first answer */
  turn: TasksTurn | null;
  filter: Filter;
  /** the task the panel shows; the host holds it */
  selected: string | null;
  /** the rows that are unfolded */
  open: ReadonlySet<string>;
}

// the Tasks page uses this store for *Your turn* and the selection; it draws no tree, so it does not ask for one

export const useTasks = create<Held>(() => ({ tree: null, turn: null, filter: "all", selected: null, open: new Set() }));

let asked = 0;
let askedTurn = 0;

/** Asks the host for *Your turn* again; the newest ask is the one taken, and a failed ask keeps what is drawn. */
export function loadTurn(): void {
  const mine = ++askedTurn;
  request("tasksTurn").then(
    (turn) => mine === askedTurn && useTasks.setState({ turn }),
    () => {},
  );
}

export const setFilter = (filter: Filter) => useTasks.setState({ filter });

/** A button was clicked, on a row of *Your turn* or in a panel: the host asks what the button says to ask, sends the verb to the core and says what came back. */
export function doButton(id: string, button: TaskButton): void {
  void request("taskDo", { id, button }).catch(() => {});
}

/** `⊞` on the title of TASKS, and `⌖` on a parent's row: the Tasks page comes up (an editor tab), focused on the task when one is given. */
export function openPage(focus?: string): void {
  void request("tasksPageOpen", focus === undefined ? {} : { focus }).catch(() => {});
}

/** `+` on a row: the host asks what the new task is, one question at a time, and the core adds it under this one. */
export function addTask(id: string): void {
  void request("taskAdd", { id }).catch(() => {});
}

/** A title or a touch's why was edited in place (Enter keeps): the core edits it, by you. `touch`: the node of the touch whose why it is. */
export function editTask(id: string, field: "title" | "why", text: string, touch?: string): void {
  void request("taskEdit", { id, field, text, ...(touch === undefined ? {} : { touch }) }).catch(() => {});
}

/** `✎ Edit plan`: the task's plan opens in an editor tab. */
export function editPlan(id: string): void {
  void request("taskEditPlan", { id }).catch(() => {});
}

/** `✎ Edit rules`: the task's own rules open in an editor tab, saved through the core. */
export function editRules(id: string): void {
  void request("taskEditRules", { id }).catch(() => {});
}

/** *As the agent reads it*: the brief the agent gets opens in a read-only editor tab. */
export function openBrief(id: string): void {
  void request("taskOpenBrief", { id }).catch(() => {});
}

/** A row was dropped on another: the core moves it, and says the numbers after, or why not. */
export function moveTask(id: string, place: "before" | "under" | "after", target: string): void {
  void request("taskMove", { id, [place]: target }).catch(() => {});
}

/** *Move to…* in a row's menu: the host asks where. */
export function moveTo(id: string): void {
  void request("taskMoveTo", { id }).catch(() => {});
}

/** *Restore a deleted plan…* in the TASKS menu: the host lists the trash and restores the entry picked. */
export function restoreTask(): void {
  void request("taskRestore").catch(() => {});
}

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

/** A click on a row, or Enter: the host selects the task, tells every page, and brings the panel up. On the Tasks page the click selects and nothing else comes up (`from: "page"`). */
export function selectTask(id: string | null): void {
  void request("taskSelect", ON_PAGE ? { id, from: "page" } : { id }).catch(() => {});
}

if (!ON_PAGE) loadTree();
loadTurn();
// how long a row has waited moves with the clock, and the store does not
setInterval(loadTurn, 60_000);
request("taskSelected").then(
  ({ id }) => useTasks.setState({ selected: id }),
  () => {},
);
on("tasksChanged", () => {
  if (!ON_PAGE) loadTree();
  loadTurn();
});
on("taskSelected", ({ id }) => useTasks.setState({ selected: id }));
