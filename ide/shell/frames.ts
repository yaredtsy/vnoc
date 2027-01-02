import { type Answered, type Asked, type Frame, GONE, type Hello, KEY_ITEM, type ListRow, NO_KEY, type NoticeKind, type Remove, type State, TAKEN, type Theme, type ToServer, type ToShell, UNKNOWN } from "../wire.ts";
import { type FromBridge, type ToBridge, isFromBridge } from "./frameMessages.ts";

// The line to the server, and what goes between it and the frames. It decides nothing about V-NOC.

/**
 * `open`: the server gave the project. `lost`: the line broke and is being tried again. `taken`: another tab has the project, and this one stays out.
 * `refused`: the key in this browser is not the server's, and a new one is waited for. `gone`: the project's folder is not there.
 */
export type LineState = "connecting" | "open" | "lost" | "taken" | "refused" | "gone";

/** How long before each new try; the last one from then on. */
const RETRY_MS = [500, 1000, 2000, 5000];
/** how many of them have failed before the person is told */
const SAID_AFTER = 2;

export interface LineEvents {
  /** `folder`: with `gone`, the one that is not there */
  state(state: Exclude<LineState, "open">, folder?: string): void;
  /** the line of a project, the key was right: the frames are made now */
  project?(name: string): void;
  show?(message: Extract<ToShell, { show: string }>): void;
  /** what the shell draws by itself has changed */
  update?(changed: State): void;
  /** what the bridge of a frame says to the shell: a right-click, the key of Search */
  bridge?(page: Frame, frame: HTMLIFrameElement, message: FromBridge): void;
  /** a message, a question, a list, a box, or progress */
  ask?(asked: Asked): void;
  /** something to tell, with a button */
  notice?(kind: NoticeKind, text: string): void;
  /** the pages the shell has open */
  frames?(): Frame[];
  /** a page said how many drafts it holds */
  drafts?(page: Frame, count: number): void;
  /** the line of the list, the key was right */
  projects?(rows: ListRow[]): void;
}

export interface Line {
  /** the frame of a page, or `null` when it is gone */
  frame(page: Frame, element: HTMLIFrameElement | null): void;
  /** brings the keyboard to a page */
  focus(page: Frame): void;
  /** the shell takes a page's frame away */
  close(page: Frame): void;
  /** on the list: takes a row away */
  remove(id: string): void;
  /** *Use Here*: connects again, and the tab that has the project loses it */
  useHere(): void;
  /** a menu entry was chosen */
  command(name: string, argument?: unknown): void;
  /** what the person did with a message or a question */
  answer(message: Answered): void;
  /** *Trust This Folder* */
  trust(): void;
  /** the tour's item at the foot was clicked */
  tourStatus(): void;
  /** *Try Again*, for a core that stays down */
  tryAgain(): void;
  /** *Show Log* of that notice: the server sends the project's lines */
  showLog(): void;
  /** the colours at the foot were clicked */
  chooseTheme(): void;
  /** *Open in …*, by the editor's id */
  openIn(editor: string): void;
  /** the code editor's tab came to the front */
  codeFront(): void;
  /** the colours are these now: every frame is told, and one that loads later too */
  theme(theme: Theme): void;
}

