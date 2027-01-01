import type { IncomingMessage } from "node:http";
import type { Duplex } from "node:stream";

import { type RawData, type WebSocket, WebSocketServer } from "ws";

import { type Frame, GONE, type Hello, type ListRow, NO_KEY, type Remove, TAKEN, type ToServer, type ToShell, UNKNOWN } from "../wire.ts";
import { same } from "./guard.ts";

// The lines of the tabs: the key first, then messages in and messages out, and taking over. A project has one tab: a second one that has the key gets it,
// and the first one's line is closed. Until a line has sent the key, nothing else of it is read, nothing starts for it, and it takes nothing over. The
// list of projects has a line of its own, and as many tabs as there are.

/** The first message is no longer than this. */
const FIRST_BYTES = 4 * 1024;
/** A line that sends more than this before its key was right is cut: what it sends is not held for it. */
const UNKNOWN_BYTES = 16 * 1024;
/** How long a line has for its first message. */
const FIRST_MS = 5000;
const FRAMES: Frame[] = ["sidebar", "canvas", "docs", "code"];

/** What the tab's messages reach. */
export interface Front {
  /** `frames`: the pages the shell has open */
  connect(send: (message: ToShell) => void, frames: Frame[]): Tab;
}

export interface Tab {
  receive(message: ToServer): void;
  /** the line is closed, or another tab took the project: nothing more is sent to it */
  gone(): void;
}

/** The projects a line can be for. */
export interface Lines {
  /** `undefined`: there is no such project; `gone`: its folder is not there */
  open(id: string): { name: string; front: Front } | { gone: string } | undefined;
  /** while the project is being closed: resolves when that is done. `open` is asked after it */
  ending(id: string): Promise<void> | undefined;
  /** the rows of the list */
  list(): ListRow[];
  /** takes a row whose folder is gone off the list */
  remove(id: string): Promise<void>;
  /** `run` after each change of the list, until what is returned is called */
  onChange(run: () => void): () => void;
}

export interface SocketOptions {
  projects: Lines;
  key: string;
  log(line: string): void;
  firstMs?: number;
  /** a line that had the key came or went */
  changed?(): void;
}

export function createSocket({ projects, key, log, firstMs = FIRST_MS, changed = () => {} }: SocketOptions) {
  const sockets = new WebSocketServer({ noServer: true });
  /** the lines that had the key */
  const known = new Set<WebSocket>();
  /** the tab that has each project, by id */
  const current = new Map<string, { line: WebSocket; tab: Tab }>();

  const drop = (id: string) => {
    const held = current.get(id);
    current.delete(id);
    held?.tab.gone();
    return held;
  };

  /** The pages the shell has, when the message is the key; `null` when it is not. */
  function hello(data: RawData): Frame[] | null {
    const bytes = data as Buffer;
    if (bytes.length > FIRST_BYTES) return null;
    try {
      const { key: given, frames } = JSON.parse(String(bytes)) as Partial<Hello>;
      if (typeof given !== "string" || !same(given, key)) return null;
      return FRAMES.filter((frame) => Array.isArray(frames) && frames.includes(frame));
    } catch {
      return null; // and nothing of it is said: it may be the key, badly written
    }
  }

  /** A new line: its first message, in time, is the key. `id`: the project's, or `null` for the list. */
  function greet(line: WebSocket, socket: Duplex, id: string | null): void {
    line.on("error", (e) => log(`the line to a tab: ${e.message}`));
    let read = 0;
    const count = (part: Buffer) => {
      read += part.length;
      if (read > UNKNOWN_BYTES) line.terminate();
    };
    socket.on("data", count);
    const refuse = (why: string) => {
      log(`a tab was refused: ${why}`);
      line.close(NO_KEY, "no key");
    };
    const late = setTimeout(() => refuse("no first message in time"), firstMs);
    line.once("close", () => clearTimeout(late));
    line.once("message", (data) => {
      clearTimeout(late);
      if (line.readyState !== line.OPEN) return; // refused already: what comes after is not read
      const frames = hello(data);
      if (!frames) return refuse("its first message is not the key");
      socket.off("data", count);
      known.add(line);
      line.once("close", () => {
        known.delete(line);
        changed();
      });
      changed();
      void (id === null ? admitList(line) : admit(line, id, frames)).catch((e) => {
        log(`a tab could not be served: ${String(e)}`);
        line.close(1011, "error");
      });
    });
  }

  async function admitList(line: WebSocket): Promise<void> {
    const send = () => {
      if (line.readyState === line.OPEN) line.send(JSON.stringify({ projects: projects.list() } satisfies ToShell));
    };
    const off = projects.onChange(() => {
      try {
        send();
      } catch (e) {
        log(`the list could not be sent: ${String(e)}`);
      }
    });
    line.once("close", off);
    line.on("message", (data) => {
      let id: unknown;
      try {
        id = (JSON.parse(String(data)) as Partial<Remove>).remove;
      } catch {
        return log("a message of the list is not JSON");
      }
      if (typeof id === "string") void projects.remove(id).catch((e) => log(`a project could not be removed: ${String(e)}`));
    });
    send();
  }

  async function admit(line: WebSocket, id: string, frames: Frame[]): Promise<void> {
    // one that is being closed ends first: no core of it is left, and its last write does not come over the new window's
    for (let ending = projects.ending(id); ending; ending = projects.ending(id)) await ending;
    if (line.readyState !== line.OPEN) return;
    const send = (message: ToShell) => {
      if (line.readyState === line.OPEN) line.send(JSON.stringify(message));
    };
    const project = projects.open(id);
    if (!project) return line.close(UNKNOWN, "no such project");
    if ("gone" in project) {
      // the tab that had the project is told too: what it showed is stopped. A reason of a close holds 123 bytes, a path may be longer
      for (const one of [drop(id)?.line, line]) {
        if (one?.readyState !== line.OPEN) continue;
        one.send(JSON.stringify({ gone: project.gone } satisfies ToShell));
        one.close(GONE, "gone");
      }
      return;
    }
    drop(id)?.line.close(TAKEN, "taken");
    send({ project: project.name });
    const tab = project.front.connect(send, frames);
    current.set(id, { line, tab });
    line.on("message", (data) => {
      if (current.get(id)?.line !== line) return;
      let message: ToServer;
      try {
        message = JSON.parse(String(data)) as ToServer;
      } catch {
        return log("a message of a tab is not JSON"); // not the error's words: they would repeat the message
      }
      try {
        tab.receive(message);
      } catch (e) {
        log(`a message of a tab could not be served: ${String(e)}`);
      }
    });
    line.on("close", () => {
      if (current.get(id)?.line === line) drop(id);
    });
  }

  return {
    /** how many tabs are there */
    count: () => known.size,
    upgrade(request: IncomingMessage, socket: Duplex, head: Buffer, id: string | null): void {
      sockets.handleUpgrade(request, socket, head, (line) => greet(line, socket, id));
    },
    close(): void {
      for (const id of [...current.keys()]) drop(id);
      for (const line of sockets.clients) line.terminate();
      sockets.close();
    },
  };
}
