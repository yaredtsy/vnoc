// The code editor's Monaco: the same as a card's (`node-card/monaco.ts`), with the parts of it that reading needs, and what each language calls a comment and a
// bracket. The parts are taken one by one: none of them is in a card's bundle (docs/38-standalone/04-the-shell.md §5).

import "monaco-editor/editor/contrib/bracketMatching/browser/bracketMatching.js";
import "monaco-editor/editor/contrib/find/browser/findController.js";
import "monaco-editor/editor/contrib/folding/browser/folding.js";
import "monaco-editor/editor/contrib/wordHighlighter/browser/wordHighlighter.js";

import type * as Monaco from "monaco-editor/editor/editor.api.js";
import { conf as python } from "monaco-editor/languages/definitions/python/python.js";
import { conf as javascript } from "monaco-editor/languages/definitions/javascript/javascript.js";
import { conf as rust } from "monaco-editor/languages/definitions/rust/rust.js";
import { conf as typescript } from "monaco-editor/languages/definitions/typescript/typescript.js";

import { loadMonaco } from "../node-card/monaco.ts";

const PAIRS: [string, string][] = [
  ["(", ")"],
  ["[", "]"],
  ["{", "}"],
];

/** Bend has none of Monaco's: `#` to the end of a line is a comment, and blocks are by indentation, as in Python. */
const bend: Monaco.languages.LanguageConfiguration = {
  comments: { lineComment: "#" },
  brackets: PAIRS,
  folding: { offSide: true },
};

const CONF: Record<string, Monaco.languages.LanguageConfiguration> = { python, rust, typescript, tsx: typescript, javascript, jsx: javascript, bend };

let ready: Promise<typeof Monaco> | null = null;

export function loadCodeMonaco(): Promise<typeof Monaco> {
  return (ready ??= loadMonaco().then((monaco) => {
    for (const [id, conf] of Object.entries(CONF)) monaco.languages.setLanguageConfiguration(id, conf);
    return monaco;
  }));
}
