import { BarButton } from "@/components/BarButton.tsx";
import { Codicon } from "@/components/Codicon.tsx";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskRow } from "@vnoc/shared/tasks.ts";
import { type Place, dropPlace } from "./drag.ts";
import { markColor, rightClass } from "./look.ts";

/** What a row does with a drag (TK24a): where it was picked up, over which place it is, and the drop. Null where nothing is dragged (a panel's rows, *Your turn*). */
export interface RowDrag {
  /** a row is being dragged now */
  active: boolean;
  /** where a drop on this row would go, while the drag is over it */
  mark: Place | null;
  onStart: () => void;
  onOver: (place: Place) => void;
  onDrop: () => void;
  onEnd: () => void;
}

/** What a row can do beyond being clicked: add a task under it, move it with a menu. Each is drawn only where the core's `allows` says. */
export interface RowActions {
  onAdd: () => void;
  onMoveTo: () => void;
}

/** One row's height, and what each level of depth indents it by (the structure's rows: 22 px, 8 before the first level). */
export const TASK_ROW_H = 22;
const INDENT = 14;
const INDENT_FIRST = 6;

/**
 * One row of the TASKS tree (docs/29-tasks/screens/02 §2): the chevron when something is under it, the mark, the number, a leaf's role, the line, then `done/all` and `n dropped` for a parent, and the
 * one word on the right. It draws the core's row as it came: every word and mark is the core's, and which row is on screen is `rows.ts`'s.
 */
export function TaskRowView({ row, domId, open, selected, focused, onClick, onToggle, drag, actions }: { row: TaskRow; domId: string; open: boolean; selected: boolean; focused: boolean; onClick: () => void; onToggle: () => void; drag?: RowDrag; actions?: RowActions }) {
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
        drag?.mark === "before" && "shadow-[inset_0_2px_0_0_var(--ring)]",
        drag?.mark === "after" && "shadow-[inset_0_-2px_0_0_var(--ring)]",
        drag?.mark === "under" && "outline outline-1 -outline-offset-1 outline-[color:var(--ring)]",
      )}
      data-drop={drag?.mark ?? undefined}
      draggable={drag !== undefined && row.allows.moves}
      onDragStart={(e) => {
        e.dataTransfer.setData("text/plain", row.id);
        e.dataTransfer.effectAllowed = "move";
        drag?.onStart();
      }}
      onDragEnd={() => drag?.onEnd()}
      onDragOver={(e) => {
        if (!drag?.active) return;
        e.preventDefault();
        const box = e.currentTarget.getBoundingClientRect();
        drag.onOver(dropPlace(e.clientY - box.top, box.height, row.allows.add));
      }}
      onDrop={(e) => {
        if (!drag?.active) return;
        e.preventDefault();
        drag.onDrop();
      }}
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
      {/* on a row's hover (screens/02 §2): `+` a task under it, and its menu; each only where the core allows the edit */}
      {actions && (row.allows.add || row.allows.moves) && (
        <span data-part="row-actions" className="hidden flex-none items-center group-focus-within/row:flex group-hover/row:flex">
          {row.allows.add && <BarButton icon="add" label={`Add a task under ${row.number ?? ""} ${row.line}`.trim()} data-part="add" className="size-[18px]" onClick={actions.onAdd} />}
          {row.allows.moves && (
            <DropdownMenu>
              <DropdownMenuTrigger render={<BarButton icon="ellipsis" label="More actions on this task" data-part="row-menu" className="size-[18px]" />} />
              <DropdownMenuContent>
                <DropdownMenuItem data-part="move-to" onClick={actions.onMoveTo}>
                  Move to…
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          )}
        </span>
      )}
    </div>
  );
}
