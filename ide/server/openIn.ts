import { spawn } from "node:child_process";
import * as fs from "node:fs/promises";
import * as os from "node:os";
import * as path from "node:path";

import { type Home, isObject } from "./home.ts";

// *Open in …* (docs/38-standalone/04-the-shell.md §5): another editor of the computer, started on the folder, at the line that the code editor is on. It starts a
// program, so what can be started is this list and no more, each found on the PATH or where it puts itself; the path is one argument, never through a shell.

interface Kind {
  id: string;
  name: string;
  /** its program's names on the PATH */
  commands: string[];
  /** where its program is below the folder of the Mac's applications */
  mac: string[];
  /** Windows: its own `.exe` below the folder it installs to. Never a `.cmd` or `.bat`, which only a shell can run */
  exe: string;
  /** the names that folder can have, below `%LOCALAPPDATA%\Programs` or `%ProgramFiles%` */
  windows: string[];
  /** what it is given: the folder, and the file at a line when one is shown */
  args(folder: string, file: string | undefined, line: number): string[];
}

/** VS Code and the editors made from it: `--goto file:line`. */
const goto: Kind["args"] = (folder, file, line) => (file === undefined ? [folder] : [folder, "--goto", `${file}:${line}`]);
/** Zed and Sublime Text: `file:line` is a path. */
const suffix: Kind["args"] = (folder, file, line) => (file === undefined ? [folder] : [folder, `${file}:${line}`]);

export const EDITORS: readonly Kind[] = [
  { id: "vscode", name: "VS Code", commands: ["code"], mac: ["Visual Studio Code.app/Contents/Resources/app/bin/code"], exe: "Code.exe", windows: ["Microsoft VS Code"], args: goto },
  { id: "cursor", name: "Cursor", commands: ["cursor"], mac: ["Cursor.app/Contents/Resources/app/bin/cursor"], exe: "Cursor.exe", windows: ["cursor"], args: goto },
  { id: "zed", name: "Zed", commands: ["zed", "zeditor"], mac: ["Zed.app/Contents/MacOS/cli"], exe: "Zed.exe", windows: ["Zed"], args: suffix },
  { id: "sublime", name: "Sublime Text", commands: ["subl"], mac: ["Sublime Text.app/Contents/SharedSupport/bin/subl"], exe: "subl.exe", windows: ["Sublime Text"], args: suffix },
  {
    id: "idea",
    name: "IntelliJ IDEA",
    commands: ["idea"],
    mac: ["IntelliJ IDEA.app/Contents/MacOS/idea", "IntelliJ IDEA CE.app/Contents/MacOS/idea"],
    exe: "idea64.exe",
    // JetBrains names the folder by its version: only what is on the PATH is found
    windows: [],
    args: (folder, file, line) => (file === undefined ? [folder] : [folder, "--line", String(line), file]),
  },
];

export interface Found {
  id: string;
  name: string;
  program: string;
}

/** Where programs are looked for: this computer's, but for a test. */
export interface Places {
  env: NodeJS.ProcessEnv;
  platform: NodeJS.Platform;
  /** the Mac's folder of applications */
  applications: string;
}

const here: Places = { env: process.env, platform: process.platform, applications: "/Applications" };

const within = (folder: string, file: string) => file === folder || file.startsWith(folder + path.sep);

/** A program that can be run, and that is not the project's own: what a folder brings with it is never started. */
async function runnable(file: string, folder: string, platform: NodeJS.Platform): Promise<boolean> {
  try {
    if (!(await fs.stat(file)).isFile() || within(folder, file) || within(folder, await fs.realpath(file))) return false;
    if (platform !== "win32") await fs.access(file, fs.constants.X_OK);
    return true;
  } catch {
    return false;
  }
}

