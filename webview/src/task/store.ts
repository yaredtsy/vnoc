// The panel's task, as the host holds it, and the core's panel of it (`vnoc/task`): the host says which task is selected (a click on a row of the TASKS tree) and the page asks for its panel, asked again
// whenever the core says the store moved (`tasksChanged`). Nothing is worked out here: what the panel draws is the core's answer.

import { create } from "zustand";

import type { TaskAnswer } from "@vnoc/shared/tasks.ts";
import { on, request } from "../host.ts";
import { ON_PAGE } from "./where.ts";

export type Tab = "brief" | "log";

interface Held {
  /** the field being edited in place: `title`, `description`, or `why:<node>` for the why of a read; null: none */
  editing: string | null;
  /** the selected task: null closes the panel */
  selected: string | null;
  /** the core's panel of `selected`; null until it answers */
  answer: TaskAnswer | null;
  tab: Tab;
  /** the handover words were copied a moment ago */
  copied: boolean;
  /** this surface's own ✕ closed its panel for this task (the selection is the window's, and stays): the other panel is not affected */
  dismissed: string | null;
  /** the rules (by their place in the core's list) whose other lines were opened by a click */
  rulesOpen: number[];
  /** how *waits for* and *waited for by* are drawn: grouped by where the tasks are, or in a line. One choice for both blocks, kept for the workspace */
  waitsMode: "tree" | "flat";
  /** the groups of the two blocks that are opened, as `<block>:<task id>`; a task's own panel, forgotten with it */
  waitsOpen: string[];
  /** the document the viewer shows, by its key (`panel/viewer.ts`); none: the first. A task's own panel, forgotten with it */
  docChosen: string | null;
}

export const useTaskPanel = create<Held>(() => ({ editing: null, selected: null, answer: null, tab: "brief", copied: false, dismissed: null, rulesOpen: [], waitsMode: "tree", waitsOpen: [], docChosen: null }));

/** The viewer shows this document (`panel/viewer.ts`: `docKey`). */
export const chooseDoc = (key: string | null) => useTaskPanel.setState({ docChosen: key });

/** A rule of several lines: its first is drawn, and a click draws the rest (or takes them away again). */
export const toggleRule = (index: number) => useTaskPanel.setState((s) => ({ rulesOpen: s.rulesOpen.includes(index) ? s.rulesOpen.filter((i) => i !== index) : [...s.rulesOpen, index] }));

/** *tree · flat* at the head of the waits blocks: both blocks change, and the choice is kept for the workspace (the dock's panel and the page's read the same). */
export function setWaitsMode(waitsMode: "tree" | "flat"): void {
  useTaskPanel.setState({ waitsMode });
  void request("taskPanelState", { set: { waits: waitsMode } }).catch(() => {});
}

/** A group of the waits opens, or closes: its children are drawn one level down, and nothing under a folded group is. */
export const toggleWait = (key: string) => useTaskPanel.setState((s) => ({ waitsOpen: s.waitsOpen.includes(key) ? s.waitsOpen.filter((k) => k !== key) : [...s.waitsOpen, key] }));

/** A field of the panel opens in a box (the pencil beside it), or closes (Enter kept it, Escape cancelled). */
export const setEditing = (editing: string | null) => useTaskPanel.setState({ editing });

let asked = 0;

/** Asks for the selected task's panel. Only the newest ask is taken, and only for the task that is still selected: a slow answer to an older one is dropped. A failed ask keeps what is drawn. */
export function loadPanel(): void {
  const id = useTaskPanel.getState().selected;
  const mine = ++asked;
  if (id === null) return void useTaskPanel.setState({ answer: null });
  request("task", { id }).then(
    (answer) => mine === asked && useTaskPanel.getState().selected === id && useTaskPanel.setState({ answer }),
    () => {},
  );
}

/** The ✕ of a panel, in the dock or on the Tasks page: it closes there only, and the task stays selected for every other surface (screens/02 §3: each closes on its own ✕). */
export const dismissPanel = () => useTaskPanel.setState((s) => ({ dismissed: s.selected }));

/** A click on the row of the task whose panel was closed on the page: it opens again. */
export const reopenPanel = () => useTaskPanel.setState({ dismissed: null });

/** A row of a parent's panel: its task is the selected one. */
export function selectTask(id: string): void {
  void request("taskSelect", ON_PAGE ? { id, from: "page" } : { id }).catch(() => {});
}

export const setTab = (tab: Tab) => useTaskPanel.setState({ tab });

/** `▶`: copies what hands the task to an agent (the core's words), through the host: the webview's own clipboard may be blocked. */
export function copyHandover(text: string): void {
  void request("copyText", { text }).then(
    () => {
      useTaskPanel.setState({ copied: true });
      setTimeout(() => useTaskPanel.setState({ copied: false }), 2000);
    },
    () => {},
  );
}

function selectedNow(id: string | null, from?: "page"): void {
  // another task is a new panel: the Brief tab, and none of the old task's words until the core answers
  const same = useTaskPanel.getState().selected === id;
  // the same task clicked again, outside the page, opens the dock's panel that its ✕ closed; the page's panel opens on a click on the page (`reopenPanel`)
  const reopen = !ON_PAGE && from !== "page";
  useTaskPanel.setState(same ? (reopen ? { selected: id, dismissed: null } : { selected: id }) : { selected: id, answer: null, tab: "brief", editing: null, dismissed: null, rulesOpen: [], waitsOpen: [], docChosen: null });
  loadPanel();
}

request("taskSelected").then(
  ({ id }) => selectedNow(id),
  () => {},
);
on("taskSelected", ({ id, from }) => selectedNow(id, from));
on("tasksChanged", loadPanel);
// its times are said as how long ago, which moves with the clock while the store does not
setInterval(loadPanel, 60_000);

// what was kept for the workspace: read defensively, and only a flat choice changes the first (grouped) one
request("taskPanelState", {}).then(
  (kept) => kept?.waits === "flat" && useTaskPanel.setState({ waitsMode: "flat" }),
  () => {},
);
