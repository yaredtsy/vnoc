// What the page tells the host's test suite of what it drew (the note `tasksPageDrawn`): the words of the screen, as they were drawn. Pure: it reads the state and the rows drawn.

import type { Notes } from "@vnoc/shared/messages.ts";
import type { BacklogDrawn, BoardDrawn, OrderDrawn, OverviewDrawn, TaskListRow, TasksFrame, TasksList, TasksPageState } from "@vnoc/shared/tasks.ts";
import { shownColumns } from "./columns.ts";
import { dueLook } from "./due.ts";
import type { Item } from "./items.ts";

export type Drawn = Extract<Notes, { type: "tasksPageDrawn" }>;

export interface Seen {
  kept: TasksPageState;
  search: string;
  list: TasksList | null;
  /** what every view says first, from the view that is showing */
  frame: TasksFrame | null;
  /** the Overview as the page drew it: null while it is not showing */
  overview: OverviewDrawn | null;
  /** the Order as the page drew it: null while it is not showing */
  order: OrderDrawn | null;
  /** the Backlog as the page drew it: null while it is not showing */
  backlog: BacklogDrawn | null;
  /** the Board as the page drew it: null while it is not showing */
  board: BoardDrawn | null;
  items: readonly Item[];
  /** the rows of `items` that were drawn (the others are off screen) */
  drawn: readonly TaskListRow[];
  turnOpen: boolean;
  turnCount: number | null;
  selected: string | null;
  panel: string | null;
  panelHead: string | null;
  panelWidth: number | null;
  panelViewer: Drawn["panelViewer"];
  panelBlocks: { name: string; count: number | null; waits?: { mode: string; items: { number: string | null; group: boolean; open: boolean; depth: number; words: string | null }[] } | null }[];
  open: ReadonlySet<string>;
  narrow: boolean;
  legend: boolean;
}

/** The head's words: the project's name (the core's), then each task above the focus and the focus. */
export function crumbWords(frame: TasksFrame): string[] {
  return [frame.project, ...frame.crumbs.filter((c) => !c.project).map((c) => c.text)];
}

/** The names of the head that carry the dim count of a parent outside its limit of children: the project's, and each task above the focus and the focus. */
export function headChildren(frame: TasksFrame): { name: string; count: number; words: string }[] {
  const out: { name: string; count: number; words: string }[] = [];
  if (frame.project_children) out.push({ name: frame.project, count: frame.project_children.count, words: frame.project_children.words });
  for (const c of frame.crumbs) if (!c.project && c.children) out.push({ name: c.text, count: c.children.count, words: c.children.words });
  return out;
}

export function drawnOf(seen: Seen): Drawn {
  const { list, kept, frame } = seen;
  const rowWords = (r: TaskListRow) => ({
    id: r.id,
    number: r.number,
    line: r.node !== null ? r.node.name : r.line,
    state: r.state,
    size: r.size.text,
    due: r.due !== null ? dueLook(r.due).text : null,
    kind: r.task_kind !== null ? [r.task_kind, ...r.labels.map((l) => `${l.key}=${l.value}`)].join(" · ") : r.labels.length > 0 ? r.labels.map((l) => `${l.key}=${l.value}`).join(" · ") : null,
    changed: r.changed?.words ?? null,
    depth: r.depth,
    open: r.has_children ? seen.open.has(r.id) : null,
    selected: r.id === seen.selected,
    matched: r.matched,
    touch: r.touch?.words ?? null,
    children: r.children ? { count: r.children.count, words: r.children.words } : null,
  });
  return {
    type: "tasksPageDrawn",
    view: kept.view,
    overview: seen.overview,
    order: seen.order,
    backlog: seen.backlog,
    board: seen.board,
    focus: frame?.focus ?? null,
    code: kept.code,
    on: list?.on?.words ?? null,
    crumbs: frame ? crumbWords(frame) : [],
    back: frame !== null && frame.focus !== null,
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
    message: frame?.message ?? null,
    hint: frame?.plan_hint ?? null,
    problems: frame?.problems_line ?? null,
    groups: seen.items.flatMap((i) => (i.kind === "head" ? [{ title: i.title, count: i.count }] : [])),
    rowsTotal: seen.items.filter((i) => i.kind === "row").length,
    rowsDrawn: seen.drawn.length,
    rows: seen.drawn.map(rowWords),
    headChildren: frame ? headChildren(frame) : [],
    narrow: seen.narrow,
    legend: seen.legend,
    panelHead: seen.panelHead,
    panelWidth: seen.panelWidth,
    panelViewer: seen.panelViewer,
    panelBlocks: seen.panelBlocks,
  };
}
