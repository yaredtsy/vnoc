// What the page tells the host's test suite of the Overview it drew: each part as it stands in the page, read back from the page itself (the suite cannot see it): the count the part's head shows, the words of each row,
// what it says when it is empty and when it was cut. Pure but for the element it reads.

import type { OverviewDrawn, OverviewDrawnPart } from "@vnoc/shared/tasks.ts";

const words = (el: Element | null | undefined): string => (el?.textContent ?? "").replace(/\s+/g, " ").trim();

/** One part, by the name it carries in the page (`data-overview`). A part that is not drawn (late · due soon with no date) is empty and has no count. */
function partOf(root: Element, name: string): OverviewDrawnPart {
  const part = root.querySelector(`[data-overview="${name}"]`);
  if (!part) return { count: null, rows: [], empty: null, more: null };
  const count = part.getAttribute("data-count");
  return {
    count: count === null ? null : Number(count),
    rows: Array.from(part.querySelectorAll("[data-row]")).map((row) => ({ id: row.getAttribute("data-task"), text: words(row) })),
    empty: part.querySelector("[data-empty]") ? words(part.querySelector("[data-empty]")) : null,
    more: part.querySelector("[data-more]") ? words(part.querySelector("[data-more]")) : null,
  };
}

/** The Overview as drawn: null while it is not in the page. */
export function drawnOverview(page: Element | null): OverviewDrawn | null {
  const root = page?.querySelector("[data-part=overview]");
  if (!root) return null;
  const columns = root.querySelector("[data-part=overview-columns]");
  const sections = Array.from(root.querySelectorAll("[data-overview]"));
  // two columns when the second column's first part stands to the right of the first's
  const wide = sections.length > 1 && columns !== null && getComputedStyle(columns).gridTemplateColumns.trim().split(/\s+/).length > 1;
  const drafts = root.querySelector("[data-part=drafts]");
  return {
    title: words(root.querySelector("[data-part=head-title]")),
    size: words(root.querySelector("[data-part=head-size]")),
    counts: words(root.querySelector("[data-part=head-counts]")),
    parts: sections.map((s) => s.getAttribute("data-overview")!),
    columns: wide ? 2 : 1,
    yourTurn: partOf(root, "your-turn"),
    due: partOf(root, "due"),
    work: partOf(root, "work"),
    drafts: drafts ? words(drafts) : null,
    nextUp: partOf(root, "next-up"),
    stuck: partOf(root, "stuck"),
    busy: partOf(root, "busy"),
    lately: partOf(root, "lately"),
    documents: partOf(root, "documents"),
  };
}
