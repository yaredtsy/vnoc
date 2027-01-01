import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import * as fs from "node:fs";
import { type AddressInfo, createServer } from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

import { type Browser, chromium } from "playwright-core";

// What the browser tests of the files and of the colours start with: a folder of their own for the server (`VNOC_HOME`) and for the projects, `vnoc ui`,
// and Chrome; and at the end, that no process of ours is left. They need what `ui.test.ts` needs.

const ide = fileURLToPath(new URL("../..", import.meta.url));
export const programs = path.resolve(process.env.VNOC_PROGRAMS ?? path.join(ide, ".programs"));
const launcher = path.join(ide, "dist", "vnoc.js");

export const pictures = (name: string) => path.join(ide, "test", "e2e", "out", name);

/** The command line, as a person types it in a project. */
export const vnocIn = (folder: string) => (args: string[], input?: string) =>
  execFileSync(path.join(programs, process.platform === "win32" ? "vnoc.exe" : "vnoc"), args, { cwd: folder, input, encoding: "utf8", env: { ...process.env, VNOC_DRIVERS: "", VNOC_DRIVER: "" } });

export function gitIn(folder: string) {
  const git = (...args: string[]) => execFileSync("git", args, { cwd: folder, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
  return Object.assign(git, {
    start() {
      git("init", "-q", "-b", "main");
      git("config", "user.name", "V-NOC test");
      git("config", "user.email", "test@vnoc.invalid");
      git("config", "commit.gpgsign", "false");
      git("config", "core.autocrlf", "false");
    },
    all(message: string) {
      git("add", "-A");
      git("commit", "-q", "-m", message);
    },
  });
}

export function write(file: string, text: string): void {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
}

export async function until(what: string, check: () => unknown): Promise<void> {
  for (const end = Date.now() + 30_000; !(await check()); await new Promise((resolve) => setTimeout(resolve, 20))) {
    assert.ok(Date.now() < end, `timed out waiting for ${what}`);
  }
}

export interface Served {
  tmp: string;
  home: string;
  browser: Browser;
  /** `vnoc ui <folder> --no-open`: the address it printed */
  open(folder: string): Promise<string>;
  /** `vnoc ui stop` */
  stop(): Promise<void>;
  /** ends the server's children, as a core that crashes would */
  killCores(): void;
  /** stops the server and the browser; fails when a process is left */
  end(): Promise<void>;
}

const alive = (pid: number) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

export async function served(name: string): Promise<Served> {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), `vnoc-${name}-`)));
  const home = path.join(tmp, "home");
  fs.mkdirSync(home);
  const probe = createServer();
  await new Promise<void>((resolve) => probe.listen(0, "127.0.0.1", resolve));
  fs.writeFileSync(path.join(home, "settings.json"), JSON.stringify({ port: (probe.address() as AddressInfo).port }));
  await new Promise((resolve) => probe.close(resolve));

  const vnocUi = (words: string[]) =>
    new Promise<string>((resolve, reject) => {
      const child = spawn(process.execPath, [launcher, "ui", ...words], { env: { ...process.env, VNOC_PROGRAMS: programs, VNOC_HOME: home }, stdio: ["ignore", "pipe", "pipe"] });
      let said = "";
      child.stdout!.on("data", (chunk) => (said += chunk));
      child.stderr!.on("data", (chunk) => (said += chunk));
      child.once("close", (code) => (code === 0 ? resolve(said) : reject(new Error(said))));
    });
  /** The server and what is below it. */
  const processes = (): number[] => {
    if (process.platform === "win32" || !fs.existsSync(path.join(home, "server.json"))) return [];
    const rows = execFileSync("ps", ["-A", "-o", "pid=,ppid="], { encoding: "utf8" })
      .split("\n")
      .flatMap((row) => (row.trim() ? [row.trim().split(/\s+/).map(Number)] : []));
    const found = [(JSON.parse(fs.readFileSync(path.join(home, "server.json"), "utf8")) as { pid: number }).pid];
    for (let at = 0; at < found.length; at++) found.push(...rows.filter(([, parent]) => parent === found[at]).map(([pid]) => pid));
    return found;
  };
  const browser = await chromium.launch({ channel: "chrome", headless: true });

  return {
    tmp,
    home,
    browser,
    stop: async () => void (await vnocUi(["stop"])),
    killCores() {
      for (const pid of processes().slice(1)) if (alive(pid)) process.kill(pid, "SIGKILL");
    },
    open: async (folder) => /V-NOC is at (\S+)/.exec(await vnocUi([folder, "--no-open"]))![1],
    async end() {
      await browser.close();
      const ours = processes();
      await vnocUi(["stop"]);
      for (const end = Date.now() + 5000; ours.some(alive) && Date.now() < end; ) await new Promise((resolve) => setTimeout(resolve, 100));
      const stayed = ours.filter(alive);
      for (const pid of stayed) process.kill(pid, "SIGKILL");
      fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5 });
      assert.deepEqual(stayed, [], "no process of ours is left");
    },
  };
}
