// The suite's way to open a group of the waits: by the number of its task, in either block. Pure, so that which group a number names is a test.

import type { TaskSections, TaskWaitItem } from "@vnoc/shared/tasks.ts";

const find = (items: readonly TaskWaitItem[], number: string, part: string): string | null => {
  for (const item of items) {
    if (item.kind !== "group") continue;
    if (item.row.number === number) return `${part}:${item.row.id}`;
    const inner = find(item.items, number, part);
    if (inner !== null) return inner;
  }
  return null;
};

/** The key of the group whose task is numbered `number`, in *waits for* or else *waited for by*; null when no group has it. */
export const waitGroupKey = (s: TaskSections, number: string): string | null => find(s.waits_for.tree, number, "waits-for") ?? find(s.waited_for_by.tree, number, "waited-for-by");
