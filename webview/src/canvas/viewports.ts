// Each context's pan and zoom, remembered while it is open (docs/16-ui-redesign/03-canvas.md §4). Pure; `state/viewports.ts` has what changes them, and `state/view.ts` holds the one copy
// and saves it with the page's state, so that a reload of the page keeps it. The canvas keeps `moved` up to date as it is panned, so leaving a context has already saved it.

import type { ContextId } from "@vnoc/shared/session.ts";

export interface Viewport {
  x: number;
  y: number;
  zoom: number;
}

/**
 * A viewport is the pan and zoom of one drawing: `at` names it (the same drawn root, the same load of the structure), so a context that was refocused is fitted again.
 * `restored`: it was saved before the page was loaded again, and the canvas has not drawn it since.
 */
export type Viewports = Readonly<Record<ContextId, { at: string; viewport: Viewport; restored?: true }>>;

/** The drawn root of `at` (`<load>:<root>`). The loads are counted from the start again in a page that was loaded again, so there only the root says whether the drawing is the same. */
const rootOf = (at: string) => at.slice(at.indexOf(":") + 1);

/** Remember the viewport `context` has now. The same object when it is the one already held. */
export function moved(held: Viewports, context: ContextId, at: string, viewport: Viewport): Viewports {
  const old = held[context];
  if (old && !old.restored && old.at === at && old.viewport.x === viewport.x && old.viewport.y === viewport.y && old.viewport.zoom === viewport.zoom) return held;
  return { ...held, [context]: { at, viewport } };
}

/** What to show when `context` comes up: its own pan and zoom, or null to fit the view (never seen, or the drawing is another one now). */
export function viewportFor(held: Viewports, context: ContextId, at: string): Viewport | null {
  const mine = held[context];
  if (!mine) return null;
  return mine.at === at || (mine.restored && rootOf(mine.at) === rootOf(at)) ? mine.viewport : null;
}

/** Forget the contexts that are closed. The same object when none was. */
export function forgetClosed(held: Viewports, open: readonly ContextId[]): Viewports {
  const gone = Object.keys(held).filter((id) => !open.includes(id));
  if (gone.length === 0) return held;
  return Object.fromEntries(Object.entries(held).filter(([id]) => open.includes(id)));
}

/** What goes into the page's saved state. */
export const toSave = (held: Viewports): Viewports => Object.fromEntries(Object.entries(held).map(([id, { at, viewport }]) => [id, { at, viewport }]));

/** What was in the page's saved state: whatever is not a viewport is dropped. */
export function fromSaved(saved: unknown): Viewports {
  if (typeof saved !== "object" || saved === null) return {};
  const held: Record<string, Viewports[string]> = {};
  for (const [id, entry] of Object.entries(saved as Record<string, Partial<Viewports[string]> | null>)) {
    const { x, y, zoom } = (entry?.viewport ?? {}) as Partial<Viewport>;
    if (typeof entry?.at !== "string" || ![x, y, zoom].every(Number.isFinite)) continue;
    held[id] = { at: entry.at, viewport: { x: x!, y: y!, zoom: zoom! }, restored: true };
  }
  return held;
}
