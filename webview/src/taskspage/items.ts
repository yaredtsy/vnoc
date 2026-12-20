// What the List draws, from the core's answer: group heads and rows in one list, and which of them are on screen. The core made every row, count and head (P1); here is only which rows are shown
// (a row is shown when everything above it is unfolded, and a search shows what it found whole) and where a key goes.

import type { TaskListRow, TasksList } from "@vnoc/shared/tasks.ts";

export type Item = { kind: "head"; key: string; title: string; count: number } | { kind: "row"; row: TaskListRow };

/** The rows of a tree the folds leave on screen. `open`: the ids that are unfolded. A parent folds the rows deeper than itself that follow it. */
export function foldRows(rows: readonly TaskListRow[], open: ReadonlySet<string>): TaskListRow[] {
  const shown: TaskListRow[] = [];
  let hiddenBelow: number | null = null;
  for (const row of rows) {
    if (hiddenBelow !== null && row.depth > hiddenBelow) continue;
    hiddenBelow = null;
    shown.push(row);
    if (row.has_children && !open.has(row.id)) hiddenBelow = row.depth;
  }
  return shown;
}

/**
 * What is drawn, top to bottom. At *the plan* with every level it is one tree, folded (tasks at first); with a search it is everything the core kept, unfolded (it found those rows, and their parents are the way to them).
 * Any other grouping is a head for each group and its rows, flat.
 */
export function itemsOf(list: TasksList, open: ReadonlySet<string>, searching: boolean): Item[] {
  const tree = list.group === "plan" && list.show === "all";
  if (tree) {
    const rows = list.groups.flatMap((g) => g.rows);
    return (searching ? rows : foldRows(rows, open)).map((row) => ({ kind: "row", row }));
  }
  return list.groups.flatMap((g) => [...(g.title === "" ? [] : [{ kind: "head" as const, key: g.key, title: g.title, count: g.count }]), ...g.rows.map((row) => ({ kind: "row" as const, row }))]);
}

/** Whether a list is drawn as a tree (rows fold and unfold). */
export const isTree = (list: TasksList): boolean => list.group === "plan" && list.show === "all";

/** The rows among the items, in order: what a key moves over. */
export const rowsOf = (items: readonly Item[]): TaskListRow[] => items.flatMap((i) => (i.kind === "row" ? [i.row] : []));

/** What a key does on the page. */
export type PageKey =
  | { type: "focusRow"; id: string }
  | { type: "open"; id: string }
  | { type: "shut"; id: string }
  | { type: "select"; id: string }
  | { type: "zoom"; id: string }
  | { type: "up" }
  | { type: "search" }
  | { type: "turn" }
  | { type: "legend" }
  | { type: "escape" }
  | { type: "view"; view: "overview" | "list" | "board" | "order" | "backlog" }
  | null;

/**
 * `↑` `↓` `Home` `End` move over the rows (never past the first or last); `→` unfolds a folded parent and goes into an unfolded one, `←` folds an unfolded one and goes to the parent of a folded one (a tree only);
 * `Enter` selects the row, and on a row that is selected already, focuses there when it is a parent; `Backspace` goes one level up; `/` searches; `Y` opens *Your turn*; `?` the legend; `Esc` closes what is open;
 * `1` to `5` are the views, in the order of the bar: the Overview, the List, the Board, the Order, the Backlog.
 * `rows` are the rows on screen, `at` the one the keys are on (-1: none), `selected` the one that is selected.
 */
export function pageKey(key: string, rows: readonly TaskListRow[], at: number, selected: string | null, open: ReadonlySet<string>, tree: boolean): PageKey {
  const row = rows[at];
  switch (key) {
    case "ArrowDown":
      return rows.length === 0 ? null : { type: "focusRow", id: rows[Math.min(rows.length - 1, at + 1)].id };
    case "ArrowUp":
      return rows.length === 0 ? null : { type: "focusRow", id: rows[Math.max(0, at <= 0 ? 0 : at - 1)].id };
    case "Home":
      return rows.length === 0 ? null : { type: "focusRow", id: rows[0].id };
    case "End":
      return rows.length === 0 ? null : { type: "focusRow", id: rows[rows.length - 1].id };
    case "ArrowRight":
      if (!tree || !row?.has_children) return null;
      return open.has(row.id) ? (rows[at + 1] ? { type: "focusRow", id: rows[at + 1].id } : null) : { type: "open", id: row.id };
    case "ArrowLeft": {
      if (!tree || !row) return null;
      if (row.has_children && open.has(row.id)) return { type: "shut", id: row.id };
      return row.parent !== null && rows.some((r) => r.id === row.parent) ? { type: "focusRow", id: row.parent } : null;
    }
    case "Enter":
      if (!row) return null;
      return row.id === selected && row.has_children ? { type: "zoom", id: row.id } : { type: "select", id: row.id };
    case " ":
      return row ? { type: "select", id: row.id } : null;
    case "1":
      return { type: "view", view: "overview" };
    case "2":
      return { type: "view", view: "list" };
    case "3":
      return { type: "view", view: "board" };
    case "4":
      return { type: "view", view: "order" };
    case "5":
      return { type: "view", view: "backlog" };
    case "Backspace":
      return { type: "up" };
    case "/":
      return { type: "search" };
    case "y":
    case "Y":
      return { type: "turn" };
    case "?":
      return { type: "legend" };
    case "Escape":
      return { type: "escape" };
    default:
      return null;
  }
}
