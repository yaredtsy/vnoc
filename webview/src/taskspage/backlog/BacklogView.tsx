import { useState } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { Button } from "@/components/ui/button.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskBacklogList, TaskBacklogRow, TaskBacklogSection, TasksBacklog } from "@vnoc/shared/tasks.ts";
import { type Place } from "../../sidebar/tasks/drag.ts";
import { NodeName } from "../../task/look/NodeName.tsx";
import { TaskRow } from "../../task/look/TaskRow.tsx";
import { TONE_COLOR, dueLook } from "../due.ts";

/** What the Backlog does: select, rank by a drag (`move`), hand an idea to an agent to plan, add an idea. */
export interface BacklogActions {
  select(id: string): void;
  /** an idea dropped before or after another of its list: the core's `move` */
  move(id: string, place: "before" | "after", target: string): void;
  /** *Plan it ▶*: the core's line goes to the clipboard */
  planIt(id: string, line: string): void;
  /** *+ Add an idea…*: a draft under the top task, asked of the person by the host */
  addIdea(under: string): void;
}

/** The one line the suite reads back of what *Plan it ▶* last copied is the page's; here is only the button. */
export function BacklogView({ view, selected, copied, actions }: { view: TasksBacklog; selected: string | null; copied: string | null; actions: BacklogActions }) {
  const [opened, setOpened] = useState<ReadonlySet<string>>(new Set());
  const [dragging, setDragging] = useState<string | null>(null);
  const [over, setOver] = useState<{ id: string; place: Place } | null>(null);
  const toggle = (k: string) => setOpened((o) => (o.has(k) ? new Set([...o].filter((x) => x !== k)) : new Set([...o, k])));
  if (view.empty !== null) {
    return (
      <p data-empty data-part="backlog-empty" className="px-4 py-3 text-[13px] text-muted-foreground">
        {view.empty}
      </p>
    );
  }
  return (
    <div data-part="backlog" className="min-h-0 min-w-0 flex-1 overflow-auto px-3 py-2">
      {view.lists.map((list, i) => (
        <ListView key={list.owner?.id ?? "units"} list={list} index={i} many={view.lists.length > 1} selected={selected} copied={copied} opened={opened} toggle={toggle} dragging={dragging} setDragging={setDragging} over={over} setOver={setOver} actions={actions} />
      ))}
    </div>
  );
}

function ListView({
  list,
  index,
  many,
  selected,
  copied,
  opened,
  toggle,
  dragging,
  setDragging,
  over,
  setOver,
  actions,
}: {
  list: TaskBacklogList;
  index: number;
  many: boolean;
  selected: string | null;
  copied: string | null;
  opened: ReadonlySet<string>;
  toggle: (key: string) => void;
  dragging: string | null;
  setDragging: (id: string | null) => void;
  over: { id: string; place: Place } | null;
  setOver: (over: { id: string; place: Place } | null) => void;
  actions: BacklogActions;
}) {
  return (
    <div data-backlog-list={list.owner?.id ?? ""} className="mb-4 flex flex-col gap-1">
      {many && list.owner !== null && (
        <h2 data-part="backlog-owner" className="text-[12px] font-semibold">
          {list.owner.title}
        </h2>
      )}
      {list.sections.map((section) => {
        const k = `${index}:${section.key}`;
        // what is dropped or done is folded until it is opened
        const open = section.folded ? opened.has(k) : true;
        return (
          <div key={section.key} className="flex flex-col">
            {section.line_above && (
              <div data-part="backlog-line" role="separator" aria-label="the line" className="my-2 flex items-center gap-2 text-[11px] tracking-widest text-muted-foreground uppercase">
                <span className="h-0 flex-1 border-t-2 border-double border-t-border" />
                the line
                <span className="h-0 flex-1 border-t-2 border-double border-t-border" />
              </div>
            )}
            <Section section={section} open={open} onToggle={() => toggle(k)} selected={selected} copied={copied} dragging={dragging} setDragging={setDragging} over={over} setOver={setOver} actions={actions} />
            {section.key === "next" && (
              <div className="pt-1 pl-2">
                {list.add_under !== null ? (
                  <Button type="button" variant="ghost" size="xs" data-part="add-idea" onClick={() => actions.addIdea(list.add_under!)}>
                    + Add an idea…
                  </Button>
                ) : (
                  <span data-part="add-idea-refused" className="text-[12px] text-muted-foreground">
                    {list.add_refused}
                  </span>
                )}
              </div>
            )}
          </div>
        );
      })}
    </div>
  );
}

