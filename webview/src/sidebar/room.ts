// The room a structure row keeps at its end for its buttons (docs/29-tasks/build/05 TK25c, the rule of TASKS's rows, TK38c): exactly as many buttons as it can show, so that a hover covers nothing of the row's right side and moves nothing.
import type { Placed } from "../canvas/layout.ts";
import { cardButtons } from "../node-card/cardButtons.ts";

/** One of the row's buttons is 22 px wide (`ActionStrip`'s `size-[22px]`). */
export const BUTTON_W = 22;

/** The buttons a row can show: the card's, as a sidebar row has them (`cardButtons`); a ghost has none, and so does the opened folder. */
export function rowButtons(node: Pick<Placed, "id" | "kind" | "range" | "role" | "key">, focusRoot: boolean, ghost: boolean): number {
  return ghost ? 0 : cardButtons(node, focusRoot, "sidebar").length;
}

/** The width of the column kept for them, in px. */
export const keptRoom = (buttons: number): number => buttons * BUTTON_W;
