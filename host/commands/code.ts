import type { CodeResult, Range } from "@vnoc/shared/messages";

import { fileIn } from "./inFolder.ts";
import type { Pieces } from "./index.ts";

// The code a card shows.

export function codeCommands({ editor }: Pieces) {
  /** The document of a file below the opened folder. */
  const documentIn = async (relative: string) => editor.files.open(fileIn(editor.folder, relative));

  /**
   * A definition's text and its baseline (docs/17-edit-in-canvas.md §4, §5), from the person's document (so unsaved edits show): the range's text, the version it was read at, the first
   * line's text before the range (the `def`'s own indentation, as written), the line ending, and whether the document has unsaved changes. A card is editable only while it does not:
   * its range comes from the last save and in a dirty file it can point at the wrong lines (E5). `saveFirst` saves it first (the card's Save button).
   */
  async function codeOf(relative: string, range: Range, saveFirst = false): Promise<CodeResult> {
    const doc = await documentIn(relative);
    if (saveFirst && doc.dirty && !(await doc.save())) throw new Error(`${relative} could not be saved.`);
    return {
      text: doc.text(range),
      version: doc.version,
      prefix: doc.line(range.start.line).slice(0, range.start.character),
      eol: doc.eol,
      dirty: doc.dirty,
    };
  }

  return { codeOf };
}
