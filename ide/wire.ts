// Every message between the server and the shell, declared once (docs/38-standalone/03-the-server.md §6): one JSON object for each WebSocket message.
// What a page and the host say to each other is `shared/messages.ts`'s, and goes through unchanged.

import type { EventMessage, Notes, Page, RequestMessage, ResponseMessage } from "@vnoc/shared/messages";

/** A page the shell has a frame for. */
export type Frame = "sidebar" | Page;

/** shell → server, the first message of a line: the key, and the pages the shell has open, so that a docs page that comes back is told what to show */
export interface Hello {
  key: string;
  frames: Frame[];
}

/** shell → server, after `{ project }` */
export type ToServer =
  /** what a page posted, as it was */
  | { page: Frame; message: RequestMessage | Notes }
  /** whether the browser's tab is in front */
  | { front: boolean }
  /** the shell took this page's frame away */
  | { closed: Frame }
  /** the button of a notice. Only the shell's own buttons send these: what a page posts is always `{ page, message }` */
  | { trust: true }
  | { tryAgain: true };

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
  | { show: "page"; page: Page; keepFocus?: boolean; node?: string; doc?: string }
  /** a page asked to be closed */
  | { show: "close"; page: Page }
  /** an `http(s)` address, for a new tab */
  | { show: "url"; url: string }
  /** a text for the clipboard */
  | { show: "copy"; text: string }
  /** the project's folder is not there; the line is closed after it */
  | { gone: string }
  /** what a person can do something about, with the core's sentence: `untrusted` (Rust calls) or `coreStopped`. A tab that connects later is told it too */
  | { notice: NoticeKind; text: string }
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
