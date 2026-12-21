import { Codicon } from "@/components/Codicon.tsx";
import { useEffect, useRef } from "react";

import type { TaskButton } from "@vnoc/shared/tasks.ts";
import { BarButton } from "@/components/BarButton.tsx";
import { cn } from "@/lib/utils.ts";
import { NodeName } from "./look/NodeName.tsx";
import { StateMark } from "./look/StateMark.tsx";
import { RoleMark } from "./look/RoleMark.tsx";
import { blocksOf, docsShownOf } from "./blocks.ts";
import { monoTexts } from "./mono.ts";
import { on, post } from "../host.ts";
import { addDoc, doButton, editDoc, editTask, openBrief, openTaskPage } from "../sidebar/tasks/store.ts";
import { Actions } from "./panel/Actions.tsx";
import { InPlace } from "./panel/InPlace.tsx";
import { BriefTab } from "./panel/BriefTab.tsx";
import { LogTab } from "./panel/LogTab.tsx";
import { drawnOf } from "./drawn.ts";
import { copyHandover, dismissPanel, setEditing, setTab, selectTask, setWaitsMode, toggleDocAll, toggleWait, toggleRule, useTaskPanel } from "./store.ts";
import { waitGroupKey } from "./panel/waits.ts";
import { docKey } from "./panel/Documents.tsx";
import { pageOfFile, pageOfLink } from "./panel/pages.ts";
import { followSource } from "./panel/follow.ts";

/**
 * The task panel (docs/29-tasks/screens/01 §2, 02 §4, 07 §8): the dock under the canvas while a task is selected. Its head is the task's row (number, role, line, state, who has it), `▶` copies the words
 * that hand it to an agent, ✕ closes it. Two tabs: **Brief** (the plan, and the brief's other parts) and **Log** (oldest first). It draws what `vnoc/task` gave and decides nothing.
 */
