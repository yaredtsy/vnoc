import assert from "node:assert/strict";
import { test } from "node:test";

import type { Range, TreeNode } from "@vnoc/shared/messages.ts";

import type { Baseline, Drafts } from "../state/draftRules.ts";
import { afterSaved, holds, notSaved, renamedTo, takesTyping, textToPut, typedInCode } from "./editRules.ts";

const at = (line: number, character: number, endLine: number, endCharacter: number): Range => ({ start: { line, character }, end: { line: endLine, character: endCharacter } });
const BASE: Baseline = { card: "a.py::f", key: "a.py::f", path: "a.py", range: at(2, 4, 3, 16), version: 7, text: "def f():\r\n        return 1", prefix: "    ", eol: "\r\n" };
const SHOWN = "def f():\n    return 1";
const K = BASE.key;

/** typing into the editor, a text after a text */
const type = (drafts: Drafts, ...texts: string[]) => texts.reduce((now, text) => typedInCode(now, BASE, K, text).drafts, drafts);

test("the first key that differs makes the draft; back at its start it is gone, and the baseline is there for the next", () => {
  assert.deepEqual(type({}, SHOWN), {}, "the text the code has is no draft");
  const drafts = type({}, "def f():\n    return 12");
  assert.deepEqual([drafts[K].state, drafts[K].base, drafts[K].version, drafts[K].text], ["editing", BASE.text, 7, "def f():\n    return 12"]);
  const back = typedInCode(drafts, undefined, K, SHOWN);
  assert.deepEqual(back.drafts, {});
  assert.deepEqual(back.baseline, BASE);
});

test("with no baseline and no draft nothing is made; a conflict and a gone function keep their text", () => {
  assert.deepEqual(typedInCode({}, undefined, K, "x").drafts, {});
  for (const state of ["conflict", "gone"] as const) {
    const drafts = notSaved(type({}, "def f():\n    return 2"), K, state).drafts;
    assert.equal(typedInCode(drafts, BASE, K, "typed").drafts, drafts);
  }
});

test("typing while a Save runs is kept, the text it started from too: what is being written is something else", () => {
  const saving: Drafts = { [K]: { ...type({}, "def f():\n    return 2")[K], state: "saving" } };
  const more = typedInCode(saving, BASE, K, SHOWN).drafts;
  assert.deepEqual([more[K].text, more[K].state], [SHOWN, "saving"]);
});

const WROTE = { version: 9, range: at(2, 4, 3, 16) };

test("saved, and nothing typed since: no draft, and the next one starts from what was written", () => {
  const sent = type({}, "def f():\n    return 2")[K];
  const out = afterSaved({ [K]: { ...sent, state: "saving" } }, sent, WROTE);
  assert.deepEqual(out.drafts, {});
  assert.deepEqual(out.baseline, { ...BASE, version: 9, text: "def f():\r\n        return 2" });
});

test("saved, with keys typed since: a draft of them on top of what was written", () => {
  const sent = type({}, "def f():\n    return 2")[K];
  const out = afterSaved({ [K]: { ...sent, state: "saving", text: "def f():\n    return 23" } }, sent, WROTE);
  assert.deepEqual([out.drafts[K].state, out.drafts[K].base, out.drafts[K].version, out.drafts[K].range, out.drafts[K].text], ["editing", "def f():\r\n        return 2", 9, WROTE.range, "def f():\n    return 23"]);
});

test("saved, and typed back to the old text meanwhile: that is a draft now, of what was written", () => {
  const sent = type({}, "def f():\n    return 2")[K];
  const out = afterSaved({ [K]: { ...sent, state: "saving", text: SHOWN } }, sent, WROTE);
  assert.equal(out.drafts[K].text, SHOWN);
});

test("a line typed at the margin comes back with the definition's indent, and is still no draft", () => {
  const sent = type({}, `${SHOWN}\nx = 1`)[K];
  assert.deepEqual(afterSaved({ [K]: sent }, sent, WROTE).drafts, {});
});

test("not written: the draft is as before with the keys typed meanwhile; typed back to its start it is gone", () => {
  const saving: Drafts = { [K]: { ...type({}, "def f():\n    return 2")[K], state: "saving", text: "def f():\n    return 24" } };
  for (const state of ["editing", "conflict", "gone"] as const) {
    const out = notSaved(saving, K, state).drafts[K];
    assert.deepEqual([out.state, out.text, out.base], [state, "def f():\n    return 24", BASE.text]);
  }
  assert.deepEqual(notSaved({ [K]: { ...saving[K], text: SHOWN } }, K, "editing"), { drafts: {}, baseline: BASE });
  assert.equal(notSaved({ [K]: { ...saving[K], text: SHOWN } }, K, "conflict").drafts[K].state, "conflict");
});

test("a text drawn before a draft began or ended is not put into the model; a draft's always is", () => {
  const drawn = { text: "the draft that was", stamp: 3 };
  assert.equal(textToPut(undefined, drawn, 3), "the draft that was");
  assert.equal(textToPut(undefined, drawn, 4), null, "its draft is gone since: this is not the file's text");
  assert.equal(textToPut({ text: "typed since" } as Drafts[string], drawn, 4), "typed since");
  assert.equal(textToPut(undefined, { text: null, stamp: 4 }, 4), null);
});

test("when the editor takes typing", () => {
  const draft = type({}, "x")[K];
  assert.equal(takesTyping(undefined, true, false), true);
  assert.equal(takesTyping(undefined, false, false), false, "not read yet, or read only");
  assert.equal(takesTyping(undefined, true, true), false, "held elsewhere");
  assert.equal(takesTyping(draft, false, true), true, "its own draft types whatever others hold");
  assert.equal(takesTyping({ ...draft, state: "saving" }, false, false), true);
  assert.equal(takesTyping({ ...draft, state: "conflict" }, true, false), false);
  assert.equal(takesTyping({ ...draft, state: "gone" }, true, false), false);
});

test("whether a node holds all that was written", () => {
  assert.equal(holds(at(2, 4, 3, 16), at(2, 4, 3, 16)), true);
  assert.equal(holds(at(2, 4, 9, 0), at(2, 4, 3, 16)), true);
  assert.equal(holds(at(2, 4, 3, 16), at(2, 4, 6, 12)), false, "a second function below");
  assert.equal(holds(at(4, 4, 5, 16), at(2, 4, 5, 16)), false, "an import above");
});

test("the node a save renamed: the first that starts within what was written", () => {
  const node = (id: string, kind: TreeNode["kind"], range: Range | null, children: TreeNode[] = []): TreeNode => ({ id, kind, name: id, path: "a.py", qualname: null, range, syntax_error: false, node_id: null, docs: 0, link: null, children });
  const root = node("/", "folder", null, [node("a.py", "file", null, [node("a.py::e", "function", at(0, 0, 1, 8)), node("a.py::C", "class", at(3, 0, 9, 8), [node("a.py::C.g", "function", at(5, 4, 6, 12))])])]);
  assert.equal(renamedTo(root, { path: "a.py", range: at(5, 4, 6, 12) })?.id, "a.py::C.g", "a method");
  assert.equal(renamedTo(root, { path: "a.py", range: at(3, 0, 9, 8) })?.id, "a.py::C", "a class, not a method of it");
  assert.equal(renamedTo(root, { path: "a.py", range: at(2, 0, 2, 8) }), undefined);
  assert.equal(renamedTo(root, { path: "b.py", range: at(0, 0, 1, 8) }), undefined);
});
