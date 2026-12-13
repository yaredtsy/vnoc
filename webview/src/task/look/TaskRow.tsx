import type { ReactNode } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { Codicon } from "@/components/Codicon.tsx";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskBarPiece, TaskChip, TaskNodeRef, TaskRight } from "@vnoc/shared/tasks.ts";
import { type Place, dropPlace } from "../../sidebar/tasks/drag.ts";
import { Bar } from "./Bar.tsx";
import { Chip } from "./Chip.tsx";
import { NodeName } from "./NodeName.tsx";
import { RoleMark } from "./RoleMark.tsx";
import { StateMark } from "./StateMark.tsx";
import { rightClass } from "./marks.ts";

/** What a row of any surface is drawn from: the core's `TaskRow` has all of it; a row of *Your turn* has the part that applies. Nothing in it is made on the page. */
export interface Face {
  id: string;
  number: string | null;
  mark: string;
  /** the state's word: what colours the mark */
  state: string;
  /** a leaf's role mark; null for a leaf that writes nothing */
  role: string | null;
  line: string;
  /** a leaf with no title of its own: the node its line names */
  node: TaskNodeRef | null;
  right: TaskRight | null;
  /** a parent: the leaves done and all of them */
  done: number | null;
  all: number | null;
  dropped: number;
  bar: readonly TaskBarPiece[];
  chips: readonly TaskChip[];
}

/** What a row does with a drag (TK24a): where it was picked up, over which place it is, and the drop. Null where nothing is dragged (a panel's rows, *Your turn*). */
export interface RowDrag {
  /** a row is being dragged now */
  active: boolean;
  /** where a drop on this row would go, while the drag is over it */
  mark: Place | null;
  /** the core allows this row to be moved */
  moves: boolean;
  /** the core allows a child under this row (the middle of the row is `under`) */
  takesChild: boolean;
  onStart: () => void;
  onOver: (place: Place) => void;
  onDrop: () => void;
  onEnd: () => void;
}

/** What a row can do beyond being clicked: add a task under it, move it with a menu. Each is drawn only where the core's `allows` says. */
export interface RowActions {
  onAdd: () => void;
  onMoveTo: () => void;
  /** the core's `allows.add` and `allows.moves` of this row */
  add: boolean;
  moves: boolean;
}

/** One row's height, and what each level of depth indents it by (the structure's rows: 22 px, 8 before the first level). */
export const TASK_ROW_H = 22;
const INDENT = 14;
const INDENT_FIRST = 6;

/** Where a row is in a tree: how deep, whether something is under it, and whether that is unfolded. A row of a list has none. */
export interface InTree {
  depth: number;
  hasChildren: boolean;
  open: boolean;
  onToggle: () => void;
}

/**
 * **The task row** (docs/29-tasks/screens/02 §4), the one every surface draws a task with: the TASKS tree, *Under it*, *Waits for*, *Waited for by* and *Your turn*. The chevron when something is under it, the
 * state mark, the number, the role mark, the name (a node's, with its kind's icon, or the title), a parent's bar and `done/all`, its chips, then the one thing on the right (who has it, or what it waits for);
 * a row of the panel puts its reason there instead. It draws the core's row as it came: every word, mark and count is the core's, and which row is on screen is `rows.ts`'s.
 */
