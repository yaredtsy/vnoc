import { useEffect, useRef } from "react";

import type { TaskButton } from "@vnoc/shared/tasks.ts";
import { BarButton } from "@/components/BarButton.tsx";
import { cn } from "@/lib/utils.ts";
import { on, post } from "../host.ts";
import { markColor } from "../sidebar/tasks/look.ts";
import { doButton, editPlan, editTask } from "../sidebar/tasks/store.ts";
import { Actions } from "./panel/Actions.tsx";
import { InPlace } from "./panel/InPlace.tsx";
import { BriefTab } from "./panel/BriefTab.tsx";
import { LogTab } from "./panel/LogTab.tsx";
import { drawnOf } from "./drawn.ts";
import { closePanel, copyHandover, setEditing, setTab, useTaskPanel } from "./store.ts";

/**
 * The task panel (docs/29-tasks/screens/01 §2, 02 §4, 07 §8): the dock under the canvas while a task is selected. Its head is the task's row (number, role, line, state, who has it), `▶` copies the words
 * that hand it to an agent, ✕ closes it. Two tabs: **Brief** (the plan, and the brief's other parts) and **Log** (oldest first). It draws what `vnoc/task` gave and decides nothing.
 */
export function TaskPanel() {
  const selected = useTaskPanel((s) => s.selected);
  const answer = useTaskPanel((s) => s.answer);
  const tab = useTaskPanel((s) => s.tab);
  const copied = useTaskPanel((s) => s.copied);
  const editing = useTaskPanel((s) => s.editing);
  // what the suite reads of what was drawn
  useEffect(() => post(drawnOf(selected, answer, tab, copied)), [selected, answer, tab, copied]);
  // the extension's test suite cannot click in a webview: it sends the click
  const handover = useRef<string | null>(null);
  handover.current = answer?.task?.handover ?? null;
  const latest = useRef<{ id: string | null; buttons: TaskButton[] }>({ id: null, buttons: [] });
  latest.current = { id: selected, buttons: answer?.task?.buttons ?? [] };
  // the task as the core gave it, for the keys of the suite that edit it: only an edit the core allows has a control, so only that is done
  const held = useRef(answer?.task ?? null);
  held.current = answer?.task ?? null;
  useEffect(
    () =>
      on("viewCommand", ({ name, key }) => {
        if (name !== "tasksClick" || !key) return;
        if (key === "tab:brief" || key === "tab:log") setTab(key === "tab:log" ? "log" : "brief");
        else if (key === "close") closePanel();
        // an edit made in place, as typing in the box and Enter does: `title:<text>`, `why:<n>:<text>` (the n-th touch), `editplan`
        else if (key.startsWith("title:") && held.current?.row.allows.title && latest.current.id !== null) editTask(latest.current.id, "title", key.slice("title:".length));
        else if (key.startsWith("why:") && held.current?.row.allows.why && latest.current.id !== null) {
          const [, n, ...text] = key.split(":");
          const touch = held.current.touches[Number(n)];
          if (touch) editTask(latest.current.id, "why", text.join(":"), touch.node);
        } else if (key === "editplan" && held.current?.row.allows.plan && latest.current.id !== null) editPlan(latest.current.id);
        else if (key === "handover" && handover.current !== null) copyHandover(handover.current);
        else if (key.startsWith("verb:")) {
          // a click on one of the panel's buttons, by its verb: only a button the core gave is there to click
          const button = latest.current.buttons.find((b) => b.verb === key.slice("verb:".length));
          if (button && latest.current.id !== null) doButton(latest.current.id, button);
        }
      }),
    [],
  );
  if (selected === null) return null;
  const panel = answer?.task ?? null;
  const row = panel?.row ?? null;
  return (
    <section aria-label="Task" data-part="task-panel" className="relative flex h-[260px] min-h-0 flex-none flex-col border-t border-t-[color:var(--vscode-panel-border,var(--border))] bg-[color:var(--vscode-panel-background,var(--background))] text-foreground">
      <div className="flex h-[30px] flex-none items-center gap-2 px-3 whitespace-nowrap" data-part="head">
        {row ? (
          <>
            <span data-part="mark" className="flex-none" style={{ color: markColor(row.state) }}>
              {row.mark}
            </span>
            {row.number !== null && <span className="flex-none font-semibold tabular-nums">{row.number}</span>}
            {row.role !== null && <span className="flex-none text-muted-foreground">{row.role}</span>}
            {editing === "title" && panel ? (
              <InPlace
                initial={panel.title}
                label="Title"
                onKeep={(text) => (setEditing(null), editTask(selected, "title", text))}
                onCancel={() => setEditing(null)}
              />
            ) : (
              <>
                <span data-part="line" className="min-w-0 truncate font-semibold">
                  {row.line}
                </span>
                {row.allows.title && <BarButton icon="edit" label="Edit the title" data-part="edit-title" className="size-[18px] flex-none" onClick={() => setEditing("title")} />}
              </>
            )}
            <span data-part="state" className="flex-none text-[12px] text-muted-foreground">
              {row.state}
              {row.held_by !== null && ` · ${row.held_by}`}
            </span>
          </>
        ) : (
          <span data-part="line" className="min-w-0 truncate text-muted-foreground">
            {answer !== null ? (answer.message ?? "") : ""}
          </span>
        )}
        <span className="min-w-0 flex-1" />
        {panel && (
          <BarButton icon={copied ? "check" : "play"} label={copied ? "Copied" : `Copy “${panel.handover}”`} data-part="handover" onClick={() => copyHandover(panel.handover)} />
        )}
        <BarButton icon="close" label="Close the task" data-part="close" onClick={closePanel} />
      </div>
      {panel && (
        <>
          {panel.under !== null && (
            <div data-part="under" className="flex-none truncate px-3 text-[11px] text-muted-foreground">
              {panel.under}
            </div>
          )}
          <Actions id={selected} panel={panel} />
          <div role="tablist" aria-label="Task" className="flex h-[24px] flex-none items-end gap-3 border-b border-b-border px-3 text-[12px]">
            {(["brief", "log"] as const).map((name) => (
              <button
                key={name}
                type="button"
                role="tab"
                data-tab={name}
                aria-selected={tab === name}
                className={cn("-mb-px border-b-2 px-0.5 pb-0.5 capitalize", tab === name ? "border-b-[color:var(--ring)] font-semibold text-foreground" : "border-b-transparent text-muted-foreground hover:text-foreground")}
                onClick={() => setTab(name)}
              >
                {name}
              </button>
            ))}
          </div>
          {tab === "brief" ? <BriefTab id={selected} panel={panel} /> : <LogTab panel={panel} />}
        </>
      )}
    </section>
  );
}
