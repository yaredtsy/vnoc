import type { ReactNode } from "react";

import { cn } from "@/lib/utils.ts";

/**
 * One part of the Overview (docs/29-tasks/screens/02 §5.1): its name small and dim in capitals, its count and a few words of what it is, then its rows. When it has none it says so in the core's own words
 * (`empty`); when the core cut it, it says how many are left (`more`). The suite reads the part back from the page as drawn, by `data-overview`.
 */
export function Part({ name, title, hint, count, empty, more, children, className }: { name: string; title: string; hint?: string; count: number | null; empty?: string | null; more?: string | null; children?: ReactNode; className?: string }) {
  return (
    <section data-part="overview-part" data-overview={name} data-count={count ?? undefined} aria-label={title} className={cn("flex min-w-0 flex-col gap-1", className)}>
      <h2 className="flex items-baseline gap-2 text-[11px] tracking-wide text-muted-foreground uppercase">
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
      {children}
      {empty != null && (
        <p data-empty className="text-[12px] text-muted-foreground">
          {empty}
        </p>
      )}
      {more != null && (
        <p data-more className="text-[11px] text-muted-foreground">
          {more}
        </p>
      )}
    </section>
  );
}
