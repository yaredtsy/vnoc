import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";
import type { TestContext } from "node:test";

import { dedent } from "@vnoc/shared/indent.ts";
import type { Range } from "@vnoc/shared/messages";

import { indentOf, withComments } from "./definition.ts";
import { ROOT, open, outcome } from "./pretend.ts";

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
  const save = async (text: string) => outcome(await w.vnoc.handlers.editSave({ key: `${file}::x`, path: file, range: got.range!, version: got.version, base: got.text, prefix: got.prefix, eol: got.eol, text }));
  return { w, held, got, save };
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
  assert.deepEqual(outcome(await w.vnoc.handlers.editSave({ key: "a.ts::x", path: s.file, range: s.range, version: 7, base: got.text, prefix, eol: got.eol, text: shown.replace("typed();\n", "typed();\nadded();\n") })), { saved: true });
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

const at = (line: number, character: number) => ({ line, character });

// the range goes from the first line's `from` to where the core ends it; `to` is where it ends with its comments
const comments: { name: string; file: string; lines: string[]; from?: [number, number]; end: [number, number]; to: [number, number] }[] = [
  { name: "behind the last statement", file: "a.py", lines: ["def f():", "    return 1  # why"], end: [1, 12], to: [1, 19] },
  { name: "lines below, with empty lines between", file: "a.py", lines: ["def f():", "    pass", "    # one", "", "        # two", "", "x = 1"], end: [1, 8], to: [4, 13] },
  { name: "empty lines with no comment after them are not taken", file: "a.py", lines: ["def f():", "    pass", "", "", "x = 1"], end: [1, 8], to: [1, 8] },
  { name: "a comment at the column of the def is not its own", file: "a.py", lines: ["def f():", "    pass", "# next"], end: [1, 8], to: [1, 8] },
  { name: "none is taken after a comment that is not its own", file: "a.py", lines: ["def f():", "    pass", "# col 0", "    # deeper again"], end: [1, 8], to: [1, 8] },
  { name: "the last method takes what is deeper than its def", file: "a.py", lines: ["class C:", "    def f(self):", "        pass", "        # f's", "    # C's"], from: [1, 4], end: [2, 12], to: [3, 13] },
  { name: "the class takes what is deeper than itself", file: "a.py", lines: ["class C:", "    def f(self):", "        pass", "        # f's", "    # C's"], end: [2, 12], to: [4, 9] },
  { name: "tabs", file: "a.py", lines: ["class C:", "\tdef f(self):", "\t\tpass", "\t\t# f's", "\t# C's"], from: [1, 1], end: [2, 6], to: [3, 7] },
  { name: "the end of the file", file: "a.py", lines: ["def f():", "    pass", "    # last", ""], end: [1, 8], to: [2, 10] },
  { name: "a # inside a string of the next statement", file: "a.py", lines: ["class C:", "    def f(self):", "        pass", "    x = \"\"\"", "        # not a comment", "\"\"\""], from: [1, 4], end: [2, 12], to: [2, 12] },
  { name: "a # inside a string of its own last line", file: "a.py", lines: ["def f():", "    return \"# no\""], end: [1, 17], to: [1, 17] },
  { name: "a ; is between", file: "a.py", lines: ["def f():", "    return 2;  # semi"], end: [1, 12], to: [1, 12] },
  { name: "code follows on the last line: nothing below either", file: "a.py", lines: ["def f(): pass; x = 1", "    # deeper"], end: [0, 13], to: [0, 13] },
  { name: "Bend: on the last line and below", file: "a.bend", lines: ["def a() -> U32:", "  x  # note", "  # deeper", "", "def b() -> U32:"], end: [1, 3], to: [2, 10] },
  { name: "Bend: a block that the next definition follows directly stays with it", file: "a.bend", lines: ["def a() -> U32:", "  x  # note", "  # deeper", "def b() -> U32:"], end: [1, 3], to: [1, 11] },
  { name: "Bend: the first of two blocks", file: "a.bend", lines: ["def a() -> U32:", "  x", "  # a's", "", "  # b's", "# ID: X", "def b() -> U32:"], end: [1, 3], to: [2, 7] },
  { name: "Bend: a block is whole, whatever the indent of its lines", file: "a.bend", lines: ["def a() -> U32:", "  x", "  # deeper", "# column 0", "def b() -> U32:"], end: [1, 3], to: [1, 3] },
  { name: "Bend: the end of the file", file: "a.bend", lines: ["def a() -> U32:", "  x", "  # last"], end: [1, 3], to: [2, 8] },
  { name: "Bend: the def's column is the line's, not that of the comment the range starts on", file: "a.bend", lines: ["  # about a", "def a() -> U32:", "  x", "  # a's"], from: [0, 2], end: [2, 3], to: [3, 7] },
  { name: "TypeScript: behind a ;", file: "a.ts", lines: ["export const h = (x: number) => x + 1; // h note"], end: [0, 38], to: [0, 48] },
  { name: "TypeScript: behind a }, with spaces after", file: "a.tsx", lines: ["function f() {", "} /* f */  "], end: [1, 1], to: [1, 11] },
  { name: "TypeScript: lines below are not taken", file: "a.ts", lines: ["function f() {", "}", "    // after"], end: [1, 1], to: [1, 1] },
  { name: "TypeScript: code behind the end", file: "a.ts", lines: ["const m = () => {}, n = 1; // n"], from: [0, 6], end: [0, 18], to: [0, 18] },
  { name: "TypeScript: a comment that does not end the line", file: "a.js", lines: ["function f() {} /* a */ f();"], end: [0, 15], to: [0, 15] },
  { name: "TypeScript: a comment that goes on to the next line", file: "a.mjs", lines: ["function f() {} /* a", "b */"], end: [0, 15], to: [0, 15] },
  { name: "Rust: behind a ;", file: "a.rs", lines: ["pub struct S; // s note"], end: [0, 13], to: [0, 23] },
  { name: "Rust: a block comment", file: "a.rs", lines: ["fn f() {} /* f */"], end: [0, 9], to: [0, 17] },
  ...["/// doc of i", "//! of the module", "/** doc of i */", "/*! of the module */"].map((next) => ({
    name: `Rust: ${next} says something of what follows`, file: "a.rs", lines: [`pub fn j() {} ${next}`], end: [0, 13] as [number, number], to: [0, 13] as [number, number],
  })),
  { name: "a file of no driver", file: "a.md", lines: ["x  # y"], end: [0, 1], to: [0, 1] },
];

