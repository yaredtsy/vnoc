import type { CSSProperties } from "react";

import { Codicon } from "@/components/Codicon.tsx";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip.tsx";
import { cn } from "@/lib/utils.ts";
import { ActionStrip } from "../node-card/ActionStrip.tsx";
import { KINDS, kindIcon } from "../node-card/kinds.ts";
import { nodeContext } from "../node-card/nodeContext.ts";
import { request } from "../host.ts";
import { useGhost, useMarks } from "../state/onCode.ts";
import { ghostTip, markParts } from "../state/planned.ts";
import { toursOf, useTourCounts } from "../state/tourCounts.ts";
import { activate } from "./actions.ts";
import { toursChipText, toursChipTip } from "./tours/onView.ts";
import type { FlatRow } from "./flatten.ts";
import { hoverParts } from "./hover.ts";
import { rowDescription, rowFacts, rowLabel } from "./rowFacts.ts";
import { keptRoom, rowButtons } from "./room.ts";
import { nameClasses, rowClasses } from "./rowLook.ts";

/** One row's height, and what each level of depth indents it by (07 §1: 22 px; 16 px per level, 8 before the first, as the Explorer). */
export const ROW_H = 22;
const INDENT = 16;
const INDENT_FIRST = 8;

/**
 * One row of the structure (07 §1): chevron, the kind's codicon in its colour, the name, the dim description, the cursor dot, and over the end of the row
 * the same buttons as the card (07 §3) on the hovered and the selected row: **the row keeps a column at its end for exactly the buttons it can show** (docs/29-tasks/build/05 TK25c, TASKS's rule), in its flow and empty until
 * hover or the selection, so the right side of the row (a ghost's words, `▣ n`, `✎ 1.2.2`, `+2 planned`, the cursor) stands before it and a hover covers none of it and moves nothing; under 240 px of the row's own width the column is not kept and the buttons float over its end. The row's element carries `data-vscode-context`: a right-click gives VS Code the
 * object, which shows the entries of `webview/context` for `webviewId == 'vnoc.structure'` and passes it to the command (07 §6). After the hover delay the
 * row says what it is (07 §5). Draws; decides nothing.
 */
