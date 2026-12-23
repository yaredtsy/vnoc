import type { CSSProperties, ReactNode } from "react";

import { BarButton } from "@/components/BarButton.tsx";
import { Codicon } from "@/components/Codicon.tsx";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu.tsx";
import { cn } from "@/lib/utils.ts";
import type { TaskBarPiece, TaskChildCount, TaskChip, TaskNodeRef, TaskRight } from "@vnoc/shared/tasks.ts";
import { type Place, dropPlace } from "../../sidebar/tasks/drag.ts";
import { Bar } from "./Bar.tsx";
import { Chip } from "./Chip.tsx";
import { ChildCount } from "./ChildCount.tsx";
import { NodeName } from "./NodeName.tsx";
import { RoleMark } from "./RoleMark.tsx";
import { StateMark } from "./StateMark.tsx";
import { QUIET_COLOR, rightClass } from "./marks.ts";
import { ACTION_W, countActions } from "./actions.ts";
import { ROOM, keptChars } from "./room.ts";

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
  /** a parent outside its limit of children: a dim count after its name; absent where the core does not say it */
  children?: TaskChildCount | null;
  /** the icon of the task's kind (a codicon's name), from the core; absent where a row has none (*Your turn*) */
  kind_icon?: string | null;
  /** `quiet for 40 min`, where the core says it */
  quiet?: string | null;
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
  /** `⌖` on a parent: the window is focused on it, the outline and the Tasks page */
  onFocus?: () => void;
  /** the window suite holds the row as hovered (it cannot move a pointer): the buttons show, as on a hover */
  held?: boolean;
}

/** One row's height, and what each level of depth indents it by (the structure's rows: 22 px, 8 before the first level). */
export const TASK_ROW_H = 22;
const INDENT_FIRST = 6;

/**
 * **What a narrow row gives up, and in what order** (docs/29-tasks/screens/02 §4: *the name comes first*; TK38a). It is the row's own width and a look; every word stays the core's. A wide row draws everything. Then:
 * 1. **the bar goes** (a row under 300 px: `Bar`); the right word takes the shortage before the name does (its shrink is a thousand times the name's), down to nothing;
 * 2. a row under 240 px (`@max-[240px]`: a sidebar at about 210 px) **has no right side at all**: no bar, no `done/all`, no chips, no word. And to keep 12 characters of a node's name three levels down: the node's **icon** goes (its colour
 *    stays), a leaf's **empty chevron column** goes, a depth is **6 px** and no longer 14, a parent's chevron column is 12 px and not 16, and the buttons a hovered row has float over its end;
 * 3. **the name is never cut below 12 characters**: its minimum is the name itself when it has 12 or fewer, else 13 characters of its own font (`room.ts`): the twelfth and the ellipsis that says it was cut.
 */
