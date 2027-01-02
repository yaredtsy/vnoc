import * as path from "path";

import { dropsId, idsGone } from "@vnoc/shared/idLine.ts";
import { reindent } from "@vnoc/shared/indent.ts";
import type { EditDiffParams, EditSaveParams, EditSaveResult, EditStartResult, Range } from "@vnoc/shared/messages";
import { findNode } from "@vnoc/shared/tree.ts";

import { linesOf, withComments } from "../definition.ts";
import type { Doc } from "../editor.ts";
import { SAVE_ANYWAY, afterLocate, answerForAlready, docLocate, fileIdQuestion, firstStep, idQuestion, isVnocFile, outcomeAfterApply, rangeOfWritten, vnocFileText, wholeRange, withDraft } from "../saveDraft.ts";
import { fileIn } from "./inFolder.ts";
import type { Pieces } from "./index.ts";

// What Edit, Save and Show Diff on a draft do (docs/17-edit-in-canvas.md §4 to §8). The rules of Save are `saveDraft.ts`.

/** How often the rows of Save are run again on a file that changed while it was being saved. */
const AGAIN = 3;

/** Where the function of a draft is in a document's text now, or null: the core's `vnoc/locate`. A parameter of Save so that a test can pass its own. */
export type Locate = (key: string, document: { uri: string; version: number; text: string }) => Promise<Range | null>;

/** Asks whether a draft that takes an `ID:` away may be saved (§7): the draft's key, and for a whole file how many go; true is Save Anyway. A parameter of Save so that a test can answer. */
export type AskToDropId = (key: string, gone?: number) => Promise<boolean>;

