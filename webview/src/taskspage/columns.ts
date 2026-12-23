// The List's columns (docs/29-tasks/screens/02 §5.2): number · task · state · who has it or what it waits for · size · due · kind and labels · changed. A head sorts by its column; a column can be hidden.

export interface Column {
  /** what the core's `sort.by` calls it, and what `hidden` keeps */
  key: "number" | "task" | "state" | "who" | "size" | "due" | "kind" | "changed";
  label: string;
  /** the grid's width for it */
  width: string;
  /** may be hidden: the three that name a row stay */
  hideable: boolean;
  /** the least room it needs, in px */
  min: number;
}

export const COLUMNS: readonly Column[] = [
  { key: "number", min: 56, label: "#", width: "56px", hideable: false },
  { key: "task", min: 180, label: "Task", width: "minmax(180px, 1fr)", hideable: false },
  { key: "state", min: 104, label: "State", width: "104px", hideable: false },
  // wide enough for `claude-B · quiet 42 min` whole; no wider, so that *Changed* still has room beside an open panel at 1600 px
  { key: "who", min: 128, label: "Who / waits for", width: "minmax(128px, 170px)", hideable: true },
  { key: "size", min: 100, label: "Size", width: "minmax(100px, 150px)", hideable: true },
  { key: "due", min: 80, label: "Due", width: "minmax(80px, 130px)", hideable: true },
  { key: "kind", min: 80, label: "Kind", width: "minmax(80px, 140px)", hideable: true },
  { key: "changed", min: 76, label: "Changed", width: "76px", hideable: true },
];

/** The columns that are drawn, in order. */
export function shownColumns(hidden: readonly string[]): Column[] {
  return COLUMNS.filter((c) => !c.hideable || !hidden.includes(c.key));
}

/** `grid-template-columns` of the drawn columns. */
export function templateOf(hidden: readonly string[]): string {
  return shownColumns(hidden)
    .map((c) => c.width)
    .join(" ");
}

/** What goes first when the page has no room for every column: the last ones, one at a time. The three that name a row stay (screens/02 §5.2: a narrow window keeps number, task and state). */
const GIVEN_UP: readonly string[] = ["changed", "kind", "due", "size", "who"];
/** The room a row takes besides its columns: the gaps between them, and its padding. */
const GAP = 8;
const PADDING = 14;

/** The columns hidden for a list `width` px wide: the ones the person hid, and then, in order, as many of the last as it takes for the rest to fit. Pure. */
export function fitHidden(hidden: readonly string[], width: number | null): string[] {
  if (width === null) return [...hidden];
  const now = [...hidden];
  const need = () => shownColumns(now).reduce((sum, c) => sum + c.min + GAP, PADDING);
  for (const key of GIVEN_UP) {
    if (need() <= width) break;
    if (!now.includes(key)) now.push(key);
  }
  return now;
}

/** A click on a head: the column ascending, then descending, then the plan's own order again. */
export function nextSort(current: { by: string; desc: boolean } | null, by: string): { by: string; desc: boolean } | null {
  if (current === null || current.by !== by) return { by, desc: false };
  return current.desc ? null : { by, desc: true };
}

/** What a head says of the sort: `▲`, `▼`, or nothing. */
export function arrowOf(current: { by: string; desc: boolean } | null, by: string): "" | "▲" | "▼" {
  if (current === null || current.by !== by) return "";
  return current.desc ? "▼" : "▲";
}
