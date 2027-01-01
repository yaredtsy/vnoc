// A draft whose card is not there to be shown (docs/17-edit-in-canvas.md §7): why, and what the box says. Pure, so the rules are tested; `LostDraft.tsx` draws.

import { type CallLookup, callExists, isCallId } from "@vnoc/shared/calls.ts";
import type { TreeNode } from "@vnoc/shared/messages.ts";
import { findNode } from "@vnoc/shared/tree.ts";

import type { Draft } from "../../state/draftRules.ts";

/** `file`: the code's file is not there. `node`: the file is, and the function or class is not in it. `call`: the function is there, and the call card the draft was typed in is not. */
export type Lost = "file" | "node" | "call";

/** The function or class a draft is of, as a person names it: after the `::` of `id`. */
const named = (id: string) => id.slice(id.indexOf("::") + 2);
/** The file of the code: a draft's own path, and for a doc (whose path is the `.md`) the one its node is in. */
const codeFile = (d: Draft) => (d.kind === "doc" ? d.card.split("::")[0] : d.path);

/**
 * Why there is no card to bring into view for `d`, or null when there is one. A card that is folded, off screen or hidden by the focus is there. `calls` says `null` for a
 * call that is not in its function's tree, and `undefined` when the tree was not read: what is not known is not gone. With no tree of the project, nothing is.
 */
export function lost(d: Draft, tree: TreeNode | null, calls: CallLookup): Lost | null {
  if (tree === null) return null;
  const call = isCallId(d.card);
  if (call ? callExists(tree, d.card) && calls(d.card) !== null : findNode(tree, d.card) !== undefined) return null;
  if (findNode(tree, codeFile(d)) === undefined) return "file";
  // a call card's draft is of its callee, which may well be there
  return call && findNode(tree, d.key) !== undefined ? "call" : "node";
}

/** What the box says the draft is of. */
export function lostTitle(d: Draft): string {
  if (d.kind === "doc") return `Your draft of ${d.path.slice(d.path.lastIndexOf("/") + 1)}`;
  return `Your draft of ${named(d.key)}`;
}

/** The box's one sentence: what became of the card. The first two are the words a card says (`stateLine`). */
export function lostSentence(d: Draft, why: Lost): string {
  const path = codeFile(d);
  const file = path.slice(path.lastIndexOf("/") + 1);
  if (why === "file") return `${file} is not there any more.`;
  if (why === "call") return `The call it was typed in is gone. ${named(d.key)} itself is still there.`;
  return `Not found in ${file} any more.`;
}
