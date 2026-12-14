import { Button } from "@/components/ui/button.tsx";
import type { TaskPanel } from "@vnoc/shared/tasks.ts";
import { editPlan, editTask, openBrief } from "../../sidebar/tasks/store.ts";
import { Rich } from "../../tour/stage/Rich.tsx";
import { TaskRow } from "../look/TaskRow.tsx";
import { selectTask, setEditing, useTaskPanel } from "../store.ts";
import { Fields, Lists } from "./Lists.tsx";
import { Notices } from "./Notices.tsx";
import { Relations } from "./Relations.tsx";
import { Section } from "./Section.tsx";
import { Touches } from "./Touches.tsx";

/**
 * The Brief tab (docs/29-tasks/screens/02 §6, design/02 §4): **drawn from the core's sections** and never from the lines the command line prints. Left, what a person reads first: what it was sent back with, what
 * an agent left, then the why (one line) and the plan (`plan.md`, rendered). Right, the rest in the order of §6: touches, what it waits for and is waited for by, the check, the rules, the documents, the
 * fields; for a parent, its children as task rows with their bars and the ones dropped under it. At the foot, *As the agent reads it*. Nothing is made here: every word and count is the core's.
 */
export function BriefTab({ id, panel }: { id: string; panel: TaskPanel }) {
  const editing = useTaskPanel((s) => s.editing);
  const allows = panel.row.allows;
  const s = panel.sections;
  const left = s.sent_back !== null || s.handoff !== null || s.changed_since.length > 0 || s.why !== null || s.plan !== null || allows.plan;
  return (
    <div className="flex min-h-0 flex-1 flex-col" data-part="brief">
      <div className="flex min-h-0 flex-1">
        {left && (
          <div data-part="plan" className="flex min-w-0 flex-[2] flex-col overflow-y-auto border-r border-r-border px-3 py-2 text-[13px]">
            <Notices sections={s} />
            {s.why !== null && (
              <Section name="Why" part="why">
                <p data-part="why-line" className="m-0">
                  {s.why}
                </p>
              </Section>
            )}
            {(s.plan !== null || allows.plan) && (
              <Section name="Plan" part="plan" className="flex flex-1 flex-col">
                {s.plan !== null ? <Rich text={s.plan} /> : <p className="m-0 text-muted-foreground">No plan yet.</p>}
                {/* `✎ Edit plan` (screens/02 §6): the plan in an editor tab, saved through the core */}
                {allows.plan && (
                  <div className="mt-auto flex justify-end pt-1">
                    <Button type="button" variant="ghost" size="xs" data-part="edit-plan" onClick={() => editPlan(id)}>
                      ✎ Edit plan
                    </Button>
                  </div>
                )}
              </Section>
            )}
          </div>
        )}
        <div data-part="parts" className="min-w-0 flex-[3] overflow-y-auto px-3 py-2">
          {panel.widest.length > 0 && (
            <Section name="Widest ripples" part="widest">
              {panel.widest.map((w) => (
                <div key={w.id} data-part="wide" className="text-[12px] leading-[17px]">
                  <span className="tabular-nums">{w.number}</span> {w.leaf} · {w.nodes} nodes{w.why !== null && ` · ${w.why}`}
                  {w.said !== null && <span className="block pl-3 text-muted-foreground">“{w.said}”</span>}
                </div>
              ))}
            </Section>
          )}
          <Touches
            sections={s}
            editing={editing}
            onEdit={(node) => setEditing(`why:${node}`)}
            onKeep={(touch, text) => (setEditing(null), editTask(id, "why", text, touch.node.address))}
            onCancel={() => setEditing(null)}
          />
          <Relations name="Waits for" part="waits-for" rows={s.waits_for} />
          <Relations name="Waited for by" part="waited-for-by" rows={s.waited_for_by} />
          {panel.children.length > 0 && (
            <Section name="Under it" part="children">
              {panel.children.map((row) => (
                <TaskRow key={row.id} list face={row} kind={row.kind} selected={false} focused={false} onClick={() => selectTask(row.id)} />
              ))}
            </Section>
          )}
          {panel.dropped.length > 0 && (
            <Section name="Dropped" part="dropped" className="opacity-70">
              {panel.dropped.map((row) => (
                <TaskRow key={row.id} list face={row} kind={row.kind} selected={false} focused={false} onClick={() => selectTask(row.id)} />
              ))}
            </Section>
          )}
          <Lists id={id} sections={s} canEditRules={allows.rules} />
          <Fields sections={s} />
        </div>
      </div>
      {/* the brief the agent gets, whole, to search and keep beside the code (`vnoc-task:/<id>/brief.txt`) */}
      <div className="flex h-[22px] flex-none items-center border-t border-t-border px-3 text-[12px]">
        <button type="button" data-part="agent-brief" className="text-muted-foreground underline-offset-2 hover:text-foreground hover:underline" onClick={() => openBrief(id)}>
          As the agent reads it ↗
        </button>
      </div>
    </div>
  );
}
