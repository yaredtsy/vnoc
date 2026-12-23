import type { CSSProperties } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { Codicon } from "@/components/Codicon.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskListRow } from "@vnoc/shared/tasks.ts";
import { Bar } from "../task/look/Bar.tsx";
import { ChildCount } from "../task/look/ChildCount.tsx";
import { Chip } from "../task/look/Chip.tsx";
import { NodeName } from "../task/look/NodeName.tsx";
import { RoleMark } from "../task/look/RoleMark.tsx";
import { StateMark } from "../task/look/StateMark.tsx";
import { QUIET_COLOR, rightClass } from "../task/look/marks.ts";
import { type Column, shownColumns } from "./columns.ts";
import { TONE_COLOR, dueLook } from "./due.ts";
import { ROW_H } from "./window.ts";

/** What a row of the List needs to be drawn: the core's row, and where the page is. */
export interface RowProps {
  row: TaskListRow;
  top: number;
  template: string;
  hidden: readonly string[];
  /** rows fold and unfold (the plan's tree): a depth is an indent and a parent has a chevron */
  tree: boolean;
  open: boolean;
  selected: boolean;
  /** the keys are on this row */
  cursor: boolean;
  onSelect: () => void;
  onToggle: () => void;
  onZoom: () => void;
}

const INDENT = 14;
/** The Task column is drawn with its bar, its count and its *meets N* chip only when it is this wide; narrower, they give way to the row's hover (`screens/02` §4: a name is never cut below 12 characters). */
const EXTRAS_FROM = "@min-[270px]/task:flex";

/** What the row's hover says: its number, its words, its state, its id, and what the column gave up for the name: how far its leaves are, and what it meets. */
function hoverOf(row: TaskListRow): string {
  const parts = [`${row.number ?? ""} ${row.line}`.trim(), row.state, row.id];
  if (row.all !== null && row.done !== null) parts.push(`${row.done}/${row.all} done`);
  for (const chip of row.chips) if (chip.mark === "meets") parts.push(chip.words);
  return parts.join(" · ");
}

/**
 * One row of the List (docs/29-tasks/screens/02 §5.2): **the task row's parts** (the chevron, the state mark, the number, the role, a node's name or the title, a parent's bar, its chips) laid in the columns
 * number · task · state · who has it or what it waits for · size · due · kind and labels · changed. Every word is the core's (`TaskListRow`); the page chooses only how it is set. A row the search kept
 * only for what is under it is dim.
 */
