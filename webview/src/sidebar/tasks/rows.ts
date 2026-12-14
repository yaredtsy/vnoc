// The TASKS tree's rows, as the page draws them (docs/29-tasks/build/05 TK22). The core gave every row, in order, with its parent and its depth (`TaskRow`); what is made here is only which of them
// are on screen (a row is, when everything above it is unfolded), and what a key does. Nothing is sorted, counted or named here.

import type { TaskRow } from "@vnoc/shared/tasks.ts";

/** The controls a row draws: `add` (the `+` on its hover) and `move` (*Move to…* in its menu, and the drag), as the core's `allows` says. A row the core allows nothing on draws none. */
export function controlsOf(row: Pick<TaskRow, "allows">): string[] {
  return [...(row.allows.add ? ["add"] : []), ...(row.allows.moves ? ["move"] : [])];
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

/** What a key does to the tree: the row that has the focus moves, a row folds or unfolds, or a row is selected. */
export type TaskKey = { type: "focus"; index: number } | { type: "open"; id: string } | { type: "shut"; id: string } | { type: "select"; id: string } | { type: "add"; id: string } | { type: "moveTo"; id: string } | null;

/**
 * `↑` `↓` move the focus (never past the first or the last row), `Home` and `End` go to the ends, `→` unfolds a folded row and goes into an unfolded one, `←` folds an unfolded row and goes to the parent of
 * a folded one, `Enter` and `Space` select, `+` adds a task under the row and `m` moves it (*Move to…*), each only where the row's `allows` has it. `rows` are the rows on screen, `index` the one that has the focus (-1: none yet).
 */
export function taskKey(key: string, index: number, rows: readonly TaskRow[], open: ReadonlySet<string>): TaskKey {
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
