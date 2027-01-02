// What a window of V-NOC needs from the program it runs in (docs/38-standalone/02-the-parts.md). Types only. `extension/` implements it for VS Code, `ide/`
// will for a browser. A side does what it is told and decides nothing about V-NOC.

import type { Events, PanelPage, Range } from "@vnoc/shared/messages";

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
  /** where a click in the tree shows the node: the setting `vnoc.sidebar.click` */
  treeClick(): "auto" | "code" | "canvas";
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
  /** `atMost`: a file of more bytes is refused (`EFBIG`), where the side can tell before it reads it */
  open(path: string, atMost?: number): Promise<Doc>;
  exists(path: string): Promise<boolean>;
  /** true only when there is no such file: what cannot be looked at for another reason (no permission, the disk) is not missing */
  missing(path: string): Promise<boolean>;
  kind(path: string): Promise<"file" | "folder" | undefined>;
  /** all of them, or none. Nothing is written over */
  move(moves: { from: string; to: string }[]): Promise<void>;
}

/** A file as the person has it: with the unsaved typing, where there is an editor. */
export interface Doc {
  /** `file://…` of the path that was asked for, not of what a link leads to: the core compares it */
  readonly uri: string;
  /** fits in 31 bits: the core reads it as an i32 */
  readonly version: number;
  readonly dirty: boolean;
  readonly eol: "\n" | "\r\n";
  /** why it can be read and not written, in words for the person; undefined: it may be written, or the side's editor says so itself */
  readonly readOnly?: string;
  text(range?: Range): string;
  /** one line, without its end. A line past the last is the last */
  line(n: number): string;
  /** false: nothing was written (on a disk: the file is not what was read). No `await` of the caller's is to come between its last read of the document and this call */
  replace(range: Range, text: string): Promise<boolean>;
  save(): Promise<boolean>;
}

export interface Dialogs {
  say(level: "info" | "warn" | "error", text: string, buttons?: string[]): Promise<string | undefined>;
  /** title null: the thin line above the tree */
  progress<T>(title: string | null, run: () => Promise<T>): Promise<T>;
  /** stops everything until it is answered: the button, or undefined for Cancel, which each side adds. `warn`: it is shown as a warning */
  confirm(text: string, buttons: string[], detail?: string, warn?: boolean): Promise<string | undefined>;
  pick<T extends PickItem>(items: T[], options: PickOptions<T>): Promise<T | undefined>;
  input(options: InputOptions): Promise<{ value: string; choice: number } | undefined>;
}

/** `heading`: a line between the items, which cannot be picked. `icon`: a codicon's name */
export interface PickItem {
  label: string;
  description?: string;
  detail?: string;
  icon?: string;
  heading?: boolean;
  picked?: boolean;
}

export interface PickOptions<T> {
  title: string;
  placeholder?: string;
  /** what the typed text is looked for in, beside the label */
  match?: ("description" | "detail")[];
  /** the row the person is on, before it is picked */
  onActive?(item: T): void;
}

export interface InputOptions {
  value: string;
  /**
   * What the box says for this text. `problem`: it cannot be accepted; it is shown once the text was changed or Enter was pressed, not when the box opens. `button`: pressed, `choice` is one more.
   * Asked at the start and after each change.
   */
  words(value: string, choice: number): { title: string; prompt: string; problem?: string; button?: { icon: string; tooltip: string } };
}

export interface Show {
  /** a file, to read or edit. `beside`: next to the canvas */
  file(path: string, how?: { beside?: boolean }): Promise<void>;
  url(url: string): Promise<void>;
  /**
   * Code, with `range` selected. `glance`: a click in the tree, which takes neither the keyboard nor a tab for good. `follow`: only where code is in view
   * beside the canvas already. `keepFocus`: the keyboard stays where it is. `here`: where the person is, over a canvas too. Without `glance`, `follow` and `here` it opens beside a canvas that is in front.
   */
  code(path: string, range: Range | null, how?: { glance?: boolean; follow?: boolean; keepFocus?: boolean; here?: boolean; keep?: boolean }): Promise<void>;
  /** the code editor comes to the front at the tab of a draft of its own; only the browser has such an editor, and such drafts */
  tab?(key: string): void;
  /** a folder, where the side shows folders */
  folder(path: string): Promise<void>;
  /** a file and, beside it, `left.text`, which is in memory alone: nothing is written. `left.title` names the two */
  diff(left: { title: string; text: string }, path: string): Promise<void>;
  /** a doc that was just made, to write in: an editor at that line, or the docs page */
  newDoc(node: string, file: string, line: number): Promise<void>;
}

export interface Pages {
  /** to every open page */
  emit<E extends keyof Events>(name: E, data: Events[E]): void;
  open(page: PanelPage, how?: { keepFocus?: boolean; beside?: boolean }): void;
  /** the docs page, pinned to a node, with one doc of it chosen */
  openDocs(node: string, doc?: string): void;
  /** the sidebar comes up. Resolves when its page has drawn, so that an event sent then is heard */
  openSidebar(): Promise<void>;
  /** V-NOC's side bar comes up, as a click on its icon does: nothing waits for it */
  showSidebar(): Promise<void>;
  /** open, or a tab of it waits to be shown */
  isOpen(page: PanelPage): boolean;
  /** its page runs. A tab that waits to be shown does not */
  isRunning(page: PanelPage): boolean;
  isVisible(page: PanelPage): boolean;
}
