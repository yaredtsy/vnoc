import type { TaskPanel } from "@vnoc/shared/tasks.ts";
import { TaskRowView } from "../../sidebar/tasks/TaskRowView.tsx";
import { Rich } from "../../tour/stage/Rich.tsx";
import { selectTask } from "../store.ts";

/** A part's name, small and dim, above its lines. */
function Label({ children }: { children: string }) {
  return <div className="mb-0.5 text-[11px] font-bold tracking-wide text-muted-foreground uppercase">{children}</div>;
}

/**
 * The Brief tab (docs/29-tasks/screens/02 §4, 07 §8): left, the plan (`plan.md` rendered; for a leaf with none, its `why`); right, the brief's other parts in the brief's order, each line as the core gave it,
 * and for a parent its children as rows and the ones dropped under it. A click on a row selects that task. Nothing is made here: every word is the core's.
 */
export function BriefTab({ panel }: { panel: TaskPanel }) {
  return (
    <div className="flex min-h-0 flex-1" data-part="brief">
      {panel.words !== null && (
        <div data-part="plan" className="min-w-0 flex-[2] overflow-y-auto border-r border-r-border px-3 py-2 text-[13px]">
          <Label>Plan</Label>
          <Rich text={panel.words} />
        </div>
      )}
      <div data-part="parts" className="min-w-0 flex-[3] overflow-y-auto px-3 py-2">
        {panel.widest.length > 0 && (
          <div data-part="widest" className="mb-2">
            <Label>Widest ripples</Label>
            {panel.widest.map((w) => (
              <div key={w.id} data-part="wide" className="text-[12px] leading-[17px]">
                <span className="tabular-nums">{w.number}</span> {w.leaf} · {w.nodes} nodes{w.why !== null && ` · ${w.why}`}
                {w.said !== null && <span className="block pl-3 text-muted-foreground">“{w.said}”</span>}
              </div>
            ))}
          </div>
        )}
        {panel.parts.map((part) => (
          <div key={part.name} data-part={`part:${part.name}`} className="mb-2">
            <Label>{part.name}</Label>
            <pre className="m-0 font-[family-name:var(--editor-font)] text-[12px] leading-[17px] whitespace-pre-wrap">{part.lines.join("\n")}</pre>
          </div>
        ))}
        {panel.children.length > 0 && (
          <div data-part="children" className="mb-2">
            <Label>Under it</Label>
            {panel.children.map((row) => (
              <TaskRowView key={row.id} row={row} domId={`task-child-${row.id}`} open={false} selected={false} focused={false} onClick={() => selectTask(row.id)} onToggle={() => {}} />
            ))}
          </div>
        )}
        {panel.dropped.length > 0 && (
          <div data-part="dropped" className="mb-2 opacity-70">
            <Label>Dropped</Label>
            {panel.dropped.map((row) => (
              <TaskRowView key={row.id} row={row} domId={`task-dropped-${row.id}`} open={false} selected={false} focused={false} onClick={() => selectTask(row.id)} onToggle={() => {}} />
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
