import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";
import type { TestContext } from "node:test";

import { dedent } from "@vnoc/shared/indent.ts";
import type { Range } from "@vnoc/shared/messages";

import { indentOf } from "./definition.ts";
import { ROOT, open } from "./pretend.ts";

// A definition that does not start its line, and one that starts at a comment: what a card shows of it and what a save writes, byte for byte. The ranges are
// the ones the TypeScript and Bend drivers give for these texts.

const range = (line: number, character: number, endLine: number, endCharacter: number): Range => ({ start: { line, character }, end: { line: endLine, character: endCharacter } });

/** What is typed in the card, and what of the file it changes. */
type Edit = { typed: [string, string]; file: [string, string] };

const samples: { name: string; file: string; content: string; range: Range; indent: string; shown: string; added: Edit; changed: Edit; removed: Edit }[] = [
  {
    name: "return function inner() {",
    file: "a.ts",
    content: "export function outer() {\n  return function inner() {\n    typed();\n    more();\n  };\n}\n",
    range: range(1, 9, 4, 3),
    indent: "  ",
    shown: "function inner() {\n  typed();\n  more();\n}",
    added: { typed: ["  typed();\n", "  typed();\n  added();\n"], file: ["    typed();\n", "    typed();\n    added();\n"] },
    changed: { typed: ["typed();", "typed(1);"], file: ["typed();", "typed(1);"] },
    removed: { typed: ["  more();\n", ""], file: ["    more();\n", ""] },
  },
  {
    name: "const a = 1, m = () => {",
    file: "b.ts",
    content: "export function outer() {\n  const a = 1, m = () => {\n    typed();\n    more();\n  };\n  return [a, m];\n}\n",
    range: range(1, 15, 4, 3),
    indent: "  ",
    shown: "m = () => {\n  typed();\n  more();\n}",
    added: { typed: ["  typed();\n", "  typed();\n  added();\n"], file: ["    typed();\n", "    typed();\n    added();\n"] },
    changed: { typed: ["typed();", "typed(1);"], file: ["typed();", "typed(1);"] },
    removed: { typed: ["  more();\n", ""], file: ["    more();\n", ""] },
  },
  {
    name: "{ get() {",
    file: "c.ts",
    content: "export const routes = [\n  { get() {\n    typed();\n    more();\n  } },\n];\n",
    range: range(1, 4, 4, 3),
    indent: "  ",
    shown: "get() {\n  typed();\n  more();\n}",
    added: { typed: ["  typed();\n", "  typed();\n  added();\n"], file: ["    typed();\n", "    typed();\n    added();\n"] },
    changed: { typed: ["typed();", "typed(1);"], file: ["typed();", "typed(1);"] },
    removed: { typed: ["  more();\n", ""], file: ["    more();\n", ""] },
  },
  {
    name: "a Bend def with an indented comment above it",
    file: "d.bend",
    content: "def a(x: U32) -> U32:\n  x\n  # deeper\ndef b(x: U32) -> U32:\n  y = x\n  y\n",
    range: range(2, 2, 5, 3),
    indent: "",
    shown: "# deeper\ndef b(x: U32) -> U32:\n  y = x\n  y",
    added: { typed: ["  y = x\n", "  y = x\n  z = y\n"], file: ["  y = x\n", "  y = x\n  z = y\n"] },
    changed: { typed: ["y = x", "y = x + 1"], file: ["y = x", "y = x + 1"] },
    removed: { typed: ["  y = x\n", ""], file: ["  y = x\n", ""] },
  },
];

const crlf = (text: string) => text.replace(/\n/g, "\r\n");

async function given(t: TestContext, file: string, content: string, at: Range) {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  const held = { content, version: 7, dirty: false };
  w.documents.set(path.join(ROOT, file), held);
  const got = await w.vnoc.handlers.code({ path: file, range: at });
  /** the card's Save, with this typed */
  const save = (text: string) => w.vnoc.handlers.editSave({ key: `${file}::x`, path: file, range: at, version: got.version, base: got.text, prefix: got.prefix, eol: got.eol, text });
  return { held, got, save };
}

for (const s of samples) {
  for (const [ending, as] of [["LF", (text: string) => text], ["CRLF", crlf]] as const) {
    test(`${s.name} (${ending}): a line added, changed and removed, and nothing else in the file`, async (t) => {
      for (const edit of ["added", "changed", "removed"] as const) {
        const { typed, file } = s[edit];
        const { held, got, save } = await given(t, s.file, as(s.content), s.range);
        const shown = dedent(got.text, got.prefix).replace(/\r\n/g, "\n");
        assert.deepEqual([got.prefix, shown], [s.indent, s.shown]);
        assert.deepEqual(await save(shown.replace(...typed)), { saved: true });
        assert.equal(held.content, as(s.content.replace(...file)), edit);
      }
    });
  }
}

test("a draft that an older version kept has the text before the range as its indent: a save puts only the spaces of it in front of a new line", async (t) => {
  const s = samples[0];
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  const held = { content: s.content, version: 7, dirty: false };
  w.documents.set(path.join(ROOT, s.file), held);
  const got = await w.vnoc.handlers.code({ path: s.file, range: s.range });
  // what that version answered, and showed of it
  const prefix = "  return ";
  const shown = dedent(got.text, prefix);
  assert.equal(shown, "function inner() {\ntyped();\nmore();\n}");
  assert.deepEqual(await w.vnoc.handlers.editSave({ key: "a.ts::x", path: s.file, range: s.range, version: 7, base: got.text, prefix, eol: got.eol, text: shown.replace("typed();\n", "typed();\nadded();\n") }), { saved: true });
  assert.equal(held.content, s.content.replace("    typed();\n", "    typed();\n  added();\n"));
});

test("the indent is that of the definition's own line: in Bend, of the first line of the range that is not a comment and not empty", () => {
  const lines = ["  # above", "", "\t# more", "def f():", "  pass"];
  const line = (n: number) => lines[n];
  assert.equal(indentOf(line, range(0, 2, 4, 6), "x.bend"), "");
  assert.equal(indentOf(line, range(0, 2, 4, 6), "x.py"), "  ", "elsewhere the range starts on the definition's line");
  assert.equal(indentOf((n) => ["\t\tdef m(self):"][n], range(0, 2, 0, 14), "x.py"), "\t\t");
  assert.equal(indentOf((n) => ["# only a comment"][n], range(0, 0, 0, 16), "x.bend"), "");
});
