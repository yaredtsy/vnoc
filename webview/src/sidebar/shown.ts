// What the window suite reads of a structure row's width (docs/29-tasks/build/05 TK25c): where each part of the row stands across it, and which characters of its name show. The suite cannot look at the page, so the page
// says it, measured as laid out (the same measures TASKS's rows give: `task/shown.ts`).

import type { Notes } from "@vnoc/shared/messages.ts";
import { across, fitting } from "../task/shown.ts";

export type StructureShown = Extract<Notes, { type: "structureShown" }>["rows"][number];

/** The name as it shows, and where each part of the row's right side stands in px from its left edge (`null`: the row has none), with the column kept for the buttons and whether they show in it. */
export function structureRowShown(row: Element): StructureShown {
  const name = row.querySelector("[data-part=name]");
  const text = name && (document.createTreeWalker(name, NodeFilter.SHOW_TEXT).nextNode() as Text | null);
  const actions = row.querySelector("[data-part=row-actions]");
  const at = across(row, actions);
  return {
    id: row.getAttribute("data-row") ?? "",
    name: name && text ? fitting(text, name, row) : "",
    boxes: {
      description: across(row, row.querySelector("[data-part=description]")),
      marks: across(row, row.querySelector("[data-part=marks]")),
      state: across(row, row.querySelector("[data-part=state]")),
      tours: across(row, row.querySelector("[data-part=tours]")),
      cursor: across(row, row.querySelector("[data-part=cursor]")),
      // shown: the row is hovered or selected, or the suite holds it hovered (the state, not a computed `visibility`: a window that is not in front runs no frames)
      actions: actions === null || at === null ? null : { at, shown: actions.hasAttribute("data-held") || actions.getAttribute("data-on") === "true" || row.matches(":hover") },
    },
  };
}
