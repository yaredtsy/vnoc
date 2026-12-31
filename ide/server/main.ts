import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

import type { Programs } from "../launcher/programs.ts";
import { ProcessLink } from "./coreLink.ts";
import { refusal } from "./guard.ts";
import { homeFolder, isObject, openHome, openLog } from "./home.ts";
import { createHttp } from "./http.ts";
import { createProjects } from "./projects.ts";
import { type Lines, createSocket } from "./socket.ts";

/** The port of a first start, until `settings.json` names another. */
export const PORT = 4870;

export interface ServeOptions {
  /** the project's folder, its real path */
  folder: string;
  programs: Programs;
  /** to the terminal: an error a person can act on. All else is the log's, in the home folder */
  tell(line: string): void;
  env?: NodeJS.ProcessEnv;
}

export interface Server {
  url: string;
  port: number;
  stop(): Promise<void>;
}

export interface ListenOptions {
  /** `ide/dist` */
  dist: string;
  projects: Lines & { name(id: string): string | undefined };
  log(line: string): void;
  port?: number;
}

/** The pages of the projects, on 127.0.0.1 only. */
export async function listen({ dist, projects, log, port = PORT }: ListenOptions): Promise<{ port: number; stop(): Promise<void> }> {
  const serveFile = createHttp({ dist, name: (id) => projects.name(id) });
  const sockets = createSocket(projects, log);
  let at = 0;

  const server = createServer((request, response) => {
    try {
      const why = refusal(request, at, false);
      if (why === null) return serveFile(request, response);
      log(`refused ${request.method} ${request.url}: ${why}`);
      response.writeHead(403, { "Content-Type": "text/plain; charset=utf-8" }).end("Refused.\n");
    } catch (e) {
      log(`a request could not be served: ${String(e)}`);
      response.writeHead(500).end();
    }
  });
  server.on("upgrade", (request, socket, head) => {
    socket.on("error", () => {});
    const id = /^\/p\/([0-9a-f]{12})\/socket$/.exec(request.url ?? "")?.[1];
    const why = refusal(request, at, true) ?? (id === undefined ? "there is no such line" : null);
    if (why === null) return sockets.upgrade(request, socket, head, id!);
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
    // `EACCES`: Windows keeps ranges of ports for itself
    if (e.code !== "EADDRINUSE" && e.code !== "EACCES") throw e;
    return start(0);
  });
  at = (server.address() as AddressInfo).port;

  return {
    port: at,
    stop: () =>
      new Promise<void>((resolve) => {
        sockets.close();
        server.close(() => resolve());
        server.closeAllConnections();
      }),
  };
}

const isPort = (value: unknown): value is number => Number.isInteger(value) && (value as number) > 0 && (value as number) < 65536;

export async function serve({ folder, programs, tell, env = process.env }: ServeOptions): Promise<Server> {
  // the pages and the shell are beside the bundle this file is built into
  const dist = path.dirname(fileURLToPath(import.meta.url));
  const at = homeFolder(env);
  const home = openHome(at, (line) => file.line(line));
  const file = openLog(path.join(at, "server.log"));
  const log = (line: string) => file.line(line);
  const projects = createProjects({
    home,
    log,
    tell,
    link: (root) =>
      new ProcessLink({
        command: programs.core,
        args: ["--stdio"],
        // as the extension's line says it; a person who typed `vnoc ui` has not said that the folder's programs may run (docs/43 §4.2)
        initializationOptions: () => ({ drivers: programs.drivers, root, trusted: false }),
        log: (line) => log(`[${path.basename(root)}] ${line}`),
      }),
  });
  const { id } = projects.add(folder);
  // keys of `settings.json` that are not ours to read stay as they are
  const settings = home.read("settings.json", isObject) ?? {};
  const wanted = isPort(settings.port) ? settings.port : PORT;
  const server = await listen({ dist, log, projects, port: wanted });
  // the port is something else's: the free one is kept, so that the address is the same the next time
  if (server.port !== wanted) home.write("settings.json", { ...settings, port: server.port });
  return {
    url: `http://127.0.0.1:${server.port}/p/${id}/`,
    port: server.port,
    stop: async () => {
      await server.stop();
      await projects.stop();
      file.close();
    },
  };
}
