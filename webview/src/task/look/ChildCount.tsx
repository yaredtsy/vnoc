import type { TaskChildCount } from "@vnoc/shared/tasks.ts";

/**
 * A parent outside its limit of children (docs/29-tasks/build/06 FR8): **a dim count after its name**, its tooltip *7 children: the limit is 2–5*. No colour and no sign: it is said, never refused, and a row that is
 * outside is not an error. Which parents, the count and the words are the core's; the page only draws them quiet.
 */
export function ChildCount({ of }: { of: TaskChildCount }) {
  return (
    <span data-part="children" data-situation={of.situation} title={of.words} className="flex-none text-[11px] text-muted-foreground tabular-nums">
      {of.count}
    </span>
  );
}
