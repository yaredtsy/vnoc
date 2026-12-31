import { createHash } from "node:crypto";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

import type { Programs } from "../launcher/programs.ts";
import { refusal } from "./guard.ts";
import { createHttp } from "./http.ts";
import { type Front, createSocket } from "./socket.ts";

/** The port that is tried first; taken, a free one. */
export const PORT = 4870;

export interface ServeOptions {
  /** the project's folder, its real path */
  folder: string;
  programs: Programs;
  log(line: string): void;
}

export interface Server {
  url: string;
  stop(): Promise<void>;
}

/** A project's id: the start of the SHA-256 of its folder's real path (docs/38-standalone/03-the-server.md §1). */
export const projectId = (folder: string) => createHash("sha256").update(folder).digest("hex").slice(0, 12);

export interface ListenOptions {
  folder: string;
  /** `ide/dist` */
  dist: string;
  front: Front;
  log(line: string): void;
  port?: number;
}

/** The pages of one project, on 127.0.0.1 only. */
export async function listen({ folder, dist, front, log, port = PORT }: ListenOptions): Promise<Server> {
  const id = projectId(folder);
  const serveFile = createHttp({ id, name: path.basename(folder), dist });
  const sockets = createSocket(front, log);
  let at = 0;

  const server = createServer((request, response) => {
    const why = refusal(request, at, false);
    if (why === null) return serveFile(request, response);
    log(`refused ${request.method} ${request.url}: ${why}`);
    response.writeHead(403, { "Content-Type": "text/plain; charset=utf-8" }).end("Refused.\n");
  });
  server.on("upgrade", (request, socket, head) => {
    socket.on("error", () => {});
    const why = refusal(request, at, true) ?? (request.url === `/p/${id}/socket` ? null : "there is no such line");
    if (why === null) return sockets.upgrade(request, socket, head);
    log(`refused a WebSocket at ${request.url}: ${why}`);
    socket.end("HTTP/1.1 403 Forbidden\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
  });

  const start = (wanted: number) =>
    new Promise<void>((resolve, reject) => {
      server.once("error", reject);
      server.listen(wanted, "127.0.0.1", () => {
        server.off("error", reject);
        resolve();
      });
    });
  await start(port).catch((e: NodeJS.ErrnoException) => {
    if (e.code !== "EADDRINUSE") throw e;
    return start(0);
  });
  at = (server.address() as AddressInfo).port;

  return {
    url: `http://127.0.0.1:${at}/p/${id}/`,
    stop: () =>
      new Promise<void>((resolve) => {
        sockets.close();
        server.close(() => resolve());
        server.closeAllConnections();
      }),
  };
}

export async function serve({ folder, log }: ServeOptions): Promise<Server> {
  // the pages and the shell are beside the bundle this file is built into
  const dist = path.dirname(fileURLToPath(import.meta.url));
  // nothing answers a page yet: the window comes next
  return listen({ folder, dist, log, front: { connect: () => ({ receive: () => {}, gone: () => {} }) } });
}
