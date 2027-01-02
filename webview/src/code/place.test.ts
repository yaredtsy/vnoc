import assert from "node:assert/strict";
import { test } from "node:test";

import type { Range, TreeNode } from "@vnoc/shared/messages.ts";

import { type Follow, type Target, crumbsOf, editsBetween, inText, nodeShown, placeShown, removedFrom, resolve, selectionSeen } from "./place.ts";

const at = (line: number, character: number, endLine = line, endCharacter = character): Range => ({ start: { line, character }, end: { line: endLine, character: endCharacter } });
const node = (id: string, kind: TreeNode["kind"], range: Range | null, children: TreeNode[] = []): TreeNode => ({ id, kind, name: id.split(/::|\./).pop()!, path: id.split("::")[0], qualname: null, range, syntax_error: false, node_id: null, docs: 0, link: null, children });

// class C: at line 2, its method at line 3 (indented), a class with a method on one line, as TypeScript has it, and a nested function
const METHOD = node("pkg/a.py::C.m", "function", at(3, 4, 6, 12));
const CLASS = node("pkg/a.py::C", "class", at(2, 0, 6, 12), [METHOD]);
const ONE = node("pkg/a.py::D.f", "function", at(8, 10, 8, 16));
const LINE = node("pkg/a.py::D", "class", at(8, 0, 8, 18), [ONE]);
const FILE = node("pkg/a.py", "file", null, [CLASS, LINE]);
const ROOT = node("/", "folder", null, [node("pkg", "folder", null, [FILE])]);
const NONE = () => null;

const place = (range: Range | null, whole?: boolean): Target => ({ from: "place", path: "pkg/a.py", range, whole, n: 1 });
const shown = (range: Range | null, whole?: boolean) => {
  const found = resolve(ROOT, place(range, whole), NONE);
  return found.kind === "node" ? found.node.id : found.kind;
};

test("a place is the node that begins exactly there, else the innermost one that holds it, else the file", () => {
  assert.equal(shown(null), "pkg/a.py");
  assert.equal(shown(at(3, 4)), METHOD.id, "where the method begins");
  assert.equal(shown(at(2, 0)), CLASS.id, "where the class begins");
  assert.equal(shown(at(4, 8)), METHOD.id, "inside the method");
  assert.equal(shown(at(5, 8, 5, 11)), METHOD.id, "a call site");
  assert.equal(shown(at(3, 0)), METHOD.id, "the method's first line, as a tour gives a line");
  assert.equal(shown(at(8, 10)), ONE.id, "the characters count: the method of one line");
  assert.equal(shown(at(8, 0)), LINE.id, "and the class of one line");
  assert.equal(shown(at(8, 12)), ONE.id);
  assert.equal(shown(at(8, 17)), LINE.id);
  assert.equal(shown(at(40, 0)), "pkg/a.py");
  assert.equal(shown(at(4, 8), true), "pkg/a.py", "the whole file at a line");
  assert.deepEqual(resolve(ROOT, { from: "place", path: "README.md", range: null, n: 1 }, NONE), { kind: "file", path: "README.md", place: null });
});

test("a place that was found is followed by its node: after the file changed, its range says nothing", () => {
  const moved = node(METHOD.id, "function", at(30, 4, 33, 12));
  const root = node("/", "folder", null, [node("pkg", "folder", null, [node("pkg/a.py", "file", null, [moved])])]);
  const found = { n: 1, id: METHOD.id, path: "pkg/a.py" };
  assert.deepEqual(resolve(root, place(at(3, 4)), NONE, found), { kind: "node", node: moved, place: null });
  assert.deepEqual(resolve(FILE, place(at(3, 4)), NONE, { ...found, id: "pkg/a.py::gone" }), { kind: "gone", id: "pkg/a.py::gone", path: "pkg/a.py" });
  const next = resolve(root, { ...place(at(30, 4)), n: 2 }, NONE, found);
  assert.equal(next.kind === "node" && next.node, moved, "a new place is looked for");
  // a page that is loaded again has the target and what it gave, and no more
  const call = 'call:["pkg/a.py::C.m",["x"]]';
  assert.deepEqual(resolve(root, { from: "selection", id: call, n: 1 }, NONE, found), { kind: "node", node: moved, place: null }, "a call, before its tree is here");
});

