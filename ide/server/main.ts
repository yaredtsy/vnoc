import { type Server as HttpServer, type ServerResponse, createServer } from "node:http";
import type { AddressInfo, Socket } from "node:net";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

import type { Programs } from "../launcher/programs.ts";
import type { Theme } from "../wire.ts";
import { createApi } from "./api.ts";
import { findServer } from "./client.ts";
import { ProcessLink } from "./coreLink.ts";
import { createTickets, guard, isApi, proofOf, secret, shown } from "./guard.ts";
import { type Log, SERVER_FILE, homeFolder, isObject, isPort, isServerFile, openHome, openLog, peek } from "./home.ts";
import { createHttp } from "./http.ts";
import { isStranger } from "./peer.ts";
import { type Projects, createProjects } from "./projects.ts";
import { type Lines, createSocket } from "./socket.ts";
import { createThemes } from "./themes.ts";
import { VERSION } from "./version.ts";

/** The port of a first start, until `settings.json` names another. */
export const PORT = 4870;
/** How long the server stays with no tab and no open project. */
export const IDLE_SERVER_MS = 30 * 60_000;
/** How long one that finds the port taken looks whether it is a V-NOC server's. */
const OTHER_MS = 5000;

export interface ServeOptions {
  programs: Programs;
  env?: NodeJS.ProcessEnv;
  /** how long a project stays open with no tab */
  idleProjectMs?: number;
  /** how long the server stays with no tab and no open project */
  idleServerMs?: number;
}

export interface Server {
  port: number;
  log(line: string): void;
  stop(): Promise<void>;
  /** resolves when it has stopped, by `stop()`, by `/api/stop` or by itself */
  done: Promise<void>;
}

export interface ListenOptions {
  /** `ide/dist` */
  dist: string;
  projects: Lines & Pick<Projects, "add" | "openFolders">;
  /** who may ask `/api/` */
  token: string;
  /** who may have a project's line */
  key: string;
  log(line: string): void;
  port?: number;
  /** how long a line has for its key */
  firstMs?: number;
  /** whether a connection is another user's */
  stranger?(socket: Socket): boolean;
  /** the colours the pages are drawn in */
  theme?(): Theme;
  /** `/api/stop` was asked */
  stop?(): void;
  /** a tab came or went, or a folder was opened */
  changed?(): void;
}

export interface Listening {
  port: number;
  /** a one-time address that gives a browser the key and opens the project */
  enter(id: string): string;
  /** how many tabs are there */
  tabs(): number;
  /** the server is ending: the lines are closed, and nothing more is opened. What runs already is answered */
  refuse(): void;
  stop(): Promise<void>;
}

/** Takes the port, on 127.0.0.1 only. Nothing is answered until `serveOn`. */
export function bind(port: number): Promise<HttpServer> {
  const server = createServer();
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(port, "127.0.0.1", () => {
      server.off("error", reject);
      resolve(server);
    });
  });
}

/** `EACCES`: Windows keeps ranges of ports for itself. */
const notIfTaken = (e: NodeJS.ErrnoException): undefined => {
  if (e.code !== "EADDRINUSE" && e.code !== "EACCES") throw e;
  return undefined;
};

