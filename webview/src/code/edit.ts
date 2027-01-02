// What typing, Save and Discard do in the code editor (docs/38-standalone/04-the-shell.md §5). The rules are `editRules.ts`; the drafts are the store's that the
// cards use (`state/drafts.ts`), and here a draft's key, its card and its baseline's id are all the node's key, or the file's path.

import { create } from "zustand";

import { dedent } from "@vnoc/shared/indent.ts";
import type { Draft, Range } from "@vnoc/shared/messages.ts";
import { findNode } from "@vnoc/shared/tree.ts";

import { on, post, request } from "../host.ts";
import { useConnection } from "../state/connection.ts";
import { canSave, noticeFor, savedAs } from "../state/draftRules.ts";
import { dropDraft, setBaseline, setDraftState, setNotice, useDrafts } from "../state/drafts.ts";
import { afterSaved, notSaved, renamedTo, typedInCode } from "./editRules.ts";
import { shownId, showKey, useCode } from "./state.ts";
import { renameTab } from "./tabStore.ts";

/**
 * Where the last save of a node wrote, what the file's version was then, and the structure it was written under: until the index says something newer, or the file is
 * written again, that is where the node's lines are.
 */
export interface Wrote {
  path: string;
  range: Range;
  version: number;
  revision: number;
  epoch: number | undefined;
}

export const useWrote = create<{ at: Readonly<Record<string, Wrote>>; more: ReadonlySet<string> }>(() => ({ at: {}, more: new Set() }));

export function setWrote(key: string, wrote: Wrote | null): void {
  useWrote.setState(({ at }) => {
    const { [key]: _gone, ...rest } = at;
    return { at: wrote ? { ...rest, [key]: wrote } : rest };
  });
}

/** The last save put more in the file than the node holds: the page says so until the node is left. */
export function setMore(key: string, more: boolean): void {
  useWrote.setState(({ more: held }) => {
    if (held.has(key) === more) return {};
    const next = new Set(held);
    if (more) next.add(key);
    else next.delete(key);
    return { more: next };
  });
}

/** how often the draft of a key has started or ended: a text that was read before the last time is not put into its model */
const stamps = new Map<string, number>();
// told before anything is drawn: the store tells its listeners in the order they came, and this one is here when the page starts
useDrafts.subscribe(({ drafts }, { drafts: before }) => {
  if (drafts === before) return;
  for (const key of new Set([...Object.keys(drafts), ...Object.keys(before)])) {
    if (key in drafts !== key in before) stamps.set(key, (stamps.get(key) ?? 0) + 1);
  }
});
export const draftStamp = (key: string): number => stamps.get(key) ?? 0;

/**
 * The models whose next text from the disk is not an edit of theirs, so that undo cannot bring back what was there: by the draft's key. The value is a text that
 * undo may be kept for, as what is typed over it then is typed over what was already there; `null`: none.
 */
export const forgetUndo = new Map<string, string | null>();

/** A key in the editor. */
export function typeCode(key: string, text: string): void {
  const { drafts, baselines } = useDrafts.getState();
  const out = typedInCode(drafts, baselines[key], key, text);
  if (out.baseline) setBaseline(key, out.baseline); // first: what sees the draft gone finds it
  if (out.drafts !== drafts) useDrafts.setState({ drafts: out.drafts });
}

/** the drafts whose Save was pressed again while one ran: it is done after that one */
const again = new Set<string>();
// an answer that will not come: the next line's pages are new
on("connection", ({ connected }) => connected || again.clear());

const fileOf = (d: Draft) => d.path.slice(d.path.lastIndexOf("/") + 1);