export function editCommands({ editor, core, docs }: Pieces) {
  /**
   * Edit on a doc (§8): the same answer as for a function, with the whole file as the range and no prefix. A doc with unsaved changes in a tab is refused (E5), or saved first.
   * There is no range to refresh after the save, so "Save and Edit" answers the draft's start at once. The path is the doc file's own (`DocInfo.path`), checked by `Docs`.
   */
  async function editStartDocOf(file: string, saveFirst: boolean): Promise<EditStartResult> {
    const doc = await editor.files.open(docs.resolve(file));
    if (doc.dirty) {
      if (!saveFirst) return { dirty: true };
      if (!(await doc.save())) throw new Error(`${path.basename(file)} could not be saved.`);
    }
    if (doc.readOnly !== undefined) return { readOnly: doc.readOnly };
    const text = doc.text();
    return { text, version: doc.version, prefix: "", eol: doc.eol, range: wholeRange(text) };
  }

  /**
   * The document a draft is of, and its file: a function's file below the opened folder, or, for a doc (§8), the doc's file. A file that is not there (deleted or renamed
   * since the draft started) is `null`: gone, as a function the core cannot find (§7). Every other failure (no permission, the disk, a path that is outside the opened
   * folder or is not a V-NOC doc) is an error, and the draft stays as it was.
   */
  async function draftDocument(p: { kind?: "doc" | "file"; path: string }): Promise<{ file: string; doc: Doc } | null> {
    // the code editor shows V-NOC's own files as read only, and none is written by this way whatever a page says
    if (p.kind === "file" && isVnocFile(p.path)) throw new Error(vnocFileText(p.path));
    const file = p.kind === "doc" ? docs.resolve(p.path) : fileIn(editor.folder, p.path);
    if (await editor.files.missing(file)) return null;
    return { file, doc: await editor.files.open(file) };
  }

  /**
   * Save on a draft (docs/17-edit-in-canvas.md §6, E4). A write carries no version and lands at any range, so the check is here, in three steps whose rules are
   * `saveDraft.ts`. The version and the text under the range against the draft's; if the version moved on, the core says where the function is now (`locate`, a
   * parameter so a test can pass one that edits the document before it answers) and the version is read again after it answers. **No `await` between the last
   * read and the call to `replace`**: any await lets the document move on, and nothing after it would notice. A draft that was written already answers `saved`,
   * and writes nothing. The file is saved only if it was not dirty before: unsaved work of the user's own in a tab is never saved for them.
   *
   * A whole file (`kind: "file"`, and a doc) is where it was only while nothing in it changed: there is no part of it to look for.
   *
   * §7: a draft that takes the function's `ID:` away asks first (`ask`, a parameter so a test can answer), in the row that writes and in no other. The question is an
   * await before the write, so the document may have changed while it was open: after Save Anyway the rows run again from the top, reading the version again, and the
   * second pass does not ask again. Cancel answers `{ cancelled: true }` and writes nothing.
   *
   * A document that was read from a disk says what the file held then, and no more (an editor's own is always as it is now). So when the rows did not write, and the
   * file holds something else by then, they run again on what it holds, at most {@link AGAIN} times; after that it is a conflict.
   */
  async function editSaveOf(p: EditSaveParams, locate?: Locate, ask: AskToDropId = askToDropId): Promise<EditSaveResult> {
    // §8: a doc is all of one file, as a whole file is, so the core has nothing to look for (the whole document is where it is). A doc has no ID line to take away
    const where: Locate = locate ?? (p.kind === undefined ? locateInCore : docLocate);
    const written = reindent(p.text, p.base, p.prefix, p.eol);
    // of a whole file every ID that goes is counted; one of a language no driver reads has none
    const gone = p.kind === "file" && (!core.tree || findNode(core.tree, p.path)) ? idsGone(p.base, written) : 0;
    const takesId = p.kind === undefined ? dropsId(p.base, written) : gone > 0;
    let asked = false;
    for (let again = 0; ; ) {
      const held = await draftDocument(p);
      if (held === null) return { gone: true };
      const { file, doc } = held;
      // from here to the first `await` (the core's answer, or the question) or to `replace`: synchronous
      let at = p.range;
      const step = firstStep({ draftVersion: p.version, version: doc.version, current: doc.text(p.range), base: p.base, written });
      let row: "write" | "already" | "conflict" | "gone";
      if (step !== "locate") row = step;
      else {
        const sent = doc.version;
        const found = await where(p.key, { uri: doc.uri, version: sent, text: doc.text() });
        if (await editor.files.missing(file)) return { gone: true }; // it went while the core was looking, and an editor that still holds it would make it again
        if (found) at = rangeOfDraft(doc, found, p);
        row = afterLocate({ found: found !== null, sentVersion: sent, version: doc.version, current: found ? doc.text(at) : "", base: p.base, written });
      }
      if (row === "write") {
        if (takesId && !asked) {
          if (!(await ask(p.key, gone || undefined))) return { cancelled: true };
          asked = true;
          continue; // the document may have moved while the question was open: choose the row again
        }
        const wasDirty = doc.dirty;
        if (await doc.replace(at, written)) {
          const version = doc.version; // of the text with this in it: what saving runs after it (a formatter) is a change like another
          const outcome = outcomeAfterApply(true, !wasDirty && (await doc.save()));
          return outcome === "saved" ? { saved: true, version, range: rangeOfWritten(at.start, written) } : { written: true };
        }
      }
      if (again < AGAIN && (await draftDocument(p))?.doc.version !== doc.version) {
        again++;
        continue;
      }
      if (row === "gone") return { gone: true };
      if (row === "already") return answerForAlready(doc.dirty) === "saved" ? { saved: true, version: doc.version, range: rangeOfWritten(at.start, written) } : { written: true };
      return { conflict: true };
    }
  }

  /**
   * Where the core found a draft's definition, as the draft was read: with the comments at its end (`definition.ts`). A draft that an older version kept was read
   * without them, and holds the core's own range. A doc is all of its file.
   */
  function rangeOfDraft(doc: Doc, found: Range, p: { kind?: "doc" | "file"; path: string; base: string }): Range {
    if (p.kind !== undefined) return found;
    const read = withComments(linesOf(doc), found, p.path);
    return doc.text(read) !== p.base && doc.text(found) === p.base ? found : read;
  }

  /** The question of §7: Save Anyway, or Cancel (each side adds it). Dismissing it is Cancel. */
  async function askToDropId(key: string, gone?: number): Promise<boolean> {
    const words = gone === undefined ? idQuestion(key, core.tree ? findNode(core.tree, key)?.name : undefined) : fileIdQuestion(key, gone);
    return (await editor.dialogs.confirm(words, [SAVE_ANYWAY], undefined, true)) === SAVE_ANYWAY;
  }

  /** Where the core finds the function in this text, or null. */
  async function locateInCore(key: string, document: { uri: string; version: number; text: string }): Promise<Range | null> {
    const found = await core.request<{ range: Range } | null>("vnoc/locate", { key, document });
    return found?.range ?? null;
  }

  /**
   * Show Diff on a conflict: the file, and beside it the file with the draft in the function's place (where the core finds it now, else where the draft started).
   * The text with the draft is in memory: nothing is written.
   */
  async function editDiffOf(p: EditDiffParams): Promise<void> {
    const held = await draftDocument(p);
    if (held === null) return void editor.dialogs.say("warn", `${path.basename(p.path)} is not there any more.`);
    const { file, doc } = held;
    const found = p.kind !== undefined ? wholeRange(doc.text()) : await locateInCore(p.key, { uri: doc.uri, version: doc.version, text: doc.text() }).catch(() => null);
    const range = found ? rangeOfDraft(doc, found, p) : p.range;
    const upTo = (end: Range["end"]) => doc.text({ start: { line: 0, character: 0 }, end }).length;
    const text = withDraft(doc.text(), upTo(range.start), upTo(range.end), reindent(p.text, p.base, p.prefix, p.eol));
    const name = p.kind !== undefined ? path.basename(p.path) : p.key.slice(p.key.indexOf("::") + 2);
    await editor.show.diff({ title: `${name}: your draft ↔ ${path.basename(p.path)}`, text }, file);
  }

  return { editStartDocOf, editSaveOf, editDiffOf };
}
