// What the plan puts on the code, as the host holds it, and the selected task's lens (docs/29-tasks/screens/02 §7, build/05 TK25). The host answers `tasksOnCode` (the ghosts, placed, and the marks on the nodes of the
// code: none while **Show Planned Nodes** is off) and `taskNodes` (the nodes a task lights). A page asks once when it starts and again whenever the core says the store or the code moved. Nothing is worked out here.

import { create } from "zustand";

import type { TaskGhost, TaskNodeMarks, TaskNodes, TasksOnCode } from "@vnoc/shared/tasks.ts";
import { on, request } from "../host.ts";

interface Held {
  /** the host's answer, as it came */
  view: TasksOnCode | null;
  /** the ghosts and the marks by node id */
  ghosts: ReadonlyMap<string, TaskGhost>;
  marks: ReadonlyMap<string, TaskNodeMarks>;
  /** the selected task, and the nodes it lights */
  selected: string | null;
  lit: TaskNodes | null;
  /** the ids it lights, and the one to ring: what a card reads */
  litIds: ReadonlySet<string>;
  ring: string | null;
  /** the cards whose `▣ n` is opened to its lines (a canvas's own state) */
  open: ReadonlySet<string>;
}

export const useOnCode = create<Held>(() => ({ view: null, ghosts: new Map(), marks: new Map(), selected: null, lit: null, litIds: new Set(), ring: null, open: new Set() }));

/** The ids a task lights that this page has: a ghost is lit only while the ghosts are shown (Show Planned Nodes off leaves the code alone, and nothing of it is dimmed for a node that is not there). */
function litOf(lit: TaskNodes | null, ghosts: ReadonlyMap<string, TaskGhost>): { litIds: ReadonlySet<string>; ring: string | null } {
  const nodes = (lit?.nodes ?? []).filter((n) => !n.ghost || ghosts.has(n.id));
  const litIds = new Set(nodes.map((n) => n.id));
  return { litIds, ring: lit?.ring != null && litIds.has(lit.ring) ? lit.ring : null };
}

let askedView = 0;
let askedLit = 0;

/** Asks for the ghosts and the marks. Only the newest answer is taken; the maps are kept when the answer says the same (a card draws again only when its own facts changed). */
export function loadOnCode(): void {
  const mine = ++askedView;
  request("tasksOnCode", {}).then(
    (view) => {
      if (mine !== askedView) return;
      const held = useOnCode.getState().view;
      if (held && JSON.stringify(held) === JSON.stringify(view)) return;
      const ghosts = new Map(view.ghosts.map((g) => [g.id, g]));
      useOnCode.setState({ view, ghosts, marks: new Map(view.marks.map((m) => [m.id, m])), ...litOf(useOnCode.getState().lit, ghosts) });
    },
    () => {},
  );
}

/** Asks which nodes the selected task lights. None selected: none lit. A failed ask keeps what is drawn. */
export function loadLit(): void {
  const id = useOnCode.getState().selected;
  const mine = ++askedLit;
  if (id === null) return void useOnCode.setState({ lit: null, litIds: new Set(), ring: null });
  request("taskNodes", { id }).then(
    (lit) => {
      if (mine !== askedLit || useOnCode.getState().selected !== id) return;
      const held = useOnCode.getState().lit;
      if (held && JSON.stringify(held) === JSON.stringify(lit)) return;
      useOnCode.setState({ lit, ...litOf(lit, useOnCode.getState().ghosts) });
    },
    () => {},
  );
}

/** The ghost at a node id, if it is one. */
export const useGhost = (id: string): TaskGhost | undefined => useOnCode((s) => s.ghosts.get(id));

/** What the plan says of a node of the code. */
export const useMarks = (id: string): TaskNodeMarks | undefined => useOnCode((s) => s.marks.get(id));

/** `▣ n` of a card is opened to its lines, or closed again. */
export function toggleMarks(id: string): void {
  useOnCode.setState((s) => {
    const open = new Set(s.open);
    if (!open.delete(id)) open.add(id);
    return { open };
  });
}

function selectedNow(id: string | null): void {
  if (useOnCode.getState().selected === id) return;
  useOnCode.setState({ selected: id, ...(id === null ? { lit: null, litIds: new Set<string>(), ring: null } : {}) });
  loadLit();
}

request("taskSelected").then(
  ({ id }) => selectedNow(id),
  () => {},
);
on("taskSelected", ({ id }) => selectedNow(id));
on("tasksChanged", () => {
  loadOnCode();
  loadLit();
});
on("onCodeChanged", loadOnCode);
loadOnCode();

/** A click on a ghost, or on a card or row of one: the leaf that makes it is the selected task (screens/02 §3: a node's click selects its task). */
export function selectGhostTask(ghost: TaskGhost): void {
  if (ghost.task !== null) void request("taskSelect", { id: ghost.task }).catch(() => {});
}
