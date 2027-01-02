// *Show Diff* in the browser: the page of a dialog over the window (`ide/shell`). Left the file with the draft in its place, right the file as it is, both only to be
// read; nothing here writes a file. In VS Code there is no such page: its own diff editor is there.

import { useEffect, useRef } from "react";
import type * as Monaco from "monaco-editor/editor/editor.api.js";

import type { Events } from "@vnoc/shared/messages.ts";

import { on, post } from "../host.ts";
import { languageOf } from "../node-card/languages.ts";
import { loadMonaco, lookOf } from "../node-card/monaco.ts";

// **The difference is worked out in the page, not in a worker.** The page's policy allows none, and Monaco waits for ever for one the browser refused, so no line
// would be marked. A `getWorker` that fails at once makes it do the work itself.
const noWorker = () => {
  throw new Error("this page has no worker: the difference is worked out in it");
};

export function DiffApp() {
  const place = useRef<HTMLDivElement>(null);

  useEffect(() => {
    (globalThis as { MonacoEnvironment?: Monaco.Environment }).MonacoEnvironment = { getWorker: noWorker };
    let editor: Monaco.editor.IStandaloneDiffEditor | null = null;
    let live = true;
    /** what was asked for last: it may come before Monaco is loaded */
    let wanted: Events["showDiff"] | null = null;
    let monaco: typeof Monaco | null = null;

    const draw = () => {
      if (!live || !monaco || !wanted) return;
      editor ??= monaco.editor.createDiffEditor(place.current!, {
        ...lookOf(1),
        readOnly: true,
        originalEditable: false,
        // the two are beside each other however narrow the dialog is: which is which is said by the side
        useInlineViewWhenSpaceIsLimited: false,
        renderOverviewRuler: false,
        contextmenu: false,
      });
      const before = editor.getModel();
      const language = languageOf(wanted.path);
      editor.setModel({ original: monaco.editor.createModel(wanted.left, language), modified: monaco.editor.createModel(wanted.right, language) });
      before?.original.dispose();
      before?.modified.dispose();
      editor.getOriginalEditor().updateOptions({ ariaLabel: "Your draft" });
      editor.getModifiedEditor().updateOptions({ ariaLabel: "The file" });
      // the first difference is in view
      const shown = editor;
      const done = shown.onDidUpdateDiff(() => {
        done.dispose();
        const [first] = shown.getLineChanges() ?? [];
        if (first) shown.getModifiedEditor().revealLineInCenter(Math.max(1, first.modifiedStartLineNumber));
      });
      if (document.hasFocus()) shown.getModifiedEditor().focus();
    };

    const off = on("showDiff", (texts) => {
      wanted = texts;
      draw();
    });
    void loadMonaco().then((loaded) => {
      monaco = loaded;
      draw();
    });
    post({ type: "diffReady" });

    // `Escape` closes the dialog, unless the find box is open: then it closes that. Heard before the editor, which takes the key for itself either way
    const keys = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || place.current?.querySelector(".find-widget.visible")) return;
      e.preventDefault();
      e.stopPropagation();
      post({ type: "close" });
    };
    // a frame that is given the keyboard gives it to the code
    const focus = () => editor?.getModifiedEditor().focus();
    window.addEventListener("keydown", keys, true);
    window.addEventListener("focus", focus);
    return () => {
      live = false;
      off();
      window.removeEventListener("keydown", keys, true);
      window.removeEventListener("focus", focus);
      editor?.dispose();
    };
  }, []);

  return <div ref={place} className="diff-page" />;
}
