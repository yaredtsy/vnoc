import type { TaskChip } from "@vnoc/shared/tasks.ts";

/** A chip (docs/29-tasks/screens/02 §4): a small count with its mark: `↩ 1`. The mark, the count and what it counts are the core's; the others of the family (`! 2`, `? 1`, `◎ 1`) come with their steps. */
export function Chip({ chip }: { chip: TaskChip }) {
  return (
    <span data-part="chip" title={chip.words} className="flex-none rounded-full bg-[color:var(--card-badge-bg)] px-1 text-[10px] text-[color:var(--card-badge-fg)] tabular-nums">
      {chip.mark} {chip.count}
    </span>
  );
}
