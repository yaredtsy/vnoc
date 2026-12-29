// What the card's footer counts (docs/16-ui-redesign/04-node-cards.md §1). Pure, so the rules are tested; NodeFooter only draws them.

import { linesText } from "@vnoc/shared/calls.ts";
import type { CallsFooter } from "./callsFooter.ts";
import type { CallInfo, Placed } from "../canvas/layout.ts";
import { heldBackTip } from "./chevronAction.ts";
import { toursChipText, toursChipTip } from "../sidebar/tours/onView.ts";

/** What the footer reads of a card: the counts, and for a call card who calls it and at which lines. */
export type FooterNode = Pick<Placed, "collapsed" | "plus" | "docs" | "link" | "callsFooter"> & { heldBack?: boolean; warnings?: readonly string[]; call: Pick<CallInfo, "callerName" | "lines"> | null };

export interface Chip {
  kind: "times" | "hidden" | "docs" | "link" | "tours" | "selected" | "cursor" | "warnings" | "calls";
  /** the text beside the icon (the chip's own mark for `selected` and `cursor`); empty when the icon says it all */
  text: string;
  tip: string;
  /** drawn dim: a link that was found by name only */
  faded: boolean;
  /** `calls` only: which state it says; `failed` is drawn with a Retry beside it, `loading` as a spinner */
  calls?: "nothing" | "loading" | "failed";
}

/** How long a card's calls are being read before the spinner's tip says that the project is being loaded (docs/43 §4.3 point 5). */
export const LOADING_SAID_MS = 3000;

/** "1 doc", "2 docs". */
export const docsCount = (n: number): string => `${n} ${n === 1 ? "doc" : "docs"}`;

/** The chips in the footer's order: `×N` (a call node with several call sites), what a closed card hides, docs, the link, the marks, then the tree's warnings and the calls' state (both drawn on the right). `hides`: whether this card, closed, holds the selection or the text cursor inside it. `tours`: how many tours go through the node (the core's count): `▶ N`, after the docs. */
export function footerChips(node: FooterNode, hides: { selected: boolean; cursor: boolean }, tours = 0, loadingProject: string | null = null): Chip[] {
  const chips: Chip[] = [];
  const merged = node.call;
  // `×N` is the places the parent calls it: the call sites on the card. Never the core's `call_count`, which counts the calls that reach the node, once per
  // copy of a merged parent (two calls to `reserve_stock` each call `_lookup` once: count 2, one site).
  if (merged && merged.lines.length > 1) {
    const times = merged.lines.length;
    chips.push({ kind: "times", text: `×${times}`, tip: `${merged.callerName} calls it ${times} times: ${linesText(merged.lines)}`, faded: false });
  }
  if (node.collapsed && node.plus > 0) chips.push({ kind: "hidden", text: `+${node.plus}`, tip: node.heldBack ? heldBackTip({ role: node.call ? "call" : "node" }) : `${node.plus} hidden: open to see them`, faded: false });
  if (node.docs > 0) {
    chips.push({ kind: "docs", text: String(node.docs), tip: `${docsCount(node.docs)}: click to read`, faded: false });
    if (node.link) {
      const byName = node.link === "name";
      chips.push({ kind: "link", text: "", tip: byName ? "found by name only: Write ID to keep it on renames" : "ID in the code", faded: byName });
    }
  }
  if (tours > 0) chips.push({ kind: "tours", text: toursChipText(tours), tip: toursChipTip(tours), faded: false });
  if (hides.selected) chips.push({ kind: "selected", text: "●", tip: "the selection is inside", faded: false });
  if (hides.cursor) chips.push({ kind: "cursor", text: "○", tip: "the cursor is inside", faded: false });
  if (node.warnings && node.warnings.length > 0) chips.push({ kind: "warnings", text: "may miss calls", tip: node.warnings.join("\n"), faded: false });
  chips.push(...callsChip(node.callsFooter, loadingProject));
  return chips;
}

/** The footer's right side: what the card's calls are (04 §1). `loadingProject`: the language whose project has been loading for a while, under the spinner. */
function callsChip(calls: CallsFooter, loadingProject: string | null): Chip[] {
  if (!calls) return [];
  switch (calls.state) {
    case "nothing":
      return [{ kind: "calls", calls: "nothing", text: "calls nothing", tip: "opening it shows nothing: it calls no function in this project", faded: false }];
    case "loading":
      return [{ kind: "calls", calls: "loading", text: "", tip: loadingProject === null ? "reading what it calls…" : `the ${loadingProject} project is being loaded…`, faded: false }];
    case "failed":
      return [{ kind: "calls", calls: "failed", text: "couldn't read calls", tip: calls.message ? `couldn't read calls: ${calls.message}` : "couldn't read calls", faded: false }];
  }
}
