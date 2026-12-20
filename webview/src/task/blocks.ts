// What the suite reads of the blocks of the Brief tab (docs/29-tasks/build/05 TK38b): their names and counts in the order they stand on the page, and the documents as drawn, read from the page as it is laid out and not from
// what the components mean to do.

import type { TaskDrawn } from "./drawn.ts";

/** Each block under `root`, in document order: its name, and the count at it (null: none). */
export function blocksOf(root: Element): TaskDrawn["blocks"] {
  return Array.from(root.querySelectorAll("[data-block]")).map((el) => {
    const count = el.querySelector("[data-part=block-count]")?.textContent?.trim();
    return { name: el.querySelector("[data-part=block-name]")?.textContent?.trim() ?? "", count: count === undefined || count === "" ? null : Number(count), waits: waitsOf(el) };
  });
}

/** What a *waits for* or *waited for by* block drew: how (`tree` or `flat`) and each line in order, with its depth, whether it is a group and open, and the core's words of a group. Null for any other block. */
function waitsOf(block: Element): NonNullable<TaskDrawn["blocks"][number]["waits"]> | null {
  const waits = block.querySelector("[data-part=waits]");
  if (!waits) return null;
  const grouped = Array.from(waits.querySelectorAll("[data-part=wait-item]"));
  // flat: the rows have no wrapper; each task row is a line at depth 0
  const items = grouped.length > 0 ? grouped : Array.from(waits.querySelectorAll("[data-task]"));
  return {
    mode: waits.getAttribute("data-mode") ?? "",
    items: items.map((el) => ({
      number: el.querySelector("[data-part=number]")?.textContent?.trim() ?? null,
      group: el.getAttribute("data-kind") === "group",
      open: el.getAttribute("data-open") === "true",
      depth: Number(el.getAttribute("data-depth") ?? 0),
      words: el.querySelector("[data-part=group-words]")?.textContent?.trim() ?? null,
    })),
  };
}

/** The lines of each document drawn, and whether **Show all** is there. */
export function docsShownOf(root: Element): TaskDrawn["docsShown"] {
  return Array.from(root.querySelectorAll("[data-part=document-text]")).map((text) => ({
    file: text.getAttribute("data-file") ?? "",
    lines: Number(text.getAttribute("data-lines")),
    showAll: text.closest("[data-part=document]")?.querySelector("[data-part=show-all]") != null,
  }));
}
