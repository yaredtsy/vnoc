// The node a window is looking at, for the TASKS filter and the Tasks page's `code ▾` (docs/29-tasks/screens/02 §8): the active context's selected node, and the node the canvas is focused on. Both come from the session, which
// every page has; which tasks touch a node, and how, is the core's. A selected call is no node here (the tours follow its callee: tasks do not), a tour context has none, and the project's root (`/`) is no filter.

import { isCallId } from "@vnoc/shared/calls.ts";
import type { Session } from "@vnoc/shared/session.ts";

/** The project's root, as the structure names it: every task is on it, so it filters nothing. */
const ROOT = "/";

type Seen = Pick<Session, "contexts" | "active">;

/** The structure key of the node the active context has selected; null: none, a call, the root, or a tour context. */
export function selectedNode(session: Seen): string | null {
  const c = session.contexts[session.active];
  if (!c || c.kind === "tour" || c.selected === null || c.selected === ROOT || isCallId(c.selected)) return null;
  return c.selected;
}

/** The structure key of the node the active context is focused on (the last of its focus path); null: no focus, or a tour context. */
export function focusedNode(session: Seen): string | null {
  const c = session.contexts[session.active];
  if (!c || c.kind === "tour") return null;
  const last = c.focus.at(-1);
  return last === undefined || last === ROOT ? null : last;
}
