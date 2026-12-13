import type { ReactNode } from "react";

import { cn } from "@/lib/utils.ts";

/** A section's name, small and dim, above its rows (docs/29-tasks/screens/02 §6: *a section's name small and dim, its rows as rows, not as text blocks*). The name is a label of the page's; what is under it is the core's. */
export function Section({ name, part, className, children }: { name: string; part: string; className?: string; children: ReactNode }) {
  return (
    <section data-part={`section:${part}`} className={cn("mb-2", className)}>
      <div className="mb-0.5 text-[10px] font-semibold tracking-wide text-muted-foreground uppercase">{name}</div>
      {children}
    </section>
  );
}

/** A row of a section: its parts side by side on one line, as a list is. */
export function Line({ children, className, part, indent }: { children: ReactNode; className?: string; part?: string; indent?: number }) {
  return (
    <div data-part={part} className={cn("flex min-w-0 items-baseline gap-1.5 text-[12px] leading-[18px]", className)} style={indent ? { paddingLeft: indent * 14 } : undefined}>
      {children}
    </div>
  );
}
