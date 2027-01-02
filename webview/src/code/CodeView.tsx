// The editor of the page: one Monaco, with one model for each node that was shown and where its reader was in it. The last 20 are kept, so going to another
// node and back keeps the cursor, the scroll, the folds and the undo; a node with a draft is never let go.
//
// **What a model holds and what its next key starts a draft from are set together** (the baseline, `state/drafts.ts`), in one step with nothing between, so a key
// is never measured against another text than the one it was typed into. **A draft in the store wins over what was read**: a text from the disk is not put into
// a model whose node has one, also when the key came between the read and the drawing. Nor is a text put in that was drawn before a draft began or ended
// (`textToPut`).
//
// **A text that comes back is shown where it was read.** A file is read again by the lines the tree has, and the tree can be older than the file: a function that
// was taken out is then read as whatever stands at its lines now, until the tree says that it is gone. So where the reader was in a text that the disk replaced is
// remembered, and they are put there when that text is back. Once they move, none of it counts.

import { useEffect, useRef, useState } from "react";
import type * as Monaco from "monaco-editor/editor/editor.api.js";

import type { Range } from "@vnoc/shared/messages.ts";

import { post } from "../host.ts";
import { lineNumbersFrom, lookOf } from "../node-card/monaco.ts";
import type { Baseline } from "../state/draftRules.ts";
import { setBaseline, useDrafts } from "../state/drafts.ts";
import { draftStamp, forgetUndo, renamed, typeCode } from "./edit.ts";
import { textToPut } from "./editRules.ts";
import { loadCodeMonaco } from "./monaco.ts";
import { type Shown, editsBetween, inText } from "./place.ts";
import { modelOf } from "./tabs.ts";
import { closed } from "./tabStore.ts";

const KEPT = 20;
/** how many replaced texts of one model are remembered: a file can be read several times before the tree says what became of it */
const PLACES = 4;

/** What is on the screen. */
export interface Text {
  /** which model: a node's id, or a file's path */
  model: string;
  /** what a draft of it is held by: the node's key, or the file's path */
  key: string;
  language: string;
  /** with `\n`: the draft's, or what was read. null: nothing to put in, the model stays as it is (it is being read) */
  text: string | null;
  /** what a first key starts a draft from, when `text` is what was read; null: it takes none (it is read only) */
  base: Baseline | null;
  /** the file line of its first line, from 1 */
  firstLine: number;
  /** where its lines are in the file, for a place */
  shown: Shown;
  node: string | null;
  path: string;
  /** where to look, once for each `n`; `asked`: a line that was typed, gone to even where the text begins */
  place: { range: Range; n: number; asked: boolean } | null;
}

/** What a render made of it: `stamp` is what the key's drafts had then (`draftStamp`), as an effect can run after they changed. */
export type Drawn = Text & { stamp: number };

interface Held {
  key: string;
  model: Monaco.editor.ITextModel;
  view: Monaco.editor.ICodeEditorViewState | null;
  /** by a text that the disk replaced, where the reader was in it; the oldest first */
  places: Map<string, Monaco.editor.ICodeEditorViewState>;
}

/** The text that changed goes in as edits, and the line at the top stays the line at the top. */
function update(editor: Monaco.editor.IStandaloneCodeEditor, text: string): void {
  const model = editor.getModel()!;
  const edits = editsBetween(model.getValue(), text);
  if (edits.length === 0) return;
  const top = editor.getScrollTop() > 0 ? editor.getVisibleRanges()[0]?.startLineNumber : undefined;
  const above = top === undefined ? 0 : editor.getScrollTop() - editor.getTopForLineNumber(top);
  // a mark that moves with its line
  const mark = top === undefined ? [] : model.deltaDecorations([], [{ range: { startLineNumber: top, startColumn: 1, endLineNumber: top, endColumn: 1 }, options: {} }]);
  model.pushStackElement();
  model.pushEditOperations([], edits, () => null);
  model.pushStackElement();
  const moved = mark.length > 0 ? model.getDecorationRange(mark[0])?.startLineNumber : undefined;
  model.deltaDecorations(mark, []);
  if (moved !== undefined) editor.setScrollTop(editor.getTopForLineNumber(moved) + above);
}

