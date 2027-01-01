// The bar's "N unsaved drafts" (docs/17-edit-in-canvas.md §7, 9.5a; the chips' look is docs/16-ui-redesign/02-top-bar.md). Pure, so the rules are tested; the chip only draws.

import { type Drafts, isUnsaved } from "../../state/draftRules.ts";

export interface UnsavedDrafts {
  count: number;
  /** "1 unsaved draft", "3 unsaved drafts" */
  label: string;
  /** their keys, in reading order: by file, then by line, then by key. A click walks this list */
  keys: string[];
}

/** The chip's content, or null (no chip) when no draft is unsaved. */
export function unsavedDrafts(drafts: Drafts): UnsavedDrafts | null {
  const held = Object.values(drafts)
    .filter(isUnsaved)
    .sort((a, b) => a.path.localeCompare(b.path) || a.range.start.line - b.range.start.line || a.range.start.character - b.range.start.character || a.key.localeCompare(b.key));
  if (held.length === 0) return null;
  return { count: held.length, label: held.length === 1 ? "1 unsaved draft" : `${held.length} unsaved drafts`, keys: held.map((d) => d.key) };
}

/**
 * The draft a click goes to: the one after `last` in the list, back to the first after the end; the first when `last` is not in the list (never clicked, or that draft is
 * gone). By draft and not by card: a function's draft and a doc's may have the same card.
 */
export function nextDraft(keys: readonly string[], last: string | null): string | null {
  if (keys.length === 0) return null;
  const at = last === null ? -1 : keys.indexOf(last);
  return keys[(at + 1) % keys.length];
}