/** The pages of the projects, on a port that is bound. */
export function serveOn(server: HttpServer, { dist, projects, token, key, log, firstMs, stranger = isStranger, theme = () => "system", stop = () => {}, changed = () => {} }: ListenOptions): Listening {
  const tickets = createTickets();
  const at = (server.address() as AddressInfo).port;
  const enter = (id: string) => `http://127.0.0.1:${at}/enter/${tickets.issue(id)}`;
  let ending = false;
  const serveFile = createHttp({ dist, key, use: (ticket) => tickets.use(ticket), theme });
  const serveApi = createApi({
    prove: (number) => proofOf(token, at, number),
    health: () => ({ open: projects.openFolders(), stopping: ending }),
    open: (folder) => {
      if (ending) return null;
      const { id } = projects.add(folder);
      log(`asked to open ${folder}`);
      changed();
      return enter(id);
    },
    stop: () => {
      log("asked to stop");
      stop();
    },
  });
  const sockets = createSocket({ projects, key, log, firstMs, changed });

  const failed = (response: ServerResponse, e: unknown) => {
    log(`a request could not be served: ${String(e)}`);
    if (!response.headersSent) response.writeHead(500);
    response.end();
  };

  server.on("error", (e) => log(`the server: ${e.message}`));
  server.on("request", (request, response) => {
    try {
      const verdict = guard(request, { port: at, token, upgrade: false, stranger: () => stranger(request.socket) });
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
    const id = request.url === "/socket" ? null : /^\/p\/([0-9a-f]{12})\/socket$/.exec(request.url ?? "")?.[1];
    const verdict = guard(request, { port: at, token, upgrade: true, stranger: () => stranger(request.socket) });
    if (verdict === null && id !== undefined) return sockets.upgrade(request, socket, head, id);
    log(`refused a WebSocket at ${shown(request.url)}: ${verdict !== null && "why" in verdict ? verdict.why : "there is no such line"}`);
    socket.end("HTTP/1.1 403 Forbidden\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
  });

  return {
    port: at,
    enter,
    tabs: () => sockets.count(),
    refuse: () => {
      ending = true;
      sockets.close();
    },
    stop: () =>
      new Promise<void>((resolve) => {
        sockets.close();
        server.close(() => resolve());
        server.closeAllConnections();
      }),
  };
}

/** `bind` and `serveOn`, with a free port when the one asked for is taken. */
export async function listen(options: ListenOptions): Promise<Listening> {
  return serveOn((await bind(options.port ?? PORT).catch(notIfTaken)) ?? (await bind(0)), options);
}

/** Whether a V-NOC server of this home folder answers within the time. */
async function another(home: string, ms: number): Promise<boolean> {
  for (const end = Date.now() + ms; ; await new Promise((resolve) => setTimeout(resolve, 100))) {
    if (await findServer(home)) return true;
    if (Date.now() >= end) return false;
  }
}

/**
 * The server of a home folder: it knows no project until `/api/open` names one. `null`: another one is there already, and nothing was changed. The order
 * is: the port, then the log, then `server.json`.
 */
export async function serve({ programs, env = process.env, idleProjectMs, idleServerMs = IDLE_SERVER_MS }: ServeOptions): Promise<Server | null> {
  // the pages and the shell are beside the bundle this file is built into
  const dist = path.dirname(fileURLToPath(import.meta.url));
  const at = homeFolder(env);
  // only looked at: until the port is this server's, the home folder is not
  const settingsNow = peek(at, "settings.json", isObject) ?? {};
  const wanted = isPort(settingsNow.port) ? settingsNow.port : PORT;
  let bound = await bind(wanted).catch(notIfTaken);
  if (!bound) {
    if (await another(at, OTHER_MS)) return null;
    // the port is something else's
    bound = await bind(0);
    if (await findServer(at)) {
      bound.close();
      return null;
    }
  }

  // from here to the end of this function nothing waits: no request comes before there is what answers it
  let file: Log | undefined;
  const log = (line: string) => file?.line(line);
  const home = openHome(at, log);
  file = openLog(path.join(at, "server.log"));

  let listening: Listening;
  let stopped: Promise<void> | undefined;
  let idle: NodeJS.Timeout | undefined;
  let finish = () => {};
  const done = new Promise<void>((resolve) => (finish = resolve));

  /** The server's clock runs from the last time something used it, while nothing does. */
  const used = () => {
    clearTimeout(idle);
    if (stopped || listening.tabs() > 0 || projects.openCount() > 0) return;
    idle = setTimeout(() => {
      log("nothing has used the server for a while: it stops");
      void stop();
    }, idleServerMs);
  };

  const themes = createThemes(home);
  const projects = createProjects({
    home,
    themes,
    log,
    tell: log,
    idleMs: idleProjectMs,
    closed: used,
    link: (root, trusted, said) =>
      new ProcessLink({
        command: programs.core,
        args: ["--stdio"],
        // as the extension's line says it; a person who typed `vnoc ui` has not said that the folder's programs may run (docs/43 §4.2), until
        // *Trust This Folder*
        initializationOptions: () => ({ drivers: programs.drivers, root, trusted: trusted() }),
        log: said,
      }),
  });

  const token = secret();
  const end = async () => {
    clearTimeout(idle);
    listening.refuse();
    // what the windows remember is written, and every core has ended
    await projects.stop();
    // only when it is still ours: another server may have written its own
    if (peek(at, SERVER_FILE, isServerFile)?.token === token) home.remove(SERVER_FILE);
    await listening.stop();
    log("stopped");
    file.close();
  };
  const stop = () => (stopped ??= end().catch((e) => log(`it did not stop in order: ${String(e)}`)).finally(finish));

  listening = serveOn(bound, { dist, log, projects, token, key: secret(), theme: themes.current, changed: used, stop: () => void stop() });
  log(`V-NOC ${VERSION} listens on 127.0.0.1:${listening.port}, pid ${process.pid}`);
  // keys of `settings.json` that are not ours to read stay as they are
  const settings = home.read("settings.json", isObject) ?? {};
  // the port was something else's: the free one is kept, so that the address is the same the next time
  if (listening.port !== wanted) home.write("settings.json", { ...settings, port: listening.port });
  home.read(SERVER_FILE, isServerFile); // a broken one is kept aside, not written over
  home.write(SERVER_FILE, { port: listening.port, pid: process.pid, token, version: VERSION });
  used();
  return { port: listening.port, log, stop, done };
}

/** The server as the background process: until it is stopped. */
export async function run(programs: Programs): Promise<void> {
  const server = await serve({ programs });
  if (!server) return;
  // closing a terminal and Ctrl+C in it do not reach it: these are somebody who asks it to end
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const) process.on(signal, () => void server.stop());
  process.on("uncaughtExceptionMonitor", (e) => server.log(`the server ends: ${e.stack ?? String(e)}`));
  await server.done;
}
