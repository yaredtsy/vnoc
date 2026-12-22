// The Tasks page's state (docs/29-tasks/screens/02 §5): what it keeps for the workspace (the focus, the group, the sort, the hidden columns, the rows unfolded), the search, and the core's List for the ask those make.
// Asked once when the page starts, and again whenever the core says the store moved (`tasksChanged`) or an ask changes. Nothing is sorted, grouped, searched or counted here: the core's answer is drawn.

import { create } from "zustand";

import type { TasksBacklog, TasksBoard, TasksFrame, TasksList, TasksOrder, TasksOverview, TasksPageState } from "@vnoc/shared/tasks.ts";
import { on, request } from "../host.ts";
import { useSession } from "../state/session.ts";
import { focusedNode, selectedNode } from "../task/codeNode.ts";
import { ON_PAGE } from "../task/where.ts";
import { DEFAULT_STATE, askBoardOf, askOf, askOrderOf, askOverviewOf, foldsKey, readKept } from "./state.ts";

interface Held {
  /** what is kept for the workspace */
  kept: TasksPageState;
  search: string;
  /** the core's List; null until it answers, and while the Overview is the view */
  list: TasksList | null;
  /** the core's Overview; null until it answers, and while another view shows */
  overview: TasksOverview | null;
  /** the core's Order; null until it answers, and while another view shows */
  order: TasksOrder | null;
  /** the core's Backlog; null until it answers, and while another view shows */
  backlog: TasksBacklog | null;
  /** the core's Board; null until it answers, and while another view shows */
  board: TasksBoard | null;
  /** *Your turn* drops over the List */
  turnOpen: boolean;
  legendOpen: boolean;
  /** the row the keys are on */
  cursor: string | null;
  /** the page's width as the suite holds it; null: its own */
  heldWidth: number | null;
  /** how many times the search box was asked for (`/`): the box takes the focus on each */
  searchAsk: number;
  /** the problems list is open */
  problemsOpen: boolean;
  /** the kept state has been read: the first ask waits for it */
  ready: boolean;
  /** the Order's arrow that was clicked: both its ends are ringed and its reason said */
  picked: { from: string; to: string } | null;
  /** the Order's leaf whose chain is in front: asked of the core (never together with `picked`) */
  chained: string | null;
  /** the Overview's box whose `?` card is open (TK33f): one at a time; null when none */
  help: string | null;
  /** the line *Plan it ▶* last copied */
  copied: string | null;
  /** the Board's card the pointer is on, or the suite holds as hovered: the cards it meets are lit (the core's `meets`) */
  hovered: string | null;
}

export const usePage = create<Held>(() => ({ kept: { ...DEFAULT_STATE }, search: "", list: null, overview: null, order: null, backlog: null, board: null, turnOpen: false, legendOpen: false, cursor: null, heldWidth: null, searchAsk: 0, problemsOpen: false, ready: false, picked: null, chained: null, help: null, copied: null, hovered: null }));

let asked = 0;

/** What every view says first, from the one that is showing (until its answer comes, from the one that was: the focus is the same): the head of the page is drawn from it. */
export const frameOf = (s: Pick<Held, "kept" | "list" | "overview" | "order" | "backlog" | "board">): TasksFrame | null => s[s.kept.view] ?? s.overview ?? s.list ?? s.order ?? s.backlog ?? s.board;

/** The answers of the views, all empty: a view that shows keeps its own, and the others are let go (they are asked again when they show). */
const NONE: Pick<Held, "list" | "overview" | "order" | "backlog" | "board"> = { list: null, overview: null, order: null, backlog: null, board: null };

/**
 * Asks the core for the view that is showing, for what is asked now (the Overview, the Order and the Backlog: the focus; the List: the focus, the search, the group, the sort). Only the newest ask is taken; a failed ask keeps
 * what is drawn (the core is starting again, or stopped). The answer of a view that is not showing is let go: it is asked again when that view is.
 */
