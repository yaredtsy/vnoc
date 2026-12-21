// What the Tasks page keeps for the workspace, and what it asks the core (docs/29-tasks/screens/02 §5). Pure: the store reads and writes these, the tests read them.

import { readWidth } from "./panelWidth.ts";
import type { OrderFolds, TasksBacklogParams, TasksBoardParams, TasksListParams, TasksOrderParams, TasksOverviewParams, TasksPageState } from "@vnoc/shared/tasks.ts";

/** The columns that can be hidden: number, task and state stay (a narrow window keeps them). */
export const HIDEABLE = ["who", "size", "due", "kind", "changed"] as const;

export const DEFAULT_STATE: TasksPageState = { view: "overview", focus: null, group: "plan", show: "all", sort: null, hidden: [], open: [], code: "all", order: {}, board: "cards", panel: null };

/** What was kept, read defensively: a state written by a newer or older version, or by hand, never breaks the page. */
export function readKept(raw: unknown): TasksPageState {
  if (typeof raw !== "object" || raw === null) return { ...DEFAULT_STATE };
  const r = raw as Record<string, unknown>;
  const strings = (v: unknown): string[] => (Array.isArray(v) ? v.filter((x): x is string => typeof x === "string") : []);
  const sort = r.sort as { by?: unknown; desc?: unknown } | null | undefined;
  return {
    // the Overview is the first view; what was kept before is read as it
    view: r.view === "list" || r.view === "board" || r.view === "order" || r.view === "backlog" ? r.view : "overview",
    focus: typeof r.focus === "string" && r.focus !== "" ? r.focus : null,
    group: typeof r.group === "string" && r.group !== "" ? r.group : "plan",
    show: r.show === "leaves" ? "leaves" : "all",
    sort: sort && typeof sort.by === "string" ? { by: sort.by, desc: sort.desc === true } : null,
    hidden: strings(r.hidden).filter((c) => (HIDEABLE as readonly string[]).includes(c)),
    open: strings(r.open),
    code: r.code === "focus" || r.code === "node" ? r.code : "all",
    order: readFolds(r.order),
    board: r.board === "leaves" ? "leaves" : "cards",
    panel: readWidth(r.panel),
  };
}

/** The Order's lanes the page opened or folded, read defensively. */
function readFolds(raw: unknown): Record<string, OrderFolds> {
  if (typeof raw !== "object" || raw === null) return {};
  const out: Record<string, OrderFolds> = {};
  for (const [focus, value] of Object.entries(raw as Record<string, unknown>)) {
    if (typeof value !== "object" || value === null) continue;
    const v = value as Record<string, unknown>;
    const ids = (x: unknown): string[] => (Array.isArray(x) ? x.filter((i): i is string => typeof i === "string") : []);
    out[focus] = { all: v.all === "open" || v.all === "fold" ? v.all : null, open: ids(v.open), folded: ids(v.folded) };
  }
  return out;
}

/** Where the Order's folds are kept: for each focus (`""` is the project). */
export const foldsKey = (focus: string | null): string => focus ?? "";

/** The core's ask for what the page shows: the focus, the search, the group, the sort and the levels, and the node of the code it follows (`code ▾`). */
export function askOf(state: TasksPageState, search: string, node: string | null = null): TasksListParams {
  const ask: TasksListParams = { group: state.group, show: state.show };
  if (node !== null) ask.node = node;
  if (state.focus !== null) ask.focus = state.focus;
  if (search.trim() !== "") ask.search = search.trim();
  if (state.sort !== null) ask.sort = { by: state.sort.by as NonNullable<TasksListParams["sort"]>["by"], desc: state.sort.desc };
  return ask;
}

/** The core's ask for the Overview, the Order and the Backlog: only where the page is. */
export function askOverviewOf(state: TasksPageState): TasksOverviewParams & TasksOrderParams & TasksBacklogParams {
  return state.focus !== null ? { focus: state.focus } : {};
}

/** The core's ask for the Board: where the page is, and whether a card is a task one level under the focus or a leaf. */
export function askBoardOf(state: TasksPageState): TasksBoardParams {
  return { ...(state.focus !== null ? { focus: state.focus } : {}), show: state.board };
}

/** The core's ask for the Order: where the page is, the lanes it opened or folded by hand, and the leaf or the arrow whose chain it has brought to the front (never both). */
export function askOrderOf(state: TasksPageState, picked: { from: string; to: string } | null, chained: string | null): TasksOrderParams {
  const ask: TasksOrderParams = askOverviewOf(state);
  if (chained !== null) ask.leaf = chained;
  else if (picked !== null) ask.arrow = { from: picked.from, to: picked.to };
  // the lanes the page opened or folded by hand: what is in neither list is the core's to say
  const folds = state.order[foldsKey(state.focus)];
  if (folds) {
    if (folds.all !== null) ask.all = folds.all;
    if (folds.open.length > 0) ask.open = folds.open;
    if (folds.folded.length > 0) ask.folded = folds.folded;
  }
  return ask;
}
