#!/usr/bin/env node
import { spawn } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";

import { homeFolder } from "../server/home.ts";
import { openInRunning } from "./attach.ts";
import { openBrowser } from "./browser.ts";
import { findPrograms } from "./programs.ts";

// The `vnoc` that npm installs: `ui` is ours, everything else is the Rust program's (docs/38-standalone/02-the-parts.md).

const USAGE = "Usage: vnoc ui [folder] [--no-open]";

function fail(sentence: string, code: number): never {
  process.stderr.write(`${sentence}\n`);
  process.exit(code);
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

async function ui(args: string[], core: string, drivers: string[]): Promise<void> {
  const flags = args.filter((a) => a.startsWith("-"));
  const words = args.filter((a) => !a.startsWith("-"));
  if (flags.some((f) => f !== "--no-open") || words.length > 1) fail(USAGE, 2);
  const asked = path.resolve(words[0] ?? ".");
  if (!fs.existsSync(asked) || !fs.statSync(asked).isDirectory()) fail(`${asked} is not a folder.`, 2);
  const folder = fs.realpathSync.native(asked);
  /** the address works once: it is the only secret that is ever printed */
  const show = (url: string) => {
    process.stdout.write(`V-NOC is at ${url}\n`);
    if (!flags.includes("--no-open")) openBrowser(url);
  };

  const there = await openInRunning(homeFolder(), folder);
  if (there !== null) return show(there);

  const { serve } = await import("../server/main.ts");
  const server = await serve({ folder, programs: { core, drivers }, tell: (line) => process.stderr.write(`${line}\n`) });
  show(server.url);
  process.stdout.write("Press Ctrl+C to stop it.\n");

  let stopping = false;
  const stop = () => {
    if (stopping) return;
    stopping = true;
    void server.stop().then(
      () => process.exit(0),
      (e) => fail(String(e), 1),
    );
  };
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const) process.on(signal, stop);
}

const args = process.argv.slice(2);
const programs = findPrograms();
if ("error" in programs) fail(programs.error, 3);
if (args[0] === "ui") await ui(args.slice(1), programs.core, programs.drivers).catch((e) => fail(String((e as Error).message ?? e), 1));
else passThrough(programs.core, args);