export function loadList(): void {
  const { kept, search, ready, picked, chained } = usePage.getState();
  if (!ready) return;
  const mine = ++asked;
  // the focus the page held is not in the plan any more: the view is at *All tasks*, and the page says so by going there
  const gone = (frame: TasksFrame): boolean => frame.focus_gone !== null && usePage.getState().kept.focus !== null;
  const take = (patch: Partial<typeof NONE>, frame: TasksFrame): void => {
    if (mine !== asked) return;
    if (gone(frame)) {
      usePage.setState((s) => ({ ...NONE, ...patch, kept: { ...s.kept, focus: null } }));
      void request("taskFocus", { set: null }).catch(() => {});
    } else usePage.setState({ ...NONE, ...patch });
  };
  switch (kept.view) {
    case "overview":
      return void request("tasksOverview", askOverviewOf(kept)).then((overview) => take({ overview }, overview), () => {});
    case "order":
      return void request("tasksOrder", askOrderOf(kept, picked, chained)).then((order) => take({ order }, order), () => {});
    case "backlog":
      return void request("tasksBacklog", askOverviewOf(kept)).then((backlog) => take({ backlog }, backlog), () => {});
    case "board":
      return void request("tasksBoard", askBoardOf(kept)).then((board) => take({ board }, board), () => {});
    case "list":
      return void request("tasksList", askOf(kept, search, codeNode(kept.code))).then((list) => take({ list }, list), () => {});
  }
}

let keeping: ReturnType<typeof setTimeout> | undefined;

/** What the page keeps goes to the host (the workspace's own state, never the store's), a moment after the last change. */
function keep(): void {
  clearTimeout(keeping);
  keeping = setTimeout(() => void request("tasksPageState", { set: usePage.getState().kept }).catch(() => {}), 150);
}

/** Changes what is kept, keeps it, and asks again when the ask changed (`ask`). */
function change(patch: Partial<TasksPageState>, ask = true): void {
  usePage.setState((s) => ({ kept: { ...s.kept, ...patch } }));
  keep();
  if (ask) loadList();
}

/** The node of the code the page follows (`code ▾`): the canvas's focus, or the selected node; none for *All* and where the window has none (no focus is the whole project). */
export function codeNode(code: TasksPageState["code"]): string | null {
  const session = useSession.getState();
  return code === "focus" ? focusedNode(session) : code === "node" ? selectedNode(session) : null;
}

/** The `?` of an Overview box: opens its card, and closes it when it is the one open; another box's card closes (one at a time). `null` closes it. */
export const setHelp = (part: string | null) => usePage.setState((s) => ({ help: part === null || s.help === part ? null : part }));
export const setView = (view: TasksPageState["view"]) => (usePage.setState({ picked: null, chained: null, help: null, hovered: null }), change({ view }));
/** The Board's `cards · leaves`, kept for the workspace. */
export const setBoardShow = (board: "cards" | "leaves") => change({ board });
/** The pointer is on a card of the Board (or leaves it: `null`), or the suite holds one as hovered: the cards it meets light up. */
export const setHovered = (hovered: string | null) => usePage.setState({ hovered });
/** A click on an arrow of the Order, or on the page under it: both its ends are ringed, its words said, and the core is asked for the chain it is part of. */
export function pickArrow(picked: { from: string; to: string } | null): void {
  const s = usePage.getState();
  const same = picked !== null && s.picked !== null && s.picked.from === picked.from && s.picked.to === picked.to;
  if (same || (picked === null && s.picked === null && s.chained === null)) return;
  usePage.setState({ picked, chained: null });
  loadList();
}
/** A click on a leaf of the Order brings its chain to the front (asked of the core); the same leaf again, or `null` (empty space), puts all back. */
export function chainLeaf(id: string | null): void {
  const s = usePage.getState();
  const next = id === s.chained ? null : id;
  if (next === null && s.chained === null && s.picked === null) return;
  usePage.setState({ chained: next, picked: null });
  loadList();
}
/**
 * A click on a lane's ▸ ▾ in the Order: a lane that is open is folded by hand, one that is folded is opened by hand (`open` is what the core's answer says it is now). The page keeps the two lists for the workspace, for each
 * focus, and the core says the rest: which lane is open the first time, and the parts of a lane that opens.
 */
