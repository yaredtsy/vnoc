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
import { type Follow, type Found, type Target, nodeShown, placeShown, selectionSeen } from "./place.ts";
import type { Tabs } from "./tabs.ts";
import { useTabs } from "./tabStore.ts";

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
  tabs?: Tabs;
}

const saved = vscode.getState<Saved>();

export const useCode = create<Code>(() => ({ follow: { target: saved?.target ?? null, selected: undefined }, context: "main", structure: null, disk: 0 }));

/** what was on the screen before the page was loaded again */
export const shownBefore = saved?.shown;
let shownNode = shownBefore;
const save = () => vscode.setState<Saved>({ target: useCode.getState().follow.target ?? undefined, shown: shownNode, drafts: useDrafts.getState().drafts, draftIds, tabs: useTabs.getState() });

// a page that is loaded again shows what it showed
useCode.subscribe(({ follow }, was) => {
  if (follow.target !== was.follow.target) save();
});

/** the node that is on the screen */
export const shownId = (): string | null => shownNode?.id ?? null;

/** `null`: nothing is on the screen, its last tab was closed. */
export function keepShown(shown: Shown | null): void {
  shownNode = shown ? { n: shown.n, id: shown.id, path: shown.path, target: shown.target } : undefined;
  save();
}

/** A node or a file is asked for by the page itself, or by the canvas' count of drafts: its tab comes to the front, and the selection stays. */
export function showKey(key: string): void {
  useCode.setState(({ follow }) => ({ follow: key.includes("::") ? nodeShown(follow, key) : placeShown(follow, key, null) }));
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
on("showCode", ({ path, range, keep }) => useCode.setState(({ follow }) => ({ follow: placeShown(follow, path, range, false, keep) })));
on("showTab", ({ key }) => showKey(key));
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
  useTabs.subscribe(save);
  save(); // this load's id is kept before anything else changes
  // a page with nothing to come back to, which was opened for its drafts: it shows the first. Another shows what it showed, and the draft has its tab
  startDraftFeed((taken) => {
    if (!saved?.target && taken.length > 0) showKey(taken[0].key);
  });
}
