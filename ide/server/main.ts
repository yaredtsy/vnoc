import { type ServerResponse, createServer } from "node:http";
import type { AddressInfo } from "node:net";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

import type { Programs } from "../launcher/programs.ts";
import { ProcessLink } from "./coreLink.ts";
import { createApi } from "./api.ts";
import { createTickets, guard, isApi, secret, shown } from "./guard.ts";
import { SERVER_FILE, homeFolder, isObject, isPort, isServerFile, openHome, openLog, peek } from "./home.ts";
import { createHttp } from "./http.ts";
import { type Projects, createProjects } from "./projects.ts";
import { type Lines, createSocket } from "./socket.ts";
import { VERSION } from "./version.ts";

/** The port of a first start, until `settings.json` names another. */
export const PORT = 4870;

export interface ServeOptions {
  /** the project's folder, its real path */
  folder: string;
  programs: Programs;
  /** to the terminal: an error a person can act on. All else is the log's, in the home folder */
  tell(line: string): void;
  env?: NodeJS.ProcessEnv;
  /** how long a project stays open with no tab */
  idleProjectMs?: number;
}

export interface Server {
  url: string;
  port: number;
  stop(): Promise<void>;
}

export interface ListenOptions {
  /** `ide/dist` */
  dist: string;
  projects: Lines & Pick<Projects, "add">;
  /** who may ask `/api/` */
  token: string;
  /** who may have a project's line */
  key: string;
  log(line: string): void;
  port?: number;
  /** how long a line has for its key */
  firstMs?: number;
}

export interface Listening {
  port: number;
  /** a one-time address that gives a browser the key and opens the project */
  enter(id: string): string;
  stop(): Promise<void>;
}

/** The pages of the projects, on 127.0.0.1 only. */
export async function listen({ dist, projects, token, key, log, port = PORT, firstMs }: ListenOptions): Promise<Listening> {
  const tickets = createTickets();
  let at = 0;
  const enter = (id: string) => `http://127.0.0.1:${at}/enter/${tickets.issue(id)}`;
  const serveFile = createHttp({ dist, key, use: (ticket) => tickets.use(ticket) });
  const serveApi = createApi((folder) => enter(projects.add(folder).id));
  const sockets = createSocket({ projects, key, log, firstMs });

  const failed = (response: ServerResponse, e: unknown) => {
    log(`a request could not be served: ${String(e)}`);
    if (!response.headersSent) response.writeHead(500);
    response.end();
  };

  const server = createServer((request, response) => {
    try {
      const verdict = guard(request, { port: at, token, upgrade: false });
      if (verdict === null) {
        if (!isApi(request.url!)) return serveFile(request, response);
        return void serveApi(request, response).catch((e) => failed(response, e));
      }
      if ("sendOn" in verdict) return void response.writeHead(307, { Location: verdict.sendOn, "Cache-Control": "no-store" }).end();
      log(`refused ${request.method} ${shown(request.url)}: ${verdict.why}`);
      response.writeHead(verdict.status, { "Content-Type": "text/plain; charset=utf-8" }).end("Refused.\n");
    } catch (e) {
      failed(response, e);
    }
  });
  server.on("upgrade", (request, socket, head) => {
    socket.on("error", () => {});
    const id = /^\/p\/([0-9a-f]{12})\/socket$/.exec(request.url ?? "")?.[1];
    const verdict = guard(request, { port: at, token, upgrade: true });
    if (verdict === null && id !== undefined) return sockets.upgrade(request, socket, head, id);
    log(`refused a WebSocket at ${shown(request.url)}: ${verdict !== null && "why" in verdict ? verdict.why : "there is no such line"}`);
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
    enter,
    stop: () =>
      new Promise<void>((resolve) => {
        sockets.close();
        server.close(() => resolve());
        server.closeAllConnections();
      }),
  };
}

export async function serve({ folder, programs, tell, env = process.env, idleProjectMs }: ServeOptions): Promise<Server> {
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
    idleMs: idleProjectMs,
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
  const token = secret();
  const server = await listen({ dist, log, projects, token, key: secret(), port: wanted });
  // the port is something else's: the free one is kept, so that the address is the same the next time
  if (server.port !== wanted) home.write("settings.json", { ...settings, port: server.port });
  home.read(SERVER_FILE, isServerFile); // a broken one is kept aside, not written over
  home.write(SERVER_FILE, { port: server.port, pid: process.pid, token, version: VERSION });
  return {
    url: server.enter(id),
    port: server.port,
    stop: async () => {
      await server.stop();
      await projects.stop();
      // only when it is still ours: another server may have written its own
      if (peek(at, SERVER_FILE, isServerFile)?.token === token) home.remove(SERVER_FILE);
      file.close();
    },
  };
}
