// The TASKS tree's rows, as the page draws them (docs/29-tasks/build/05 TK22). The core gave every row, in order, with its parent and its depth (`TaskRow`); what is made here is only which of them
// are on screen (a row is, when everything above it is unfolded), and what a key does. Nothing is sorted, counted or named here.

import type { TaskChildCount, TaskCrumb, TaskRow, TasksTree } from "@vnoc/shared/tasks.ts";

/** The controls a row draws: `add` (the `+` on its hover) and `move` (*Move to…* in its menu, and the drag), as the core's `allows` says. A row the core allows nothing on draws none. */
export function controlsOf(row: Pick<TaskRow, "allows">): string[] {
  return [...(row.allows.add ? ["add"] : []), ...(row.allows.moves ? ["move"] : [])];
}

/** One step of the focus bar's path: what it says, and the task a click on it focuses (null: all of them). `depth` is its place, 0 the project. */
export interface FocusStep {
  id: string;
  label: string;
  depth: number;
  to: string | null;
  children?: TaskChildCount;
}

/** The focus bar's path: the project's name, the way back to all tasks, then each of the core's crumbs under it. The words are the core's. */
export function focusSteps(project: string, crumbs: readonly TaskCrumb[]): FocusStep[] {
  return [{ id: "all", label: project, depth: 0, to: null }, ...crumbs.filter((c) => !c.project).map((c, i) => ({ id: c.id, label: c.text, depth: i + 1, to: c.id, children: c.children }))];
}

/** The rows on screen: every row whose parents are all unfolded. `open` is the ids of the rows that are unfolded; the rows are in the core's order, each before what is under it. */
export function visibleRows(rows: readonly TaskRow[], open: ReadonlySet<string>): TaskRow[] {
  const shown: TaskRow[] = [];
  // the depth of the folded row whose children are being skipped; null while rows are shown
  let hiddenBelow: number | null = null;
  for (const row of rows) {
    if (hiddenBelow !== null && row.depth > hiddenBelow) continue;
    hiddenBelow = null;
    shown.push(row);
    if (row.has_children && !open.has(row.id)) hiddenBelow = row.depth;
  }
  return shown;
}

/** The rows of an answer about a node, all unfolded (each task is shown with its parents above it, so its place is clear) but the ones `shut`: the set `visibleRows` takes as `open`. */
export function unfolded(rows: readonly TaskRow[], shut: ReadonlySet<string>): Set<string> {
  return new Set(rows.filter((r) => r.has_children && !shut.has(r.id)).map((r) => r.id));
}

/** The ids of the rows above the row of `id`, from the top, by the core's `parent`; null when no row is `id`. */
export function rowsAbove(rows: readonly TaskRow[], id: string): string[] | null {
  const byId = new Map(rows.map((r) => [r.id, r]));
  let row = byId.get(id);
  if (row === undefined) return null;
  const above: string[] = [];
  while (row !== undefined && row.parent !== null) {
    row = byId.get(row.parent);
    if (row !== undefined) above.unshift(row.id);
  }
  return above;
}

/** What the tree does to show a task that was selected: `wait` for the rows of the window's focus, go to `all` when the list on screen does not hold it, unfold what is `above` it, or nothing (`none`: no list has a row for it). */
export type Reveal = { type: "wait" } | { type: "all" } | { type: "show"; above: string[] } | { type: "none" };

/**
 * **One selection, shown in the tree** (build/06 LOOK1). `whole` is the tree of all tasks under its own focus; `turn` the ids of *Your turn* and the focus it was asked under; `about` the tree about `node`, the selected
 * node. A task with no row in `whole` has none anywhere: it was dropped, it is gone, or it is the focused task itself, which the focus bar names.
 */
export function revealOf(id: string, focus: string | null, filter: "all" | "node" | "turn", whole: TasksTree | null, turn: { ids: readonly string[]; under: string | null } | null, node: string | null, about: TasksTree | null): Reveal {
  if (whole === null || whole.focus !== focus) return { type: "wait" };
  const above = rowsAbove(whole.rows, id);
  if (above === null) return { type: "none" };
  if (filter === "all") return { type: "show", above };
  if (filter === "turn") {
    if (turn === null || turn.under !== focus) return { type: "wait" };
    return turn.ids.includes(id) ? { type: "show", above: [] } : { type: "all" };
  }
  if (node === null) return { type: "all" };
  if (about === null || about.focus !== focus) return { type: "wait" };
  const inAbout = rowsAbove(about.rows, id);
  return inAbout === null ? { type: "all" } : { type: "show", above: inAbout };
}

/** What a key does to the tree: the cursor moves, a row folds or unfolds, a row is selected, or the window is focused on a parent (`zoom`). */
export type TaskKey = { type: "focus"; index: number } | { type: "open"; id: string } | { type: "shut"; id: string } | { type: "select"; id: string } | { type: "zoom"; id: string } | { type: "add"; id: string } | { type: "moveTo"; id: string } | null;

/**
 * `↑` `↓` move the focus (never past the first or the last row), `Home` and `End` go to the ends, `→` unfolds a folded row and goes into an unfolded one, `←` folds an unfolded row and goes to the parent of
 * a folded one, `Enter` and `Space` select, `Enter` on the selected parent focuses on it (as on the Tasks page: it selects, then focuses), `+` adds a task under the row and `m` moves it (*Move to…*), each only where the row's `allows` has it. `rows` are the rows on screen, `index` the one that has the cursor (-1: none yet), `selected` the selected task.
 */
export function taskKey(key: string, index: number, rows: readonly TaskRow[], open: ReadonlySet<string>, selected: string | null = null): TaskKey {
  if (rows.length === 0) return null;
  const row = rows[index];
  switch (key) {
    case "ArrowDown":
      return { type: "focus", index: Math.min(rows.length - 1, index + 1) };
    case "ArrowUp":
      return { type: "focus", index: Math.max(0, index <= 0 ? 0 : index - 1) };
    case "Home":
      return { type: "focus", index: 0 };
    case "End":
      return { type: "focus", index: rows.length - 1 };
    case "ArrowRight":
      if (!row || !row.has_children) return null;
      return open.has(row.id) ? { type: "focus", index: index + 1 } : { type: "open", id: row.id };
    case "ArrowLeft": {
      if (!row) return null;
      if (row.has_children && open.has(row.id)) return { type: "shut", id: row.id };
      const parent = rows.findIndex((r) => r.id === row.parent);
      return parent >= 0 ? { type: "focus", index: parent } : null;
    }
    case "Enter":
      if (!row) return null;
      return row.id === selected && row.has_children ? { type: "zoom", id: row.id } : { type: "select", id: row.id };
    case " ":
      return row ? { type: "select", id: row.id } : null;
    case "+":
      return row?.allows.add ? { type: "add", id: row.id } : null;
    case "m":
      return row?.allows.moves ? { type: "moveTo", id: row.id } : null;
    default:
      return null;
  }
}
