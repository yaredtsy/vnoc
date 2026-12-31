import type { IncomingMessage } from "node:http";
import type { Duplex } from "node:stream";

import { type WebSocket, WebSocketServer } from "ws";

import { TAKEN, type ToServer, type ToShell } from "../wire.ts";

// One tab: messages in, messages out, taking over. A project has one tab: a second one gets it, and the first one's line is closed.

/** What the tab's messages reach. */
export interface Front {
  connect(send: (message: ToShell) => void): Tab;
}

export interface Tab {
  receive(message: ToServer): void;
  /** the line is closed, or another tab took the project: nothing more is sent to it */
  gone(): void;
}

export function createSocket(front: Front, log: (line: string) => void) {
  const sockets = new WebSocketServer({ noServer: true });
  let current: { line: WebSocket; tab: Tab } | undefined;

  const drop = () => {
    const held = current;
    current = undefined;
    held?.tab.gone();
    return held;
  };

  sockets.on("connection", (line: WebSocket) => {
    drop()?.line.close(TAKEN, "taken");
    const tab = front.connect((message) => {
      if (line.readyState === line.OPEN) line.send(JSON.stringify(message));
    });
    current = { line, tab };
    line.on("message", (data) => {
      if (current?.line !== line) return;
      try {
        tab.receive(JSON.parse(String(data)) as ToServer);
      } catch (e) {
        log(`a message of the tab could not be served: ${String(e)}`);
      }
    });
    line.on("close", () => {
      if (current?.line === line) drop();
    });
    line.on("error", (e) => log(`the line to the tab: ${e.message}`));
  });

  return {
    upgrade(request: IncomingMessage, socket: Duplex, head: Buffer): void {
      sockets.handleUpgrade(request, socket, head, (line) => sockets.emit("connection", line, request));
    },
    close(): void {
      drop();
      for (const line of sockets.clients) line.terminate();
      sockets.close();
    },
  };
}