/** The places a program of this kind may be, the best first. */
function* candidates(kind: Kind, { env, platform, applications }: Places): Generator<{ program: string; beside?: string }> {
  // a relative entry of the PATH would be looked up in whatever folder we stand in
  const folders = (env.PATH ?? env.Path ?? "").split(platform === "win32" ? ";" : ":").filter((folder) => path.isAbsolute(folder));
  for (const folder of folders) {
    for (const command of kind.commands) {
      if (platform !== "win32") yield { program: path.join(folder, command) };
      else {
        yield { program: path.join(folder, `${command}.exe`) };
        // what is on the PATH is a `.cmd` in a folder below the program's own
        for (const up of ["..", path.join("..", "..", "..")]) yield { program: path.join(folder, up, kind.exe), beside: path.join(folder, `${command}.cmd`) };
      }
    }
  }
  if (platform === "darwin") {
    for (const app of kind.mac) yield { program: path.join(applications, app) };
  } else if (platform === "win32") {
    const roots = [env.LOCALAPPDATA && path.join(env.LOCALAPPDATA, "Programs"), env.ProgramFiles];
    for (const root of roots) if (root) for (const name of kind.windows) yield { program: path.join(root, name, kind.exe) };
  }
}

/** The editors of the list that this computer has. `folder`: the project's, whose own programs are not among them. */
export async function findEditors(folder: string, places: Places = here): Promise<Found[]> {
  const found: Found[] = [];
  for (const kind of EDITORS) {
    for (const { program, beside } of candidates(kind, places)) {
      if (beside !== undefined && !(await fs.stat(beside).then(() => true, () => false))) continue;
      if (!(await runnable(program, folder, places.platform))) continue;
      found.push({ id: kind.id, name: kind.name, program });
      break;
    }
  }
  return found;
}

/** How long a program has to end with an error and be one that could not be started. One that still runs after it, or ended with none, was started. */
export const FAILS_MS = 3000;

/**
 * Starts a program with these arguments, without a shell. It goes on when the server stops, and has nothing of ours: no pipe, no folder, and none of what says that
 * a program runs inside VS Code, which would make VS Code's own run as Node. Resolves when it was started, which takes `failsMs` for one that goes on; only the
 * message to the person waits for that. Rejects when it could not be started, or ended with an error before then.
 */
export function startProgram(program: string, args: string[], env: NodeJS.ProcessEnv, failsMs = FAILS_MS): Promise<void> {
  const clean = Object.fromEntries(Object.entries(env).filter(([name]) => !/^(ELECTRON_RUN_AS_NODE$|VSCODE_)/i.test(name)));
  return new Promise((resolve, reject) => {
    const child = spawn(program, args, { shell: false, detached: true, stdio: "ignore", env: clean, cwd: os.homedir() });
    let timer: NodeJS.Timeout | undefined;
    const settle = (error?: Error) => {
      clearTimeout(timer);
      child.unref();
      if (error) reject(error);
      else resolve();
    };
    child.once("error", settle);
    child.once("exit", (code, signal) => settle(code === 0 ? undefined : new Error(code === null ? `it was ended by ${signal}` : `it ended with exit code ${code}`)));
    child.once("spawn", () => (timer = setTimeout(() => settle(), failsMs)));
  });
}

const FILE = "settings.json";

export interface OpenIn {
  find(folder: string): Promise<Found[]>;
  /** the id of the one used last */
  last(): string | undefined;
  /** starts it, and remembers it as the one used last */
  open(editor: Found, folder: string, file: string | undefined, line: number): Promise<void>;
}

export function createOpenIn(home: Pick<Home, "read" | "write">, places: Places = here): OpenIn {
  const settings = () => home.read(FILE, isObject) ?? {};
  return {
    find: (folder) => findEditors(folder, places),
    last: () => {
      const { openIn } = settings();
      return typeof openIn === "string" ? openIn : undefined;
    },
    async open({ id, program }, folder, file, line) {
      await startProgram(program, EDITORS.find((kind) => kind.id === id)!.args(folder, file, line), places.env);
      home.write(FILE, { ...settings(), openIn: id });
    },
  };
}