test("a selection is its node; a call is the function it calls; a folder and a call of code outside leave what is there; a node that went is gone", () => {
  const select = (id: string, facts: Parameters<typeof resolve>[2] = NONE) => resolve(ROOT, { from: "selection", id, n: 1 }, facts);
  assert.equal(select(METHOD.id).kind, "node");
  assert.deepEqual(select("pkg"), { kind: "keep" });
  const call = 'call:["pkg/a.py::C.m",["x"]]';
  const calls = (key: string | null) => () => ({ callee: { key, name: "f" }, callerName: "m", lines: [1] });
  assert.equal(select(call, calls(ONE.id)).kind, "node");
  assert.deepEqual(select(call, calls(null)), { kind: "keep" }, "outside the project");
  assert.deepEqual(select(call), { kind: "keep" }, "its tree is not here yet");
  assert.deepEqual(select("pkg/a.py::gone"), { kind: "gone", id: "pkg/a.py::gone", path: "pkg/a.py" });
});

test("the selection counts when it changes; a place is kept over the first selection that is seen", () => {
  const start: Follow = { target: null, selected: undefined };
  const first = selectionSeen(start, "a");
  assert.deepEqual(first.target, { from: "selection", id: "a", n: 1 });
  assert.equal(selectionSeen(first, "a"), first, "the same again changes nothing");
  assert.equal(selectionSeen(first, null).target, first.target, "no selection leaves what is there");
  const placed = placeShown(first, "x.py", null);
  assert.equal(selectionSeen(placed, "a"), placed);
  assert.deepEqual(selectionSeen(placed, "b").target, { from: "selection", id: "b", n: 3 }, "the next click is followed again");
  assert.deepEqual(selectionSeen(placeShown(start, "x.py", null), "a").target, { from: "place", path: "x.py", range: null, n: 1 });
  assert.deepEqual(nodeShown(placed, "a").target, { from: "selection", id: "a", n: 3 });
});

test("the crumbs: the folders as text, then each node down to this one", () => {
  const { folders, nodes } = crumbsOf(ROOT, METHOD.id);
  assert.deepEqual(folders, ["pkg"]);
  assert.deepEqual(nodes.map((n) => n.id), ["pkg/a.py", CLASS.id, METHOD.id]);
});

test("a position of the file in a node's text, whose indent was taken off", () => {
  const raw = "def m(self):\n        return 1\n\n    x";
  const removed = removedFrom(raw, "    ");
  assert.deepEqual(removed, [0, 4, 0, 4]);
  const text = { start: { line: 3, character: 4 }, removed };
  assert.deepEqual(inText(text, { line: 3, character: 4 }), { lineNumber: 1, column: 1 });
  assert.deepEqual(inText(text, { line: 3, character: 8 }), { lineNumber: 1, column: 5 });
  assert.deepEqual(inText(text, { line: 4, character: 8 }), { lineNumber: 2, column: 5 });
  assert.deepEqual(inText(text, { line: 4, character: 0 }), { lineNumber: 2, column: 1 });
  assert.deepEqual(inText(text, { line: 99, character: 0 }), { lineNumber: 4, column: 1 });
});

/** As Monaco applies them: by line and column, from the end so that the places of the earlier ones hold. */
function apply(text: string, edits: ReturnType<typeof editsBetween>): string {
  const offset = (line: number, column: number) => text.split("\n").slice(0, line - 1).reduce((sum, l) => sum + l.length + 1, 0) + column - 1;
  return [...edits].reverse().reduce((out, { range, text: words }) => out.slice(0, offset(range.startLineNumber, range.startColumn)) + words + out.slice(offset(range.endLineNumber, range.endColumn)), text);
}

test("new text goes in as edits of the lines that differ", () => {
  const cases: [string, string][] = [
    ["a\nb\nc", "a\nB\nc"],
    ["a\nb\nc", "x\na\nb\nc"],
    ["a\nb\nc", "b\nc"],
    ["a\nb\nc", "a\nb\nc\nd\ne"],
    ["a\nb\nc", "a\nb"],
    ["a\nb\nc", "a"],
    ["a\nb\nc", ""],
    ["", "a\nb"],
    ["a\nb\nc\nd\ne", "a\nB\nc\nD\ne"],
    ["a\nb\n", "a\nb"],
    ["a", "a\n"],
  ];
  for (const [was, now] of cases) assert.equal(apply(was, editsBetween(was, now)), now, `${JSON.stringify(was)} to ${JSON.stringify(now)}`);
  assert.deepEqual(editsBetween("a\nb", "a\nb"), []);
  assert.equal(editsBetween("a\nb\nc\nd\ne", "a\nB\nc\nD\ne").length, 2, "two places that differ are two edits");
});
