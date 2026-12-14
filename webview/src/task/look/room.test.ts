import assert from "node:assert/strict";
import { test } from "node:test";

import { keptChars } from "./room.ts";

test("a name of 12 characters or fewer keeps all of it", () => {
  assert.equal(keptChars(""), 0);
  assert.equal(keptChars("Like"), 4);
  assert.equal(keptChars("Add likes"), 9);
  assert.equal(keptChars("123456789012"), 12);
});

test("a longer name keeps 12 characters and the ellipsis", () => {
  assert.equal(keptChars("1234567890123"), 13);
  assert.equal(keptChars("Rename Post.body to text"), 13);
});