for (const c of comments) {
  test(`the comments at the end: ${c.name}`, () => {
    const range = { start: at(...(c.from ?? [0, 0])), end: at(...c.end) };
    assert.deepEqual(withComments(c.lines, range, c.file), { start: range.start, end: at(...c.to) });
  });
}

const PY = "def f():\n    return 1\n\nx = 1\n";
/** what the core says `f` is: to its last statement, whatever is typed behind it */
const F = range(0, 0, 1, 12);

async function typing(t: TestContext) {
  const g = await given(t, "a.py", PY, F);
  g.w.link.replies["vnoc/locate"] = { range: F };
  return g;
}

test("a comment typed at the end of a definition is saved, and read again with it", async (t) => {
  const { w, held, got, save } = await typing(t);
  assert.deepEqual(got.range, F);
  assert.deepEqual(await save("def f():\n    return 1  # why\n    # and more"), { saved: true });
  assert.equal(held.content, "def f():\n    return 1  # why\n    # and more\n\nx = 1\n");
  const again = await w.vnoc.handlers.code({ path: "a.py", range: F });
  assert.deepEqual([again.text, again.range], ["def f():\n    return 1  # why\n    # and more", range(0, 0, 2, 14)]);
});

for (const [name, now, answer, after] of [
  ["the file moved on: the core says where the function is, and the comment is still its own", "def f():\n    return 1  # why\n\nx = 2\n", { saved: true }, "def f():\n    return 2  # why\n\nx = 2\n"],
  ["someone changed the comment: nothing is written", "def f():\n    return 1  # because\n\nx = 1\n", { conflict: true }, "def f():\n    return 1  # because\n\nx = 1\n"],
] as const) {
  test(name, async (t) => {
    const w = open(t);
    await w.vnoc.handlers.structure(undefined);
    const held = { content: PY.replace("return 1", "return 1  # why"), version: 7, dirty: false };
    w.documents.set(path.join(ROOT, "a.py"), held);
    w.link.replies["vnoc/locate"] = { range: F };
    const got = await w.vnoc.handlers.code({ path: "a.py", range: F });
    held.content = now;
    held.version++;
    const draft = { key: "a.py::f", path: "a.py", range: got.range!, version: got.version, base: got.text, prefix: got.prefix, eol: got.eol, text: "def f():\n    return 2  # why" };
    await w.vnoc.handlers.editDiff(draft);
    assert.deepEqual(w.shown.at(-1), ["diff", path.join(ROOT, "a.py"), { title: "f: your draft ↔ a.py", text: now.replace(/def f\(\):\n.*/, "def f():\n    return 2  # why") }]);
    assert.deepEqual(outcome(await w.vnoc.handlers.editSave(draft)), answer);
    assert.equal(held.content, after);
  });
}

test("a draft that was read without the comment, as an older version read it, is saved, and the comment stays", async (t) => {
  const { w, held, got } = await typing(t);
  held.content = PY.replace("return 1", "return 1  # why");
  held.version++;
  assert.deepEqual(outcome(await w.vnoc.handlers.editSave({ key: "a.py::f", path: "a.py", range: F, version: got.version, base: got.text, prefix: got.prefix, eol: got.eol, text: "def f():\n    return 2" })), { saved: true });
  assert.equal(held.content, "def f():\n    return 2  # why\n\nx = 1\n");
});
