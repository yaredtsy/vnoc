import { type Frame, GONE, TAKEN, type ToServer, type ToShell, UNKNOWN } from "../wire.ts";

// The line to the server, and what goes between it and the frames. It decides nothing about V-NOC.

/**
 * `open`: the line is up. `lost`: it broke and is being tried again. `taken`: another tab has the project, and this one stays out. `refused`: the server
 * does not give the project to this page. `gone`: its folder is not there.
 */
export type LineState = "connecting" | "open" | "lost" | "taken" | "refused" | "gone";

/** How long before each new try; the last one from then on. */
const RETRY_MS = [500, 1000, 2000, 5000];

export interface LineEvents {
  /** `folder`: with `gone`, the one that is not there */
  state(state: LineState, folder?: string): void;
  show(message: Extract<ToShell, { show: string }>): void;
}

export interface Line {
  /** the frame of a page, or `null` when it is gone */
  frame(page: Frame, element: HTMLIFrameElement | null): void;
  /** brings the keyboard to a page */
  focus(page: Frame): void;
  /** the shell takes a page's frame away */
  close(page: Frame): void;
}

export function connect(address: string, events: LineEvents): Line {
  const frames = new Map<Frame, HTMLIFrameElement>();
  let socket: WebSocket | undefined;
  let tries = 0;

  const send = (message: ToServer) => {
    if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message));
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
    if ("gone" in message) return events.state("gone", message.gone);
    if ("show" in message) return events.show(message);
    frames.get(message.to)?.contentWindow?.postMessage(message.message, location.origin);
  };

  const open = () => {
    socket = new WebSocket(address);
    socket.onopen = () => {
      tries = 0;
      // the frames of before the break say nothing on the new line: they are loaded again
      frames.clear();
      front();
      events.state("open");
    };
    socket.onmessage = (e) => receive(JSON.parse(e.data as string) as ToShell);
    socket.onclose = (e) => {
      if (e.code === TAKEN || e.code === GONE || e.code === UNKNOWN) {
        frames.clear();
        // `gone` was said by the message before it, with the folder
        if (e.code !== GONE) events.state(e.code === TAKEN ? "taken" : "refused");
        return;
      }
      events.state("lost");
      setTimeout(open, RETRY_MS[Math.min(tries++, RETRY_MS.length - 1)]);
    };
  };
  open();

  return {
    frame: (page, element) => void (element ? frames.set(page, element) : frames.delete(page)),
    focus: (page) => frames.get(page)?.focus(),
    close: (page) => {
      if (frames.delete(page)) send({ closed: page });
    },
  };
}
