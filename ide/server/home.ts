import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";

// V-NOC's own folder, beside no project (docs/38-standalone/03-the-server.md §1): which projects there are, what each window remembers, where the server
// listens, and the log of the last run. It holds drafts of a person's code and the token: only that person may read it.

/** A log that would pass this becomes `<name>.old`, and a new one starts. */
const LOG_BYTES = 5 * 1024 * 1024;

/** `VNOC_HOME`, else the system's place for a program's settings. */
export function homeFolder(env: NodeJS.ProcessEnv = process.env, platform: NodeJS.Platform = process.platform): string {
  if (env.VNOC_HOME) return path.resolve(env.VNOC_HOME);
  if (platform === "win32") return path.join(env.APPDATA || path.join(os.homedir(), "AppData", "Roaming"), "vnoc");
  // a relative XDG_CONFIG_HOME is not one (the XDG specification)
  const config = env.XDG_CONFIG_HOME && path.isAbsolute(env.XDG_CONFIG_HOME) ? env.XDG_CONFIG_HOME : path.join(os.homedir(), ".config");
  return path.join(config, "vnoc");
}

export interface Home {
  folder: string;
  /**
   * A JSON file of the folder; `undefined`: there is none. One that cannot be read, or is not what `is` expects, is moved to `<name>.broken` and said in the
   * log: it is never written over. `name` may be `windows/<id>.json`.
   */
  read<T>(name: string, is: (value: unknown) => value is T): T | undefined;
  /** to a temporary file beside it, then a rename: a reader sees the old file or the new one, never a part */
  write(name: string, value: unknown): void;
  remove(name: string): void;
}

export const isObject = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);

const codeOf = (e: unknown) => (e as NodeJS.ErrnoException).code;

/** `server.json`: where the server listens, and the token that may ask it to open a folder. There while it runs. */
export const SERVER_FILE = "server.json";

export interface ServerFile {
  port: number;
  pid: number;
  token: string;
  version: string;
}

export const isPort = (value: unknown): value is number => Number.isInteger(value) && (value as number) > 0 && (value as number) < 65536;

export const isServerFile = (value: unknown): value is ServerFile =>
  isObject(value) && isPort(value.port) && Number.isInteger(value.pid) && (value.pid as number) > 0 && typeof value.token === "string" && /^[A-Za-z0-9_-]{43}$/.test(value.token) && typeof value.version === "string";

/** `why`: the file is there and cannot be used. It never holds any of its text, which may be the token. */
function load<T>(file: string, is: (value: unknown) => value is T): { value?: T; why?: string } {
  let text: string;
  try {
    text = fs.readFileSync(file, "utf8");
  } catch (e) {
    return codeOf(e) === "ENOENT" ? {} : { why: codeOf(e) ?? "not readable" };
  }
  try {
    const value = JSON.parse(text) as unknown;
    if (is(value)) return { value };
  } catch {
    // not JSON
  }
  return { why: "it is not what V-NOC wrote" };
}

/** A file of the home folder for a process that is not the server: nothing is made, moved or said. */
export const peek = <T>(folder: string, name: string, is: (value: unknown) => value is T): T | undefined => load(path.join(folder, name), is).value;

/**
 * Windows refuses a rename over a file that another program is just reading (a virus scanner): a few short tries. `still` is asked before each: `false`, and
 * nothing is renamed.
 */
export function replace(from: string, to: string, still: () => boolean = () => true): boolean {
  for (let attempt = 1; ; attempt++) {
    if (!still()) return false;
    try {
      fs.renameSync(from, to);
      return true;
    } catch (e) {
      if (process.platform !== "win32" || attempt === 5 || !["EPERM", "EACCES", "EBUSY"].includes(codeOf(e)!)) throw e;
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 20 * attempt);
    }
  }
}

/** Made, and closed to everyone but its owner. */
export function makeFolder(folder: string): void {
  fs.mkdirSync(folder, { recursive: true, mode: 0o700 });
  fs.chmodSync(folder, 0o700); // one that was there already, or a umask that took more away
}

/** `rename`: a test stops a write between its two halves. */
export function openHome(folder: string, log: (line: string) => void, rename: (from: string, to: string) => void = replace): Home {
  makeFolder(folder);
  const at = (name: string) => path.join(folder, name);

  return {
    folder,
    read(name, is) {
      const { value, why } = load(at(name), is);
      if (why === undefined) return value;
      // if it cannot be moved aside this throws, and nothing is written over it
      replace(at(name), `${at(name)}.broken`);
      log(`${at(name)} could not be read (${why}): it is now ${path.basename(name)}.broken, and V-NOC goes on without it`);
      return undefined;
    },
    write(name, value) {
      const file = at(name);
      makeFolder(path.dirname(file));
      const temporary = `${file}.${process.pid}.tmp`;
      try {
        fs.rmSync(temporary, { force: true }); // one a crash left, whose mode is not ours to trust
        // `wx` and the mode: only its owner can read it from the moment it is there
        fs.writeFileSync(temporary, `${JSON.stringify(value, null, 2)}\n`, { flag: "wx", mode: 0o600 });
        rename(temporary, file);
      } catch (e) {
        fs.rmSync(temporary, { force: true });
        throw e;
      }
    },
    remove: (name) => fs.rmSync(at(name), { force: true }),
  };
}

export interface Log {
  line(text: string): void;
  close(): void;
}

/** `server.log`: the last run only, in at most two files of `bytes`. A log that cannot be written stops nothing. */
export function openLog(file: string, bytes = LOG_BYTES): Log {
  const fresh = () => {
    const opened = fs.openSync(file, "w", 0o600);
    if (process.platform !== "win32") fs.fchmodSync(opened, 0o600); // the mode above is only for a new file
    return opened;
  };
  let handle: number | undefined = fresh();
  let written = 0;
  const close = () => {
    if (handle !== undefined) fs.closeSync(handle);
    handle = undefined;
  };
  /** what is written goes beside, and the file starts again */
  const turn = () => {
    close(); // Windows renames no file that is open
    try {
      fs.renameSync(file, `${file}.old`);
    } catch {
      // another program holds the old one: it stays, and what this one had goes
    }
    handle = fresh();
    written = 0;
  };
  return {
    line(text) {
      if (handle === undefined) return;
      const line = `${new Date().toISOString()} ${text}\n`;
      try {
        if (written > 0 && written + Buffer.byteLength(line) > bytes) turn();
        written += fs.writeSync(handle!, line);
      } catch {
        // the disk is full
      }
    },
    close,
  };
}
