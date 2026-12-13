import { cn } from "@/lib/utils.ts";
import { markColor } from "./marks.ts";

/**
 * The state mark (docs/29-tasks/screens/02 §4): `◇` proposed · `○` ready · `⊘` waiting · `◐` doing · `?` needs you · `◎` review · `✓` done · `◌` draft · `✕` dropped. The mark and the state's word are the
 * core's; the colour is the theme's.
 */
export function StateMark({ mark, state, className }: { mark: string; state: string; className?: string }) {
  const color = markColor(state);
  return (
    <span data-part="mark" aria-label={state} title={state} className={cn("w-3.5 flex-none text-center text-[12px]", color === undefined && "text-muted-foreground", className)} style={color === undefined ? undefined : { color }}>
      {mark}
    </span>
  );
}
