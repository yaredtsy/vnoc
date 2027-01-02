import type { Pages } from "@vnoc/host/editor.ts";
import { event } from "@vnoc/host/relay.ts";
import type { Events, Page, ResponseMessage } from "@vnoc/shared/messages";

import type { Frame, ToShell } from "../../wire.ts";

// The pages of the one tab. A page listens from its first message on; what is sent to a page of the tab before that is kept and then sent in order, so
// nothing is lost while a page starts (docs/38-standalone/03-the-server.md §6).

/** How long `openSidebar` waits for the sidebar to draw: the command that waits must not hang. */
const DREW_MS = 5000;

interface State {
  /** the tab has a frame for it */
  open: boolean;
  listening: boolean;
  /** which frame of this page it is: an answer for a frame that is gone is not sent to the next one, whose requests count from 1 again */
  frame: number;
  /** what waits for it to listen */
  kept: ToShell[];
}

const state = (): State => ({ open: false, listening: false, frame: 0, kept: [] });

export class BrowserPages implements Pages {
  private send: ((message: ToShell) => void) | undefined;
  /** the browser's tab is in front */
  private front = true;
  private readonly frames: Record<Frame, State> = { sidebar: state(), canvas: state(), docs: state(), code: state(), diff: state() };
  private sidebarHasDrawn = false;
  private waiting: (() => void)[] = [];
  private readonly drewMs: number;

  constructor(drewMs = DREW_MS) {
    this.drewMs = drewMs;
  }

  // ── what the tab does ────────────────────────────────────────────────────────────────────────────────────────────────

  /** A tab has connected: it makes the sidebar and the canvas, and the docs page and the code editor when asked to, or now when it comes back with one (`frames`). */
  connect(send: (message: ToShell) => void, frames: Frame[] = []): void {
    this.gone();
    this.send = send;
    this.front = true;
    this.frames.sidebar.open = true;
    this.frames.canvas.open = true;
    this.frames.docs.open = frames.includes("docs");
    this.frames.code.open = frames.includes("code");
    this.frames.diff.open = false; // a dialog is not made again with its tab
  }

  gone(): void {
    this.send = undefined;
    for (const page of Object.keys(this.frames) as Frame[]) this.closed(page);
  }

  /** The same tab makes its pages again: those that were there are gone. */
  anew(): void {
    this.connect(this.send!, []);
  }

  /** The shell took a page's frame away, or the tab is gone. */
  closed(page: Frame): void {
    const held = this.frames[page];
    held.open = false;
    held.listening = false;
    held.frame++;
    held.kept = [];
    if (page === "sidebar") this.sidebarHasDrawn = false;
  }

  /** A message of a page: its frame is there and listens now (a docs page that was open comes back by itself when the line does). */
  heard(page: Frame): void {
    const held = this.frames[page];
    held.open = true;
    if (held.listening) return;
    held.listening = true;
    for (const message of held.kept.splice(0)) this.send?.(message);
  }

  /** The way back for an answer to what this frame asks. */
  answerTo(page: Frame): (message: ResponseMessage) => void {
    const { frame } = this.frames[page];
    return (message) => {
      if (this.frames[page].frame === frame) this.send?.({ to: page, message });
    };
  }

  sidebarDrew(): void {
    this.sidebarHasDrawn = true;
    this.waiting.splice(0).forEach((done) => done());
  }

  setFront(front: boolean): void {
    this.front = front;
  }

  hasTab(): boolean {
    return this.send !== undefined;
  }

  /** To the shell itself, when there is a tab. */
  tell(message: ToShell): void {
    this.send?.(message);
  }

  // ── what the window asks (`host/editor.ts`) ──────────────────────────────────────────────────────────────────────────

  emit<E extends keyof Events>(name: E, data: Events[E]): void {
    for (const page of Object.keys(this.frames) as Frame[]) this.to(page, name, data);
  }

  open(page: Page, how?: { keepFocus?: boolean }): void {
    if (!this.send) return;
    this.frames[page].open = true;
    this.send({ show: "page", page, keepFocus: how?.keepFocus });
  }

  openDocs(node: string, doc?: string): void {
    if (!this.send) return;
    const held = this.frames.docs;
    // a new page learns both from its HTML; one that is there is told
    if (held.open) this.to("docs", "showNode", doc ? { id: node, path: doc } : { id: node });
    held.open = true;
    this.send({ show: "page", page: "docs", keepFocus: true, node, doc });
  }

  // ── the code editor, which only the browser has ──────────────────────────────────────────────────────────────────────

  /** It comes to the front, and takes the keyboard unless `keepFocus` says not to. */
  openCode(keepFocus?: boolean): void {
    if (!this.send) return;
    this.frames.code.open = true;
    this.send({ show: "page", page: "code", keepFocus });
  }

  get codeOpen(): boolean {
    return this.frames.code.open;
  }

  /** To the code editor alone: nothing when it is not there. */
  toCode<E extends keyof Events>(name: E, data: Events[E]): void {
    this.to("code", name, data);
  }

  /** The dialog of *Show Diff*, with these texts: its frame is told them when it listens, or at once when it is there already. */
  openDiff(texts: Events["showDiff"]): void {
    if (!this.send) return;
    this.frames.diff.open = true;
    this.send({ show: "diff", title: texts.title });
    this.to("diff", "showDiff", texts);
  }

  openSidebar(): Promise<void> {
    if (this.sidebarHasDrawn) return Promise.resolve();
    return new Promise((resolve) => {
      const done = () => (clearTimeout(timer), resolve());
      const timer = setTimeout(() => {
        this.waiting = this.waiting.filter((w) => w !== done);
        resolve();
      }, this.drewMs);
      this.waiting.push(done);
    });
  }

  /** the sidebar is always there, beside the pages */
  showSidebar(): Promise<void> {
    return Promise.resolve();
  }

  isOpen(page: Page): boolean {
    return this.frames[page].open;
  }

  isRunning(page: Page): boolean {
    return this.frames[page].listening;
  }

  isVisible(page: Page): boolean {
    return this.frames[page].listening && this.front;
  }

  private to<E extends keyof Events>(page: Frame, name: E, data: Events[E]): void {
    const held = this.frames[page];
    if (!held.open || !this.send) return;
    const message: ToShell = { to: page, message: event(name, data) };
    if (held.listening) this.send(message);
    else held.kept.push(message);
  }
}
