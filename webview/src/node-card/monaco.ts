// Monaco with Shiki for the colours. Monaco's own Monarch tokenizers are dropped: Shiki (the TextMate grammars VS Code itself uses)
// tokenizes, and `shikiToMonaco` hands the result to Monaco. Loaded once, on the first card that opens its code.
//
// Webview limits (the CSP in extension.ts): no wasm, so Shiki runs on its JavaScript regex engine; no `worker-src`, so Monaco has no
// language workers and falls back to the main thread (fine: read-only slices, and Shiki does the tokenizing, not a worker).

import * as monaco from "monaco-editor/editor/editor.api.js";
import type * as Monaco from "monaco-editor/editor/editor.api.js";
import { shikiToMonaco } from "@shikijs/monaco";
import { currentTheme, languageOf, loadHighlighter } from "../lib/highlighter.ts";

// the language table, the theme names and the highlighter itself are `lib/highlighter.ts`: the tour's stage uses them without Monaco
export { currentTheme, languageOf };

/** The file's line numbers beside a part of it whose first line is `firstLine`. */
export const lineNumbersFrom = (firstLine: number) => (n: number) => String(n + firstLine - 1);

/** What a card's code and the code editor of the browser have in common: the theme, the line numbers of the file, and how an editor behaves in a page of ours. */
export function lookOf(firstLine: number) {
  return {
    // Monaco's own hidden textarea, not its EditContext (a div): VS Code's webview takes ⌘X and ⌘V, and sends them back to the page to run on the focused
    // element, where a textarea cuts and pastes and the EditContext div did nothing (⌘C only reads the selection, so it worked)
    editContext: false,
    theme: currentTheme(), // Shiki builds its colour map when an editor is created with a theme; without it everything is one colour
    automaticLayout: true, // the editor follows its container: a card is resized by the canvas
    minimap: { enabled: false },
    scrollBeyondLastLine: false,
    lineNumbers: lineNumbersFrom(firstLine), // lines of the file, not of the slice
    lineNumbersMinChars: 4,
    fontFamily: getComputedStyle(document.body).getPropertyValue("--editor-font") || "monospace",
  } satisfies Monaco.editor.IStandaloneEditorConstructionOptions;
}

let ready: Promise<typeof monaco> | null = null;

export function loadMonaco(): Promise<typeof monaco> {
  return (ready ??= (async () => {
    const highlighter = await loadHighlighter();
    // `shikiToMonaco` only tokenizes languages Monaco already knows, and the bare editor API registers none
    for (const id of highlighter.getLoadedLanguages()) monaco.languages.register({ id });
    shikiToMonaco(highlighter, monaco);
    // the user switches VS Code's theme while the canvas is open: follow it (the theme is global to all Monaco editors)
    new MutationObserver(() => monaco.editor.setTheme(currentTheme())).observe(document.body, { attributes: true, attributeFilter: ["class"] });
    return monaco;
  })());
}