function Section({
  section,
  open,
  onToggle,
  selected,
  copied,
  dragging,
  setDragging,
  over,
  setOver,
  actions,
}: {
  section: TaskBacklogSection;
  open: boolean;
  onToggle: () => void;
  selected: string | null;
  copied: string | null;
  dragging: string | null;
  setDragging: (id: string | null) => void;
  over: { id: string; place: Place } | null;
  setOver: (over: { id: string; place: Place } | null) => void;
  actions: BacklogActions;
}) {
  const drop = () => {
    if (dragging !== null && over !== null && over.id !== dragging && over.place !== "under") actions.move(dragging, over.place, over.id);
    setDragging(null);
    setOver(null);
  };
  return (
    <section data-backlog={section.key} data-count={section.count} data-folded={section.folded && !open ? "true" : "false"} aria-label={section.title}>
      <button type="button" data-part="backlog-head" aria-expanded={open} className="flex w-full items-baseline gap-2 py-0.5 text-left text-[11px] tracking-wide text-muted-foreground uppercase" onClick={onToggle}>
        <span aria-hidden>{open ? "▾" : "▸"}</span>
        <span className="font-semibold">{section.title}</span>
        <span className="tabular-nums">{section.count}</span>
        {section.note !== null && <span className="tracking-normal normal-case">{section.note}</span>}
      </button>
      {open &&
        section.rows.map((row) => (
          <Row key={row.id} row={row} selected={row.id === selected} copied={copied} dragging={dragging} over={over} setDragging={setDragging} setOver={setOver} onDrop={drop} actions={actions} />
        ))}
      {open && section.empty !== null && (
        <p data-empty className="pl-5 text-[12px] text-muted-foreground">
          {section.empty}
        </p>
      )}
    </section>
  );
}

function Row({
  row,
  selected,
  copied,
  dragging,
  over,
  setDragging,
  setOver,
  onDrop,
  actions,
}: {
  row: TaskBacklogRow;
  selected: boolean;
  copied: string | null;
  dragging: string | null;
  over: { id: string; place: Place } | null;
  setDragging: (id: string | null) => void;
  setOver: (over: { id: string; place: Place } | null) => void;
  onDrop: () => void;
  actions: BacklogActions;
}) {
  const look = row.due === null ? null : dueLook(row.due);
  return (
    <div data-row={row.id} data-task={row.id} data-idea={row.idea} data-rank={row.rank ?? undefined} className="flex items-start gap-1">
      <span data-part="rank" className="w-5 flex-none pt-[3px] text-right text-[12px] text-muted-foreground tabular-nums">
        {row.rank ?? ""}
      </span>
      <div className="min-w-0 flex-1">
        <TaskRow
          list
          strong={!row.idea}
          face={row}
          kind={row.kind}
          selected={selected}
          focused={false}
          onClick={() => actions.select(row.id)}
          drag={
            row.idea
              ? {
                  active: dragging !== null && dragging !== row.id,
                  mark: dragging !== null && over?.id === row.id ? over.place : null,
                  moves: true,
                  takesChild: false,
                  onStart: () => setDragging(row.id),
                  onOver: (place) => setOver({ id: row.id, place }),
                  onDrop,
                  onEnd: () => (setDragging(null), setOver(null)),
                }
              : undefined
          }
          right={
            <span data-part="backlog-meta" className="flex min-w-0 items-center gap-2 text-[11px] text-muted-foreground">
              {row.unit_kind !== null && <span data-part="kind">{row.unit_kind}</span>}
              <span data-part="words" className={cn(row.idea && "italic")}>
                {row.words}
              </span>
              {row.size.text !== "" && <span data-part="size">{row.size.text}</span>}
              {look !== null && (
                <span data-part="due" title={look.title} style={{ color: TONE_COLOR[look.tone] }}>
                  {look.text}
                </span>
              )}
            </span>
          }
          second={
            row.about.length > 0 || row.why !== null ? (
              <span data-part="backlog-second" className="flex min-w-0 flex-wrap items-center gap-x-3 text-[11px] text-muted-foreground">
                {row.about.map((n) => (
                  <span key={n.address} data-part="about" title={n.address} className="flex items-center gap-1">
                    ~ <NodeName node={n} />
                  </span>
                ))}
                {row.why !== null && <span data-part="why">{row.why}</span>}
              </span>
            ) : undefined
          }
          after={
            row.plan_it !== null ? (
              <BarButton
                icon={copied === row.plan_it ? "check" : "play"}
                label={copied === row.plan_it ? "Copied: hand it to an agent" : "Plan it: copy the line that hands this idea to an agent"}
                data-part="plan-it"
                className="size-[18px] flex-none"
                onClick={() => actions.planIt(row.id, row.plan_it!)}
              />
            ) : undefined
          }
        />
      </div>
    </div>
  );
}
