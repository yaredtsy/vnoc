// The TASKS tree as the host gave it (the core's rows, in the core's order), which task is selected, and the window's focus: asked once when the page starts, then again whenever the core says the store moved
// (`tasksChanged`). *Your turn* is asked the same way, and once a minute (how long a row has waited moves). Nothing is sorted or counted here. Which rows are unfolded is the page's own (the core cannot know what you opened).

import { create } from "zustand";

import type { TaskButton, TaskDocChange, TaskPageRef, TasksTree, TasksTurn } from "@vnoc/shared/tasks.ts";
import { on, request } from "../../host.ts";
import { ON_PAGE } from "../../task/where.ts";

/** Which list the section shows: every task (`all`), only the tasks that touch the selected node (`node`, `screens/02` §8), or what waits for you (`turn`). */
export type Filter = "all" | "node" | "turn";

interface Held {
  /** null until the first answer */
  tree: TasksTree | null;
  /** *Your turn* as the core made it; null until the first answer */
  turn: TasksTurn | null;
  /** the focus `turn` was asked under */
  turnUnder: string | null;
  /** a task that was selected and whose row the tree has not shown yet */
  reveal: string | null;
  filter: Filter;
  /** the tree about a node, as the core made it: only the open tasks that touch the node it was asked for; null until it answers. `node` is what it was asked for */
  onTree: { node: string; tree: TasksTree } | null;
  /** the task the panel shows; the host holds it */
  selected: string | null;
  /** the window's one focus, the tree's and the Tasks page's; the host holds it. The tree's rows, *Your turn* and the node's list are those under it */
  focus: string | null;
  /** the rows that are unfolded */
  open: ReadonlySet<string>;
}

// the Tasks page uses this store for *Your turn* and the selection; it draws no tree, so it does not ask for one

export const useTasks = create<Held>(() => ({ tree: null, turn: null, turnUnder: null, reveal: null, filter: "all", onTree: null, selected: null, focus: null, open: new Set() }));

let asked = 0;
let askedTurn = 0;
let askedOn = 0;
/** the node the tree about a node was last asked for: asked again for it when the store moves */
let wantedOn: string | null = null;

/** What the focus adds to an ask: nothing with none. The Tasks page asks for no focus here: its *Your turn* in the head is all of it. */
const under = (): { focus?: string } => {
  const { focus } = useTasks.getState();
  return focus === null ? {} : { focus };
};

/** Asks the host for *Your turn* again; the newest ask is the one taken, and a failed ask keeps what is drawn. */
export function loadTurn(): void {
  const mine = ++askedTurn;
  const ask = under();
  request("tasksTurn", ask).then(
    (turn) => mine === askedTurn && useTasks.setState({ turn, turnUnder: ask.focus ?? null }),
    () => {},
  );
}

export const setFilter = (filter: Filter) => useTasks.setState({ filter });

/**
 * Asks the host for the tree about `node` (null: none is wanted, what was held is let go). Only the newest ask is taken; a failed ask keeps what is drawn. The core says which tasks touch it, how, in what order and which
 * parents stand above them.
 */
export function loadOnNode(node: string | null): void {
  wantedOn = node;
  const mine = ++askedOn;
  if (node === null) return void useTasks.setState({ onTree: null });
  request("tasks", { node, ...under() }).then(
    (tree) => mine === askedOn && useTasks.setState({ onTree: { node, tree } }),
    () => {},
  );
}

/** A button was clicked, on a row of *Your turn* or in a panel: the host asks what the button says to ask, sends the verb to the core and says what came back. */
export function doButton(id: string, button: TaskButton): void {
  void request("taskDo", { id, button }).catch(() => {});
}

/** `⊞` on the title of TASKS, and a double-click on a row: the Tasks page comes up (an editor tab), on the window's focus. */
export function openPage(): void {
  void request("tasksPageOpen", {}).catch(() => {});
}

/** `⌖`, `Enter` on a selected parent, a step of the focus bar, `←` and `✕`: moves the window's focus (null: all tasks). The host tells every page (`taskFocused`), and the tree is asked again there. */
export function setFocus(focus: string | null): void {
  void request("taskFocus", { set: focus }).catch(() => {});
}

/** `+` on a row: the host asks what the new task is, one question at a time, and the core adds it under this one. */
export function addTask(id: string): void {
  void request("taskAdd", { id }).catch(() => {});
}

/** A title, a description or the why of a read was edited in place (Enter keeps): the core edits it, by you. `touch`: the node of the read whose why it is. */
export function editTask(id: string, field: "title" | "description" | "why", text: string, touch?: string): void {
  void request("taskEdit", { id, field, text, ...(touch === undefined ? {} : { touch }) }).catch(() => {});
}

/** `✎` on one of a task's own documents: the file opens in an editor tab, saved through the core. */
export function editDoc(id: string, file: string): void {
  void request("taskEditDoc", { id, file }).catch(() => {});
}

/** **Open** on a page for people (`.html`): it opens in an editor tab of its own, in the sandboxed viewer. Which documents are pages is the core's. */
export function openTaskPage(ref: TaskPageRef): void {
  void request("taskOpenPage", ref).catch(() => {});
}

/** The viewer changed one of the task's own documents: marked `always` or not, put at a place, or taken away (the host asks first). The core says whether it may be, and the host says what came back. */
export function docDo(id: string, doc: string, change: TaskDocChange): void {
  void request("taskDoc", { id, doc, change }).catch(() => {});
}

/** `+ document`: asks a name, the core makes the file, and it opens in an editor tab. */
export function addDoc(id: string): void {
  void request("taskAddDoc", { id }).catch(() => {});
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
  const ask = under();
  request("tasks", ask).then(
    (tree) => {
      if (mine !== asked) return;
      useTasks.setState({ tree });
      // the focused task is not in the plan any more: the rows are the whole tree, and the window says so too
      if (tree.focus_gone !== null && tree.focus_gone === useTasks.getState().focus) setFocus(null);
    },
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

if (ON_PAGE) loadTurn();
else {
  // the focus first: the rows and *Your turn* are asked under it
  const start = () => (loadTree(), loadTurn());
  request("taskFocus", {}).then(({ focus }) => (useTasks.setState({ focus }), start()), start);
}
// how long a row has waited, and *quiet for 40 min*, move with the clock, and the store does not
setInterval(() => {
  if (!ON_PAGE) loadTree();
  loadTurn();
  if (wantedOn !== null) loadOnNode(wantedOn);
}, 60_000);
request("taskSelected").then(
  ({ id }) => useTasks.setState({ selected: id, ...(ON_PAGE ? {} : { reveal: id }) }),
  () => {},
);
on("tasksChanged", () => {
  if (!ON_PAGE) loadTree();
  loadTurn();
  if (wantedOn !== null) loadOnNode(wantedOn);
});
on("taskSelected", ({ id }) => useTasks.setState({ selected: id }));
on("taskRevealed", ({ id }) => {
  if (!ON_PAGE) useTasks.setState({ reveal: id });
});
on("taskFocused", ({ focus }) => {
  if (ON_PAGE) return;
  useTasks.setState({ focus });
  loadTree();
  loadTurn();
  if (wantedOn !== null) loadOnNode(wantedOn);
});
