import { useRef } from "react";

import { PANEL_LEAST, panelMost, panelWidthOf } from "./panelWidth.ts";

/**
 * **The panel's left edge** (docs/29-tasks/build/06 DOC1): a bar between the views and the panel that drags to resize it, and with the keys (the arrows by 16 px, Home and End to the least and the most). The panel is held between its least and
 * the most that leaves the List its room (`panelWidth.ts`). While it is dragged the page shows the width at once (`onLive`); when it lets go, the width is kept (`onKeep`: for the window).
 */
export function PanelResize({ width, page, onLive, onKeep }: { width: number; page: number; onLive: (w: number | null) => void; onKeep: (w: number) => void }) {
  const start = useRef<{ x: number; width: number; now: number } | null>(null);
  const most = panelMost(page);
  return (
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label="Resize the panel"
      aria-valuenow={width}
      aria-valuemin={PANEL_LEAST}
      aria-valuemax={most}
      tabIndex={0}
      data-part="panel-resize"
      title="Drag to resize the panel"
      className="relative z-10 -mr-[3px] -ml-[3px] w-[6px] flex-none cursor-col-resize bg-transparent hover:bg-[color:var(--ring)] focus-visible:bg-[color:var(--ring)] focus-visible:outline-none"
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId);
        start.current = { x: e.clientX, width, now: width };
      }}
      onPointerMove={(e) => {
        const s = start.current;
        if (s === null) return;
        // the panel is on the right: the edge moving left makes it wider
        s.now = panelWidthOf(s.width + (s.x - e.clientX), page);
        onLive(s.now);
      }}
      onPointerUp={(e) => {
        const s = start.current;
        start.current = null;
        if (e.currentTarget.hasPointerCapture(e.pointerId)) e.currentTarget.releasePointerCapture(e.pointerId);
        onLive(null);
        if (s !== null && s.now !== s.width) onKeep(s.now);
      }}
      onKeyDown={(e) => {
        const step = e.key === "ArrowLeft" ? 16 : e.key === "ArrowRight" ? -16 : 0;
        const to = e.key === "Home" ? PANEL_LEAST : e.key === "End" ? most : width + step;
        if (step === 0 && e.key !== "Home" && e.key !== "End") return;
        e.preventDefault();
        onKeep(panelWidthOf(to, page));
      }}
    />
  );
}