/**
 * `update` with what was read (`set`: as a new value, which forgets the undo): the place in the text that goes is remembered, and one that was remembered for the
 * text that comes is gone back to.
 */
function reread(editor: Monaco.editor.IStandaloneCodeEditor, { places }: Held, text: string, set: boolean): void {
  const was = editor.getValue();
  if (was === text && !set) return;
  const view = editor.saveViewState();
  if (set) editor.getModel()!.setValue(text);
  else update(editor, text);
  const back = places.get(text);
  places.delete(text);
  if (back) editor.restoreViewState(back);
  if (!view) return;
  places.delete(was);
  places.set(was, view);
  if (places.size > PLACES) places.delete(places.keys().next().value!);
}

/** A place that is not empty is selected and in the middle; an empty one takes the cursor, but where the text begins: the second of one click changes nothing. */
function goTo(editor: Monaco.editor.IStandaloneCodeEditor, shown: Shown, { range, asked }: NonNullable<Text["place"]>): void {
  const model = editor.getModel()!;
  const start = model.validatePosition(inText(shown, range.start));
  const end = model.validatePosition(inText(shown, range.end));
  if (start.lineNumber !== end.lineNumber || start.column !== end.column) {
    editor.setSelection({ startLineNumber: start.lineNumber, startColumn: start.column, endLineNumber: end.lineNumber, endColumn: end.column });
    editor.revealRangeInCenter(editor.getSelection()!);
  } else if (asked || start.lineNumber > 1 || start.column > 1) {
    editor.setPosition(start);
    editor.revealPositionInCenterIfOutsideViewport(start);
  }
}

