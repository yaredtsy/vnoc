// The panel's task, as the host holds it, and the core's panel of it (`vnoc/task`): the host says which task is selected (a click on a row of the TASKS tree) and the page asks for its panel, asked again
// whenever the core says the store moved (`tasksChanged`). Nothing is worked out here: what the panel draws is the core's answer.

import { create } from "zustand";

import type { TaskAnswer } from "@vnoc/shared/tasks.ts";
import { on, request } from "../host.ts";
import { ON_PAGE } from "./where.ts";

export type Tab = "brief" | "log";

interface Held {
  /** the field being edited in place: `title`, or `why:<node>` for the why of a touch; null: none */
  editing: string | null;
  /** the selected task: null closes the panel */
  selected: string | null;
  /** the core's panel of `selected`; null until it answers */
  answer: TaskAnswer | null;
  tab: Tab;
  /** the handover words were copied a moment ago */
  copied: boolean;
  /** the Tasks page's own ✕ closed its panel for this task (the selection is the window's, and stays): the dock under the canvas is not affected */
  dismissed: string | null;
}

export const useTaskPanel = create<Held>(() => ({ editing: null, selected: null, answer: null, tab: "brief", copied: false, dismissed: null }));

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

/** The ✕ of the Tasks page's panel: it closes there only, and the task stays selected for every other surface (screens/02 §3: each closes on its own ✕). */
export const dismissPanel = () => useTaskPanel.setState((s) => ({ dismissed: s.selected }));

/** A click on the row of the task whose panel was closed on the page: it opens again. */
export const reopenPanel = () => useTaskPanel.setState({ dismissed: null });

/** The ✕: the host closes the panel and tells every page. */
export function closePanel(): void {
  void request("taskSelect", { id: null }).catch(() => {});
}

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

function selectedNow(id: string | null): void {
  // another task is a new panel: the Brief tab, and none of the old task's words until the core answers
  const same = useTaskPanel.getState().selected === id;
  useTaskPanel.setState(same ? { selected: id } : { selected: id, answer: null, tab: "brief", editing: null, dismissed: null });
  loadPanel();
}

request("taskSelected").then(
  ({ id }) => selectedNow(id),
  () => {},
);
on("taskSelected", ({ id }) => selectedNow(id));
on("tasksChanged", loadPanel);
