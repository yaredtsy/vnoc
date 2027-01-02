import { createHash } from "node:crypto";
import * as fs from "node:fs/promises";
import * as path from "node:path";
import { pathToFileURL } from "node:url";

import type { Doc, Files } from "@vnoc/host/editor.ts";
import type { Position, Range } from "@vnoc/shared/messages";

import { readOnlyWhy, writeFile } from "./write.ts";

// The files from the disk. There is no editor here, so nothing is ever unsaved. Nothing outside the project is read, by a link either: every path is
// resolved with `realpath` before it is compared (docs/38-standalone/03-the-server.md §3).

/** The same text has the same version: a number made from it, of 31 bits, because the core reads it as an i32. */
const versionOf = (text: string) => createHash("sha256").update(text).digest().readUInt32BE(0) >>> 1;

/**
 * A file as VS Code's document gives it: without a byte order mark, lines counted as it counts them, a position past an end brought back to it. `offsets`: where
 * a range starts and ends in that text.
 */
export function textDoc(content: string) {
  const text = content.startsWith("\uFEFF") ? content.slice(1) : content;
  // where each line starts and where it ends, without its line ending
  const lines: { start: number; end: number }[] = [];
  let start = 0;
  // the ending most of the lines have is the file's, as VS Code takes it
  let crlf = 0;
  for (const ending of text.matchAll(/\r\n|\r|\n/g)) {
    lines.push({ start, end: ending.index });
    start = ending.index + ending[0].length;
    if (ending[0] === "\r\n") crlf++;
  }
  const eol: Doc["eol"] = crlf * 2 > lines.length ? "\r\n" : "\n";
  lines.push({ start, end: text.length });
  const offset = ({ line, character }: Position) => {
    if (line >= lines.length) return text.length;
    const at = lines[Math.max(0, line)];
    return Math.min(at.start + Math.max(0, character), at.end);
  };
  const offsets = (range: Range) => [offset(range.start), offset(range.end)] as const;
  return {
    version: versionOf(text),
    dirty: false,
    eol,
    offsets,
    text: (range?: Range) => (range ? text.slice(...offsets(range)) : text),
    line: (n: number) => {
      const at = lines[Math.max(0, Math.min(n, lines.length - 1))];
      return text.slice(at.start, at.end);
    },
  };
}

/** A file of the disk as a document: what it held when it was read, or what it has written since, and `replace`, which writes only while the file still holds that. */
function diskDoc(file: string, real: string, first: Buffer): Doc {
  let bytes = first;
  let content = bytes.toString("utf8");
  let read = textDoc(content);
  const readOnly = readOnlyWhy(file, real, bytes);
  return {
    get version() {
      return read.version;
    },
    get eol() {
      return read.eol;
    },
    dirty: false,
    text: (range) => read.text(range),
    line: (n) => read.line(n),
    uri: pathToFileURL(file).href,
    readOnly,
    replace: async (range, text) => {
      if (readOnly !== undefined) throw new Error(readOnly);
      // half of a character is written as another one
      if (/\p{Surrogate}/u.test(text)) throw new Error("The text holds half of a character, so it was not written.");
      // the range's bytes: the file is valid UTF-8, so the text before a place has as many bytes there as here. A byte order mark comes before all of it
      const mark = content.startsWith("\uFEFF") ? 1 : 0;
      const [from, to] = read.offsets(range).map((offset) => Buffer.byteLength(content.slice(0, offset + mark)));
      const written = Buffer.concat([bytes.subarray(0, from), Buffer.from(text), bytes.subarray(to)]);
      if (!(await writeFile({ file, real, read: bytes, written }))) return false;
      bytes = written;
      content = bytes.toString("utf8");
      read = textDoc(content);
      return true;
    },
    // there is no buffer: `replace` wrote the file
    save: async () => true,
  };
}

const isMissing = (e: unknown) => (e as NodeJS.ErrnoException).code === "ENOENT";

/** The real path a file would have: of the nearest folder above it that is there, and the names below that one. */
async function placed(file: string): Promise<string> {
  const full = path.resolve(file);
  for (let folder = path.dirname(full); ; folder = path.dirname(folder)) {
    try {
      return path.join(await fs.realpath(folder), path.relative(folder, full));
    } catch (e) {
      if (!isMissing(e) || folder === path.dirname(folder)) throw e;
    }
  }
}

/**
 * `roots`: the folders, as real paths, that a file may be in. `vnocFolder`: V-NOC's own folder, the only one that anything is moved in (`undefined`
 * before the core has said where the git root is).
 */
export function createFiles(roots: () => Promise<string[]>, vnocFolder: () => Promise<string | undefined> = async () => undefined): Files {
  /** The real path of a file, when it is in the project. */
  async function inside(file: string): Promise<string> {
    const real = await fs.realpath(file);
    if (!(await roots()).some((root) => real === root || real.startsWith(root + path.sep))) throw new Error(`${file} leads outside the project`);
    return real;
  }
  const open = async (file: string, atMost?: number): Promise<Doc> => {
    const real = await inside(file);
    // asked before it is read: a file of any size may be there
    if (atMost !== undefined && (await fs.stat(real)).size > atMost) throw Object.assign(new Error(`${file} has more than ${atMost} bytes`), { code: "EFBIG" });
    return diskDoc(file, real, await fs.readFile(real));
  };

  /** One move of `move`: both ends in V-NOC's folder, and nothing written over. */
  async function rename(vnoc: string, from: string, to: string): Promise<[from: string, to: string]> {
    const [source, target] = [await placed(from), await placed(to)];
    for (const end of [source, target]) if (!end.startsWith(vnoc + path.sep)) throw new Error(`${end} is not in ${vnoc}: nothing is moved out of it or into it`);
    const there = await fs.lstat(target).then(() => true, (e) => (isMissing(e) ? false : Promise.reject(e)));
    if (there) throw new Error(`${to} is there already: nothing is written over`);
    await fs.mkdir(path.dirname(target), { recursive: true });
    await fs.rename(source, target);
    return [source, target];
  }

  return {
    text: async (file) => (await open(file)).text(),
    dirty: () => [],
    open,
    exists: (file) => inside(file).then(() => true, () => false),
    missing: (file) =>
      fs.stat(file).then(
        () => false,
        (e) => (e as NodeJS.ErrnoException).code === "ENOENT" || (e as NodeJS.ErrnoException).code === "ENOTDIR",
      ),
    kind: async (file) => {
      const found = await inside(file).then((real) => fs.stat(real), () => undefined).catch(() => undefined);
      return found?.isDirectory() ? "folder" : found?.isFile() ? "file" : undefined;
    },
    move: async (moves) => {
      const vnoc = await vnocFolder();
      if (vnoc === undefined) throw new Error("V-NOC does not know its folder yet. Nothing was moved.");
      const done: [string, string][] = [];
      try {
        for (const { from, to } of moves) done.push(await rename(vnoc, from, to));
      } catch (e) {
        for (const [from, to] of done.reverse()) await fs.rename(to, from);
        throw e;
      }
    },
  };
}
