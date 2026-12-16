// What the page tells the host's test suite of the Overview it drew: each part as it stands in the page, read back from the page itself (the suite cannot see it): the count the part's head shows, the words of each row,
// what it says when it is empty, and the box it stands in as laid out (how high, how far its rows are scrolled). Pure but for the element it reads.

import type { OverviewDrawn, OverviewDrawnPart } from "@vnoc/shared/tasks.ts";

const words = (el: Element | null | undefined): string => (el?.textContent ?? "").replace(/\s+/g, " ").trim();

/** One part, by the name it carries in the page (`data-overview`). A part that is not drawn (late · due soon with no date) is empty and has no count. */
function partOf(root: Element, name: string): OverviewDrawnPart {
  const part = root.querySelector(`[data-overview="${name}"]`);
  if (!part) return { count: null, rows: [], empty: null, box: null, about: null, help: null };
  const body = part.querySelector("[data-part=box-body]");
  const count = part.getAttribute("data-count");
  return {
    count: count === null ? null : Number(count),
    rows: Array.from(part.querySelectorAll("[data-row]")).map((row) => ({ id: row.getAttribute("data-task"), text: words(row) })),
    empty: part.querySelector("[data-empty]") ? words(part.querySelector("[data-empty]")) : null,
    about: part.querySelector("[data-part=box-help-card]") ? words(part.querySelector("[data-part=box-help-card]")) : null,
    help: part.querySelector("[data-part=box-help]")?.getAttribute("aria-label") ?? null,
    box: body ? { height: Math.round(part.getBoundingClientRect().height), body: Math.round(body.clientHeight), content: Math.round(body.scrollHeight), scrolled: Math.round(body.scrollTop), row: Math.round(body.querySelector("[data-row]")?.getBoundingClientRect().height ?? 0) } : null,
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
  // the name of the project, or of the focus, is drawn once: by the page's head line (`data-title`), and nowhere in the Overview
  const titles = Array.from(page!.querySelectorAll("[data-title]"));
  return {
    title: words(titles[0]),
    titles: titles.length,
    scroll: { height: root.clientHeight, content: root.scrollHeight },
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
    helpOpen: root.querySelector("[data-part=box-help-card]")?.closest("[data-overview]")?.getAttribute("data-overview") ?? null,
    // what a head draws beside its name, its count and its `?`: nothing (no head has a hint of its own)
    hints: sections.map((s) => Array.from(s.querySelectorAll("h2 > :not([data-part=part-title]):not([data-part=part-count]):not([data-part=box-help])")).map(words).filter(Boolean)).flat(),
  };
}
