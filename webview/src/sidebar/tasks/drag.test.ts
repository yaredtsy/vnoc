import assert from "node:assert/strict";
import { test } from "node:test";

import { dropPlace } from "./drag.ts";

// The geometry of a drop on a row 22 px high.

test("on a row that takes a child the middle is under it, and the edges are beside it", () => {
  assert.equal(dropPlace(1, 22, true), "before");
  assert.equal(dropPlace(5, 22, true), "before");
  assert.equal(dropPlace(11, 22, true), "under");
  assert.equal(dropPlace(17, 22, true), "after");
  assert.equal(dropPlace(21, 22, true), "after");
});

test("on a row that takes none the half decides, and never under", () => {
  assert.equal(dropPlace(2, 22, false), "before");
  assert.equal(dropPlace(10, 22, false), "before");
  assert.equal(dropPlace(12, 22, false), "after");
  assert.equal(dropPlace(11, 0, false), "after", "a row with no height is the lower half");
});
