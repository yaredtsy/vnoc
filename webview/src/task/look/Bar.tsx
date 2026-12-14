import { cn } from "@/lib/utils.ts";
import type { TaskBarPiece } from "@vnoc/shared/tasks.ts";
import { markColor } from "./marks.ts";

/** The bar is drawn when the row it is in is at least this wide, and not before: a narrow row gives it up first (`TaskRow`). */
const BAR_FROM = "@min-[300px]/row:flex";

/**
 * The bar (docs/29-tasks/screens/02 §4): one piece for each leaf under a parent, coloured by its state, in the order the core gave (done first). A piece is as wide as the leaves it stands for, so the bar
 * is the same length for every parent: the core's counts are all it draws. Colours are the state marks' (a theme's); the quiet states are dim. A row gives it up first when it is narrow; `plain` is the bar of a head or a card, which
 * is drawn whatever the width of the box.
 */
export function Bar({ pieces, className, plain }: { pieces: readonly TaskBarPiece[]; className?: string; plain?: boolean }) {
  if (pieces.length === 0) return null;
  return (
    <span data-part="bar" role="img" aria-label={pieces.map((p) => `${p.count} ${p.state}`).join(", ")} title={pieces.map((p) => `${p.count} ${p.state}`).join(" · ")} className={cn("h-1.5 w-8 flex-none gap-px overflow-hidden rounded-sm", plain ? "flex" : `hidden ${BAR_FROM}`, className)}>
      {pieces.map((p) => (
        <span key={p.state} data-state={p.state} data-count={p.count} className="h-full" style={{ flexGrow: p.count, flexBasis: 0, background: markColor(p.state) ?? "var(--muted-foreground)", opacity: markColor(p.state) === undefined ? 0.35 : 1 }} />
      ))}
    </span>
  );
}
