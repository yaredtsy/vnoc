import * as path from "path";

import type { CodeResult, Range } from "@vnoc/shared/messages";

import { indentOf, linesOf, withComments } from "../definition.ts";
import type { Doc } from "../editor.ts";
import { WHOLE_EDIT_BYTES, isVnocFile, tooLargeToEditText, vnocFileText, wholeRange } from "../saveDraft.ts";
import { fileIn } from "./inFolder.ts";
import type { Pieces } from "./index.ts";

// The code a card shows, and the code editor of the browser.

/** The most a file may have to be shown whole. */
export const WHOLE_BYTES = 5 * 1024 * 1024;

/** What is said of a file that cannot be shown whole, by the system's word for it. */
const REFUSED: Record<string, string> = {
  ENOENT: "is not there any more.",
  EISDIR: "is a folder.",
  EFBIG: "is too large to show: it has more than 5 MB.",
};

const readOnlyOf = (doc: Doc) => (doc.readOnly === undefined ? {} : { readOnly: doc.readOnly });

export function codeCommands({ editor }: Pieces) {
  /** the files whose code a page was given, by their path below the opened folder: a write of one is told to the pages */
  const given = new Set<string>();

  /** The document of a file below the opened folder. */
  const documentIn = async (relative: string) => editor.files.open(fileIn(editor.folder, relative));

  /** A whole file, which is nothing a card shows: one sentence says why not. */
  async function wholeOf(relative: string): Promise<CodeResult> {
    try {
      const doc = await editor.files.open(fileIn(editor.folder, relative), WHOLE_BYTES);
      const text = doc.text();
      if (text.includes("\0")) throw new Error(`${relative} is not a text file.`);
      const readOnly = isVnocFile(relative) ? vnocFileText(relative) : (doc.readOnly ?? (Buffer.byteLength(text) > WHOLE_EDIT_BYTES ? tooLargeToEditText(relative) : undefined));
      return { text, range: wholeRange(text), version: doc.version, prefix: "", eol: doc.eol, dirty: doc.dirty, ...(readOnly === undefined ? {} : { readOnly }) };
    } catch (e) {
      const why = REFUSED[(e as NodeJS.ErrnoException).code ?? ""];
      throw why ? new Error(`${relative} ${why}`) : e;
    }
  }

  /**
   * A definition's text and its baseline (docs/17-edit-in-canvas.md §4, §5), from the person's document (so unsaved edits show): the range's text, the range that was read
   * (the core's, with the comments at the definition's end: `definition.ts`), the version it was read at, the
   * definition's indent (`definition.ts`), the line ending, and whether the document has unsaved changes. A card is editable only while it does not:
   * its range comes from the last save and in a dirty file it can point at the wrong lines (E5). `saveFirst` saves it first (the card's Save button). `range: null`: the whole file.
   */
  async function codeOf(relative: string, range: Range | null, saveFirst = false): Promise<CodeResult> {
    given.add(relative); // before it is read: one that is not there yet may be written
    if (range === null) return wholeOf(relative);
    const doc = await documentIn(relative);
    if (saveFirst && doc.dirty && !(await doc.save())) throw new Error(`${relative} could not be saved.`);
    const read = withComments(linesOf(doc), range, relative);
    return {
      text: doc.text(read),
      range: read,
      version: doc.version,
      prefix: indentOf((n) => doc.line(n), range, relative),
      eol: doc.eol,
      dirty: doc.dirty,
      ...readOnlyOf(doc),
    };
  }

  /**
   * These files were written (by their absolute paths), or, with none named, any file may have been. Each one whose code a page was given is said to every page,
   * which reads it again: a change inside a function moves nothing, so the index says nothing of it.
   */
  function written(files: readonly string[]): void {
    const folder = editor.folder;
    if (folder === undefined) return;
    const named = files.length === 0 ? [...given] : files.map((file) => path.relative(folder, file).split(path.sep).join("/")).filter((file) => given.has(file));
    for (const file of named) editor.pages.emit("codeChanged", { path: file });
  }

  return { codeOf, written };
}
