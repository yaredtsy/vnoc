import type { Range } from "@vnoc/shared/messages";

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
