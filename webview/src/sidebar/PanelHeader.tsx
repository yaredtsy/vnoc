import { Codicon } from "@/components/Codicon.tsx";
import { cn } from "@/lib/utils.ts";
import { panelContext } from "../node-card/nodeContext.ts";
import { dispatch } from "../state/session.ts";
import { activate } from "./actions.ts";
import type { Panel } from "./panels.ts";

/** The word before the names. VS Code writes it in capitals, as its section headers; the browser as it stands (`--section-case`, tokens.css). */
const WORD = "[text-transform:var(--section-case)]";

/**
 * A panel's header, drawn when there are two or more contexts (06 §4): `MAIN`, or `◇ EXPLORE: reserve_stock · from checkout_order` with a ✕ (`Main` and
 * `Explore:` in the browser, whose sizes are those of the Tours header). Bold when the panel is the active one, in italics while it is a preview (09 §4); the
 * tooltip says what the call is. A click activates it; a right-click is the header's menu (08 §5: Close, Close Others). Draws; decides nothing.
 */
export function PanelHeader({ panel }: { panel: Panel }) {
  return (
    <div className="flex h-[var(--section-h)] flex-none items-center gap-1 bg-[color:var(--section-header-bg)] pr-[var(--section-pad-end)] pl-2 text-[length:var(--section-font)] text-[color:var(--section-header-fg)]" data-vscode-context={panelContext(panel)}>
      <button type="button" className={cn("min-w-0 flex-1 truncate text-left", panel.active && "font-bold", panel.preview && "italic")} title={panel.tooltip ?? undefined} aria-current={panel.active ? "true" : undefined} onClick={() => activate(panel.id)}>
        {panel.name === null ? (
          <span className={WORD}>Main</span>
        ) : (
          <>
            ◇ <span className={WORD}>Explore:</span> {panel.name}
          </>
        )}
      </button>
      {panel.closable && (
        <button
          type="button"
          aria-label={`Close ${panel.label}`}
          title="Close"
          className="flex size-[var(--panel-close)] flex-none items-center justify-center rounded-sm hover:bg-toolbar-hover"
          onPointerDown={(e) => e.stopPropagation()} // closing it must not first make it the active one
          onClick={() => dispatch({ type: "closeContext", id: panel.id }, panel.id)}
        >
          <Codicon name="close" className="text-[14px]" />
        </button>
      )}
    </div>
  );
}
