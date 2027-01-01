// What changes each context's pan and zoom (canvas/viewports.ts has the rules). The one copy is in the view (`view.ts`), which saves it with the page's state: a reload of the page keeps it.
// It is not saved across windows, so a new window fits every context.

import { type Viewport, type Viewports, forgetClosed, moved, viewportFor } from "../canvas/viewports.ts";
import { post } from "../host.ts";
import { useSession } from "./session.ts";
import { useView } from "./view.ts";

function keep(change: (held: Viewports) => Viewports): void {
  const held = useView.getState().viewports;
  const next = change(held);
  if (next !== held) useView.setState({ viewports: next });
}

/** The canvas calls this as it is panned or zoomed. */
export function rememberViewport(context: string, at: string, viewport: Viewport): void {
  keep((held) => moved(held, context, at, viewport));
  post({ type: "viewport", context, x: viewport.x, y: viewport.y, zoom: viewport.zoom }); // the extension's test suite reads it
}

/** The pan and zoom to start `context`'s canvas with; null: fit the view. */
export function savedViewport(context: string, at: string): Viewport | null {
  const found = viewportFor(useView.getState().viewports, context, at);
  // one saved before the page was loaded again is of this drawing from now on
  if (found) keep((held) => moved(held, context, at, found));
  return found;
}

// a closed context is forgotten, so one opened later for the same call starts fitted
useSession.subscribe((s) => keep((held) => forgetClosed(held, s.order)));

/** Tells the host the viewport a canvas starts with, without remembering anything: the extension's test suite reads it (a context that comes back reports the one it kept). */
export const reportViewport = (context: string, viewport: Viewport): void => post({ type: "viewport", context, x: viewport.x, y: viewport.y, zoom: viewport.zoom });
