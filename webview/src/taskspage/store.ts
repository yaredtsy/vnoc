// The Tasks page's state (docs/29-tasks/screens/02 §5): what it keeps for the workspace (the focus, the group, the sort, the hidden columns, the rows unfolded), the search, and the core's List for the ask those make.
// Asked once when the page starts, and again whenever the core says the store moved (`tasksChanged`) or an ask changes. Nothing is sorted, grouped, searched or counted here: the core's answer is drawn.

import { create } from "zustand";

import type { TasksList, TasksPageState } from "@vnoc/shared/tasks.ts";
import { on, request } from "../host.ts";
import { DEFAULT_STATE, askOf, readKept } from "./state.ts";

interface Held {
  /** what is kept for the workspace */
  kept: TasksPageState;
  search: string;
  /** the core's List; null until it answers */
  list: TasksList | null;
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
}

export const usePage = create<Held>(() => ({ kept: { ...DEFAULT_STATE }, search: "", list: null, turnOpen: false, legendOpen: false, cursor: null, heldWidth: null, searchAsk: 0, problemsOpen: false, ready: false }));

let asked = 0;

/** Asks the core for the List of what is asked now. Only the newest ask is taken; a failed ask keeps what is drawn (the core is starting again, or stopped). */
export function loadList(): void {
  const { kept, search, ready } = usePage.getState();
  if (!ready) return;
  const mine = ++asked;
  request("tasksList", askOf(kept, search)).then(
    (list) => {
      if (mine !== asked) return;
      // the focus the page held is not in the plan any more: the list is at *All tasks*, and the page says so by going there
      if (list.focus_gone !== null && usePage.getState().kept.focus !== null) usePage.setState((s) => ({ kept: { ...s.kept, focus: null }, list }));
      else usePage.setState({ list });
      if (list.focus_gone !== null) keep();
    },
    () => {},
  );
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

export const setFocus = (focus: string | null) => (usePage.setState({ cursor: null }), change({ focus }));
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

export function setSearch(search: string): void {
  usePage.setState({ search });
  loadList();
}

export const setCursor = (cursor: string | null) => usePage.setState({ cursor });
export const setTurnOpen = (turnOpen: boolean) => usePage.setState({ turnOpen });
export const setLegend = (legendOpen: boolean) => usePage.setState({ legendOpen });
export const setProblemsOpen = (problemsOpen: boolean) => usePage.setState({ problemsOpen });
export const holdWidth = (heldWidth: number | null) => usePage.setState({ heldWidth });
export const askForSearch = () => usePage.setState((s) => ({ searchAsk: s.searchAsk + 1 }));

/** `Backspace` and `[←]`: one level up. The crumbs are the path from the top (the project's task first, the focus last). */
export function up(): void {
  const list = usePage.getState().list;
  if (!list || list.focus === null) return;
  const path = list.crumbs.filter((c) => !c.project);
  setFocus(path.length >= 2 ? path[path.length - 2].id : null);
}

/** The host told the page where to be (`⌖` on a row, `V-NOC: Open Tasks`, the status bar's item). */
function told(where: { focus?: string; turn?: boolean }): void {
  if (where.focus !== undefined) setFocus(where.focus);
  if (where.turn) setTurnOpen(true);
}

// start: what was kept, then what the host says this page was opened for (its own element), then the first ask
const root = document.getElementById("root");
request("tasksPageState", {}).then(
  (raw) => {
    usePage.setState({ kept: readKept(raw), ready: true });
    told({ ...(root?.dataset.focus ? { focus: root.dataset.focus } : {}), turn: root?.dataset.turn === "true" });
    loadList();
  },
  () => {
    usePage.setState({ ready: true });
    loadList();
  },
);
on("tasksChanged", loadList);
on("tasksPage", told);