// (whole class names, as written: the stylesheet is made from the names found in the source, not from strings put together)
const RIGHT_YIELDS = "shrink-[1000] @max-[240px]/row:hidden";
/** the right side's other parts: what takes room after the name and goes with the right word */
const RIGHT_SIDE = "@max-[240px]/row:hidden";
/** the chevron's column, and what a depth is, narrow and wide: a depth is a spacer in the row so that the row's own width decides it */
const CHEVRON = "size-4 @max-[240px]/row:w-3";
const NO_CHEVRON = "size-4 @max-[240px]/row:hidden";
const DEPTH = "w-[calc(var(--depth)*14px)] @max-[240px]/row:w-[calc(var(--depth)*6px)]";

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
  onDoubleClick,
  drag,
  actions,
  right,
  second,
  after,
  list,
  dim: dimmed,
  strong,
  flush,
  gutter,
  plainBar,
}: {
  face: Face;
  /** what the row is (`parent`, `leaf`): a parent at the top of a tree is bold */
  kind?: string;
  inTree?: InTree;
  domId?: string;
  selected: boolean;
  focused: boolean;
  onClick: () => void;
  /** a double-click that is not on a control: the tree's rows open the Tasks page */
  onDoubleClick?: () => void;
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
  /** the line is bold: a parent at the top of a tree, and a plan that waits for you */
  strong?: boolean;
  /** a row of a block of the panel (layout A): flush with the block's left edge, with no column for a chevron, and room for a reason on its right */
  flush?: boolean;
  /** a flush row keeps the column of a chevron, so that its line stands where a group's does: the rows of a block that has groups */
  gutter?: boolean;
  /** the bar is drawn whatever the row's width: a card's is (it is the card's second part), a row's is the first to go */
  plainBar?: boolean;
}) {
  const dim = dimmed || face.state === "done";
  const depth = inTree?.depth ?? 0;
  const bold = (kind === "parent" && inTree !== undefined && depth === 0) || strong === true;
  // the buttons this row can show: the column kept for them is exactly that wide (a leaf: one; a parent with all three: three)
  const keeps = actions === undefined ? 0 : countActions(actions, inTree?.hasChildren === true);
  // the number, the role and the name: what a row is. The name is never cut below 12 characters (see `nameRoom`)
  const head = (
    <>
      {face.number !== null && (
        <span data-part="number" className="flex-none text-[11px] text-muted-foreground tabular-nums">
          {face.number}
        </span>
      )}
      {face.role !== null && <RoleMark mark={face.role} />}
      <span data-part="line" title={face.line} className={cn("flex-auto truncate", second === undefined ? (face.node !== null ? ROOM.node : ROOM.text) : "min-w-0", bold && "font-bold", dim && "text-muted-foreground", face.node !== null && "font-[family-name:var(--editor-font)]")} style={second === undefined ? ({ "--chars": keptChars(face.node?.name ?? face.line) } as CSSProperties) : undefined}>
        {face.node !== null ? <NodeName node={face.node} className="flex" /> : face.line}
      </span>
      {face.children != null && <ChildCount of={face.children} />}
    </>
  );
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
        "group/row @container/row relative flex flex-none cursor-pointer items-center gap-1 border-l-2 pr-2 text-[13px]",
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
      style={{ paddingLeft: flush ? 0 : INDENT_FIRST }}
      onClick={(e) => !(e.target as Element).closest("button") && onClick()}
      onDoubleClick={(e) => !(e.target as Element).closest("button") && onDoubleClick?.()}
    >
      {depth > 0 && <span aria-hidden data-part="depth" className={cn("-mr-1 flex-none", DEPTH)} style={{ "--depth": depth } as CSSProperties} />}
      {inTree?.hasChildren ? (
        <button type="button" tabIndex={-1} aria-hidden data-part="chevron" className={cn("flex flex-none items-center justify-center rounded-sm hover:bg-toolbar-hover", CHEVRON)} onClick={inTree.onToggle}>
          <Codicon name="chevron-right" className={cn("text-[16px] motion-safe:transition-transform", inTree.open && "rotate-90")} />
        </button>
      ) : (
        (!flush || gutter === true) && <span className={cn("flex-none", NO_CHEVRON)} />
      )}
      <StateMark mark={face.mark} state={face.state} />
      {face.kind_icon != null && <Codicon name={face.kind_icon} className="flex-none text-[13px] text-muted-foreground @max-[240px]/row:hidden" />}
      {second === undefined ? (
        head
      ) : (
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="flex min-w-0 items-center gap-1">{head}</span>
          {second}
        </span>
      )}
      <Bar pieces={face.bar} plain={plainBar} />
      {face.all !== null && face.done !== null && (
        <span data-part="count" className={cn("flex-none text-[11px] text-muted-foreground tabular-nums", RIGHT_SIDE)}>
          {face.done}/{face.all}
        </span>
      )}
      {face.dropped > 0 && (
        <span data-part="dropped" className={cn("flex-none text-[11px] text-muted-foreground", RIGHT_SIDE)}>
          {face.dropped} dropped
        </span>
      )}
      {face.chips.length > 0 && (
        <span data-part="chips" className={cn("flex flex-none gap-1", RIGHT_SIDE)}>
          {face.chips.map((chip) => (
            <Chip key={chip.mark} chip={chip} />
          ))}
        </span>
      )}
      {face.quiet != null && (
        <span data-part="quiet" title={face.quiet} className={cn("min-w-0 truncate pl-1 text-[11px]", RIGHT_YIELDS)} style={{ color: QUIET_COLOR }}>
          {face.quiet}
        </span>
      )}
      {right !== undefined ? (
        <span data-part="right" className={cn("min-w-0", flush ? "max-w-[55%]" : "max-w-[36%]", RIGHT_YIELDS, "truncate pl-1 text-[11px] text-muted-foreground")}>
          {right}
        </span>
      ) : (
        face.right !== null && (
          <span data-part="right" data-right={face.right.kind} className={cn("min-w-0 max-w-[36%]", RIGHT_YIELDS, "truncate pl-1 text-[11px]", rightClass(face.right.kind))}>
            {face.right.text}
          </span>
        )
      )}
      {after}
      {/* the buttons of a row (screens/02 §2 and §4): `⌖` a parent's focus, `+` a task under it, and its menu; each only where the core allows it. **The row keeps a column at its end for exactly the buttons it can show**, in its flow and
          empty until the row is hovered or has the focus: the right side is laid out before it, so a hover covers nothing and moves nothing. Under 240 px, where a row has no right side, the column is not kept and the buttons float over its end. */}
      {actions && keeps > 0 && (
        <span
          data-part="row-actions"
          data-held={actions.held ? "" : undefined}
          style={{ "--keep": `${keeps * ACTION_W}px` } as CSSProperties}
          className={cn(
            "invisible flex w-[var(--keep)] flex-none items-center group-focus-within/row:visible group-hover/row:visible data-[held]:visible",
            "@max-[240px]/row:absolute @max-[240px]/row:inset-y-0 @max-[240px]/row:right-0 @max-[240px]/row:hidden @max-[240px]/row:w-auto @max-[240px]/row:pr-1 @max-[240px]/row:pl-2 @max-[240px]/row:group-focus-within/row:flex @max-[240px]/row:group-hover/row:flex @max-[240px]/row:data-[held]:flex",
            selected ? "@max-[240px]/row:bg-[color:var(--list-inactive-bg)]" : "@max-[240px]/row:bg-[color:var(--list-hover-bg)]",
          )}
        >
          {actions.onFocus && inTree?.hasChildren && <BarButton icon="target" label={`Focus on ${face.number ?? ""} ${face.line}`.trim()} data-part="focus" className="size-[18px]" onClick={actions.onFocus} />}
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
