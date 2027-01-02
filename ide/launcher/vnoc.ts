#!/usr/bin/env node
import { spawn, spawnSync } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

import { findServer, openFolders } from "../server/client.ts";
import { homeFolder } from "../server/home.ts";
import { SERVER_COMMAND, openInServer, stopServer } from "./attach.ts";
import { openBrowser } from "./browser.ts";
import { type Programs, findPrograms } from "./programs.ts";

// The `vnoc` that npm installs: `ui` is ours, everything else is the Rust program's (docs/38-standalone/02-the-parts.md).

const USAGE = "Usage: vnoc ui [folder] [--no-open]\n       vnoc ui status\n       vnoc ui stop";

function fail(sentence: string, code: number): never {
  process.stderr.write(`${sentence}\n`);
  process.exit(code);
}

const say = (sentence: string) => void process.stdout.write(`${sentence}\n`);

function programs(): Programs {
  const found = findPrograms();
  if ("error" in found) fail(found.error, 3);
  return found;
}

/** The Rust program with the same arguments and streams; this process ends as it ends, and a signal sent to this one is sent on to it. */
function passThrough(core: string, args: string[]): void {
  const child = spawn(core, args, { stdio: "inherit" });
  const signals: NodeJS.Signals[] = ["SIGINT", "SIGTERM", "SIGHUP", "SIGQUIT"];
  // on Windows Ctrl+C reaches both by itself, and `kill` would end the program before it could answer it
  const forward = (signal: NodeJS.Signals) => void (process.platform === "win32" || child.kill(signal));
  for (const signal of signals) process.on(signal, forward);
  child.on("error", (e) => fail(`V-NOC could not start ${core}: ${e.message}`, 3));
  child.on("exit", (code, signal) => {
    for (const s of signals) process.off(s, forward);
    if (signal) process.kill(process.pid, signal);
    else process.exit(code ?? 1);
  });
}

/** The project that `folder` is in, as the command line finds it (`vnoc root`): so `vnoc ui` in `src/` opens the project. */
function projectOf(core: string, folder: string): string {
  const result = spawnSync(core, ["root"], { cwd: folder, encoding: "utf8", windowsHide: true });
  const root = result.stdout?.replace(/\r?\n$/, "");
  if (result.status !== 0 || !root) fail(`V-NOC could not find the project of ${folder}: ${result.error?.message ?? result.stderr.trim()}`, 3);
  return fs.realpathSync.native(root);
}

async function open(args: string[]): Promise<void> {
  const flags = args.filter((a) => a.startsWith("-"));
  const words = args.filter((a) => !a.startsWith("-"));
  if (flags.some((f) => f !== "--no-open") || words.length > 1) fail(USAGE, 2);
  const asked = path.resolve(words[0] ?? ".");
  if (!fs.existsSync(asked) || !fs.statSync(asked).isDirectory()) fail(`${asked} is not a folder.`, 2);
  const { core } = programs();
  const project = projectOf(core, fs.realpathSync.native(asked));

  const home = homeFolder();
  // the server's working folder is another one: what names a folder is made absolute
  const env = { ...process.env, VNOC_HOME: home, VNOC_PROGRAMS: path.resolve(process.env.VNOC_PROGRAMS!) };
  const url = await openInServer(project, { home, script: fileURLToPath(import.meta.url), env });
  // the address works once: it is the only secret that is ever printed
  say(`V-NOC is at ${url}`);
  if (!flags.includes("--no-open")) openBrowser(url);
}

async function status(): Promise<void> {
  const server = await findServer(homeFolder());
  if (!server) {
    process.exitCode = 1;
    return say("V-NOC is not running.");
  }
  say(`V-NOC ${server.version} is at http://127.0.0.1:${server.port}/`);
  const open = await openFolders(server);
  say(open.length === 0 ? "No project is open." : `Open projects:\n${open.map((folder) => `  ${folder}`).join("\n")}`);
}

async function stop(): Promise<void> {
  const server = await findServer(homeFolder());
  if (!server) return say("V-NOC is not running.");
  if (!(await stopServer(server))) fail(`V-NOC did not end (pid ${server.pid}).`, 1);
  say("V-NOC stopped.");
}

async function ui(args: string[]): Promise<void> {
  // these two words are commands, wherever they stand: a folder of that name is `./status`
  const word = args.find((a) => !a.startsWith("-"));
  if (word !== "status" && word !== "stop") return open(args);
  if (args.length > 1) fail(USAGE, 2);
  return word === "status" ? status() : stop();
}

const args = process.argv.slice(2);
const report = (e: unknown) => fail(String((e as Error).message ?? e), 1);
if (args[0] === "ui") await ui(args.slice(1)).catch(report);
else if (args[0] === SERVER_COMMAND) {
  const { run } = await import("../server/main.ts");
  await run(programs()).catch((e) => fail(String((e as Error).stack ?? e), 1));
  process.exit(0);
} else passThrough(programs().core, args);
