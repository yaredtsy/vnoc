import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";

import { ROOT, open, range } from "../pretend.ts";

// A path that a page sends stays inside what it may name. Each way out is tried: `..`, a folder whose name only starts like the opened one, an absolute path.

const OUTSIDE = ["../outside.py", "a/../../outside.py", "../project-other/a.py", path.resolve("/elsewhere/a.py")];

test("a call site is opened only inside the opened folder", async (t) => {
  const w = open(t);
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
