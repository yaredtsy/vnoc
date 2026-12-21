import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskDocRow } from "@vnoc/shared/tasks.ts";
import { canDrag, chosenOf, docKey, dropAt } from "./viewer.ts";

// The viewer picks among the core's documents and passes the core's own numbers back; it decides no order.

const row = (over: Partial<TaskDocRow>): TaskDocRow => ({ n: 1, kind: "file", name: "plan.md", at: "plan.md", doc: "plan.md", text: "words", lines: 1, always: false, why: null, from: null, missing: false, page: false, ...over });
const docs: TaskDocRow[] = [
  row({ n: 1, name: "likes-flow.html", at: "likes-flow.html", doc: "likes-flow.html", page: true }),
  row({ n: 2 }),
  row({ n: 3, kind: "path", name: "style", at: "docs/style.md", doc: "style", text: null, lines: 0 }),
  row({ n: null, name: "rules.md", at: "rules.md", doc: null, always: true, from: { id: "m0a1", title: "Miniblog" } }),
];

test("the first document is shown when none was chosen, or when the one chosen is not listed any more; the one chosen is shown while it is", () => {
  assert.equal(chosenOf(docs, null)?.at, "likes-flow.html");
  assert.equal(chosenOf(docs, docKey(docs[1]))?.at, "plan.md");
  assert.equal(chosenOf(docs, "own:file:gone.md")?.at, "likes-flow.html");
  assert.equal(chosenOf([], null), null);
  // a file of the task and a file of a task above with one name are two documents
  assert.notEqual(docKey(row({})), docKey(row({ from: { id: "m0a1", title: "Miniblog" } })));
});

test("a document is dragged only when it is the task's own, the core can act on it and the panel may be edited", () => {
  assert.equal(canDrag(docs[0], true), true);
  assert.equal(canDrag(docs[0], false), false);
  assert.equal(canDrag(docs[3], true), false, "from above: no handle");
  assert.equal(canDrag(row({ n: 4, kind: "url", doc: null }), true), false, "a url with no name: nothing to say to the core");
});

test("a drop sends the core's number of the row it was dropped on, and nothing when it is not a drop on another of the task's own", () => {
  assert.deepEqual(dropAt(docs[0], docs[1]), { doc: "likes-flow.html", at: 2 });
  assert.deepEqual(dropAt(docs[1], docs[0]), { doc: "plan.md", at: 1 });
  assert.deepEqual(dropAt(docs[0], docs[2]), { doc: "likes-flow.html", at: 3 }, "a path is a place too");
  assert.equal(dropAt(docs[0], docs[0]), null, "on itself");
  assert.equal(dropAt(docs[0], docs[3]), null, "on one from above");
  assert.equal(dropAt(docs[3], docs[0]), null, "one from above is not dragged");
});