/** Save: what a card sends. Typing goes on meanwhile, and what is typed before the answer is a draft on top of what was written. `structure`: as it is now. */
export async function saveCode(key: string, structure: () => { revision: number; epoch?: number } | null): Promise<void> {
  const sent = useDrafts.getState().drafts[key];
  if (sent?.state === "saving") return void again.add(key);
  if (!canSave(sent) || useConnection.getState().away) return;
  setNotice(key, null);
  setDraftState(key, "saving");
  const before = structure();
  const back = (state: "editing" | "conflict" | "gone") => {
    again.delete(key); // nothing was written: pressing again is the person's to do
    const { drafts } = useDrafts.getState();
    const out = notSaved(drafts, key, state);
    if (out.baseline) setBaseline(key, out.baseline);
    useDrafts.setState({ drafts: out.drafts });
  };
  let answer;
  try {
    answer = await request("editSave", { ...(sent.kind ? { kind: sent.kind } : {}), key, path: sent.path, range: sent.range, version: sent.version, base: sent.base, prefix: sent.prefix, eol: sent.eol, text: sent.text });
  } catch (e) {
    back("editing");
    setNotice(key, noticeFor("error", fileOf(sent), (e as Error).message));
    return;
  }
  if (!("saved" in answer)) {
    const outcome = savedAs(answer);
    back(outcome === "conflict" || outcome === "gone" ? outcome : "editing");
    if (outcome === "written") setNotice(key, noticeFor("written", fileOf(sent))); // an editor with a buffer of its own: the browser has none
    return;
  }
  const out = afterSaved(useDrafts.getState().drafts, sent, answer);
  setBaseline(key, out.baseline);
  useDrafts.setState({ drafts: out.drafts });
  if (before) setWrote(key, { path: sent.path, range: answer.range, version: answer.version, revision: before.revision, epoch: before.epoch });
  if (again.delete(key)) await saveCode(key, structure);
}

/** Discard, and Reload on a conflict: nothing of the draft is kept, and the editor shows the file's text, which it reads once the draft is gone. */
export function discardCode(key: string): void {
  const d = useDrafts.getState().drafts[key];
  if (!d) return;
  // undo stays only over the text the draft started from: over a newer one it would put the old lines back over what others wrote
  forgetUndo.set(key, dedent(d.base.replace(/\r\n?/g, "\n"), d.prefix));
  setNotice(key, null);
  setBaseline(key, null); // until the text is read
  dropDraft(key);
}

/** Told as a node's key changes: the editor moves its model, with its cursor and undo, so a key typed right after is the new one's. */
export const renamed = new Set<(from: string, to: string) => void>();

/** The draft and the baseline go on under the new key. One that the new key has of its own stays where it is, and so does this one: both are kept. */
function rename(from: string, to: string): void {
  useDrafts.setState(({ drafts, baselines }) => {
    if (drafts[to]) return {};
    const { [from]: draft, ...rest } = drafts;
    const { [from]: baseline, ...others } = baselines;
    return {
      // *gone* was said of a Save under the old name: the node is found
      drafts: draft ? { ...rest, [to]: { ...draft, key: to, card: to, state: draft.state === "gone" ? "editing" : draft.state } } : drafts,
      baselines: baseline ? { ...others, [to]: { ...baseline, key: to, card: to } } : others,
    };
  });
  renamed.forEach((told) => told(from, to));
}

/**
 * A save that renamed the function: the page, and what was typed since, go on with the node that starts there now. Done as the tree or the save's answer
 * arrives, whichever is last, and before anything is drawn.
 */
function followRenames(): void {
  const { structure } = useCode.getState();
  if (!structure) return;
  for (const [id, at] of Object.entries(useWrote.getState().at)) {
    if (!id.includes("::") || (at.revision === structure.revision && at.epoch === structure.epoch)) continue;
    const draft = useDrafts.getState().drafts[id];
    if (findNode(structure.root, id)) {
      if (id !== shownId() && !draft) setWrote(id, null);
      continue;
    }
    if (draft?.state === "saving") continue; // its answer is looked for under this key
    const next = renamedTo(structure.root, at);
    const shown = id === shownId();
    setWrote(id, null);
    if (!next) continue;
    renameTab(id, next.id, next.name); // first: the tab keeps its place, where a draft of a node with none would be given one at the end
    rename(id, next.id);
    setWrote(next.id, at);
    if (shown) {
      const { context } = useCode.getState();
      post({ type: "intent", context, intent: { type: "select", id: next.id } });
      showKey(next.id);
    }
    if (again.delete(id)) void saveCode(next.id, () => useCode.getState().structure);
  }
}
useCode.subscribe(({ structure }, was) => structure !== was.structure && followRenames());
useWrote.subscribe(({ at }, was) => at !== was.at && followRenames());

export function showDiffCode(key: string): void {
  const d = useDrafts.getState().drafts[key];
  if (d) void request("editDiff", { ...(d.kind ? { kind: d.kind } : {}), key, path: d.path, range: d.range, base: d.base, prefix: d.prefix, eol: d.eol, text: d.text }).catch(() => {});
}

/** The host's clipboard: the page's may be blocked. */
export function copyCode(key: string): void {
  const d = useDrafts.getState().drafts[key];
  if (d) void request("copyText", { text: d.text }).catch(() => {});
}
