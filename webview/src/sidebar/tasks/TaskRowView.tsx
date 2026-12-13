import { Codicon } from "@/components/Codicon.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskRow } from "@vnoc/shared/tasks.ts";
import { markColor, rightClass } from "./look.ts";

/** One row's height, and what each level of depth indents it by (the structure's rows: 22 px, 8 before the first level). */
export const TASK_ROW_H = 22;
const INDENT = 14;
const INDENT_FIRST = 6;

/**
 * One row of the TASKS tree (docs/29-tasks/screens/02 §2): the chevron when something is under it, the mark, the number, a leaf's role, the line, then `done/all` and `n dropped` for a parent, and the
 * one word on the right. It draws the core's row as it came: every word and mark is the core's, and which row is on screen is `rows.ts`'s.
 */
export function TaskRowView({ row, domId, open, selected, focused, onClick, onToggle }: { row: TaskRow; domId: string; open: boolean; selected: boolean; focused: boolean; onClick: () => void; onToggle: () => void }) {
  const dim = row.state === "done" || row.kind === "ripple";
  return (
    <div
      role="treeitem"
      id={domId}
      aria-level={row.depth + 1}
      aria-expanded={row.has_children ? open : undefined}
      aria-selected={selected}
      data-task={row.id}
      data-kind={row.kind}
      title={`${row.number ?? ""} ${row.line} · ${row.state} · ${row.id}`.trim()}
      className={cn(
        "group/row flex h-[22px] flex-none cursor-pointer items-center gap-1 border-l-2 pr-2 text-[13px] leading-[22px]",
        selected ? "border-l-[color:var(--ring)] bg-[color:var(--list-inactive-bg)] text-[color:var(--list-inactive-fg)]" : "border-l-transparent hover:bg-[color:var(--list-hover-bg)]",
        focused && "group-focus-within:outline group-focus-within:outline-1 group-focus-within:-outline-offset-1 group-focus-within:outline-[color:var(--ring)]",
      )}
      style={{ paddingLeft: INDENT_FIRST + row.depth * INDENT }}
      onClick={(e) => !(e.target as Element).closest("button") && onClick()}
    >
      {row.has_children ? (
        <button type="button" tabIndex={-1} aria-hidden data-part="chevron" className="flex size-4 flex-none items-center justify-center rounded-sm hover:bg-toolbar-hover" onClick={onToggle}>
          <Codicon name="chevron-right" className={cn("text-[16px] motion-safe:transition-transform", open && "rotate-90")} />
        </button>
      ) : (
        <span className="size-4 flex-none" />
      )}
      <span data-part="mark" className="w-3.5 flex-none text-center text-[12px]" style={{ color: markColor(row.state) }} aria-label={row.state}>
        {row.mark}
      </span>
      {row.number !== null && (
        <span data-part="number" className="flex-none text-[11px] text-muted-foreground tabular-nums">
          {row.number}
        </span>
      )}
      {row.role !== null && (
        <span data-part="role" className="flex-none text-muted-foreground">
          {row.role}
        </span>
      )}
      <span data-part="line" className={cn("min-w-0 flex-1 truncate", row.kind === "unit" && "font-bold", dim && "text-muted-foreground")}>
        {row.line}
      </span>
      {row.all !== null && row.done !== null && (
        <span data-part="count" className="flex-none text-[11px] text-muted-foreground tabular-nums">
          {row.done}/{row.all}
        </span>
      )}
      {row.dropped > 0 && (
        <span data-part="dropped" className="flex-none text-[11px] text-muted-foreground">
          {row.dropped} dropped
        </span>
      )}
      {row.right !== null && (
        <span data-part="right" data-right={row.right.kind} className={cn("flex-none pl-1 text-[11px]", rightClass(row.right.kind))}>
          {row.right.text}
        </span>
      )}
    </div>
  );
}
