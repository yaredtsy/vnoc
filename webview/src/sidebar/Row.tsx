import { Codicon } from "@/components/Codicon.tsx";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip.tsx";
import { cn } from "@/lib/utils.ts";
import { ActionStrip } from "../node-card/ActionStrip.tsx";
import { KINDS, kindIcon } from "../node-card/kinds.ts";
import { nodeContext } from "../node-card/nodeContext.ts";
import { request } from "../host.ts";
import { toursOf, useTourCounts } from "../state/tourCounts.ts";
import { activate } from "./actions.ts";
import { toursChipText, toursChipTip } from "./tours/onView.ts";
import type { FlatRow } from "./flatten.ts";
import { hoverParts } from "./hover.ts";
import { rowDescription, rowFacts, rowLabel } from "./rowFacts.ts";
import { nameClasses, rowClasses } from "./rowLook.ts";

/**
 * One row's height: 22 px as in VS Code (07 §1), and what the page says otherwise (`data-row-height`, docs/38-standalone/07-the-look.md §3). The list scrolls,
 * pages and draws with this number.
 */
export const ROW_H = Number(document.getElementById("root")?.dataset.rowHeight) || 22;
/** What each level of depth indents a row by (07 §1). What is in front of the first is `--row-indent-first`. */
const INDENT = 16;

/**
 * One row of the structure (07 §1): chevron, the kind's codicon in its colour, the name, the dim description, the cursor dot, and at the end of the row
 * the same buttons as the card (07 §3) on the hovered and the selected row. The row's element carries `data-vscode-context`: a right-click gives VS Code the
 * object, which shows the entries of `webview/context` for `webviewId == 'vnoc.structure'` and passes it to the command (07 §6). After the hover delay the
 * row says what it is (07 §5). Draws; decides nothing.
 */
export function Row({ row, domId, start, contextId, selected, highlighted, cursor, treeFocused, onClick, onDoubleClick, onToggle, onContextMenu, onHover }: {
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
      data-vscode-context={nodeContext({ node: rowFacts(row), contextId, isFocusRoot: row.focusRoot, surface: "sidebar", tours })}
      className={rowClasses({ selected, highlighted, treeFocused })}
      style={{ top: start, height: ROW_H, paddingLeft: `calc(var(--row-indent-first) + ${row.depth * INDENT}px)` }}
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
          <span key={i} aria-hidden className="pointer-events-none absolute inset-y-0 w-px bg-[var(--indent-guide)] opacity-[var(--guide-rest)] motion-safe:transition-opacity group-hover/tree:opacity-[var(--guide-hover)]" style={{ left: `calc(var(--row-indent-first) + ${i * INDENT + 7}px)` }} />
        ))}
        {/* everything but the buttons: they are after it, so the name is cut with `…` before them */}
        <span className="flex min-w-0 flex-1 items-center self-stretch overflow-hidden">
          {row.hasChildren ? (
            <button
              type="button"
              tabIndex={-1}
              aria-hidden
              className={cn("flex size-4 flex-none items-center justify-center rounded-sm hover:bg-toolbar-hover", selected ? "opacity-80" : "text-muted-foreground")}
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
          <span className={nameClasses(node.syntax_error)}>{node.name}</span>
          {description && <span className={cn("ml-2 flex-none text-[0.92em]", selected ? "opacity-80" : "text-muted-foreground")}>{description}</span>}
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
            <span className={cn("flex-none pl-2 text-[color:var(--card-cursor)]", tours === 0 && "ml-auto")} title="the cursor is here">
              ●
            </span>
          )}
        </span>
        <div className="mr-[calc(var(--row-actions-end)-var(--row-pad-end))] hidden flex-none items-center pl-1 group-hover:flex data-[on=true]:flex" data-on={selected}>
          <ActionStrip node={{ id: row.id, key: row.id, role: "node", kind: node.kind, range: node.range, codeOpen: false, path: node.path }} contextId={contextId} focusRoot={row.focusRoot} selected={selected} surface="sidebar" before={() => activate(contextId)} />
        </div>
      </TooltipTrigger>
      <TooltipContent side="right" align="start" arrow={false} className="border border-[color:var(--hover-border)] bg-[color:var(--hover-bg)] text-[length:var(--font-size)] text-[color:var(--hover-fg)]">
        <span>
          <b>{hover.name}</b> · {hover.kind} · <span className="font-[family-name:var(--editor-font)]">{hover.where}</span>
          {hover.docs && <> · {hover.docs}</>}
          {hover.link && (
            <>
              {" "}
              · <i>{hover.link}</i>
            </>
          )}
        </span>
      </TooltipContent>
    </Tooltip>
  );
}
