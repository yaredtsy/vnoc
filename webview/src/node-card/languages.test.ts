import assert from "node:assert/strict";
import { test } from "node:test";

import { languageOf } from "./languages.ts";

test("Bend code is coloured with Bend's grammar (Python's without its error marks), whatever the case of the extension", () => {
  assert.equal(languageOf("demos/app_win_is_bug_2d/PROOF.bend"), "bend");
  assert.equal(languageOf("main.BEND"), "bend");
});

test("the other languages keep their grammar; an unknown extension is plain text", () => {
  assert.equal(languageOf("httpx/_client.py"), "python");
  assert.equal(languageOf("src/lib.rs"), "rust");
  assert.equal(languageOf("README.md"), "markdown");
  assert.equal(languageOf("flow.html"), "html");
  assert.equal(languageOf("Makefile"), "plaintext");
  assert.equal(languageOf("a.hvm"), "plaintext");
});

test("every extension the TypeScript driver claims is coloured: .mts and .cts as TypeScript, the module variants of .js as JavaScript", () => {
  const expected: Record<string, string> = {
    ts: "typescript", mts: "typescript", cts: "typescript", tsx: "tsx",
    js: "javascript", mjs: "javascript", cjs: "javascript", jsx: "jsx",
  };
  for (const [ext, language] of Object.entries(expected)) assert.equal(languageOf(`src/a.${ext}`), language, ext);
  assert.equal(languageOf("types/index.d.ts"), "typescript");
});
