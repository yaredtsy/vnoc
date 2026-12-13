import { Button } from "@/components/ui/button.tsx";
import type { TaskPanel } from "@vnoc/shared/tasks.ts";
import { doButton } from "../../sidebar/tasks/store.ts";

/**
 * The strip of the panel's verbs (docs/29-tasks/screens/01 §6, TK24): what a proposed plan would do, in one line, and the buttons the core gave this task, in its order and no others. A click sends the button's
 * verb back (`taskDo`): the host asks what the button says to ask, and the core does it. Which verbs a task has is the core's: nothing is decided here.
 */
export function Actions({ id, panel }: { id: string; panel: TaskPanel }) {
  if (panel.plan === null && panel.buttons.length === 0) return null;
  return (
    <div data-part="actions" className="flex min-h-[28px] flex-none flex-wrap items-center gap-1.5 border-b border-b-border px-3 py-0.5">
      {panel.plan !== null && (
        <span data-part="plan-summary" className="mr-1 min-w-0 truncate text-[12px] text-muted-foreground">
          {panel.plan.text}
        </span>
      )}
      <span className="min-w-0 flex-1" />
      {panel.buttons.map((b) => (
        <Button key={b.verb} type="button" variant={b.primary ? "default" : "outline"} size="xs" data-verb={b.verb} onClick={() => doButton(id, b)}>
          {b.label}
        </Button>
      ))}
    </div>
  );
}
