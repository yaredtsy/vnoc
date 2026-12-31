import type { Store } from "@vnoc/host/editor.ts";

import { type Home, isObject } from "../home.ts";

/** How long after a change it may still be only in memory. */
const LATER_MS = 500;

/** `windows/<id>.json`: what VS Code calls the workspace state of a project, the session and the drafts. */
export interface KeptStore extends Store {
  /** writes now what is not written yet */
  flush(): void;
  /** `flush`, and nothing is written from here on: what a window that ended still says does not come over the file */
  close(): void;
}

/** Through JSON, as VS Code keeps it: what is read is a copy. `tell`: the file cannot be written. */
export function createStore(home: Home, name: string, tell: (line: string) => void, laterMs = LATER_MS): KeptStore {
  const held = new Map(Object.entries(home.read(name, isObject) ?? {}).map(([key, value]) => [key, JSON.stringify(value)]));
  let timer: NodeJS.Timeout | undefined;
  let changed = false;
  let ended = false;

  const flush = () => {
    clearTimeout(timer);
    timer = undefined;
    if (!changed) return;
    try {
      home.write(name, Object.fromEntries([...held].map(([key, text]) => [key, JSON.parse(text) as unknown])));
      changed = false;
    } catch (e) {
      tell(`V-NOC could not save what a window remembers: ${(e as Error).message}`);
    }
  };

  return {
    get: (key) => {
      const text = held.get(key);
      return text === undefined ? undefined : JSON.parse(text);
    },
    set: (key, value) => {
      if (ended) return;
      if (value === undefined) held.delete(key);
      else held.set(key, JSON.stringify(value));
      changed = true;
      timer ??= setTimeout(flush, laterMs); // not started again by a later change: none waits longer than this
    },
    flush,
    close: () => {
      flush();
      ended = true;
    },
  };
}
