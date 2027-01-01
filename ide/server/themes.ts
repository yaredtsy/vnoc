import type { Theme } from "../wire.ts";
import { type Home, isObject } from "./home.ts";

// The colours of every project (docs/38-standalone/04-the-shell.md §4): one choice, kept in `settings.json`, whose other keys stay as they are.

const FILE = "settings.json";

export const isTheme = (value: unknown): value is Theme => value === "system" || value === "dark" || value === "light";

export interface Themes {
  /** *Same as the Computer* when the file says nothing, or something else */
  current(): Theme;
  choose(theme: Theme): void;
  /** `run` after each choice, until what is returned is called */
  onChange(run: (theme: Theme) => void): () => void;
}

export function createThemes(home: Pick<Home, "read" | "write">): Themes {
  const watchers = new Set<(theme: Theme) => void>();
  const settings = () => home.read(FILE, isObject) ?? {};
  return {
    current: () => {
      const { theme } = settings();
      return isTheme(theme) ? theme : "system";
    },
    choose(theme) {
      home.write(FILE, { ...settings(), theme });
      for (const watcher of watchers) watcher(theme);
    },
    onChange(run) {
      watchers.add(run);
      return () => void watchers.delete(run);
    },
  };
}
