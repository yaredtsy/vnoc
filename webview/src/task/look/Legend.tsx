import type { TaskLegend } from "@vnoc/shared/tasks.ts";
import { RoleMark } from "./RoleMark.tsx";
import { StateMark } from "./StateMark.tsx";

/**
 * The legend (docs/29-tasks/screens/02 §4): `?` in the head of TASKS lists the nine marks of a state and the five of a role, each with its words. The marks and the words are the core's, sent with the tree: the
 * same words the rows use, so that nine marks and five roles are not learned by guessing.
 */
export function Legend({ legend }: { legend: TaskLegend }) {
  return (
    <div role="dialog" aria-label="What the marks mean" data-part="legend" className="absolute top-[22px] right-1 left-1 z-20 max-h-[calc(100%-26px)] overflow-y-auto rounded-md border border-border bg-popover p-2 text-[12px] text-popover-foreground shadow-md normal-case">
      <div className="mb-0.5 text-[10px] font-semibold tracking-wide text-muted-foreground uppercase">State</div>
      {legend.marks.map((m) => (
        <div key={m.state} data-part="legend-mark" className="flex items-baseline gap-1.5 leading-[18px]">
          <StateMark mark={m.mark} state={m.state} />
          <span className="w-[68px] flex-none font-semibold">{m.state}</span>
          <span className="min-w-0 text-muted-foreground">{m.words}</span>
        </div>
      ))}
      <div className="mt-1.5 mb-0.5 text-[10px] font-semibold tracking-wide text-muted-foreground uppercase">What a leaf does to its node</div>
      {legend.roles.map((r) => (
        <div key={r.role} data-part="legend-role" className="flex items-baseline gap-1.5 leading-[18px]">
          <RoleMark mark={r.mark} role={r.role} className="w-3.5" />
          <span className="w-[68px] flex-none font-semibold">{r.role}</span>
          <span className="min-w-0 text-muted-foreground">{r.words}</span>
        </div>
      ))}
    </div>
  );
}
