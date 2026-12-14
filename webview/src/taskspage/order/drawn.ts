// What the page tells the host's test suite of the Order it drew: each lane with the leaves in the columns they stand in, each arrow with how it was drawn (dashed, strong, dim), the arrow that was clicked and the words the page said
// of it, read back from the page itself (the suite cannot see it). Pure but for the element it reads.

import type { OrderDrawn } from "@vnoc/shared/tasks.ts";

const words = (el: Element | null | undefined): string => (el?.textContent ?? "").replace(/\s+/g, " ").trim();

/** The Order as drawn: null while it is not in the page. */
export function drawnOrder(page: Element | null): OrderDrawn | null {
  const root = page?.querySelector("[data-part=order]");
  if (!root) return null;
  const picked = words(root.querySelector("[data-part=order-picked]"));
  return {
    chain: words(root.querySelector("[data-part=order-chain]")),
    size: words(root.querySelector("[data-part=order-size]")),
    columns: Array.from(root.querySelectorAll("[data-column-head]")).map(words),
    lanes: Array.from(root.querySelectorAll("[data-lane]")).map((lane) => ({
      id: lane.getAttribute("data-lane")!,
      number: lane.getAttribute("data-number"),
      line: words(lane.querySelector("[data-part=lane-head] [data-part=line]")),
      due: lane.querySelector("[data-part=lane-due]") ? words(lane.querySelector("[data-part=lane-due]")) : null,
      commits: Array.from(lane.querySelectorAll("[data-part=lane-commit]")).map(words),
      leaves: Array.from(lane.querySelectorAll("[data-leaf]")).map((leaf) => ({
        id: leaf.getAttribute("data-leaf")!,
        number: words(leaf.querySelector("[data-part=number]")) || null,
        line: words(leaf.querySelector("[data-part=line]")),
        column: Number(leaf.getAttribute("data-column")),
        waited: leaf.querySelector("[data-part=waited]") ? words(leaf.querySelector("[data-part=waited]")) : null,
        chain: leaf.getAttribute("data-chain") === "true",
        ringed: leaf.getAttribute("data-ringed") === "true",
        outside: Array.from(leaf.querySelectorAll("[data-part=outside]")).map(words),
      })),
    })),
    arrows: Array.from(root.querySelectorAll("[data-arrow]")).map((a) => ({
      from: a.getAttribute("data-from")!,
      to: a.getAttribute("data-to")!,
      chain: a.getAttribute("data-chain") === "true",
      byHand: a.getAttribute("data-by-hand") === "true",
      between: a.getAttribute("data-between") === "true",
      met: a.getAttribute("data-met") === "true",
      dashed: (a.querySelector("path")?.getAttribute("stroke-dasharray") ?? "") !== "",
      strong: Number(a.querySelector("path")?.getAttribute("stroke-width") ?? 0) > 2,
    })),
    picked: picked === "" ? null : picked,
    empty: root.querySelector("[data-empty]") ? words(root.querySelector("[data-empty]")) : null,
  };
}
