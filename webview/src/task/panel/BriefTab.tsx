import { Button } from "@/components/ui/button.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskPanel } from "@vnoc/shared/tasks.ts";
import { editPlan, editTask, openBrief } from "../../sidebar/tasks/store.ts";
import { Rich } from "../../tour/stage/Rich.tsx";
import { TaskRow } from "../look/TaskRow.tsx";
import { selectTask, setEditing, togglePlanAll, useTaskPanel } from "../store.ts";
import { Fields, Lists } from "./Lists.tsx";
import { InPlace } from "./InPlace.tsx";
import { Notices } from "./Notices.tsx";
import { Relations } from "./Relations.tsx";
import { Section } from "./Section.tsx";
import { Touches } from "./Touches.tsx";

/**
 * The Brief tab (docs/29-tasks/screens/02 §6, design/02 §4): **layout A of `screens/mockups/panel-layouts.html`**, drawn from the core's sections and never from the lines the command line prints. Each part is a block
 * with its name, its count, space and a thin line. In the dock the words stand on the left (what it was sent back with, what an agent left, the description, the plan) and the other blocks on the right: touches, what it
 * waits for and is waited for by, the check, the rules, the documents, the fields; for a parent, its children as task rows with their bars and the ones dropped under it. On the Tasks page they are one column. A plan
 * of more than 8 lines shows them and **Show all**. At the foot, *As the agent reads it*. Nothing is made here: every word, count and row is the core's.
 */
export function BriefTab({ id, panel, columns }: { id: string; panel: TaskPanel; columns: boolean }) {
  const editing = useTaskPanel((s) => s.editing);
  const planAll = useTaskPanel((s) => s.planAll);
  const allows = panel.row.allows;
  const s = panel.sections;
  const counts = panel.counts;
  const left = s.sent_back !== null || s.handoff !== null || s.changed_since.length > 0 || s.description !== null || allows.description || s.plan !== null || allows.plan;
  // the plan as it is drawn: all of it, or the first lines the core gave while it is cut
  const cut = s.plan_head !== null && !planAll;
  const planText = cut ? s.plan_head : s.plan;
  return (
    <div className="flex min-h-0 flex-1 flex-col" data-part="brief">
      <div className={cn("min-h-0 flex-1", columns ? "flex" : "flex flex-col overflow-y-auto")}>
        {left && (
          <div data-part="plan" className={cn("px-3.5 py-1 text-[13px] [&>section]:border-b-0", columns ? "flex min-w-0 flex-[2] flex-col overflow-y-auto border-r border-r-[color:var(--panel-line)]" : "flex-none border-b border-b-[color:var(--panel-line)]")}>
            <Notices sections={s} />
            {(s.description !== null || allows.description) && (
              <Section name="Description" part="description">
                {editing === "description" ? (
                  // a description that is the one above is not the task's own: the box starts empty, and what is typed becomes its own
                  <InPlace initial={s.description_from === null ? (s.description ?? "") : ""} label="Description" onKeep={(text) => (setEditing(null), editTask(id, "description", text))} onCancel={() => setEditing(null)} />
                ) : (
                  <p data-part="description-line" className="m-0 text-[14px] leading-[1.5]">
                    {s.description}
                    {/* the core says where it is from: the page draws the words and selects that task on a click */}
                    {s.description_from !== null && (
                      <button type="button" data-part="description-from" title={`The description of ${s.description_from.title}`} className="ml-1.5 text-[12px] text-muted-foreground underline-offset-2 hover:text-foreground hover:underline" onClick={() => selectTask(s.description_from?.id ?? id)}>
                        (from {s.description_from.title})
                      </button>
                    )}
                    {allows.description && (
                      <button type="button" data-part="edit-description" title="Edit the description" className="ml-1.5 text-[12px] text-muted-foreground hover:text-foreground" onClick={() => setEditing("description")}>
                        ✎
                      </button>
                    )}
                  </p>
                )}
              </Section>
            )}
            {(s.plan !== null || allows.plan) && (
              <Section name="Plan" part="plan" className="flex flex-1 flex-col">
                {planText !== null ? (
                  <div data-part="plan-text" data-lines={cut ? planText.split("\n").length : s.plan_lines}>
                    <Rich text={planText} />
                  </div>
                ) : (
                  <p className="m-0 text-muted-foreground">No plan yet.</p>
                )}
                <div className="mt-auto flex items-center justify-between pt-1">
                  {s.plan_head !== null ? (
                    <Button type="button" variant="ghost" size="xs" data-part="show-all" onClick={togglePlanAll}>
                      {planAll ? "Show less" : `Show all ${s.plan_lines} lines`}
                    </Button>
                  ) : (
                    <span />
                  )}
                  {/* `✎ Edit plan` (screens/02 §6): the plan in an editor tab, saved through the core */}
                  {allows.plan && (
                    <Button type="button" variant="ghost" size="xs" data-part="edit-plan" onClick={() => editPlan(id)}>
                      ✎ Edit plan
                    </Button>
                  )}
                </div>
              </Section>
            )}
          </div>
        )}
        <div data-part="parts" className={cn("px-3.5 pt-0.5 pb-2", columns ? "min-w-0 flex-[3] overflow-y-auto" : "flex-none")}>
          {panel.widest.length > 0 && (
            <Section name="Widest ripples" part="widest">
              {panel.widest.map((w) => (
                <div key={w.id} data-part="wide" className="py-0.5 text-[12px] leading-[17px]">
                  <span className="tabular-nums">{w.number}</span> {w.leaf} · {w.nodes} nodes{w.why !== null && ` · ${w.why}`}
                  {w.said !== null && <span className="block pl-8 text-muted-foreground">“{w.said}”</span>}
                </div>
              ))}
            </Section>
          )}
          <Touches
            sections={s}
            counts={counts}
            editing={editing}
            onEdit={(node) => setEditing(`why:${node}`)}
            onKeep={(touch, text) => (setEditing(null), editTask(id, "why", text, touch.node.address))}
            onCancel={() => setEditing(null)}
          />
          {panel.children.length > 0 && (
            <Section name="Under it" part="children" count={counts.under}>
              {panel.children.map((row) => (
                <TaskRow key={row.id} list flush face={row} kind={row.kind} selected={false} focused={false} onClick={() => selectTask(row.id)} />
              ))}
            </Section>
          )}
          {panel.dropped.length > 0 && (
            <Section name="Dropped" part="dropped" count={counts.dropped} className="opacity-70">
              {panel.dropped.map((row) => (
                <TaskRow key={row.id} list flush face={row} kind={row.kind} selected={false} focused={false} onClick={() => selectTask(row.id)} />
              ))}
            </Section>
          )}
          <Relations name="Waits for" part="waits-for" count={counts.waits_for} waits={s.waits_for} />
          <Relations name="Waited for by" part="waited-for-by" count={counts.waited_for_by} waits={s.waited_for_by} />
          <Lists id={id} sections={s} counts={counts} canEditRules={allows.rules} />
          <Fields sections={s} />
        </div>
      </div>
      {/* the brief the agent gets, whole, to search and keep beside the code (`vnoc-task:/<id>/brief.txt`) */}
      <div className="flex h-[22px] flex-none items-center border-t border-t-[color:var(--panel-line)] px-3 text-[12px]">
        <button type="button" data-part="agent-brief" className="text-muted-foreground underline-offset-2 hover:text-foreground hover:underline" onClick={() => openBrief(id)}>
          As the agent reads it ↗
        </button>
      </div>
    </div>
  );
}
