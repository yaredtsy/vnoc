// What the page tells the host's test suite of the Backlog it drew: the lists, their sections in the order they stand, each row with its words, and the line copied by *Plan it ▶*. Read back from the page itself.

import type { BacklogDrawn } from "@vnoc/shared/tasks.ts";

const words = (el: Element | null | undefined): string => (el?.textContent ?? "").replace(/\s+/g, " ").trim();

/** The Backlog as drawn: null while it is not in the page. */
export function drawnBacklog(page: Element | null, copied: string | null): BacklogDrawn | null {
  const root = page?.querySelector("[data-part=backlog], [data-part=backlog-empty]");
  if (!root) return null;
  return {
    counts: "",
    copied,
    empty: root.matches("[data-part=backlog-empty]") ? words(root) : null,
    lists: Array.from(root.querySelectorAll("[data-backlog-list]")).map((list) => ({
      owner: list.getAttribute("data-backlog-list") || null,
      add: list.querySelector("[data-part=add-idea]") !== null,
      // the line is drawn over a section: it is found by its place in the list
      sections: Array.from(list.querySelectorAll("[data-backlog]")).map((s) => ({
        key: s.getAttribute("data-backlog")!,
        title: words(s.querySelector("[data-part=backlog-head] span:nth-child(2)")),
        note: words(s.querySelector("[data-part=backlog-head] span:nth-child(4)")) || null,
        count: Number(s.getAttribute("data-count")),
        folded: s.getAttribute("data-folded") === "true",
        lineAbove: s.parentElement?.querySelector("[data-part=backlog-line]") !== null && s.parentElement?.firstElementChild?.matches("[data-part=backlog-line]") === true,
        rows: Array.from(s.querySelectorAll("[data-row]")).map((r) => ({
          id: r.getAttribute("data-row")!,
          rank: r.getAttribute("data-rank") === null ? null : Number(r.getAttribute("data-rank")),
          number: words(r.querySelector("[data-part=number]")) || null,
          line: words(r.querySelector("[data-part=line]")),
          words: words(r.querySelector("[data-part=words]")),
          about: Array.from(r.querySelectorAll("[data-part=about]")).map((a) => a.getAttribute("title") ?? ""),
          planIt: r.querySelector("[data-part=plan-it]") !== null,
          why: r.querySelector("[data-part=why]") ? words(r.querySelector("[data-part=why]")) : null,
          draggable: r.querySelector("[draggable=true]") !== null,
          selected: r.querySelector("[data-selected=true], [aria-selected=true]") !== null,
        })),
      })),
    })),
  };
}
