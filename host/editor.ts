// What a window of V-NOC needs from the program it runs in (docs/38-standalone/02-the-parts.md). Types only. `extension/` implements it for VS Code, `ide/`
// will for a browser. A side does what it is told and decides nothing about V-NOC.

import type { Events, Page } from "@vnoc/shared/messages";

export interface Editor {
  /** the opened folder, absolute. undefined: VS Code with no folder open */
  folder: string | undefined;
  store: Store;
  files: Files;
  dialogs: Dialogs;
  show: Show;
  pages: Pages;
  /** a key that the menus' `when` reads (`vnoc.hasMissing`) */
  setKey(key: string, value: unknown): void;
  log(line: string): void;
  copy(text: string): Promise<void>;
  /** the tour's item at the foot (`▶ Tour 3/10`); null hides it */
  tourStatus(text: string | null): void;
  /** the core refused a call tree because the folder is not trusted. Each side has its own way to trust one */
  untrusted(message: string): void;
  /** the core does not run and will not come back by itself. `restart` is there when it can be tried */
  coreStopped(reason: string, restart?: () => Promise<void>): void;
}

/** What is remembered for this project: the session, the drafts. `undefined` removes the key. */
export interface Store {
  get<T>(key: string): T | undefined;
  set(key: string, value: unknown): void;
}

export interface Files {
  /** the text as the person sees it: with the unsaved typing, where there is an editor */
  text(path: string): Promise<string>;
  /** the files with unsaved changes. Always [] where there is no editor */
  dirty(): string[];
}

export interface Dialogs {
  say(level: "info" | "warn" | "error", text: string, buttons?: string[]): Promise<string | undefined>;
  /** title null: the thin line above the tree */
  progress<T>(title: string | null, run: () => Promise<T>): Promise<T>;
}

export interface Show {
  /** a file, to read or edit. `beside`: next to the canvas */
  file(path: string, how?: { beside?: boolean }): Promise<void>;
  url(url: string): Promise<void>;
}

export interface Pages {
  /** to every open page */
  emit<E extends keyof Events>(name: E, data: Events[E]): void;
  open(page: Page): void;
  /** open, or a tab of it waits to be shown */
  isOpen(page: Page): boolean;
  isVisible(page: Page): boolean;
}
