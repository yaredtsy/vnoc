import assert from "node:assert/strict";
import { test } from "node:test";

import { type CallLookup, callId } from "@vnoc/shared/calls.ts";
import type { TreeNode } from "@vnoc/shared/messages.ts";

import { type Draft, newDocDraft, newDraft } from "../../state/draftRules.ts";
import { type Lost, lost, lostSentence, lostTitle } from "./lostDraft.ts";

const node = (id: string, kind: string, children: TreeNode[] = []) => ({ id, kind, name: id, path: id.split("::")[0], children }) as unknown as TreeNode;
const TREE = node("/", "folder", [node("lib.py", "file", [node("lib.py::helper", "function"), node("lib.py::main", "function")])]);

const range = { start: { line: 0, character: 0 }, end: { line: 1, character: 10 } };
const got = { text: "def f():\n    return 1", version: 1, prefix: "", eol: "\n" as const };
const draft = (key: string, card = key, path = key.split("::")[0]): Draft => newDraft({ id: card, key, path, range }, got);
const doc = (card: string): Draft => newDocDraft({ path: "/p/.vnoc/nodes/x/why.md", node: card }, { text: "a", version: 1, eol: "\n" });

const CALL = callId("lib.py::main", ["lib.py::helper"]);
const unread: CallLookup = () => undefined;
const there: CallLookup = () => ({ key: "lib.py::helper", name: "helper" });
const gone: CallLookup = () => null;

const table: { name: string; draft: Draft; calls?: CallLookup; why: Lost | null; says?: string }[] = [
  { name: "the function is there: its card, folded or not", draft: draft("lib.py::helper"), why: null },
  { name: "the function is gone", draft: draft("lib.py::old"), why: "node", says: "Not found in lib.py any more." },
  { name: "the file is gone", draft: draft("was.py::helper"), why: "file", says: "was.py is not there any more." },
  { name: "a call that is in its function's tree", draft: draft("lib.py::helper", CALL), calls: there, why: null },
  { name: "a call whose tree was not read: not known is not gone", draft: draft("lib.py::helper", CALL), calls: unread, why: null },
  { name: "the call is gone and the function is there", draft: draft("lib.py::helper", CALL), calls: gone, why: "call", says: "The call it was typed in is gone. helper itself is still there." },
  { name: "the caller is gone and the function is there", draft: draft("lib.py::helper", callId("lib.py::was", ["lib.py::helper"])), why: "call" },
  { name: "the call's function is gone too", draft: draft("lib.py::old", callId("lib.py::main", ["lib.py::old"])), why: "node", says: "Not found in lib.py any more." },
  { name: "a doc on a function that is there", draft: doc("lib.py::helper"), why: null },
  { name: "a doc on a function that is gone", draft: doc("lib.py::old"), why: "node", says: "Not found in lib.py any more." },
];
for (const row of table) {
  test(`a draft with no card: ${row.name}`, () => {
    const why = lost(row.draft, TREE, row.calls ?? unread);
    assert.equal(why, row.why);
    if (row.says) assert.equal(lostSentence(row.draft, why!), row.says);
  });
}

test("with no tree of the project, nothing is gone", () => {
  assert.equal(lost(draft("lib.py::old"), null, unread), null);
});

test("the box says what the draft is of", () => {
  assert.equal(lostTitle(draft("lib.py::Shop.hold")), "Your draft of Shop.hold");
  assert.equal(lostTitle(doc("lib.py::helper")), "Your draft of why.md");
});
