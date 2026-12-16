// What the page tells the host's test suite of the Board it drew: the columns with their words and count, each lane with the cards in the cells they stand in, the proposed line, the card held as hovered and the cards
// lit for it, and how many cards can be dragged (none). Read back from the page itself (the suite cannot see it).

import type { BoardDrawn } from "@vnoc/shared/tasks.ts";

const words = (el: Element | null | undefined): string => (el?.textContent ?? "").replace(/\s+/g, " ").trim();

/** The Board as drawn: null while it is not in the page. */
export function drawnBoard(page: Element | null, hovered: string | null): BoardDrawn | null {
  const root = page?.querySelector("[data-part=board], [data-part=board-empty]");
  if (!root) return null;
  const empty = root.matches("[data-part=board-empty]");
  const cards = Array.from(root.querySelectorAll("[data-card]"));
  return {
    show: root.getAttribute("data-show") === "leaves" ? "leaves" : "cards",
    size: words(root.querySelector("[data-part=board-size]")),
    columns: Array.from(root.querySelectorAll("[data-column-head]")).map((c) => ({
      key: c.getAttribute("data-column-head")!,
      title: words(c.querySelector("[data-part=column-title]")),
      count: Number(words(c.querySelector("[data-part=column-count]"))),
      yours: c.hasAttribute("data-yours"),
      tinted: c.hasAttribute("data-tint"),
      empty: c.querySelector("[data-part=column-empty]") ? words(c.querySelector("[data-part=column-empty]")) : null,
    })),
    lanes: Array.from(root.querySelectorAll("[data-lane]")).map((lane) => ({
      head: lane.querySelector("[data-part=lane-head]") ? words(lane.querySelector("[data-part=lane-head]")) : null,
      cells: Array.from(lane.querySelectorAll("[data-cell]")).map((cell) => ({
        column: cell.getAttribute("data-cell")!,
        cards: Array.from(cell.querySelectorAll("[data-card]")).map((card) => {
          const face = card.querySelector("[data-part=task-card]");
          const right = card.querySelector("[data-part=right]");
          return {
            id: card.getAttribute("data-card")!,
            number: words(card.querySelector("[data-part=number]")) || null,
            line: words(card.querySelector("[data-part=line]")),
            column: card.getAttribute("data-column")!,
            parent: card.querySelector("[data-part=focus]") !== null,
            dim: face?.hasAttribute("data-dim") === true,
            right: right ? words(right) : null,
            lit: face?.hasAttribute("data-lit") === true,
            meets: (card.getAttribute("data-meets") ?? "").split(",").filter((m) => m !== ""),
            selected: card.querySelector("[aria-current=true]") !== null,
          };
        }),
      })),
    })),
    proposed: Array.from(root.querySelectorAll("[data-proposed]")).map((p) => ({
      id: p.getAttribute("data-proposed")!,
      number: words(p.querySelector("[data-part=proposed-line] .tabular-nums")) || null,
      line: words(p.querySelector("[data-part=proposed-line] [data-part=line]")),
      words: words(p.querySelector("[data-part=proposed-words]")),
      approve: p.querySelector("[data-part=approve]") !== null,
    })),
    hovered,
    lit: cards.filter((c) => c.querySelector("[data-lit]") !== null).map((c) => c.getAttribute("data-card")!),
    draggable: root.querySelectorAll("[draggable=true]").length,
    empty: empty ? words(root) : null,
  };
}
