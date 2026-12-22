// **Show Planned Nodes** (docs/29-tasks/screens/02 §7): the window's one switch, as the host holds it. The canvas bar's button shows and switches it, and the task panel says of a planned node that it is not drawn.

import { create } from "zustand";

import { on, request } from "../host.ts";

/** null: the host has not answered yet, and nothing is said of it. */
export const usePlannedShown = create<{ shown: boolean | null }>(() => ({ shown: null }));

request("plannedNodes", {}).then(
  ({ shown }) => usePlannedShown.setState({ shown }),
  () => {},
);
on("onCodeChanged", ({ shown }) => usePlannedShown.setState({ shown }));

export function setPlannedShown(shown: boolean): void {
  void request("plannedNodes", { set: shown }).catch(() => {});
}
