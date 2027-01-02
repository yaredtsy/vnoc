// What typing and Save do in the code editor of the browser (docs/38-standalone/04-the-shell.md §5). A card's rules are `state/draftRules.ts`, and these stand on
// them. The one difference: here typing never stops for a Save. Pure, so the table is tested.

import { isChanged } from "@vnoc/shared/drafts.ts";
import { reindent } from "@vnoc/shared/indent.ts";
import type { Draft, Range, TreeNode } from "@vnoc/shared/messages.ts";
import { allNodes } from "@vnoc/shared/tree.ts";

import { type Baseline, type Drafts, draftFrom, settleTyping, withDraft, without } from "../state/draftRules.ts";

/** What a draft started from: the baseline that a next key would start one from again. */
export const baselineOfDraft = (d: Draft): Baseline => ({ ...(d.kind ? { kind: d.kind } : {}), card: d.card, key: d.key, path: d.path, range: d.range, version: d.version, text: d.base, prefix: d.prefix, eol: d.eol });

export interface Typed {
  drafts: Drafts;
  /** a draft was dropped because the text is what it started from again: the next key starts from this */
  baseline?: Baseline;
}

/**
 * A key in the editor: `text` is what it holds now. A draft follows it, and is dropped when it is the text it started from again; one that is being saved follows it
 * whatever it says, as what is written is not what it started from. A `conflict` or a `gone` draft keeps its text. With no draft the baseline makes one, and with
 * neither nothing is kept (the editor takes no typing then).
 */
export function typedInCode(drafts: Drafts, baseline: Baseline | undefined, key: string, text: string): Typed {
  const held = drafts[key];
  if (held) {
    if (held.state === "saving") return { drafts: held.text === text ? drafts : { ...drafts, [key]: { ...held, text } } };
    const next = settleTyping(drafts, key, text);
    return key in next ? { drafts: next } : { drafts: next, baseline: baselineOfDraft(held) };
  }
  const fresh = baseline ? draftFrom(baseline, text) : null;
  return { drafts: fresh ? withDraft(drafts, fresh) : drafts };
}

/**
 * The answer of a Save came: `sent` is the draft as it was sent, and `drafts` may hold newer text by now. What was written is the start of whatever comes next: its
 * text, and the version and range of the answer. Text that was typed since is a draft on top of it; with none, there is no draft.
 */
export function afterSaved(drafts: Drafts, sent: Draft, answer: { version: number; range: Range }): { drafts: Drafts; baseline: Baseline } {
  const now = drafts[sent.key] ?? sent;
  const baseline: Baseline = { ...baselineOfDraft(sent), card: now.card, range: answer.range, version: answer.version, text: reindent(sent.text, sent.base, sent.prefix, sent.eol) };
  const next = draftFrom(baseline, now.text);
  return { drafts: next ? { ...drafts, [sent.key]: next } : without(drafts, sent.key), baseline };
}

/** A Save that wrote nothing: the draft is as before, with what was typed meanwhile, in the state the answer gives it. */
export function notSaved(drafts: Drafts, key: string, state: "editing" | "conflict" | "gone"): Typed {
  const held = drafts[key];
  if (!held) return { drafts };
  // typed back to its start while it was being saved: there is nothing to keep
  if (state === "editing" && !isChanged(held)) return { drafts: without(drafts, key), baseline: baselineOfDraft(held) };
  return { drafts: { ...drafts, [key]: { ...held, state } } };
}

/**
 * The text to put into a key's model now; null: the model stays as it is. A draft's wins. `drawn` is what a render made: its text, and the stamp the key's drafts
 * had then (`edit.ts`). An effect can run after a draft began or ended since, and that text is then an older one: a draft's that is gone would be put over the undo
 * that ended it, as what was read from the file.
 */
export function textToPut(draft: Draft | undefined, drawn: { text: string | null; stamp: number }, stamp: number): string | null {
  if (draft) return draft.text;
  return drawn.stamp === stamp ? drawn.text : null;
}

/**
 * Whether the editor takes typing. With a draft: while it is `editing` or being saved. With none: when there is a text to start one from (a file that is read only has
 * none) and no draft elsewhere holds these lines.
 */
export function takesTyping(draft: Draft | undefined, baseline: boolean, held: boolean): boolean {
  if (draft) return draft.state === "editing" || draft.state === "saving";
  return baseline && !held;
}

const before = (a: Range["start"], b: Range["start"]) => a.line < b.line || (a.line === b.line && a.character < b.character);

/** Whether a node's range holds all of what was written: where it does not, the file got more than the node shows. */
export const holds = (node: Range, written: Range): boolean => !before(written.start, node.start) && !before(node.end, written.end);

/** The node that took over from one its own save renamed: the first in the file that starts within what was written. */
export function renamedTo(root: TreeNode, wrote: { path: string; range: Range }): TreeNode | undefined {
  const file = allNodes(root).find((n) => n.kind === "file" && n.path === wrote.path);
  return file && allNodes(file).find((n) => n !== file && n.range !== null && n.range.start.line >= wrote.range.start.line && n.range.start.line <= wrote.range.end.line);
}
