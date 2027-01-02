import type { Range } from "@vnoc/shared/messages";

import type { Doc } from "./editor.ts";

// What a reader takes for a definition's, beyond the core's range of it (docs/38-standalone/04-the-shell.md §5). Pure. The core's range stays as it is: docs and
// tours are checked against it.

/** The spaces and tabs a line starts with. */
export const leading = (line: string): string => /^[ \t]*/.exec(line)![0];

/**
 * The indent of a definition: the spaces and tabs at the start of the line the definition itself is on. It is not the text before the range, which can be code
 * (`  return function inner() {`). The Bend driver starts a range at the comment lines above a definition, so there it is the first line of the range that is not a
 * comment and not empty. `line`: a line of the file, by its number from 0.
 */
export function indentOf(line: (n: number) => string, range: Range, file: string): string {
  let at = range.start.line;
  if (file.endsWith(".bend")) {
    while (at < range.end.line && /^\s*(#|$)/.test(line(at))) at++;
  }
  return leading(line(at));
}

/** A document's lines, without their ends, split where its `line` splits them. */
export const linesOf = (doc: Pick<Doc, "text">): string[] => doc.text().split(/\r\n|\r|\n/);

// A comment that ends the line, by what the language takes for one. In Rust `///`, `//!`, `/** */` and `/*! */` are left out: they say something of what follows.
const HASH = /^[ \t]*#.*$/;
const SLASHES = /^[ \t]*(?:\/\/.*|\/\*(?:(?!\*\/).)*\*\/[ \t]*)$/;
const RUST = /^[ \t]*(?:\/\/(?![/!]).*|\/\*(?![*!])(?:(?!\*\/).)*\*\/[ \t]*)$/;

/** By the end of a file's name, for each language a driver reads: what a comment behind a definition looks like. A file of another kind gets nothing added. */
const COMMENTS: Readonly<Record<string, RegExp>> = { py: HASH, bend: HASH, rs: RUST, ts: SLASHES, tsx: SLASHES, mts: SLASHES, cts: SLASHES, js: SLASHES, jsx: SLASHES, mjs: SLASHES, cjs: SLASHES };

const blank = (text: string) => /^\s*$/.test(text);

/**
 * The range of a definition with the comments at its end, which the core leaves out: it ends a definition at its last statement, or at its closing bracket, and a
 * comment typed after that was saved and then not shown (docs/38-standalone/04-the-shell.md §5). It is what is shown and what a save looks up; the core's own range
 * stays, because docs and tours are checked against it. `lines`: the file's, without their ends.
 * - On the last line: a comment behind the end, when nothing but spaces is between the two and the comment ends the line.
 * - Below, in Python and Bend, when nothing but that is left of the last line: the comment lines indented deeper than the definition, with the empty lines between.
 * - In Bend a block of comment lines that code follows directly stays with what follows: its `ID:` is written there, and the driver counts it to the next definition.
 */
export function withComments(lines: readonly string[], range: Range, file: string): Range {
  const kind = file.slice(file.lastIndexOf(".") + 1);
  if (!Object.hasOwn(COMMENTS, kind)) return range;
  let { line, character } = range.end;
  const rest = (lines[line] ?? "").slice(character);
  if (COMMENTS[kind].test(rest)) character = lines[line].length;
  else if (!blank(rest)) return range; // code follows on the line
  if (kind === "py" || kind === "bend") {
    const indent = indentOf((n) => lines[n] ?? "", range, file);
    const own = (text: string) => HASH.test(text) && leading(text).length > indent.length && text.startsWith(indent);
    for (let n = range.end.line + 1; n < lines.length; n++) {
      if (blank(lines[n])) continue;
      if (!own(lines[n])) break;
      if (kind === "bend") {
        let after = n;
        while (after < lines.length && HASH.test(lines[after])) after++;
        if (after < lines.length && !blank(lines[after])) break;
      }
      line = n;
      character = lines[n].length;
    }
  }
  return { start: range.start, end: { line, character } };
}
