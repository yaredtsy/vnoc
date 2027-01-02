import { spawn } from "node:child_process";
import * as os from "node:os";
import * as path from "node:path";

// The person's browser, at the one-time address of a page (docs/38-standalone/03-the-server.md §3). On macOS the address is in no program's arguments,
// which every user of the computer can list; Windows shows another user's to nobody but the administrator. On Linux it is an argument, and the server
// asks whose the connection is (`server/peer.ts`).

/** Whether this is the address of a ticket at a server on 127.0.0.1, and nothing else: what is opened is read by a script or a shell. */
export const isEnterAddress = (url: string, port: number | string = "[0-9]{1,5}") => new RegExp(`^http://127\\.0\\.0\\.1:${port}/enter/[A-Za-z0-9_-]{43}$`).test(url);

export interface Opening {
  /** by its whole path where a system would look in the current folder for a name */
  program: string;
  args: string[];
  /** its standard input */
  input?: string;
  cwd?: string;
  windowsVerbatimArguments?: boolean;
}

/** What is started to open the address. Refuses anything that is not one. */
export function opening(url: string, platform: NodeJS.Platform = process.platform, env: NodeJS.ProcessEnv = process.env, home = os.homedir()): Opening {
  if (!isEnterAddress(url)) throw new Error("Only the address of a page of V-NOC is opened in a browser.");
  if (platform === "darwin") return { program: "/usr/bin/osascript", args: [], input: `open location "${url}"\n` };
  if (platform === "win32") {
    // `cmd` by its name would be looked for in the current folder first
    const root = env.SystemRoot && /^[A-Za-z]:\\/.test(env.SystemRoot) ? env.SystemRoot : "C:\\Windows";
    return { program: path.win32.join(root, "System32", "cmd.exe"), args: ["/c", "start", '""', url], cwd: home, windowsVerbatimArguments: true };
  }
  return { program: "xdg-open", args: [url] };
}

/** Opens the address in the person's browser. Where nothing can open one, the printed address is what is left: nothing fails. */
export function openBrowser(url: string): void {
  const { program, args, input, cwd, windowsVerbatimArguments } = opening(url);
  const child = spawn(program, args, { cwd, windowsVerbatimArguments, detached: true, stdio: [input === undefined ? "ignore" : "pipe", "ignore", "ignore"] });
  child.on("error", () => {});
  // a program that ended before it read its input
  child.stdin?.on("error", () => {});
  child.stdin?.end(input);
  child.unref();
}
