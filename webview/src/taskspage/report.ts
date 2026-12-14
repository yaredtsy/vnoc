// What the page tells the host's test suite of what it drew (the note `tasksPageDrawn`): the words of the screen, as they were drawn. Pure: it reads the state and the rows drawn.

import type { Notes } from "@vnoc/shared/messages.ts";
import type { TaskListRow, TasksList, TasksPageState } from "@vnoc/shared/tasks.ts";
import { shownColumns } from "./columns.ts";
import { dueLook } from "./due.ts";
import type { Item } from "./items.ts";

export type Drawn = Extract<Notes, { type: "tasksPageDrawn" }>;

export interface Seen {
  kept: TasksPageState;
  search: string;
  list: TasksList | null;
  items: readonly Item[];
  /** the rows of `items` that were drawn (the others are off screen) */
  drawn: readonly TaskListRow[];
  turnOpen: boolean;
  turnCount: number | null;
  selected: string | null;
  panel: string | null;
  panelHead: string | null;
  panelBlocks: { name: string; count: number | null }[];
  open: ReadonlySet<string>;
  narrow: boolean;
  legend: boolean;
}

/** The head's words: the project's name (the core's), then each task above the focus and the focus. */
export function crumbWords(list: TasksList): string[] {
  return [list.project, ...list.crumbs.filter((c) => !c.project).map((c) => c.text)];
}

export function drawnOf(seen: Seen): Drawn {
  const { list, kept } = seen;
  const rowWords = (r: TaskListRow) => ({
    id: r.id,
    number: r.number,
    line: r.node !== null ? r.node.name : r.line,
    state: r.state,
    size: r.size.text,
    due: r.due !== null ? dueLook(r.due).text : null,
    kind: r.unit_kind !== null ? [r.unit_kind, ...r.labels.map((l) => `${l.key}=${l.value}`)].join(" · ") : r.labels.length > 0 ? r.labels.map((l) => `${l.key}=${l.value}`).join(" · ") : null,
    changed: r.changed?.words ?? null,
    depth: r.depth,
    open: r.has_children ? seen.open.has(r.id) : null,
    selected: r.id === seen.selected,
    matched: r.matched,
  });
  return {
    type: "tasksPageDrawn",
    focus: list?.focus ?? null,
    crumbs: list ? crumbWords(list) : [],
    back: list !== null && list.focus !== null,
    summary: list?.summary ?? "",
    group: list?.group ?? kept.group,
    show: list?.show ?? kept.show,
    sort: list?.sort ?? null,
    search: seen.search,
    found: list?.found ?? null,
    total: list?.total ?? 0,
    columns: shownColumns(kept.hidden).map((c) => c.label),
    hidden: kept.hidden,
    turnOpen: seen.turnOpen,
    turnCount: seen.turnCount,
    selected: seen.selected,
    panel: seen.panel,
    message: list === null ? null : list.store ? (list.message ?? null) : (list.message ?? null),
    hint: list?.plan_hint ?? null,
    problems: list?.problems_line ?? null,
    groups: seen.items.flatMap((i) => (i.kind === "head" ? [{ title: i.title, count: i.count }] : [])),
    rowsTotal: seen.items.filter((i) => i.kind === "row").length,
    rowsDrawn: seen.drawn.length,
    rows: seen.drawn.map(rowWords),
    narrow: seen.narrow,
    legend: seen.legend,
    panelHead: seen.panelHead,
    panelBlocks: seen.panelBlocks,
  };
}
