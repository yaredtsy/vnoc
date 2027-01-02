import { shortName } from "@vnoc/shared/qualname.ts";

// What Save does with a draft (docs/17-edit-in-canvas.md §6). Pure, so the tables are tested; `commands/edit.ts` (`editSaveOf`) only reads the document, asks the core
// where the function is, and writes. Three questions are asked, in this order, and each is a function here.

/** What the host knows when a draft's Save arrives, before it asks the core anything. */
export interface FirstFacts {
  /** the document's version when the draft started */
  draftVersion: number;
  /** the document's version now */
  version: number;
  /** the text at the draft's own range now */
  current: string;
  /** the range's text when the draft started */
  base: string;
  /** what Save would write: the draft re-indented (`reindent`) */
  written: string;
}

/**
 * Row one of §6, and the way to the others.
 * - `write`: the version is the draft's and the range still holds `base`: write at the draft's own range.
 * - `already`: the version is the draft's and the range holds what Save would write: it was saved already (a second Save, or a Save the page lost with a reload).
 * - `conflict`: the version is the draft's and the range holds something else: never write over it.
 * - `locate`: the version moved on. An edit elsewhere may have moved the function, or changed it: the core says where it is now (`vnoc/locate`).
 */
export function firstStep(f: FirstFacts): "write" | "already" | "conflict" | "locate" {
  if (f.version !== f.draftVersion) return "locate";
  if (f.current === f.base) return "write";
  return f.current === f.written ? "already" : "conflict";
}

export interface LocatedFacts {
  /** the core found the function in the text it was given */
  found: boolean;
  /** the version of the text the core was given */
  sentVersion: number;
  /** the document's version now, read after the core answered */
  version: number;
  /** the text at the range the core gave, read now (`""` when it found nothing) */
  current: string;
  base: string;
  written: string;
}

/**
 * Rows two and three of §6, after `vnoc/locate` answered.
 * - `gone`: the text has no such function.
 * - `conflict`: the document changed while the core was looking (the answer is about text that is not there any more), or the function at the new place is not
 *   the one the draft started from.
 * - `write`: the function is where the core says, and holds `base`: write at the new range.
 * - `already`: the function at the new place holds what Save would write.
 */
export function afterLocate(f: LocatedFacts): "gone" | "conflict" | "write" | "already" {
  if (!f.found) return "gone";
  if (f.version !== f.sentVersion) return "conflict";
  if (f.current === f.base) return "write";
  return f.current === f.written ? "already" : "conflict";
}

/** "Already saved" writes nothing: it answers `saved`, or `written` when the document has unsaved changes (the text is in the buffer, not on disk). */
export const answerForAlready = (documentIsDirty: boolean): "saved" | "written" => (documentIsDirty ? "written" : "saved");

/**
 * The answer after `applyEdit`: it refused, a conflict (nothing was written); it applied and the document was saved, `saved`; it applied and the document was
 * not saved (it was dirty before, E4: the unsaved work of the user's own is never saved for them, or the save failed), `written`: in the buffer, not on disk.
 */
export function outcomeAfterApply(applied: boolean, saved: boolean): "saved" | "written" | "conflict" {
  if (!applied) return "conflict";
  return saved ? "saved" : "written";
}

/** The text of a file with the draft in place of `[from, to)`: what "Show Diff" puts beside the file. */
export function withDraft(file: string, from: number, to: number, written: string): string {
  return file.slice(0, from) + written + file.slice(to);
}

/**
 * The name the question uses (§7): the node's own name, as the core's outline gives it (`Nat.double` stays `Nat.double`, a Python method `C.f` is `f`), when the caller
 * has the node. A key alone falls back to the short name of its qualname: `path::Outer.inner` → `inner`, `path::<S as a::T>::m` → `m`; a file or a folder: the last part of its path, `path::f#2` → `f` (the card's name). A class that holds methods
 * is asked about by its own name even when it is a method's ID that goes: the text does not say whose it was.
 */
export function nodeName(key: string, name?: string): string {
  if (name) return name;
  if (!key.includes("::")) return key.split("/").pop() || key; // a file or a folder: its own name
  const qualname = key.slice(key.indexOf("::") + 2);
  return shortName(qualname) || qualname;
}

/** A whole file that is larger is read and not edited: its draft would be the whole of it, kept and sent at every key. */
export const WHOLE_EDIT_BYTES = 500 * 1024;

const nameOf = (relative: string) => relative.slice(relative.lastIndexOf("/") + 1);

/** Whether a file, by its path below the opened folder, is one of V-NOC's own: a doc is edited on the docs page, and the rest is the core's. */
export const isVnocFile = (relative: string): boolean => relative.split("/").includes(".vnoc");

export const vnocFileText = (relative: string): string => `${nameOf(relative)} is one of V-NOC's own files, so it can be read here and not edited. A doc is edited on the docs page.`;

export const tooLargeToEditText = (relative: string): string => `${nameOf(relative)} has more than 500 KB, so it can be read here and not edited.`;

/** The question of §7 for a whole file: every ID that goes is counted, and it is asked once. */
export const fileIdQuestion = (relative: string, gone: number): string =>
  gone === 1 ? `This removes an ID from ${nameOf(relative)}: its docs will be Missing.` : `This removes ${gone} IDs from ${nameOf(relative)}: their docs will be Missing.`;

/** The modal's text, and the button that goes on (Cancel is VS Code's own). */
export const idQuestion = (key: string, name?: string): string => `This removes ${nodeName(key, name)}'s ID: its docs will be Missing.`;
export const SAVE_ANYWAY = "Save Anyway";

/** The end of a text as a position, lines counted the way VS Code counts them: a line ends at `\r\n`, `\n` or a lone `\r`. */
export function endOf(text: string): { line: number; character: number } {
  let line = 0;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    if (text[i] === "\n" || (text[i] === "\r" && text[i + 1] !== "\n")) {
      line++;
      start = i + 1;
    }
  }
  return { line, character: text.length - start };
}

/** Where `written` is once it is put at `start`. */
export function rangeOfWritten(start: { line: number; character: number }, written: string): { start: { line: number; character: number }; end: { line: number; character: number } } {
  const end = endOf(written);
  return { start, end: { line: start.line + end.line, character: end.line === 0 ? start.character + end.character : end.character } };
}

/** The whole text as a range: a doc's draft is of the whole file (§8). */
export const wholeRange = (text: string): { start: { line: number; character: number }; end: { line: number; character: number } } => ({ start: { line: 0, character: 0 }, end: endOf(text) });

/**
 * `locate` for a doc (§8): there is one thing in a Markdown file, all of it, so wherever the file has moved to the function is the whole document it is now. The rows of §6 do the
 * rest: the version moved and the text still equals `base` is a write at the whole range; any other text is a conflict, and a text that already holds what Save would write is "already saved".
 */
export const docLocate = async (_key: string, document: { text: string }) => wholeRange(document.text);
