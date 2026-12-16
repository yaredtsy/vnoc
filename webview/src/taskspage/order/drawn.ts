// What the page tells the host's test suite of the Order it drew: each lane with the leaves in the columns they stand in, each arrow with how it was drawn (dashed, strong, dim), the arrow that was clicked and the words the page said
// of it, read back from the page itself (the suite cannot see it). Pure but for the element it reads.

import type { OrderDrawn } from "@vnoc/shared/tasks.ts";

const words = (el: Element | null | undefined): string => (el?.textContent ?? "").replace(/\s+/g, " ").trim();

/** The Order as drawn: null while it is not in the page. */
export function drawnOrder(page: Element | null, arrow: { from: string; to: string } | null = null, chained: string | null = null): OrderDrawn | null {
  const root = page?.querySelector("[data-part=order]");
  if (!root) return null;
  // the layer a part is set in: its own `z-index`, not the computed one (a window that is not in front runs no frames, so a computed value can still be the one before the last change)
  const z = (el: Element | null): number | null => {
    if (!el) return null;
    const v = Number.parseInt((el as HTMLElement | SVGElement).style.zIndex, 10);
    return Number.isNaN(v) ? 0 : v;
  };
  const leafEls = Array.from(root.querySelectorAll("[data-leaf]"));
  const chain = chainDrawn(root);
  // the lowest of the cards that are not in the picked chain (all of them when nothing is picked)
  const cards = leafEls.filter((l) => l.getAttribute("data-picked") !== "true").map((l) => z(l) ?? 0);
  const picked = words(root.querySelector("[data-part=order-picked]"));
  return {
    chain: words(root.querySelector("[data-part=order-chain]")),
    size: words(root.querySelector("[data-part=order-size]")),
    columns: Array.from(root.querySelectorAll("[data-column-head]")).map(words),
    lanes: Array.from(root.querySelectorAll("[data-lane]")).map((lane) => {
      const band = lane.querySelector("[data-band]");
      return {
        id: lane.getAttribute("data-lane")!,
        number: lane.getAttribute("data-number"),
        line: words(lane.querySelector("[data-part=lane-head] [data-part=line]")),
        due: lane.querySelector("[data-part=lane-due]") ? words(lane.querySelector("[data-part=lane-due]")) : null,
        commits: Array.from(lane.querySelectorAll("[data-part=lane-commit]")).map(words),
        depth: Number(lane.getAttribute("data-depth")),
        open: lane.getAttribute("data-open") === "true",
        summary: lane.querySelector("[data-part=lane-summary]") ? words(lane.querySelector("[data-part=lane-summary]")) : null,
        band: Array.from(lane.querySelectorAll("[data-band-cell]"))
          .filter((c) => words(c) !== "")
          .map((c) => `${c.getAttribute("data-band-cell")}:${words(c)}`),
        lit: band?.getAttribute("data-lit") === "true",
        dim: lane.querySelector("[data-part=lane-head]")?.getAttribute("data-dim") === "true",
        leaves: Array.from(lane.querySelectorAll("[data-leaf]")).map((leaf) => ({
          id: leaf.getAttribute("data-leaf")!,
          number: words(leaf.querySelector("[data-part=number]")) || null,
          line: words(leaf.querySelector("[data-part=line]")),
          column: Number(leaf.getAttribute("data-column")),
          waited: leaf.querySelector("[data-part=waited]") ? words(leaf.querySelector("[data-part=waited]")) : null,
          chain: leaf.getAttribute("data-chain") === "true",
          ringed: leaf.getAttribute("data-ringed") === "true",
          picked: leaf.getAttribute("data-picked") === "true",
          dim: leaf.getAttribute("data-dim") === "true",
          opaque: isOpaque(leaf),
          z: z(leaf) ?? 0,
          outside: Array.from(leaf.querySelectorAll("[data-part=outside]")).map(words),
        })),
      };
    }),
    arrows: Array.from(root.querySelectorAll("[data-arrow]")).map((a) => ({
      from: a.getAttribute("data-from")!,
      to: a.getAttribute("data-to")!,
      fromBand: a.getAttribute("data-from-band") === "true",
      toBand: a.getAttribute("data-to-band") === "true",
      count: Number(a.getAttribute("data-count")),
      countWords: a.querySelector("[data-part=arrow-count]") ? words(a.querySelector("[data-part=arrow-count]")) : null,
      chain: a.getAttribute("data-chain") === "true",
      byHand: a.getAttribute("data-by-hand") === "true",
      between: a.getAttribute("data-between") === "true",
      met: a.getAttribute("data-met") === "true",
      dashed: (a.querySelector("path")?.getAttribute("stroke-dasharray") ?? "") !== "",
      strong: Number(a.querySelector("path")?.getAttribute("stroke-width") ?? 0) > 2,
      picked: a.getAttribute("data-picked") === "true",
      dim: a.getAttribute("data-dim") === "true",
      layer: a.getAttribute("data-layer") === "over" ? ("over" as const) : ("under" as const),
    })),
    layers: {
      arrows: z(root.querySelector("svg[data-layer=under]")) ?? 0,
      cards: cards.length === 0 ? 0 : Math.min(...cards),
      pickedArrows: z(root.querySelector("svg[data-layer=over]")),
      pickedCards: leafEls.some((l) => l.getAttribute("data-picked") === "true") ? Math.max(...leafEls.filter((l) => l.getAttribute("data-picked") === "true").map((l) => z(l) ?? 0)) : null,
    },
    chained: arrow === null && chained === null ? null : { leaf: chained, arrow, leaves: chain.leaves, arrows: chain.arrows },
    picked: picked === "" ? null : picked,
    empty: root.querySelector("[data-empty]") ? words(root.querySelector("[data-empty]")) : null,
  };
}

/** What the page draws as the picked chain: the cards and arrows that are in it. */
function chainDrawn(root: Element): { leaves: number; arrows: number } {
  return { leaves: root.querySelectorAll("[data-leaf][data-picked=true]").length, arrows: root.querySelectorAll("[data-arrow][data-picked=true]").length };
}

/** Whether the card's paint covers what is under it: its background is an image (the opaque card paint) or a colour with no transparency. */
function isOpaque(el: Element): boolean {
  const style = getComputedStyle(el);
  return style.backgroundImage !== "none" || !/rgba\(.*,\s*0(\.\d+)?\)|transparent/.test(style.backgroundColor);
}
