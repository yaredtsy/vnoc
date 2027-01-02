import { type ChildProcess, spawn } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";

import { type Running, ask, findServer } from "../server/client.ts";
import { isObject, makeFolder } from "../server/home.ts";
import { VERSION } from "../server/version.ts";
import { isEnterAddress } from "./browser.ts";

// The server, from the terminal's side (docs/38-standalone/03-the-server.md §2): `vnoc ui` finds the one of this home folder, or starts it in the
// background, and asks it to open a folder; `vnoc ui stop` asks it to end. Nothing is ever killed by the pid in `server.json`: that number may be
// another program's by now.

/** The word that makes the launcher the server. No person types it. */
export const SERVER_COMMAND = "__server";

/** How long a server has to answer after it was started, and to end after it was asked to. */
const START_MS = 10_000;
const STOP_MS = 10_000;
const OPEN_MS = 10_000;
/** how often it is looked for in that time */
const LOOK_MS = 50;

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** Signal 0 sends nothing: it only asks whether there is such a process. */
function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return (e as NodeJS.ErrnoException).code === "EPERM";
  }
}

/** Whether the process has ended within the time. */
async function ended(pid: number, ms: number): Promise<boolean> {
  for (const end = Date.now() + ms; alive(pid); await wait(LOOK_MS)) if (Date.now() >= end) return false;
  return true;
}

/** Asks the server to end, and waits for that. `false`: it is still there. */
export async function stopServer(server: Running): Promise<boolean> {
  if (!server.stopping) {
    try {
      const { status } = await ask(server.port, server.token, "POST", "/api/stop", OPEN_MS);
      if (status !== 200) return false;
    } catch {
      // it may have ended in the meantime: the wait says
    }
  }
  return ended(server.pid, STOP_MS);
}

/** The one-time address of the folder's page. `null`: the server ended or is ending. */
export async function openFolder(server: Running, folder: string): Promise<string | null> {
  let answered: Awaited<ReturnType<typeof ask>>;
  try {
    answered = await ask(server.port, server.token, "POST", "/api/open", OPEN_MS, JSON.stringify({ folder }));
  } catch (e) {
    if ((e as NodeJS.ErrnoException).code === "ECONNREFUSED" || (e as NodeJS.ErrnoException).code === "ECONNRESET") return null;
    throw e;
  }
  const { status, body } = answered;
  if (status === 503) return null;
  const answer = isObject(body) ? body : {};
  // only an address of that server is opened in the browser
  if (status === 200 && typeof answer.url === "string" && isEnterAddress(answer.url, server.port)) return answer.url;
  throw new Error(`The V-NOC server that runs did not open the folder: ${typeof answer.error === "string" ? answer.error : `status ${status}`}`);
}

export interface Start {
  home: string;
  /** this program's own file, which is the server too */
  script: string;
  env: NodeJS.ProcessEnv;
}

/** A server of its own: in no terminal's group, with no window, and what it says before it has a log in `start.log`. */
function startInBackground({ home, script, env }: Start): ChildProcess {
  const said = path.join(home, "start.log");
  let out: number;
  try {
    makeFolder(home);
    fs.writeFileSync(said, "", { mode: 0o600 });
    out = fs.openSync(said, "a");
  } catch (e) {
    throw new Error(`V-NOC cannot write to its folder ${home} (${(e as NodeJS.ErrnoException).code}). VNOC_HOME names another one.`);
  }
  // the home folder is an argument too, so that a list of processes says which server is which
  const child = spawn(process.execPath, [...process.execArgv, script, SERVER_COMMAND, home], {
    // it holds no project's folder
    cwd: home,
    env,
    detached: true,
    windowsHide: true,
    stdio: ["ignore", "ignore", out],
  });
  fs.closeSync(out);
  child.unref();
  return child;
}

function failed(home: string, how: string): Error {
  let said = "";
  try {
    said = fs.readFileSync(path.join(home, "start.log"), "utf8").trim().slice(-4000);
  } catch {
    // nothing was said
  }
  return new Error(`V-NOC did not start: ${how}.${said ? `\n${said}` : ""}\nIts log is ${path.join(home, "server.log")}`);
}

/** The server of this home folder that answers and has this program's version: the one that runs, or a new one. */
async function serverFor(start: Start): Promise<Running> {
  const running = await findServer(start.home);
  if (running && !running.stopping && running.version === VERSION) return running;
  // another version, or one that is ending: it goes first, so that the new one gets its port
  if (running && !(await stopServer(running))) throw new Error(`The V-NOC ${running.version} server that runs did not end (pid ${running.pid}).`);

  const child = startInBackground(start);
  let exit: string | undefined;
  child.once("error", (e) => (exit = e.message));
  // with code 0 another server was first, and it is that one that answers
  child.once("exit", (code, signal) => void (code !== 0 && (exit = signal ? `it was ended by ${signal}` : `it ended with code ${code}`)));
  for (const end = Date.now() + START_MS; ; await wait(LOOK_MS)) {
    const gave = exit;
    const found = await findServer(start.home);
    if (found && !found.stopping && found.version === VERSION) return found;
    if (gave !== undefined) throw failed(start.home, gave);
    if (Date.now() >= end) throw failed(start.home, `no server answered within ${START_MS / 1000} s`);
  }
}

/** Opens `folder` in the server, which is started when none runs, and gives the one-time address of its page. */
export async function openInServer(folder: string, start: Start): Promise<string> {
  for (let attempt = 1; ; attempt++) {
    const url = await openFolder(await serverFor(start), folder);
    if (url !== null) return url;
    // it stopped by itself between the two: the next one is a new one
    if (attempt === 2) throw new Error("The V-NOC server ended while it was asked to open the folder.");
  }
}
