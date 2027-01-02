import assert from "node:assert/strict";
import { test } from "node:test";

import type { Draft } from "../../state/draftRules.ts";
import { newDraft } from "../../state/draftRules.ts";
import { IN_CODE, nextDraft, unsavedDrafts } from "./unsavedDrafts.ts";

const at = (path: string, line: number) => ({ start: { line, character: 0 }, end: { line: line + 2, character: 10 } });
/** A draft of `key` started on `card` in `path` at `line`; `over` is what typing or a save did to it. */
function draft(key: string, path: string, line: number, over: Partial<Draft> = {}, card = key): Draft {
  return { ...newDraft({ id: card, key, path, range: at(path, line) }, { text: "def f():\n    return 1", version: 1, prefix: "", eol: "\n" }), ...over };
}
const typed = (d: Draft): Draft => ({ ...d, text: d.text + "\n# typed" });
const held = (...ds: Draft[]) => Object.fromEntries(ds.map((d) => [d.key, d]));

test("no drafts, or only untouched ones: no chip", () => {
  assert.equal(unsavedDrafts({}), null);
  assert.equal(unsavedDrafts(held(draft("a.py::f", "a.py", 0))), null, "editing, nothing typed");
});

// each row: the drafts, then the count, the label and their keys
const table: { name: string; drafts: Draft[]; count: number; label: string; keys: string[] }[] = [
  { name: "one changed draft", drafts: [typed(draft("a.py::f", "a.py", 3))], count: 1, label: "1 unsaved draft", keys: ["a.py::f"] },
  { name: "typed and typed back: not counted", drafts: [draft("a.py::f", "a.py", 3, { text: "def f():\n    return 1" })], count: 0, label: "", keys: [] },
  { name: "saving counts", drafts: [draft("a.py::f", "a.py", 3, { state: "saving" })], count: 1, label: "1 unsaved draft", keys: ["a.py::f"] },
  { name: "a conflict counts, changed or not", drafts: [draft("a.py::f", "a.py", 3, { state: "conflict" })], count: 1, label: "1 unsaved draft", keys: ["a.py::f"] },
  { name: "a function that is gone counts", drafts: [draft("a.py::f", "a.py", 3, { state: "gone" })], count: 1, label: "1 unsaved draft", keys: ["a.py::f"] },
  { name: "three: the label says drafts", drafts: [typed(draft("a.py::f", "a.py", 3)), draft("a.py::g", "a.py", 9, { state: "conflict" }), typed(draft("b.py::h", "b.py", 1))], count: 3, label: "3 unsaved drafts", keys: ["a.py::f", "a.py::g", "b.py::h"] },
  { name: "an untouched one among them is left out", drafts: [typed(draft("a.py::f", "a.py", 3)), draft("a.py::g", "a.py", 9), typed(draft("b.py::h", "b.py", 1))], count: 2, label: "2 unsaved drafts", keys: ["a.py::f", "b.py::h"] },
  { name: "the order is by file, then line, whatever the order they were started in", drafts: [typed(draft("b.py::h", "b.py", 1)), typed(draft("a.py::g", "a.py", 9)), typed(draft("a.py::f", "a.py", 3))], count: 3, label: "3 unsaved drafts", keys: ["a.py::f", "a.py::g", "b.py::h"] },
  { name: "a call card's draft is listed by its function's key", drafts: [typed(draft("a.py::f", "a.py", 3, {}, 'call:["x.py::main","a.py::f"]'))], count: 1, label: "1 unsaved draft", keys: ["a.py::f"] },
];
for (const row of table) {
  test(`the bar: ${row.name}`, () => {
    const got = unsavedDrafts(held(...row.drafts));
    if (row.count === 0) return assert.equal(got, null);
    assert.deepEqual([got?.count, got?.label, got?.keys], [row.count, row.label, row.keys]);
  });
}

test("a click walks the drafts in order and starts again after the last", () => {
  const keys = ["a", "b", "c"];
  assert.equal(nextDraft(keys, null), "a", "never clicked");
  assert.equal(nextDraft(keys, "a"), "b");
  assert.equal(nextDraft(keys, "b"), "c");
  assert.equal(nextDraft(keys, "c"), "a", "after the last");
  assert.equal(nextDraft(keys, "gone"), "a", "the last one clicked has no unsaved draft any more");
  assert.equal(nextDraft(["only"], "only"), "only");
  assert.equal(nextDraft([], null), null);
});

test("the code editor's drafts count, and the walk reaches them after the canvas' own", () => {
  const got = unsavedDrafts(held(typed(draft("b.py::h", "b.py", 1))), [{ key: "b.py::h" }, { key: "a.py" }]);
  assert.deepEqual([got?.count, got?.label, got?.keys], [3, "3 unsaved drafts", ["b.py::h", `${IN_CODE}a.py`, `${IN_CODE}b.py::h`]]);
  assert.equal(unsavedDrafts({}, [{ key: "a.py::f" }])?.label, "1 unsaved draft", "with none of the canvas' own");
});
