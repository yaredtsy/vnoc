import { useEffect, useRef } from "react";
import type { ReactNode } from "react";

import { cn } from "@/lib/utils.ts";
import { setHelp, usePage } from "../store.ts";

/**
 * One part of the Overview as a **box** (docs/29-tasks/screens/02 §5.1, *its look*): a visible edge, its head (the name small and dim in capitals, its count and a `?`), and its rows, which scroll inside the
 * box when there are more than about eight, so that the page stays still. The core sends every row; the head says how many there are. When there is none the box says so in the core's own words (`empty`). The suite reads the
 * box back from the page as drawn, by `data-overview` and `data-part=box-body`.
 *
 * **The `?` in the head** (TK33f) opens a card over the box (it floats under the head, over what is below, and is not clipped by a short box) with `about`: the core's words for what the box shows, in what order, and what a click on a row does. One card is open at a time; `Esc` or a click outside closes it.
 * **No head has a hint of its own**: no word of a box is the page's.
 *
 * The box is as high as its rows up to `max` (eight rows of the task row by default), and gives way when the column is short: it has a floor, the head and a row. *Your turn* does not give way (screens/02 §5.1: never below the fold).
 */
export function Part({ name, title, about, count, empty, children, className, max = "max-h-[11rem]" }: { name: string; title: string; about: string; count: number | null; empty?: string | null; children?: ReactNode; className?: string; max?: string }) {
  const open = usePage((s) => s.help === name);
  const box = useRef<HTMLElement>(null);
  // Esc, or a click outside the card and its `?`, closes it
  useEffect(() => {
    if (!open) return;
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setHelp(null);
    const away = (e: PointerEvent) => !(e.target as Element).closest("[data-part=box-help], [data-part=box-help-card]") && setHelp(null);
    window.addEventListener("keydown", esc);
    document.addEventListener("pointerdown", away);
    return () => (window.removeEventListener("keydown", esc), document.removeEventListener("pointerdown", away));
  }, [open]);
  return (
    <section ref={box} data-part="overview-part" data-overview={name} data-count={count ?? undefined} aria-label={title} className={cn("relative flex min-h-[4.5rem] min-w-0 flex-col rounded-md border border-border", open ? "z-20" : "overflow-hidden", className)}>
      <h2 className="flex flex-none items-baseline gap-2 border-b border-b-border px-2.5 py-1 text-[11px] tracking-wide text-muted-foreground uppercase">
        <span data-part="part-title" className="font-semibold">
          {title}
        </span>
        {count !== null && count > 0 && (
          <span data-part="part-count" className="tabular-nums">
            {count}
          </span>
        )}
        <button type="button" data-part="box-help" aria-label="What this box shows" aria-expanded={open} title="What this box shows" className={cn("ml-auto flex size-4 flex-none items-center justify-center self-center rounded-full border border-border text-[10px] leading-none font-semibold normal-case hover:bg-toolbar-hover", open && "bg-toolbar-hover text-foreground")} onClick={() => setHelp(name)}>
          ?
        </button>
      </h2>
      <div data-part="box-body" className={cn("flex min-h-0 flex-1 flex-col overflow-y-auto px-2 py-0.5", max)}>
        {children}
        {empty != null && (
          <p data-empty className="text-[12px] text-muted-foreground">
            {empty}
          </p>
        )}
      </div>
      {open && (
        <div data-part="box-help-card" role="dialog" aria-label={`About ${title}`} className="absolute inset-x-0 top-[26px] z-10 max-h-64 overflow-y-auto rounded-b-md border border-border bg-popover px-2.5 py-1.5 text-[12px] leading-snug text-popover-foreground normal-case shadow-lg">
          {about}
        </div>
      )}
    </section>
  );
}
