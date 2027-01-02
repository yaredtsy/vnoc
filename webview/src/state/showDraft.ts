// Bringing a draft to the person (docs/17-edit-in-canvas.md §7): its card into view, or, when there is no card, the box that holds its text. The canvas's alone.

import { create } from "zustand";

import { callLookup } from "@vnoc/shared/calls.ts";

import { lost } from "../canvas/top-bar/lostDraft.ts";
import { IN_CODE, nextDraft, unsavedDrafts } from "../canvas/top-bar/unsavedDrafts.ts";
import { request } from "../host.ts";
import { useCalls } from "./calls.ts";
import { useData } from "./data.ts";
import { useDrafts } from "./drafts.ts";
import { revealCard } from "./edit.ts";
import { useHeld } from "./held.ts";
import { setDocsOpen } from "./view.ts";

/** The key of the draft whose box is open, or null. Not saved: a page that starts again has the box closed. */
export const useLostDraft = create<{ key: string | null }>(() => ({ key: null }));

export const closeLostDraft = (): void => useLostDraft.setState({ key: null });

/** Shows the draft of `key`: its card, or the box. Neither changes the draft. */
export function showDraft(key: string): void {
  const draft = useDrafts.getState().drafts[key];
  if (!draft) return;
  const missing = lost(draft, useData.getState().structure?.root ?? null, callLookup(useCalls.getState().trees)) !== null;
  useLostDraft.setState({ key: missing ? key : null });
  if (missing) return;
  revealCard(draft.card);
  // a doc's draft shows in the doc panel: open it, for the node the draft was started on (the reveal selected it)
  if (draft.kind === "doc") setDocsOpen(true);
}

/** The last draft the bar's chip took you to: the next click goes to the one after it. */
let lastCycled: string | null = null;

/** The bar's "N unsaved drafts": shows the next one. */
export function showNextDraft(): void {
  const next = nextDraft(unsavedDrafts(useDrafts.getState().drafts, useHeld.getState().code)?.keys ?? [], lastCycled);
  if (next === null) return;
  lastCycled = next;
  // one of the code editor's: it opens at that tab
  if (next.startsWith(IN_CODE)) void request("codeTab", { key: next.slice(IN_CODE.length) }).catch(() => {});
  else showDraft(next);
}