export function connect(address: string, events: LineEvents): Line {
  const frames = new Map<Frame, HTMLIFrameElement>();
  let socket: WebSocket;
  let tries = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  /** this line was given the project: before that, nothing but the key goes over it */
  let admitted = false;
  /** no line is up or being made, and one may be */
  let idle = false;
  let theme: Theme | undefined;
  const dress = (frame: HTMLIFrameElement) => {
    if (theme) frame.contentWindow?.postMessage({ vnocShell: "theme", theme } satisfies ToBridge, location.origin);
  };

  const send = (message: ToServer | Remove) => {
    if (admitted && socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message));
  };
  const front = () => send({ front: document.visibilityState === "visible" });
  document.addEventListener("visibilitychange", front);

  // only our own frames are heard: a frame inside one of them is another window
  window.addEventListener("message", (e: MessageEvent) => {
    for (const [page, element] of frames) {
      if (element.contentWindow !== e.source) continue;
      // what the bridge says is the shell's, and the rest is the page's
      if (isFromBridge(e.data)) return events.bridge?.(page, element, e.data);
      const said = e.data as { type?: unknown; drafts?: unknown };
      // heard here too, with the line down: the shell does not cover a page that holds one
      if (said?.type === "drafts" && Array.isArray(said.drafts)) events.drafts?.(page, said.drafts.length);
      return send({ page, message: e.data });
    }
  });

  const receive = (message: ToShell) => {
    if ("projects" in message) {
      tries = 0;
      admitted = true;
      return events.projects?.(message.projects);
    }
    if ("project" in message) {
      tries = 0;
      // the frames of before a break say nothing on the new line: they are loaded again
      frames.clear();
      admitted = true;
      front();
      return events.project?.(message.project);
    }
    if ("gone" in message) return events.state("gone", message.gone);
    if ("show" in message) return events.show?.(message);
    if ("notice" in message) return events.notice?.(message.notice, message.text);
    if ("ask" in message) return events.ask?.(message);
    if ("state" in message) return events.update?.(message.state);
    frames.get(message.to)?.contentWindow?.postMessage(message.message, location.origin);
  };

  const open = () => {
    clearTimeout(timer);
    idle = false;
    admitted = false;
    const key = localStorage.getItem(KEY_ITEM) ?? "";
    const mine = new WebSocket(address);
    socket = mine;
    // a line that another has replaced says nothing
    mine.onopen = () => mine.send(JSON.stringify({ key, frames: events.frames?.() ?? [] } satisfies Hello));
    mine.onmessage = (e) => {
      if (socket === mine) receive(JSON.parse(e.data as string) as ToShell);
    };
    mine.onclose = (e) => {
      if (socket !== mine) return;
      admitted = false;
      // each page is told, so that a draft says that it cannot be saved; when the line is back the pages are made anew
      for (const element of frames.values()) element.contentWindow?.postMessage({ type: "event", name: "connection", data: { connected: false } }, location.origin);
      if (e.code === TAKEN) {
        frames.clear();
        return events.state("taken");
      }
      idle = true;
      if (e.code === NO_KEY || e.code === UNKNOWN || e.code === GONE) {
        frames.clear();
        // a new key may have come while this line was being made: its `storage` event is over
        if (e.code === NO_KEY && (localStorage.getItem(KEY_ITEM) ?? "") !== key) return open();
        // `gone` was said by the message before it, with the folder
        if (e.code !== GONE) events.state("refused");
        return;
      }
      // a short break is not said; a server that does not come back is
      if (tries >= SAID_AFTER) events.state("lost");
      timer = setTimeout(open, RETRY_MS[Math.min(tries++, RETRY_MS.length - 1)]);
    };
  };

  // `vnoc ui` was run again: its page of `/enter/` left a new key here. A tab that waits takes it now, before the new tab is up
  window.addEventListener("storage", (e) => {
    if (e.key === KEY_ITEM && e.newValue !== null && idle) open();
  });
  open();

  return {
    frame: (page, element) => {
      if (!element) return void frames.delete(page);
      frames.set(page, element);
      // its HTML may have been asked for before a change
      element.addEventListener("load", () => dress(element));
    },
    focus: (page) => frames.get(page)?.focus(),
    close: (page) => {
      if (frames.delete(page)) send({ closed: page });
    },
    remove: (id) => send({ remove: id }),
    useHere: open,
    answer: send,
    command: (name, argument) => send({ command: name, argument }),
    trust: () => send({ trust: true }),
    tourStatus: () => send({ tourStatus: true }),
    tryAgain: () => send({ tryAgain: true }),
    showLog: () => send({ showLog: true }),
    chooseTheme: () => send({ theme: true }),
    openIn: (editor) => send({ openIn: editor }),
    codeFront: () => send({ codeFront: true }),
    theme: (next) => {
      theme = next;
      frames.forEach(dress);
    },
  };
}
