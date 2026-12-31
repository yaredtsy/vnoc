import { type Frame, GONE, type Hello, KEY_ITEM, type ListRow, NO_KEY, type Remove, TAKEN, type ToServer, type ToShell, UNKNOWN } from "../wire.ts";

// The line to the server, and what goes between it and the frames. It decides nothing about V-NOC.

/**
 * `open`: the server gave the project. `lost`: the line broke and is being tried again. `taken`: another tab has the project, and this one stays out.
 * `refused`: the key in this browser is not the server's, and a new one is waited for. `gone`: the project's folder is not there.
 */
export type LineState = "connecting" | "open" | "lost" | "taken" | "refused" | "gone";

/** How long before each new try; the last one from then on. */
const RETRY_MS = [500, 1000, 2000, 5000];

export interface LineEvents {
  /** `folder`: with `gone`, the one that is not there */
  state(state: Exclude<LineState, "open">, folder?: string): void;
  /** the line of a project, the key was right: the frames are made now */
  project?(name: string): void;
  show?(message: Extract<ToShell, { show: string }>): void;
  /** the pages the shell has open */
  frames?(): Frame[];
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

  const send = (message: ToServer | Remove) => {
    if (admitted && socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message));
  };
  const front = () => send({ front: document.visibilityState === "visible" });
  document.addEventListener("visibilitychange", front);

  // only our own frames are heard: a frame inside one of them is another window
  window.addEventListener("message", (e: MessageEvent) => {
    for (const [page, element] of frames) {
      if (element.contentWindow === e.source) return send({ page, message: e.data });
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
    frames.get(message.to)?.contentWindow?.postMessage(message.message, location.origin);
  };

  const open = () => {
    clearTimeout(timer);
    idle = false;
    admitted = false;
    const key = localStorage.getItem(KEY_ITEM) ?? "";
    socket = new WebSocket(address);
    socket.onopen = () => socket.send(JSON.stringify({ key, frames: events.frames?.() ?? [] } satisfies Hello));
    socket.onmessage = (e) => receive(JSON.parse(e.data as string) as ToShell);
    socket.onclose = (e) => {
      admitted = false;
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
      events.state("lost");
      timer = setTimeout(open, RETRY_MS[Math.min(tries++, RETRY_MS.length - 1)]);
    };
  };

  // `vnoc ui` was run again: its page of `/enter/` left a new key here. A tab that waits takes it now, before the new tab is up
  window.addEventListener("storage", (e) => {
    if (e.key === KEY_ITEM && e.newValue !== null && idle) open();
  });
  open();

  return {
    frame: (page, element) => void (element ? frames.set(page, element) : frames.delete(page)),
    focus: (page) => frames.get(page)?.focus(),
    close: (page) => {
      if (frames.delete(page)) send({ closed: page });
    },
    remove: (id) => send({ remove: id }),
  };
}
