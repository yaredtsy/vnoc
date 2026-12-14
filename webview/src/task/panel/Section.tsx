import type { ReactNode } from "react";

import { cn } from "@/lib/utils.ts";

/**
 * **A block of the panel** (docs/29-tasks/screens/02 §6, layout A of `screens/mockups/panel-layouts.html`): its name small and dim, its count (the core's) beside it, an action at the head's right when it has one,
 * space under, and a thin line between it and the next block. The name is a label of the page's; what is under it is the core's.
 */
export function Section({ name, part, count, action, className, children }: { name: string; part: string; count?: number | null; action?: ReactNode; className?: string; children: ReactNode }) {
  return (
    <section data-part={`section:${part}`} data-block={part} className={cn("border-b border-b-[color:var(--panel-line)] pt-2 pb-2.5 last:border-b-0", className)}>
      <div data-part="block-head" className="mb-1 flex items-baseline gap-1.5 text-[11px] font-semibold tracking-[0.06em] text-muted-foreground uppercase">
        <span data-part="block-name">{name}</span>
        {count !== undefined && count !== null && (
          <span data-part="block-count" className="font-normal tracking-normal text-[color:var(--panel-dim)] tabular-nums">
            {count}
          </span>
        )}
        {action !== undefined && <span className="ml-auto flex-none font-normal tracking-normal normal-case">{action}</span>}
      </div>
      {children}
    </section>
  );
}

/** A row of a block: its parts side by side on one line. */
export function Line({ children, className, part, indent }: { children: ReactNode; className?: string; part?: string; indent?: number }) {
  return (
    <div data-part={part} className={cn("flex min-w-0 items-baseline gap-1.5 py-0.5 text-[12px] leading-[18px]", className)} style={indent ? { paddingLeft: indent * 14 } : undefined}>
      {children}
    </div>
  );
}
