import { BarButton } from "@/components/BarButton.tsx";
import { Codicon } from "@/components/Codicon.tsx";
import { CrumbButton } from "../../canvas/top-bar/CrumbButton.tsx";
import { FoldedCrumbs } from "../../canvas/top-bar/FoldedCrumbs.tsx";
import { foldCrumbs } from "../../canvas/top-bar/foldCrumbs.ts";
import { useElementWidth } from "../../canvas/top-bar/useElementWidth.ts";
import { ChildCount } from "../../task/look/ChildCount.tsx";
import type { TaskCrumb } from "@vnoc/shared/tasks.ts";
import { focusSteps } from "./rows.ts";

/**
 * The TASKS tree's focus bar (docs/29-tasks/screens/02 §5), while the window has a focus: drawn as the Structure tree's (`../FocusBar.tsx`): `⌖`, the path, `←` one level up, `✕` clear. The path is the core's; its
 * steps fold from the left into `…` when it is narrow. `onJump`: the task to focus, or null for all of them.
 */
export function TaskFocusBar({ project, crumbs, onJump }: { project: string; crumbs: readonly TaskCrumb[]; onJump: (focus: string | null) => void }) {
  const [ref, width] = useElementWidth<HTMLDivElement>();
  const steps = focusSteps(project, crumbs);
  const { folded, shown } = foldCrumbs(steps, width);
  const jump = (depth: number) => onJump(steps[depth].to);
  const up = steps[steps.length - 2];
  return (
    <div ref={ref} data-part="focus-bar" className="relative flex h-[30px] flex-none items-center gap-0.5 border-b border-border px-1.5">
      <span className="flex size-[22px] flex-none items-center justify-center text-muted-foreground" title="the tree and the Tasks page are focused on this task">
        <Codicon name="target" className="text-[16px]" />
      </span>
      <nav aria-label="Focus" className="flex min-w-0 flex-1 items-center overflow-hidden">
        {folded.length > 0 && <FoldedCrumbs steps={folded} onJump={jump} />}
        {shown.map((s, i) => (
          <span key={s.id} data-crumb={s.to ?? "all"} className="flex min-w-0 items-center">
            {i > 0 && <Codicon name="chevron-right" className="flex-none text-[16px] text-muted-foreground" />}
            <CrumbButton label={s.label} title={s.label} current={s.depth === steps.length - 1} onClick={() => jump(s.depth)} />
            {s.children != null && <ChildCount of={s.children} />}
          </span>
        ))}
      </nav>
      <BarButton icon="arrow-left" label={`Back to ${up?.to == null ? "all tasks" : up.label}`} data-part="focus-up" onClick={() => onJump(up?.to ?? null)} />
      <BarButton icon="close" label="Clear focus" data-part="focus-clear" onClick={() => onJump(null)} />
    </div>
  );
}
