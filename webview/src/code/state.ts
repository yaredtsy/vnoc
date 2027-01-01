// What the code editor's page knows: what was asked for last, the tree, and when to read the file again. Its listeners are made when the script is read, before
// anything is posted, so nothing the host sends once the page is heard is missed.

import { create } from "zustand";

import type { StructureResult } from "@vnoc/shared/messages.ts";
import type { ContextId, Session } from "@vnoc/shared/session.ts";

import { on, request, vscode } from "../host.ts";
import { type Follow, type Target, placeShown, selectionSeen } from "./place.ts";

/** How long a change of the file waits for the index to say where the functions are now: it has nothing to say of a change that moves none. */
const INDEX_MS = 500;

interface Code {
  follow: Follow;
  /** the session's active context, which a crumb's selection is made in */
  context: ContextId;
  structure: StructureResult | null;
  /** goes up when the file that is shown was written and the index had nothing to say */
  disk: number;
}

interface Saved {
  target?: Target;
}

export const useCode = create<Code>(() => ({ follow: { target: vscode.getState<Saved>()?.target ?? null, selected: undefined }, context: "main", structure: null, disk: 0 }));

// a page that is loaded again shows what it showed
useCode.subscribe(({ follow }, was) => {
  if (follow.target !== was.follow.target) vscode.setState<Saved>({ target: follow.target ?? undefined });
});

// only the newest ask speaks: two can cross
let asked = 0;
function readStructure(): void {
  const ask = ++asked;
  request("structure").then(
    (structure) => ask === asked && useCode.setState({ structure }),
    () => {},
  );
}

let session = -1;
function take({ seq, active, contexts }: Session): void {
  if (seq < session) return; // a snapshot that arrived late
  session = seq;
  useCode.setState(({ follow }) => ({ context: active, follow: selectionSeen(follow, contexts[active].selected) }));
}

/** the file that is on the screen, by its path below the opened folder */
let shown: string | null = null;
export const setShownPath = (path: string | null) => void (shown = path);
let waiting: ReturnType<typeof setTimeout> | undefined;

on("session", take);
on("showCode", ({ path, range }) => useCode.setState(({ follow }) => ({ follow: placeShown(follow, path, range) })));
on("indexChanged", () => {
  clearTimeout(waiting);
  readStructure();
});
on("codeChanged", ({ path }) => {
  if (path !== shown) return;
  clearTimeout(waiting);
  waiting = setTimeout(() => useCode.setState(({ disk }) => ({ disk: disk + 1 })), INDEX_MS);
});

request("session").then(take, () => {});
readStructure();
