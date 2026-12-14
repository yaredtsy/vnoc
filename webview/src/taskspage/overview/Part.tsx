import type { ReactNode } from "react";

import { cn } from "@/lib/utils.ts";

/**
 * One part of the Overview as a **box** (docs/29-tasks/screens/02 §5.1, *its look*): a visible edge, its head (the name small and dim in capitals, its count and a few words of what it is), and its rows, which scroll inside the
 * box when there are more than about eight, so that the page stays still. The core sends every row; the head says how many there are. When there is none the box says so in the core's own words (`empty`). The suite reads the
 * box back from the page as drawn, by `data-overview` and `data-part=box-body`.
 *
 * The box is as high as its rows up to `max` (eight rows of the task row by default), and gives way when the column is short: it has a floor, the head and a row. *Your turn* does not give way (screens/02 §5.1: never below the fold).
 */
export function Part({ name, title, hint, count, empty, children, className, max = "max-h-[11rem]" }: { name: string; title: string; hint?: string; count: number | null; empty?: string | null; children?: ReactNode; className?: string; max?: string }) {
  return (
    <section data-part="overview-part" data-overview={name} data-count={count ?? undefined} aria-label={title} className={cn("flex min-h-[4.5rem] min-w-0 flex-col overflow-hidden rounded-md border border-border", className)}>
      <h2 className="flex flex-none items-baseline gap-2 border-b border-b-border px-2.5 py-1 text-[11px] tracking-wide text-muted-foreground uppercase">
        <span data-part="part-title" className="font-semibold">
          {title}
        </span>
        {count !== null && count > 0 && (
          <span data-part="part-count" className="tabular-nums">
            {count}
          </span>
        )}
        {hint !== undefined && <span className="tracking-normal normal-case">{hint}</span>}
      </h2>
      <div data-part="box-body" className={cn("flex min-h-0 flex-1 flex-col overflow-y-auto px-2 py-0.5", max)}>
        {children}
        {empty != null && (
          <p data-empty className="text-[12px] text-muted-foreground">
            {empty}
          </p>
        )}
      </div>
    </section>
  );
}
