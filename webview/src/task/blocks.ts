// What the suite reads of the blocks of the Brief tab (docs/29-tasks/build/05 TK38b): their names and counts in the order they stand on the page, and the plan as drawn, read from the page as it is laid out and not from
// what the components mean to do.

import type { TaskDrawn } from "./drawn.ts";

/** Each block under `root`, in document order: its name, and the count at it (null: none). */
export function blocksOf(root: Element): TaskDrawn["blocks"] {
  return Array.from(root.querySelectorAll("[data-block]")).map((el) => {
    const count = el.querySelector("[data-part=block-count]")?.textContent?.trim();
    return { name: el.querySelector("[data-part=block-name]")?.textContent?.trim() ?? "", count: count === undefined || count === "" ? null : Number(count) };
  });
}

/** The lines of the plan drawn, and whether **Show all** is there. */
export function planShownOf(root: Element): TaskDrawn["planShown"] {
  const text = root.querySelector("[data-part=plan-text]");
  if (!text) return null;
  return { lines: Number(text.getAttribute("data-lines")), showAll: root.querySelector("[data-part=show-all]") !== null };
}
