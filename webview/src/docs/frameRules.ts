// The two rate rules of an HTML doc's frame (docs/36-html-docs.md §4). Pure, so they are tested without a browser; `HtmlDoc.tsx` applies them.

/** A link from the page is taken at most once in this many ms. */
export const LINK_EVERY_MS = 1000;

/** A frame that loads again with no reason (the page went somewhere else) is put back at most this many times in a second, then the panel gives up. */
export const PUT_BACK_PER_SECOND = 3;

/**
 * What a load of the frame is. `expected` is how many loads the panel has asked for and not yet seen: 1 when it fills the frame with a new document (a new document replaces whatever the old one did, so
 * the count starts again there), and 1 more for each time it puts the page back. A load while one is expected is the panel's own; a load when none is expected is the page's doing (it navigated its
 * own frame away). Returns whether the load was the panel's, and what is expected now.
 */
export function afterLoad(expected: number): { own: boolean; expected: number } {
  return expected > 0 ? { own: true, expected: expected - 1 } : { own: false, expected: 0 };
}

/** Whether another put-back is allowed: fewer than `PUT_BACK_PER_SECOND` in the last second (`at` are the times of the earlier ones, `now` is now, both in ms). */
export function mayPutBack(at: readonly number[], now: number): boolean {
  return at.filter((t) => now - t < 1000).length < PUT_BACK_PER_SECOND;
}

/** Whether a link may be taken now: `last` is when the last one was (0: none yet). */
export function mayLink(last: number, now: number): boolean {
  return now - last >= LINK_EVERY_MS;
}
