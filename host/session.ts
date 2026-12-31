import type { CallLookup } from "@vnoc/shared/calls.ts";
import type { TreeNode } from "@vnoc/shared/messages";
import { type ContextId, type Intent, type Session, reduce, restoreSession, toSaved } from "@vnoc/shared/session.ts";

import type { Editor, Store } from "./editor.ts";
import { Signal } from "./signal.ts";

// The one copy of the session (docs/10-ui-rework/01-state.md). Everything that changes focus, selection, the canvas's open nodes, the cursor node
// or a reveal does it through `dispatch`; the sidebar reads `get()`, and every page is sent the new snapshot from `onChange`.

const SAVED_KEY = "vnoc.session.v1";
/** What the version before the session kept: a plain array, the focus stack. Read once, then deleted. */
const OLD_FOCUS_KEY = "vnoc.focus";

export interface Change {
  prev: Session;
  next: Session;
  intent: Intent;
}

export class SessionStore {
  private state: Session;
  private readonly changes = new Signal<Change>();
  /** Fires with the session before and after, so a listener can do only what moved. */
  readonly onChange = this.changes.on;
  private readonly store: Store;
  private readonly setKey: Editor["setKey"];
  private readonly tree: () => TreeNode | undefined;
  private readonly calls: CallLookup;

  constructor(
    store: Store,
    setKey: Editor["setKey"],
    /** the structure the intents are checked against; none before the first one arrives */
    tree: () => TreeNode | undefined,
    /** what a call id points at, from the call trees the host holds (EXPLORE contexts open from calls) */
    calls: CallLookup,
  ) {
    this.store = store;
    this.setKey = setKey;
    this.tree = tree;
    this.calls = calls;
    const old = store.get<unknown>(OLD_FOCUS_KEY);
    this.state = restoreSession(store.get<unknown>(SAVED_KEY), old);
    if (old !== undefined) {
      store.set(SAVED_KEY, toSaved(this.state)); // the converted focus must not be lost if nothing is dispatched
      store.set(OLD_FOCUS_KEY, undefined);
    }
    setContextKeys(setKey, undefined, this.state);
  }

  get(): Session {
    return this.state;
  }

  dispatch(intent: Intent, context: ContextId = this.state.active): void {
    const tree = this.tree();
    if (!tree) return; // nothing can be checked before the first structure arrives
    const prev = this.state;
    const next = reduce(prev, context, intent, tree, this.calls);
    if (next === prev) return;
    this.state = next;
    // the cursor, the highlight and a reveal are not saved: a cursor move must not write to disk
    if (next.contexts !== prev.contexts || next.order !== prev.order || next.active !== prev.active) this.store.set(SAVED_KEY, toSaved(next));
    setContextKeys(this.setKey, prev, next);
    this.changes.fire({ prev, next, intent });
  }
}

/** The context keys that menus and the view test: set only when the value moves. */
function setContextKeys(setKey: Editor["setKey"], prev: Session | undefined, next: Session) {
  const keys = {
    "vnoc.focused": (s: Session) => s.contexts[s.active].focus.length > 0,
    "vnoc.hasSelection": (s: Session) => s.contexts[s.active].selected !== null,
    // the canvas background's Close Explore, and the palette's Close
    "vnoc.activeIsExplore": (s: Session) => s.contexts[s.active].kind === "explore",
  };
  for (const [key, value] of Object.entries(keys)) {
    if (!prev || value(prev) !== value(next)) setKey(key, value(next));
  }
}
