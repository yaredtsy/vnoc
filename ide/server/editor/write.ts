import * as fs from "node:fs";
import * as path from "node:path";

import { replace as rename } from "../home.ts";

// The one way a file of the project is written (docs/38-standalone/02-the-parts.md): the bytes of one range are replaced, as `write_atomic` of the core writes.
// Everything here is synchronous, so that nothing else of the server runs between the last read of the file and the rename.

/** What may not be written, in the words a card shows; `undefined`: it may. `bytes`: what the file holds. */
export function readOnlyWhy(file: string, real: string, bytes: Uint8Array): string | undefined {
  const name = path.basename(file);
  try {
    new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    // what could not be read would be written back wrong
    return `${name} is not valid UTF-8, so it can be read here and not edited.`;
  }
  try {
    fs.accessSync(real, fs.constants.W_OK);
  } catch {
    // a rename over it would write it all the same: the folder's permission is what a rename asks for
    return `${name} is read-only, so it can be read here and not edited.`;
  }
  return undefined;
}

export interface Write {
  /** the path that was asked for, which may be a link */
  file: string;
  /** what it led to when it was read, inside the project */
  real: string;
  /** what it held then: the draft was checked against this */
  read: Buffer;
  /** what is to be written: `read` with one range replaced */
  written: Buffer;
}

/** Two writes of one process do not share a temporary file. */
let writes = 0;

/** What `file` holds is still `read`, and it is still at `real`. A file that is not there any more is not. */
function unchanged({ file, real, read }: Write): boolean {
  try {
    return fs.realpathSync.native(file) === real && fs.readFileSync(real).equals(read);
  } catch (e) {
    const code = (e as NodeJS.ErrnoException).code;
    if (code === "ENOENT" || code === "ENOTDIR") return false;
    throw e;
  }
}

/**
 * Writes `written` where `read` is. `false`: the file is not what was read, and nothing was written.
 *
 * The bytes go to a temporary file beside the file, which is then renamed over it: a full disk or a crash leaves the old file whole. A link is written through: what it
 * leads to is replaced, and the link stays. The mode stays. **A file with a second name** (a hard link) or of another owner is written in place, because a rename would
 * leave the other name with the old text, or take the file from its owner; the old bytes are kept beside it until the write is done, and put back if it fails.
 *
 * `over`: the rename, which a test makes fail.
 */
export function writeFile(write: Write, over: (from: string, to: string, still: () => boolean) => boolean = rename): boolean {
  const { real, read, written } = write;
  if (!unchanged(write)) return false;
  const before = fs.statSync(real);
  const inPlace = before.nlink > 1 || (process.getuid !== undefined && before.uid !== process.getuid());
  // a name that neither the watcher nor the core takes for code: it ends in no language's extension
  const temporary = path.join(path.dirname(real), `.${path.basename(real).slice(0, 60)}.${process.pid}-${++writes}.vnoc-tmp`);
  let keep = false;
  try {
    const handle = fs.openSync(temporary, "wx", 0o600);
    try {
      fs.writeFileSync(handle, inPlace ? read : written);
      // the mode the file had, whatever the umask. Windows has none to give
      if (process.platform !== "win32") fs.fchmodSync(handle, before.mode & 0o7777);
      fs.fsyncSync(handle);
    } finally {
      fs.closeSync(handle);
    }
    // read once more: the disk was slow enough for another program to write
    if (!inPlace) return over(temporary, real, () => unchanged(write));
    if (!unchanged(write)) return false;
    try {
      overwrite(real, written);
    } catch (e) {
      try {
        overwrite(real, read);
      } catch {
        keep = true; // the only whole copy of what the file held
        throw new Error(`${write.file} could not be written, nor put back as it was: its old text is in ${temporary}`, { cause: e });
      }
      throw e;
    }
    return true;
  } finally {
    // after a rename it is not there; after an error, of the rename too, it must not stay
    if (!keep) fs.rmSync(temporary, { force: true });
  }
}

/** The file that is there gets these bytes: the same file, by every name it has. */
function overwrite(file: string, bytes: Buffer): void {
  const handle = fs.openSync(file, "r+");
  try {
    for (let at = 0; at < bytes.length; ) at += fs.writeSync(handle, bytes, at, bytes.length - at, at);
    fs.ftruncateSync(handle, bytes.length);
    fs.fsyncSync(handle);
  } finally {
    fs.closeSync(handle);
  }
}
