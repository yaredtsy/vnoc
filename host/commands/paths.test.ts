import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";

import { ROOT, open, range } from "../pretend.ts";

// A path that a page sends stays inside what it may name. Each way out is tried: `..`, a folder whose name only starts like the opened one, an absolute path.

const OUTSIDE = ["../outside.py", "a/../../outside.py", "../project-other/a.py", path.resolve("/elsewhere/a.py")];

test("a call site is opened only inside the opened folder", async (t) => {
  const w = open(t);
  w.documents.set(path.join(ROOT, "app.py"), { content: "x = 1\n", version: 1, dirty: false });
  await w.vnoc.handlers.openAt({ path: "lib/../app.py", range: range(3) });
  assert.deepEqual(w.shown, [["code", path.join(ROOT, "app.py"), range(3), undefined]]);
  for (const outside of OUTSIDE) {
    await assert.rejects(w.vnoc.handlers.openAt({ path: outside, range: range(0) }), { message: `${outside} is outside the opened folder` });
  }
  assert.equal(w.shown.length, 1);
});

test("a card reads code only inside the opened folder", async (t) => {
  const w = open(t);
  const outside = { content: "secret", version: 1, dirty: false };
  for (const file of OUTSIDE) w.documents.set(path.resolve(ROOT, file), outside); // it is there to be read
  for (const file of OUTSIDE) {
    await assert.rejects(w.vnoc.handlers.code({ path: file, range: range(0) }), { message: `${file} is outside the opened folder` });
  }
});

const DOCS_OUTSIDE = [".vnoc/nodes/../../outside.md", ".vnoc/nodes-other/X/a.md", path.resolve("/elsewhere/a.md")];

test("a doc is opened only inside .vnoc/nodes/", async (t) => {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  for (const outside of DOCS_OUTSIDE) {
    const file = path.resolve(ROOT, outside);
    w.documents.set(file, { content: "secret", version: 1, dirty: false }); // it is there to be opened
    await assert.rejects(w.vnoc.handlers.showDoc({ node: null, nodeId: "X", missing: false, path: file }), /is not a V-NOC doc/, outside);
  }
  // a link of a step is taken from the project's root
  for (const outside of DOCS_OUTSIDE) await assert.rejects(w.vnoc.handlers.showDocLink({ path: outside }), /is not a V-NOC doc/, outside);
  assert.deepEqual([w.shown, w.said], [[], []]);
});
