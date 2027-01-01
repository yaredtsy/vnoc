// Every message between the server and the shell, declared once (docs/38-standalone/03-the-server.md §6): one JSON object for each WebSocket message.
// What a page and the host say to each other is `shared/messages.ts`'s, and goes through unchanged.

import type { AttentionRow, DrawnRow } from "@vnoc/host/attention.ts";
import type { InputOptions, PickItem } from "@vnoc/host/editor.ts";
import type { EventMessage, Notes, Page, RequestMessage, ResponseMessage } from "@vnoc/shared/messages";

/** The colours: those of the computer, dark or light. */
export type Theme = "system" | "dark" | "light";

/** A page the shell has a frame for. */
/** `diff`: the frame of the dialog of *Show Diff*, which is there only while the dialog is */
export type Frame = "sidebar" | Page | "code" | "diff";

/** shell → server, the first message of a line: the key, and the pages the shell has open, so that a docs page that comes back is told what to show */
export interface Hello {
  key: string;
  frames: Frame[];
}

/** What the input box says for one text (`InputOptions.words`): the server's, asked on each change. */
export type InputWords = ReturnType<InputOptions["words"]>;

/** A message, a question, a list, a box to type in, or the progress of something (docs/38-standalone/04-the-shell.md §2). The server numbers each. */
export type Ask =
  | { kind: "say"; level: "info" | "warn" | "error"; text: string; buttons: string[] }
  /** answered with one of `buttons`, or nothing for Cancel, which the shell adds */
  | { kind: "confirm"; text: string; buttons: string[]; detail?: string; warn?: boolean }
  /** answered with the index of the picked item */
  | { kind: "pick"; title: string; placeholder?: string; items: PickItem[]; match?: ("description" | "detail")[] }
  /** `value`: what is in the box at the start. `words` are those of `at`. The same number again: other words, for another text */
  | { kind: "input"; value: string; words: InputWords; at: { value: string; choice: number } }
  /** stays until `done` with the same number */
  | { kind: "progress"; title: string }
  | { kind: "done" };

export type Asked = { ask: number } & Ask;

/** A row of Needs Attention: what a click or a menu entry sends back, how it is drawn, and the rows of a group. */
export interface AttentionNode {
  row: AttentionRow;
  drawn: DrawnRow;
  rows?: AttentionNode[];
}

/** What the shell draws by itself: all of it to a tab that connects, and after that what changed. */
export interface State {
  /** the menus' keys (`vnoc.focused` …): these are added to those the shell has */
  keys?: Record<string, unknown>;
  /** the entries of the table that the browser runs */
  names?: string[];
  /** something is being read */
  busy?: boolean;
  /** the groups of Needs Attention that have rows */
  attention?: AttentionNode[];
  /** the tour's item at the foot (`▶ Tour 3/10`), or `null` for none */
  tour?: string | null;
  /** the folder may run programs that it can choose (docs/38-standalone/03-the-server.md §4) */
  trusted?: boolean;
  /** the colours, the same for every project */
  theme?: Theme;
  /** the editors this computer has for *Open in …*, and the id of the one used last; there when the code editor was opened */
  openIn?: { editors: { id: string; name: string }[]; last?: string };
}

/** shell → server: what the person did with a message or a question */
export type Answered =
  /** a button's text, the index of a picked item, `{ value, choice }` of the box; no `value`: it was dismissed */
  | { answer: number; value?: string | number | { value: string; choice: number } }
  /** the text of an input box while it is typed */
  | { typing: number; value: string; choice: number }
  /** the row of a list the person is on */
  | { active: number; value: number };

/** shell → server, after `{ project }` */
export type ToServer =
  /** what a page posted, as it was */
  | { page: Frame; message: RequestMessage | Notes }
  /** whether the browser's tab is in front */
  | { front: boolean }
  /** the shell took this page's frame away */
  | { closed: Frame }
  /** *Open in …*: a program of the computer is started, on what the code editor shows. Only the shell's button sends this */
  | { openIn: string }
  /** the code editor's tab came to the front: a file that nothing watches is read again */
  | { codeFront: true }
  /** the tour's item at the foot was clicked */
  | { tourStatus: true }
  /** the colours at the foot were clicked: the server asks which. Only the shell's button sends this */
  | { theme: true }
  /** the button of a notice. Only the shell's own buttons send these: what a page posts is always `{ page, message }` */
  | { trust: true }
  | { tryAgain: true }
  /** *Show Log* of a notice */
  | { showLog: true }
  /** a menu entry was chosen: its name, and what the page said of the thing that was clicked */
  | { command: string; argument?: unknown }
  /** only the shell answers: what a page posts is always `{ page, message }` */
  | Answered;

/** A row of the list of projects, at `/`. */
export interface ListRow {
  id: string;
  name: string;
  /** as it is shown: `~/…` for a folder of the person's own */
  path: string;
  /** ISO 8601 */
  lastOpened: string;
  /** whether the folder is there */
  found: boolean;
}

/** shell → server on the line of the list, after the first `{ projects }` */
export interface Remove {
  /** the id of a row that is not found */
  remove: string;
}

export type NoticeKind = "untrusted" | "coreStopped";

/** server → shell */
export type ToShell =
  /** the key was right: the project's name. The shell makes its frames now */
  | { project: string }
  /** an answer to one page, or an event */
  | { to: Frame; message: ResponseMessage | EventMessage }
  /** a page comes up; `node` and `doc` are what a new docs page is pinned to */
  | { show: "page"; page: Page | "code"; keepFocus?: boolean; node?: string; doc?: string }
  /** a page asked for Needs Attention */
  | { show: "attention" }
  /** a page asked to be closed */
  | { show: "close"; page: Page | "diff" }
  /** the dialog of *Show Diff* opens; its frame is told the texts */
  | { show: "diff"; title: string }
  /** an `http(s)` address, for a new tab */
  | { show: "url"; url: string }
  /** a text for the clipboard */
  | { show: "copy"; text: string }
  /** the project's log: its last lines */
  | { show: "log"; text: string }
  /** the project's folder is not there; the line is closed after it */
  | { gone: string }
  /** what a person can do something about, with the core's sentence: `untrusted` (Rust calls) or `coreStopped`. A tab that connects later is told it too */
  | { notice: NoticeKind; text: string }
  | Asked
  | { state: State }
  /** the line of the list: its rows, at the start and after each change */
  | { projects: ListRow[] };

/** The name of the key in the browser's `localStorage`: the page of `/enter/` puts it there, the shell reads it. */
export const KEY_ITEM = "vnoc:key";

/** The codes the server closes a line with. Another tab has taken the project. */
export const TAKEN = 4000;
/** The first message was not the key, or none came in time. */
export const NO_KEY = 4001;
/** The project's folder is not there any more. */
export const GONE = 4002;
/** The server knows no project of this id. */
export const UNKNOWN = 4003;