export function CodeView({ shown, writable, onEditor }: { shown: Drawn | null; writable: boolean; onEditor: (editor: Monaco.editor.IStandaloneCodeEditor | null) => void }) {
  const host = useRef<HTMLDivElement>(null);
  const [made, setMade] = useState<{ monaco: typeof Monaco; editor: Monaco.editor.IStandaloneCodeEditor } | null>(null);
  const models = useRef(new Map<string, Held>());
  const drawn = useRef<string | null>(null);
  const gone = useRef<number>(0);
  /** what the cursor's line is counted from */
  const now = useRef<Text | null>(null);
  /** the change of the model is the page's own, not a key */
  const ours = useRef(false);

  const say = (editor: Monaco.editor.IStandaloneCodeEditor) => {
    const text = now.current;
    if (text) post({ type: "codeDrawn", node: text.node, path: text.path, firstLine: text.firstLine, line: text.firstLine + (editor.getPosition()?.lineNumber ?? 1) - 1 });
  };

  useEffect(() => {
    let editor: Monaco.editor.IStandaloneCodeEditor | undefined;
    let disposed = false;
    const kept = models.current;
    const move = (from: string, to: string) => {
      const held = kept.get(from);
      if (!held || kept.has(to)) return;
      kept.delete(from);
      kept.set(to, { ...held, key: to });
      if (drawn.current === from) drawn.current = to;
    };
    renamed.add(move);
    // its tab is closed: the model goes, with its undo
    const drop = (key: string) => {
      const id = modelOf(key);
      const held = kept.get(id);
      if (!held) return;
      if (drawn.current === id) {
        ours.current = true;
        editor?.setModel(null);
        ours.current = false;
        drawn.current = null;
        now.current = null;
      }
      held.model.dispose();
      kept.delete(id);
    };
    closed.add(drop);
    void loadCodeMonaco().then((monaco) => {
      if (disposed) return;
      editor = monaco.editor.create(host.current!, {
        ...lookOf(1),
        model: null,
        readOnly: true,
        // VS Code's size, and its line
        fontSize: 13,
        lineHeight: 19,
        folding: true,
        showFoldingControls: "mouseover",
        glyphMargin: false,
        renderLineHighlight: "all",
        guides: { indentation: true },
        matchBrackets: "always",
        occurrencesHighlight: "singleFile",
        // the browser's own menu, for Copy
        contextmenu: false,
        fixedOverflowWidgets: true,
        find: { addExtraSpaceOnTop: false },
        scrollbar: { verticalScrollbarSize: 12, horizontalScrollbarSize: 12 },
      });
      // the reader has moved, by the keys, the mouse or *Go to Line*: where they were in a text that was replaced counts no more
      const moved = () => {
        if (drawn.current !== null && !ours.current) models.current.get(drawn.current)?.places.clear();
      };
      editor.onDidChangeCursorPosition(() => {
        moved();
        say(editor!);
      });
      // scrolled with the wheel or the scroll bar, which moves no cursor
      for (const event of ["wheel", "pointerdown"]) host.current!.addEventListener(event, moved, { capture: true, passive: true });
      // a key, a paste, an undo. The model's own key: the page may be on its way to another node
      editor.onDidChangeModelContent(() => {
        const key = drawn.current === null ? undefined : models.current.get(drawn.current)?.key;
        if (key !== undefined && !ours.current) typeCode(key, editor!.getValue());
      });
      setMade({ monaco, editor });
      onEditor(editor);
    });
    return () => {
      disposed = true;
      renamed.delete(move);
      closed.delete(drop);
      onEditor(null);
      editor?.dispose();
      kept.forEach((held) => held.model.dispose());
      kept.clear();
    };
  }, []);

  useEffect(() => {
    now.current = null; // the moves of the cursor while the model changes, and under a sentence, are not a reader's
    if (!made) return;
    const { monaco, editor } = made;
    const kept = models.current;
    const takes = (yes: boolean) => editor.updateOptions({ readOnly: !yes, domReadOnly: !yes });
    if (!shown) return takes(false); // a sentence covers the editor, which must not be typed into unseen
    const { drafts } = useDrafts.getState(); // as they are now: a key may have come since this was rendered
    const draft = drafts[shown.key];
    const text = textToPut(draft, shown, draftStamp(shown.key));
    let held = kept.get(shown.model);
    // another node, and nothing to show of it yet: what is there stays, and takes nothing
    if (!held && text === null) return takes(false);

    ours.current = true;
    if (drawn.current !== shown.model) {
      const before = drawn.current === null ? undefined : kept.get(drawn.current);
      if (before) before.view = editor.saveViewState();
      if (!held) {
        held = { key: shown.key, model: monaco.editor.createModel(text!, shown.language), view: null, places: new Map() };
        held.model.setEOL(monaco.editor.EndOfLineSequence.LF);
      }
      // the one used last is last
      kept.delete(shown.model);
      kept.set(shown.model, held);
      editor.setModel(held.model);
      if (held.view) editor.restoreViewState(held.view);
      drawn.current = shown.model;
      for (const [id, old] of kept) {
        if (kept.size <= KEPT) break;
        if (drafts[old.key]) continue;
        old.model.dispose();
        kept.delete(id);
      }
    }
    held!.key = shown.key;
    editor.updateOptions({ lineNumbers: lineNumbersFrom(shown.firstLine) });
    if (draft) {
      // typed here, the model has it; else it came from the host's copy, or the page was loaded again
      if (editor.getValue() !== draft.text) update(editor, draft.text);
    } else if (text !== null) {
      const undo = forgetUndo.get(shown.key);
      forgetUndo.delete(shown.key);
      reread(editor, held!, text, undo !== undefined && undo !== text);
      setBaseline(shown.key, shown.base);
    }
    ours.current = false;
    takes(writable);
    if (shown.place && shown.place.n !== gone.current) {
      gone.current = shown.place.n;
      held!.places.clear(); // asked to look elsewhere
      goTo(editor, shown.shown, shown.place);
    }
    now.current = shown;
    say(editor);
  }, [made, shown, writable]);

  return <div ref={host} className="editor" />;
}