export function TaskRow({
  face,
  kind,
  inTree,
  domId,
  selected,
  focused,
  onClick,
  drag,
  actions,
  right,
  second,
  after,
  list,
  dim: dimmed,
  strong,
}: {
  face: Face;
  /** what the row is (`unit`, `part`, `leaf`, `ripple`): a unit is bold, a ripple is dim */
  kind?: string;
  inTree?: InTree;
  domId?: string;
  selected: boolean;
  focused: boolean;
  onClick: () => void;
  drag?: RowDrag;
  actions?: RowActions;
  /** what stands on the right in place of the core's one word: a reason, how long it waited */
  right?: ReactNode;
  /** a second line under the first, at the line's own indent: what a row of *Your turn* is */
  second?: ReactNode;
  /** controls at the row's end: the button of a row of *Your turn* */
  after?: ReactNode;
  /** the row is an item of a list and not of a tree */
  list?: boolean;
  dim?: boolean;
  /** the line is bold: a unit's, and a plan that waits for you */
  strong?: boolean;
}) {
  const dim = dimmed || face.state === "done" || kind === "ripple";
  const unit = kind === "unit" || strong === true;
  const depth = inTree?.depth ?? 0;
  return (
    <div
      role={list ? "listitem" : "treeitem"}
      id={domId}
      aria-level={list ? undefined : depth + 1}
      aria-expanded={inTree?.hasChildren ? inTree.open : undefined}
      aria-selected={list ? undefined : selected}
      aria-current={list ? selected : undefined}
      data-task={face.id}
      data-kind={kind}
      title={`${face.number ?? ""} ${face.line} · ${face.state} · ${face.id}`.trim()}
      className={cn(
        "group/row flex flex-none cursor-pointer items-center gap-1 border-l-2 pr-2 text-[13px]",
        second === undefined ? "h-[22px] leading-[22px]" : "min-h-[38px] py-0.5",
        selected ? "border-l-[color:var(--ring)] bg-[color:var(--list-inactive-bg)] text-[color:var(--list-inactive-fg)]" : "border-l-transparent hover:bg-[color:var(--list-hover-bg)]",
        focused && "group-focus-within:outline group-focus-within:outline-1 group-focus-within:-outline-offset-1 group-focus-within:outline-[color:var(--ring)]",
        drag?.mark === "before" && "shadow-[inset_0_2px_0_0_var(--ring)]",
        drag?.mark === "after" && "shadow-[inset_0_-2px_0_0_var(--ring)]",
        drag?.mark === "under" && "outline outline-1 -outline-offset-1 outline-[color:var(--ring)]",
      )}
      data-drop={drag?.mark ?? undefined}
      draggable={drag?.moves === true}
      onDragStart={(e) => {
        e.dataTransfer.setData("text/plain", face.id);
        e.dataTransfer.effectAllowed = "move";
        drag?.onStart();
      }}
      onDragEnd={() => drag?.onEnd()}
      onDragOver={(e) => {
        if (!drag?.active) return;
        e.preventDefault();
        const box = e.currentTarget.getBoundingClientRect();
        drag.onOver(dropPlace(e.clientY - box.top, box.height, drag.takesChild));
      }}
      onDrop={(e) => {
        if (!drag?.active) return;
        e.preventDefault();
        drag.onDrop();
      }}
      style={{ paddingLeft: INDENT_FIRST + depth * INDENT }}
      onClick={(e) => !(e.target as Element).closest("button") && onClick()}
    >
      {inTree?.hasChildren ? (
        <button type="button" tabIndex={-1} aria-hidden data-part="chevron" className="flex size-4 flex-none items-center justify-center rounded-sm hover:bg-toolbar-hover" onClick={inTree.onToggle}>
          <Codicon name="chevron-right" className={cn("text-[16px] motion-safe:transition-transform", inTree.open && "rotate-90")} />
        </button>
      ) : (
        <span className="size-4 flex-none" />
      )}
      <StateMark mark={face.mark} state={face.state} />
      <span className="flex min-w-0 flex-1 flex-col">
        <span className="flex min-w-0 items-center gap-1">
          {face.number !== null && (
            <span data-part="number" className="flex-none text-[11px] text-muted-foreground tabular-nums">
              {face.number}
            </span>
          )}
          {face.role !== null && <RoleMark mark={face.role} />}
          <span data-part="line" title={face.line} className={cn("min-w-0 flex-1 truncate", unit && "font-bold", dim && "text-muted-foreground")}>
            {face.node !== null ? <NodeName node={face.node} /> : face.line}
          </span>
        </span>
        {second}
      </span>
      <Bar pieces={face.bar} />
      {face.all !== null && face.done !== null && (
        <span data-part="count" className="flex-none text-[11px] text-muted-foreground tabular-nums">
          {face.done}/{face.all}
        </span>
      )}
      {face.dropped > 0 && (
        <span data-part="dropped" className="flex-none text-[11px] text-muted-foreground">
          {face.dropped} dropped
        </span>
      )}
      {face.chips.map((chip) => (
        <Chip key={chip.mark} chip={chip} />
      ))}
      {right !== undefined ? (
        <span data-part="right" className="min-w-0 max-w-[36%] truncate pl-1 text-[11px] text-muted-foreground">
          {right}
        </span>
      ) : (
        face.right !== null && (
          <span data-part="right" data-right={face.right.kind} className={cn("min-w-0 max-w-[36%] truncate pl-1 text-[11px]", rightClass(face.right.kind))}>
            {face.right.text}
          </span>
        )
      )}
      {after}
      {/* on a row's hover (screens/02 §2): `+` a task under it, and its menu; each only where the core allows the edit */}
      {actions && (actions.add || actions.moves) && (
        <span data-part="row-actions" className="hidden flex-none items-center group-focus-within/row:flex group-hover/row:flex">
          {actions.add && <BarButton icon="add" label={`Add a task under ${face.number ?? ""} ${face.line}`.trim()} data-part="add" className="size-[18px]" onClick={actions.onAdd} />}
          {actions.moves && (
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