export function TaskPanel({ side }: { side?: "right" | "under" } = {}) {
  const selected = useTaskPanel((s) => s.selected);
  const dismissed = useTaskPanel((s) => s.dismissed);
  const answer = useTaskPanel((s) => s.answer);
  const tab = useTaskPanel((s) => s.tab);
  const copied = useTaskPanel((s) => s.copied);
  const editing = useTaskPanel((s) => s.editing);
  const docsAll = useTaskPanel((s) => s.docsAll);
  const rulesOpen = useTaskPanel((s) => s.rulesOpen);
  const waitsMode = useTaskPanel((s) => s.waitsMode);
  const waitsOpen = useTaskPanel((s) => s.waitsOpen);
  // what the suite reads of what was drawn, and which of the text drawn is in the editor's font (docs/29-tasks/screens/02 §4: addresses, commands and ids, and nothing else)
  const box = useRef<HTMLElement>(null);
  // (the panel on the Tasks page tells the suite through the page's own note)
  // a panel its own ✕ closed draws nothing, and says so: the task is still the window's selection
  const shown = selected !== null && dismissed !== selected;
  useEffect(() => (side === undefined ? post(shown ? drawnOf(selected, answer, tab, copied, box.current ? monoTexts(box.current) : [], box.current ? { blocks: blocksOf(box.current), docsShown: docsShownOf(box.current) } : undefined) : drawnOf(null, null, tab, false, [])) : undefined), [selected, answer, tab, copied, editing, side, shown, docsAll, rulesOpen, waitsMode, waitsOpen]);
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
        // the dock answers the suite's `tasksClick`, the page's panel its `tasksPageClick`: one click is not two
        if (name !== (side === undefined ? "tasksClick" : "tasksPageClick") || !key) return;
        if (key === "tab:brief" || key === "tab:log") setTab(key === "tab:log" ? "log" : "brief");
        else if (key === "close") dismissPanel();
        // an edit made in place, as typing in the box and Enter does: `title:<text>`, `description:<text>`, `why:<n>:<text>` (the n-th read), `editdoc:<file>`, `adddoc`, `openpage:<file or path>`, `showall:<file>`, `docfrom:<n>`
        else if (key.startsWith("title:") && held.current?.row.allows.title && latest.current.id !== null) editTask(latest.current.id, "title", key.slice("title:".length));
        else if (key.startsWith("description:") && held.current?.row.allows.description && latest.current.id !== null) editTask(latest.current.id, "description", key.slice("description:".length));
        else if (key.startsWith("why:") && held.current?.row.allows.why && latest.current.id !== null) {
          const [, n, ...text] = key.split(":");
          // the n-th read whose why the core lets be edited
          const touch = held.current.sections.touches.filter((t) => t.edit)[Number(n)];
          if (touch) editTask(latest.current.id, "why", text.join(":"), touch.node.address);
        } else if (key === "brief") openBrief(latest.current.id ?? "");
        else if (key.startsWith("editdoc:") && held.current?.row.allows.documents && latest.current.id !== null) editDoc(latest.current.id, key.slice("editdoc:".length));
        else if (key === "adddoc" && held.current?.row.allows.documents && latest.current.id !== null) addDoc(latest.current.id);
        // **Open** on a page for people: its file or path, as the core's list has it
        else if (key.startsWith("openpage:") && held.current && latest.current.id !== null) {
          const name = key.slice("openpage:".length);
          const id = latest.current.id;
          const file = held.current.sections.documents.files.find((f) => f.page && f.file === name);
          const link = held.current.sections.documents.links.find((l) => l.page && l.at === name);
          if (file) openTaskPage(pageOfFile(id, file));
          else if (link) openTaskPage(pageOfLink(id, link));
        }
        // the switch of the waits blocks, and a group of them opened by its task's number
        else if (key === "waitsmode:tree" || key === "waitsmode:flat") setWaitsMode(key === "waitsmode:flat" ? "flat" : "tree");
        else if (key.startsWith("waitsopen:") && held.current) {
          const group = waitGroupKey(held.current.sections, key.slice("waitsopen:".length));
          if (group !== null) toggleWait(group);
        } else if (key.startsWith("showall:") && held.current) {
          // a document of the core's list that has a head: its **Show all**
          const file = held.current.sections.documents.files.find((f) => f.file === key.slice("showall:".length) && f.head !== null);
          if (file) toggleDocAll(docKey(file));
        } else if (key.startsWith("rulesource:") || key.startsWith("rulemore:")) {
          // the n-th rule of the core's list: its source is followed, or its other lines drawn
          const [kind, n] = key.split(":");
          const rule = held.current?.sections.rules[Number(n)];
          if (rule && kind === "rulesource") followSource(rule.source);
          else if (rule && rule.lines.length > 1) toggleRule(Number(n));
        } else if (key.startsWith("docfrom:") && held.current) {
          // the n-th file of the Documents block that is from a task above: a click on its source selects that task
          const from = held.current.sections.documents.files[Number(key.slice("docfrom:".length))]?.from;
          if (from) selectTask(from.id);
        } else if (key === "handover" && handover.current !== null) copyHandover(handover.current);
        else if (key.startsWith("verb:")) {
          // a click on one of the panel's buttons, by its verb: only a button the core gave is there to click
          const button = latest.current.buttons.find((b) => b.verb === key.slice("verb:".length));
          if (button && latest.current.id !== null) doButton(latest.current.id, button);
        }
      }),
    [side],
  );
  // this surface's ✕ closed this task's panel here; the selection is still the window's
  if (!shown) return null;
  const panel = answer?.task ?? null;
  const row = panel?.row ?? null;
  return (
    <section ref={box} aria-label="Task" data-part="task-panel" className={cn("relative flex min-h-0 flex-none flex-col border-[color:var(--vscode-panel-border,var(--border))] bg-[color:var(--vscode-panel-background,var(--background))] text-foreground", side === "right" ? "h-full w-[420px] border-l" : "h-[290px] border-t")}>
      <div className="flex h-[26px] flex-none items-center gap-2 px-3 whitespace-nowrap" data-part="head">
        {row ? (
          <>
            <StateMark mark={row.mark} state={row.state} />
            {row.number !== null && <span className="flex-none font-semibold tabular-nums">{row.number}</span>}
            {row.kind_icon != null && <Codicon name={row.kind_icon} className="flex-none text-[13px] text-muted-foreground" />}
            {row.role !== null && <RoleMark mark={row.role} />}
            {editing === "title" && panel ? (
              <InPlace
                initial={panel.title}
                label="Title"
                onKeep={(text) => (setEditing(null), editTask(selected, "title", text))}
                onCancel={() => setEditing(null)}
              />
            ) : (
              <>
                <span data-part="line" title={row.line} className="min-w-0 truncate font-semibold">
                  {row.node !== null ? <NodeName node={row.node} /> : row.line}
                </span>
                {row.allows.title && <BarButton icon="edit" label="Edit the title" data-part="edit-title" className="size-[18px] flex-none" onClick={() => setEditing("title")} />}
              </>
            )}
            <span className="min-w-0 flex-1" />
            <span data-part="state" className="flex-none text-[12px] text-muted-foreground">
              {row.mark} {row.state}
            </span>
          </>
        ) : (
          <>
            <span data-part="line" className="min-w-0 flex-1 truncate text-muted-foreground">
              {answer !== null ? (answer.message ?? "") : ""}
            </span>
          </>
        )}
        <BarButton icon="close" label="Close the task" data-part="close" onClick={dismissPanel} />
      </div>
      {panel && (
        <>
          <div className="flex h-[22px] flex-none items-center gap-2 px-3 text-[11px] text-muted-foreground">
            <span data-part="under" className="min-w-0 truncate">
              {panel.under}
              {panel.under !== null && panel.holder !== null && " · "}
              {panel.holder !== null && <span data-part="holder">{panel.holder}</span>}
            </span>
            <span className="min-w-0 flex-1" />
            <BarButton icon={copied ? "check" : "play"} label={copied ? "Copied" : `Copy “${panel.handover}”`} data-part="handover" onClick={() => copyHandover(panel.handover)} />
          </div>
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
          {tab === "brief" ? <BriefTab id={selected} panel={panel} columns={side === undefined} /> : <LogTab panel={panel} />}
        </>
      )}
    </section>
  );
}
