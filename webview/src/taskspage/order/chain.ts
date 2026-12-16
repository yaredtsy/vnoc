// Which chain the Order draws: the core's `selection`, when it is the chain of what the page asked for, and the layers the Order stacks (docs/29-tasks/build/05 TK34c). Nothing here is computed: the core made the chain.

import type { TaskOrderSelection, TasksOrder } from "@vnoc/shared/tasks.ts";

/** An arrow by its two ends. */
export const key = (a: { from: string; to: string }) => `${a.from}:${a.to}`;

/** The layers, bottom to top: every arrow · every card · the picked chain's arrows · the picked chain's cards. A card is above every arrow; the chain's arrows are above the dim cards and under the cards of their own chain. */
export const LAYER = { arrows: 1, cards: 2, pickedArrows: 3, pickedCards: 4 } as const;

/** What the core said of the chain, when it is the chain of what the page asked for (the answer on the page may be the one before the click). */
export function chainOf(view: Pick<TasksOrder, "selection">, picked: { from: string; to: string } | null, chained: string | null): TaskOrderSelection | null {
  const sel = view.selection;
  if (!sel) return null;
  if (chained !== null) return sel.of.leaf === chained ? sel : null;
  if (picked !== null) return sel.of.arrow && key(sel.of.arrow) === key(picked) ? sel : null;
  return null;
}

