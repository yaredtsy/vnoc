// What the code editor's page knows: what was asked for last, the tree, and when to read the file again. Its listeners are made when the script is read, before
// anything is posted, so nothing the host sends once the page is heard is missed.

import { create } from "zustand";

import type { StructureResult } from "@vnoc/shared/messages.ts";
import type { ContextId, Session } from "@vnoc/shared/session.ts";

import { on, request, vscode } from "../host.ts";
import type { Drafts } from "../state/draftRules.ts";
import { startDraftFeed } from "../state/draftFeed.ts";
import { useDrafts } from "../state/drafts.ts";
import { draftIds } from "../state/loads.ts";
import { type Follow, type Found, type Target, placeShown, selectionSeen } from "./place.ts";

/** How long after a write the file is read once more: the index says nothing of a change that moves no function, and a moved one it says first. */
const INDEX_MS = 500;

interface Code {
  follow: Follow;
  /** the session's active context, which a crumb's selection is made in */
  context: ContextId;
  structure: StructureResult | null;
  /** goes up when the file that is shown was written and the index had nothing to say */
  disk: number;
}

/** A node that was shown, and the target that gave it. */
export type Shown = Found & { target: Target };

interface Saved {
  target?: Target;
  /** which node was on the screen: a target's range is of the file as it was then */
  shown?: Shown;
  /** what was typed and not saved, and the loads of this frame (`state/loads.ts`): `setState` keeps one object for a page, so they are in it */
  drafts?: Drafts;
  draftIds?: string[];
}

const saved = vscode.getState<Saved>();

export const useCode = create<Code>(() => ({ follow: { target: saved?.target ?? null, selected: undefined }, context: "main", structure: null, disk: 0 }));

/** what was on the screen before the page was loaded again */
export const shownBefore = saved?.shown;
let shownNode = shownBefore;
const save = () => vscode.setState<Saved>({ target: useCode.getState().follow.target ?? undefined, shown: shownNode, drafts: useDrafts.getState().drafts, draftIds });

// a page that is loaded again shows what it showed
useCode.subscribe(({ follow }, was) => {
  if (follow.target !== was.follow.target) save();
});

/** the node that is on the screen */
export const shownId = (): string | null => shownNode?.id ?? null;

export function keepShown({ n, id, path, target }: Shown): void {
  shownNode = { n, id, path, target };
  save();
}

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
on("indexChanged", readStructure);
on("codeChanged", ({ path }) => {
  if (path !== shown) return;
  clearTimeout(waiting);
  waiting = setTimeout(() => useCode.setState(({ disk }) => ({ disk: disk + 1 })), INDEX_MS);
});

// the dialog of *Show Diff* is the same bundle and asks for none of it, and holds no drafts: as a page of drafts it would say it has none
if (document.getElementById("root")?.dataset.mode !== "diff") {
  request("session").then(take, () => {});
  readStructure();
  useDrafts.subscribe((state, before) => state.drafts !== before.drafts && save());
  save(); // this load's id is kept before anything else changes
  startDraftFeed(() => {}); // what is taken from the host's copy is shown where the page looks at its node
}