export function Row({ row, domId, start, contextId, selected, highlighted, cursor, treeFocused, held, onClick, onDoubleClick, onToggle, onContextMenu, onHover }: {
  row: FlatRow;
  /** the row's element id: unique across the panels (the list's `aria-activedescendant` names it) */
  domId: string;
  /** the row's top, in the list */
  start: number;
  contextId: string;
  selected: boolean;
  /** pointed at without selecting (`session.highlight`): the hovered card, a crumb, a search result */
  highlighted: boolean;
  /** the text cursor is in this node */
  cursor: boolean;
  /** the list has the keyboard: the selection is bright, else dim */
  treeFocused: boolean;
  /** the window suite holds the row as hovered (it cannot move a pointer): the buttons show, as on a hover */
  held: boolean;
  onClick: () => void;
  onDoubleClick: () => void;
  onToggle: () => void;
  onContextMenu: () => void;
  /** the pointer is over the row, or left it: the card on the canvas is pointed at (06 §6) */
  onHover: (on: boolean) => void;
}) {
  const { node } = row;
  const description = rowDescription(node);
  const hover = hoverParts(node);
  const tours = useTourCounts((s) => toursOf(s.counts, row.id));
  // what the plan puts here (`screens/02` §7): a node it will make is a dim italic row with its state at the right; a node of the code may show `▣ n`, what changes it, what is planned in it
  const ghost = useGhost(row.id);
  const parts = markParts(useMarks(row.id));
  // the buttons this row can show (`cardButtons`: a folder two, a file or a node of code three, the opened folder none): the column kept for them is exactly that wide
  const strip = { id: row.id, key: row.id, role: "node" as const, kind: node.kind, range: node.range, codeOpen: false, path: node.path };
  const keeps = rowButtons(strip, row.focusRoot, ghost !== undefined);
  // an item before the buttons that is pushed to the right edge (`ml-auto`) carries them there; with none, the buttons' own margin does
  const pushed = ghost !== undefined || tours > 0 || cursor;
  const line = (
    <div
      role="treeitem"
      id={domId}
      aria-level={row.depth + 1}
      aria-expanded={row.hasChildren ? row.open : undefined}
      aria-selected={selected}
      aria-setsize={row.setSize}
      aria-posinset={row.posInSet}
      aria-label={rowLabel(row, { selected, cursor })}
      data-vscode-context={ghost ? undefined : nodeContext({ node: rowFacts(row), contextId, isFocusRoot: row.focusRoot, surface: "sidebar", tours })}
      data-planned={ghost ? "" : undefined}
      data-row={row.id}
      className={cn(rowClasses({ selected, highlighted, treeFocused }), "@container/row", ghost && "italic opacity-70")}
      style={{ top: start, height: ROW_H, paddingLeft: INDENT_FIRST + row.depth * INDENT }}
      onClick={(e) => !(e.target as Element).closest("button") && onClick()}
      onDoubleClick={(e) => !(e.target as Element).closest("button") && onDoubleClick()}
      onContextMenu={onContextMenu}
      onMouseEnter={() => onHover(true)}
      onMouseLeave={() => onHover(false)}
    />
  );
  return (
    <Tooltip>
      <TooltipTrigger render={line}>
        {Array.from({ length: row.depth }, (_, i) => (
          <span key={i} aria-hidden className="pointer-events-none absolute inset-y-0 w-px bg-[var(--indent-guide)] opacity-0 motion-safe:transition-opacity group-hover/tree:opacity-60" style={{ left: INDENT_FIRST + i * INDENT + 7 }} />
        ))}
        {row.hasChildren ? (
          <button
            type="button"
            tabIndex={-1}
            aria-hidden
            className="flex size-4 flex-none items-center justify-center rounded-sm hover:bg-toolbar-hover"
            onClick={(e) => {
              e.stopPropagation();
              if (!row.focusRoot) onToggle();
            }}
          >
            <Codicon name="chevron-right" className={cn("text-[16px] motion-safe:transition-transform", row.open && "rotate-90")} />
          </button>
        ) : (
          <span className="size-4 flex-none" />
        )}
        <span className="mx-1 flex size-4 flex-none items-center justify-center" style={{ color: KINDS[node.kind].color }}>
          <Codicon name={kindIcon(node.kind, row.inClass)} className="text-[16px]" />
        </span>
        <span data-part="name" className={cn(nameClasses(node.syntax_error), parts?.removed && "line-through")}>
          {node.name}
        </span>
        {description && <span data-part="description" className={cn("ml-2 flex-none text-[0.92em]", selected ? "opacity-80" : "text-muted-foreground")}>{description}</span>}
        {parts && (
          <span className={cn("ml-2 flex flex-none items-center gap-1.5 text-[0.92em] not-italic", selected ? "opacity-80" : "text-muted-foreground")} title={parts.tip || undefined} data-part="marks">
            {parts.chip && (
              // `▣ n` selects the node and sets the TASKS filter to it (`screens/02` §8)
              <button
                type="button"
                tabIndex={-1}
                data-part="marks-chip"
                className="rounded-sm hover:bg-toolbar-hover"
                onClick={(e) => {
                  e.stopPropagation();
                  void request("showTasks", { key: row.id, context: contextId }).catch(() => {});
                }}
              >
                {parts.chip}
              </button>
            )}
            {parts.changes && <span>{parts.changes}</span>}
            {parts.planned && <span>{parts.planned}</span>}
          </span>
        )}
        {ghost && <span className={cn("ml-auto flex-none pl-2 text-[0.92em] not-italic", selected ? "opacity-80" : "text-muted-foreground")} data-part="state">{ghost.words}</span>}
        {tours > 0 && (
          <button
            type="button"
            tabIndex={-1}
            data-part="tours"
            title={toursChipTip(tours)}
            aria-label={toursChipTip(tours)}
            className={cn("flex-none rounded-sm px-1 text-[0.92em] hover:bg-toolbar-hover", "ml-auto", selected ? "opacity-80" : "text-muted-foreground")}
            onClick={(e) => {
              e.stopPropagation();
              void request("showTours", { key: row.id, context: contextId }).catch(() => {});
            }}
          >
            {toursChipText(tours)}
          </button>
        )}
        {cursor && (
          <span data-part="cursor" className={cn("flex-none pl-2 text-[color:var(--card-cursor)]", tours === 0 && !ghost && "ml-auto")} title="the cursor is here">
            ●
          </span>
        )}
        {!ghost && keeps > 0 && (
          <div
            data-part="row-actions"
            data-on={selected}
            data-held={held ? "" : undefined}
            style={{ "--keep": `${keptRoom(keeps)}px` } as CSSProperties}
            className={cn(
              "invisible flex w-[var(--keep)] flex-none items-center group-hover:visible data-[held]:visible data-[on=true]:visible",
              !pushed && "ml-auto",
              "@max-[240px]/row:absolute @max-[240px]/row:inset-y-0 @max-[240px]/row:right-0 @max-[240px]/row:hidden @max-[240px]/row:w-auto @max-[240px]/row:bg-[var(--row-bg)] @max-[240px]/row:pl-1 @max-[240px]/row:group-hover:flex @max-[240px]/row:data-[held]:flex @max-[240px]/row:data-[on=true]:flex",
            )}
          >
            <ActionStrip node={strip} contextId={contextId} focusRoot={row.focusRoot} selected={selected} surface="sidebar" before={() => activate(contextId)} />
          </div>
        )}
      </TooltipTrigger>
      <TooltipContent side="right" align="start" arrow={false} className="border border-[color:var(--hover-border)] bg-[color:var(--hover-bg)] text-[length:var(--font-size)] text-[color:var(--hover-fg)]">
        {ghost ? (
          <span className="whitespace-pre-line">{ghostTip(ghost)}</span>
        ) : (
          <span>
            <b>{hover.name}</b> · {hover.kind} · <span className="font-[family-name:var(--editor-font)]">{hover.where}</span>
            {hover.docs && <> · {hover.docs}</>}
            {hover.link && (
              <>
                {" "}
                · <i>{hover.link}</i>
              </>
            )}
            {parts?.tip && <span className="block whitespace-pre-line">{parts.tip}</span>}
          </span>
        )}
      </TooltipContent>
    </Tooltip>
  );
}