export function ListRowView({ row, top, template, hidden, tree, open, selected, cursor, onSelect, onToggle, onZoom }: RowProps) {
  const dim = row.state === "done" || !row.matched;
  const bold = row.kind === "parent" && row.depth === 0;
  const due = row.due !== null ? dueLook(row.due) : null;
  const cell = (c: Column) => {
    switch (c.key) {
      case "number":
        return (
          <span key={c.key} data-part="number" className="truncate text-[11px] text-muted-foreground tabular-nums">
            {row.number}
          </span>
        );
      case "task":
        return (
          <span key={c.key} className="@container/task flex min-w-0 items-center gap-1 overflow-hidden" style={tree ? { paddingLeft: row.depth * INDENT } : undefined}>
            {tree &&
              (row.has_children ? (
                <button type="button" tabIndex={-1} aria-label={open ? "Fold" : "Unfold"} data-part="chevron" className="flex size-4 flex-none items-center justify-center rounded-sm hover:bg-toolbar-hover" onClick={onToggle}>
                  <Codicon name="chevron-right" className={cn("text-[16px] motion-safe:transition-transform", open && "rotate-90")} />
                </button>
              ) : (
                <span className="size-4 flex-none" />
              ))}
            {row.kind_icon != null && <Codicon name={row.kind_icon} className="flex-none text-[13px] text-muted-foreground" />}
            {row.role !== null && <RoleMark mark={row.role} />}
            <span data-part="line" title={row.line} className={cn("min-w-[12ch] truncate", bold && "font-bold", dim && "text-muted-foreground", row.node !== null && "font-[family-name:var(--editor-font)]")}>
              {row.node !== null ? <NodeName node={row.node} className="flex" /> : row.line}
            </span>
            {row.children != null && <ChildCount of={row.children} />}
            {row.touch && (
              <span data-part="touch" title={`touches ${row.touch.node}`} className="flex-none text-[11px] text-muted-foreground">
                {row.touch.words}
              </span>
            )}
            <span data-part="extras" className={`hidden flex-none items-center gap-1 ${EXTRAS_FROM}`}>
              <Bar pieces={row.bar} plain />
              {row.all !== null && row.done !== null && (
                <span data-part="count" className="flex-none text-[11px] text-muted-foreground tabular-nums">
                  {row.done}/{row.all}
                </span>
              )}
              {row.chips
                .filter((chip) => chip.mark === "meets")
                .map((chip) => (
                  <Chip key={chip.mark} chip={chip} />
                ))}
            </span>
            {row.dropped > 0 && (
              <span data-part="dropped" className="flex-none text-[11px] text-muted-foreground">
                {row.dropped} dropped
              </span>
            )}
            {row.chips
              .filter((chip) => chip.mark !== "meets")
              .map((chip) => (
                <Chip key={chip.mark} chip={chip} />
              ))}
            {row.has_children && (
              <BarButton icon="target" label={`Focus on ${row.number ?? ""} ${row.line}`.trim()} data-part="zoom" className="size-[18px] opacity-0 group-hover/row:opacity-100 group-focus-within/row:opacity-100" onClick={onZoom} />
            )}
          </span>
        );
      case "state":
        return (
          <span key={c.key} data-part="state" className="flex min-w-0 items-center gap-1">
            <StateMark mark={row.mark} state={row.state} />
            <span className={cn("truncate text-[12px]", dim && "text-muted-foreground")}>{row.state}</span>
          </span>
        );
      case "who":
        return (
          <span key={c.key} data-part="right" data-right={row.right?.kind} title={[row.right?.text, row.quiet].filter(Boolean).join(" · ")} className={cn("truncate text-[11px]", row.right ? rightClass(row.right.kind) : "")}>
            {row.right?.text}
            {row.quiet !== undefined && (
              <span data-part="quiet" style={{ color: QUIET_COLOR }}>
                {row.right ? " · " : ""}
                {row.quiet}
              </span>
            )}
          </span>
        );
      case "size":
        return (
          <span key={c.key} data-part="size" title={row.size.text} className="truncate text-[11px] text-muted-foreground">
            {row.size.text}
          </span>
        );
      case "due":
        return (
          <span key={c.key} data-part="due" data-tone={due?.tone} title={due?.title} className={cn("truncate text-[11px]", due?.tone === "quiet" && "text-muted-foreground")} style={due && TONE_COLOR[due.tone] ? { color: TONE_COLOR[due.tone] } : undefined}>
            {due?.text}
          </span>
        );
      case "kind":
        return (
          <span key={c.key} data-part="kind" className="flex min-w-0 items-center gap-1 text-[11px] text-muted-foreground">
            {row.task_kind !== null && <span className="truncate">{row.task_kind}</span>}
            {row.labels.map((l) => (
              <span key={l.key} title={`${l.key} = ${l.value}`} className="flex-none rounded-full bg-[color:var(--card-badge-bg)] px-1 text-[10px] text-[color:var(--card-badge-fg)]">
                {l.key}={l.value}
              </span>
            ))}
          </span>
        );
      case "changed":
        return (
          <span key={c.key} data-part="changed" title={row.changed?.at} className="truncate text-[11px] text-muted-foreground tabular-nums">
            {row.changed?.words}
          </span>
        );
    }
  };
  return (
    <div
      role="row"
      id={`list-row-${row.id}`}
      aria-selected={selected}
      aria-level={tree ? row.depth + 1 : undefined}
      aria-expanded={tree && row.has_children ? open : undefined}
      data-task={row.id}
      data-kind={row.kind}
      title={hoverOf(row)}
      className={cn(
        "group/row @container/row absolute right-0 left-0 grid cursor-pointer items-center gap-x-2 border-l-2 pr-2 pl-1 text-[13px]",
        selected ? "border-l-[color:var(--ring)] bg-[color:var(--list-inactive-bg)] text-[color:var(--list-inactive-fg)]" : "border-l-transparent hover:bg-[color:var(--list-hover-bg)]",
        cursor && "outline outline-1 -outline-offset-1 outline-[color:var(--ring)]",
      )}
      style={{ top, height: ROW_H, gridTemplateColumns: template } as CSSProperties}
      onClick={(e) => !(e.target as Element).closest("button") && onSelect()}
      onDoubleClick={(e) => !(e.target as Element).closest("button") && row.has_children && onZoom()}
    >
      {shownColumns(hidden).map(cell)}
    </div>
  );
}
