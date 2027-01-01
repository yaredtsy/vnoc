import { createHash } from "node:crypto";
import * as fs from "node:fs/promises";
import * as path from "node:path";
import { pathToFileURL } from "node:url";

import type { Doc, Files } from "@vnoc/host/editor.ts";
import type { Position } from "@vnoc/shared/messages";

import { NOT_YET } from "../notYet.ts";

// The files from the disk. There is no editor here, so nothing is ever unsaved. Nothing outside the project is read, by a link either: every path is
// resolved with `realpath` before it is compared (docs/38-standalone/03-the-server.md §3).

/** The same text has the same version: a number made from it (48 bits, which a number holds exactly). */
const versionOf = (text: string) => parseInt(createHash("sha256").update(text).digest("hex").slice(0, 12), 16);

/** A file as VS Code's document gives it: without a byte order mark, lines counted as it counts them, a position past an end brought back to it. */
export function textDoc(content: string): Omit<Doc, "uri"> {
  const text = content.startsWith("\uFEFF") ? content.slice(1) : content;
  // where each line starts and where it ends, without its line ending
  const lines: { start: number; end: number }[] = [];
  let start = 0;
  for (const ending of text.matchAll(/\r\n|\r|\n/g)) {
    lines.push({ start, end: ending.index });
    start = ending.index + ending[0].length;
  }
  lines.push({ start, end: text.length });
  const offset = ({ line, character }: Position) => {
    if (line >= lines.length) return text.length;
    const at = lines[Math.max(0, line)];
    return Math.min(at.start + Math.max(0, character), at.end);
  };
  return {
    version: versionOf(text),
    dirty: false,
    eol: text.includes("\r\n") ? "\r\n" : "\n",
    text: (range) => (range ? text.slice(offset(range.start), offset(range.end)) : text),
    line: (n) => {
      const at = lines[Math.max(0, Math.min(n, lines.length - 1))];
      return text.slice(at.start, at.end);
    },
    save: async () => true,
  };
}

/** Nothing is moved or asked about yet (S5). */
const notYet = async (): Promise<never> => {
  throw new Error(NOT_YET);
};

/** `roots`: the folders, as real paths, that a file may be in. */
export function createFiles(roots: () => Promise<string[]>): Files {
  /** The real path of a file, when it is in the project. */
  async function inside(file: string): Promise<string> {
    const real = await fs.realpath(file);
    if (!(await roots()).some((root) => real.startsWith(root + path.sep))) throw new Error(`${file} leads outside the project`);
    return real;
  }
  const open = async (file: string): Promise<Doc> => ({ ...textDoc(await fs.readFile(await inside(file), "utf8")), uri: pathToFileURL(file).href });
  return {
    text: async (file) => (await open(file)).text(),
    dirty: () => [],
    open,
    exists: (file) => inside(file).then(() => true, () => false),
    kind: notYet,
    move: notYet,
  };
}
