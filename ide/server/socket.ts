import type { IncomingMessage } from "node:http";
import type { Duplex } from "node:stream";

import { type WebSocket, WebSocketServer } from "ws";

import { GONE, TAKEN, type ToServer, type ToShell, UNKNOWN } from "../wire.ts";

// The lines of the tabs: messages in, messages out, taking over. A project has one tab: a second one gets it, and the first one's line is closed.

/** What the tab's messages reach. */
export interface Front {
  connect(send: (message: ToShell) => void): Tab;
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
}

export function createSocket(projects: Lines, log: (line: string) => void) {
  const sockets = new WebSocketServer({ noServer: true });
  /** the tab that has each project, by id */
  const current = new Map<string, { line: WebSocket; tab: Tab }>();

  const drop = (id: string) => {
    const held = current.get(id);
    current.delete(id);
    held?.tab.gone();
    return held;
  };

  function connected(line: WebSocket, id: string): void {
    line.on("error", (e) => log(`the line to a tab: ${e.message}`));
    const send = (message: ToShell) => {
      if (line.readyState === line.OPEN) line.send(JSON.stringify(message));
    };
    const project = projects.open(id);
    if (!project) return line.close(UNKNOWN, "no such project");
    if ("gone" in project) {
      send({ gone: project.gone }); // a reason of a close holds 123 bytes, a path may be longer
      return line.close(GONE, "gone");
    }
    drop(id)?.line.close(TAKEN, "taken");
    const tab = project.front.connect(send);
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
    upgrade(request: IncomingMessage, socket: Duplex, head: Buffer, id: string): void {
      sockets.handleUpgrade(request, socket, head, (line) => {
        try {
          connected(line, id);
        } catch (e) {
          log(`a tab could not be served: ${String(e)}`);
          line.close(1011, "error");
        }
      });
    },
    close(): void {
      for (const id of [...current.keys()]) drop(id);
      for (const line of sockets.clients) line.terminate();
      sockets.close();
    },
  };
}
