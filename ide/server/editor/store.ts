import type { Store } from "@vnoc/host/editor.ts";

/** In memory until the server stops (the home folder is S4). Through JSON, as VS Code keeps it: what is read is a copy. */
export function createStore(): Store {
  const held = new Map<string, string>();
  return {
    get: (key) => {
      const text = held.get(key);
      return text === undefined ? undefined : JSON.parse(text);
    },
    set: (key, value) => void (value === undefined ? held.delete(key) : held.set(key, JSON.stringify(value))),
  };
}