export function toggleLane(id: string, open: boolean): void {
  const { kept } = usePage.getState();
  const key = foldsKey(kept.focus);
  const now = kept.order[key] ?? { all: null, open: [], folded: [] };
  const without = (list: string[]) => list.filter((l) => l !== id);
  const next = open ? { ...now, open: without(now.open), folded: [...without(now.folded), id] } : { ...now, open: [...without(now.open), id], folded: without(now.folded) };
  usePage.setState({ picked: null });
  change({ order: { ...kept.order, [key]: next } });
}
/** *open all* and *fold all* in the Order's head: every lane at every level, and what was chosen by hand before is let go. */
export function setAllLanes(all: "open" | "fold"): void {
  const { kept } = usePage.getState();
  usePage.setState({ picked: null });
  change({ order: { ...kept.order, [foldsKey(kept.focus)]: { all, open: [], folded: [] } } });
}
export const setCopied = (copied: string | null) => usePage.setState({ copied });
/** `code ▾`: which code the views follow. Only the List follows it, so choosing one while the Overview shows goes to the List (as typing in the search does). */
export const setCode = (code: TasksPageState["code"]) => change(code !== "all" && usePage.getState().kept.view === "overview" ? { code, view: "list" } : { code });
/** *n drafts, not planned yet*: where the core says they are, `to`: the Backlog for ideas, the List grouped by state for a draft part of a task. */
export const showDrafts = (to: "backlog" | "list") => change(to === "backlog" ? { view: "backlog" } : { view: "list", group: "state" });
/** The focus is the window's, the TASKS tree's too: the page moves at once, and tells the host, which tells the tree. */
export function setFocus(focus: string | null): void {
  focusOn(focus);
  void request("taskFocus", { set: focus }).catch(() => {});
}

/** The page is at `focus`: what was picked, chained, hovered and helped belonged to the place it left. */
function focusOn(focus: string | null): void {
  usePage.setState({ cursor: null, picked: null, chained: null, help: null, hovered: null });
  change({ focus });
}
export const setGroup = (group: string) => change({ group });
export const setShow = (show: "all" | "leaves") => change({ show });
export const setSort = (sort: { by: string; desc: boolean } | null) => change({ sort });
export const setHidden = (hidden: string[]) => change({ hidden }, false);

export function toggleColumn(key: string): void {
  const { hidden } = usePage.getState().kept;
  setHidden(hidden.includes(key) ? hidden.filter((h) => h !== key) : [...hidden, key]);
}

export function setOpen(id: string, open: boolean): void {
  const now = new Set(usePage.getState().kept.open);
  if (open) now.add(id);
  else now.delete(id);
  change({ open: [...now] }, false);
}

/** The search is the List's: typing in it while the Overview shows goes there, and it keeps the focus. */
export function setSearch(search: string): void {
  usePage.setState({ search });
  if (search.trim() !== "" && usePage.getState().kept.view === "overview") return setView("list");
  loadList();
}

export const setCursor = (cursor: string | null) => usePage.setState({ cursor });
export const setTurnOpen = (turnOpen: boolean) => usePage.setState({ turnOpen });
export const setLegend = (legendOpen: boolean) => usePage.setState({ legendOpen });
export const setProblemsOpen = (problemsOpen: boolean) => usePage.setState({ problemsOpen });
/** The panel beside the views was dragged to this width (px), kept for the window. */
export const setPanelWidth = (panel: number | null) => change({ panel }, false);
export const holdWidth = (heldWidth: number | null) => usePage.setState({ heldWidth });
export const askForSearch = () => usePage.setState((s) => ({ searchAsk: s.searchAsk + 1 }));

/** `Backspace` and `[←]`: one level up. The crumbs are the path from the top (the project's task first, the focus last). */
export function up(): void {
  const frame = frameOf(usePage.getState());
  if (!frame || frame.focus === null) return;
  const path = frame.crumbs.filter((c) => !c.project);
  setFocus(path.length >= 2 ? path[path.length - 2].id : null);
}

/** The host told the page to open *Your turn* (the status bar's item). */
function told(where: { turn?: boolean }): void {
  if (where.turn) setTurnOpen(true);
}

/**
 * Start: what was kept, then what the host says this page was opened for (its own element), then the first ask; then what the window says moved. **Only on the Tasks page**: every webview of the bundle
 * loads this file, and a hidden copy that heard the focus move would keep its own old state over the page's.
 */
function start(): void {
  const root = document.getElementById("root");
  request("tasksPageState", {}).then(
    (raw) => {
      usePage.setState({ kept: readKept(raw), ready: true });
      told({ turn: root?.dataset.turn === "true" });
      loadList();
    },
    () => {
      usePage.setState({ ready: true });
      loadList();
    },
  );
  on("tasksChanged", loadList);
  // the tree, or a command, moved the window's focus
  on("taskFocused", ({ focus }) => {
    if (usePage.getState().ready && focus !== usePage.getState().kept.focus) focusOn(focus);
  });
  // the code the page follows moves with the window: the selection, the canvas's focus
  useSession.subscribe((now, before) => {
    const { code } = usePage.getState().kept;
    if (code === "all") return;
    const [a, b] = code === "focus" ? [focusedNode(now), focusedNode(before)] : [selectedNode(now), selectedNode(before)];
    if (a !== b) loadList();
  });
  on("tasksPage", told);
}

if (ON_PAGE) start();
