import assert from "node:assert/strict";
import { test } from "node:test";

import { ACTION_W, countActions } from "./actions.ts";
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

test("a row keeps room for exactly the buttons it can show: a leaf that can be moved, one; a task with all three, three; none, none", () => {
  const focus = () => {};
  assert.equal(countActions({ add: false, moves: true, onFocus: focus }, false), 1, "a leaf has no ⌖: nothing is under it");
  assert.equal(countActions({ add: true, moves: true, onFocus: focus }, false), 2);
  assert.equal(countActions({ add: true, moves: true, onFocus: focus }, true), 3, "a task: ⌖ + ⋯");
  assert.equal(countActions({ add: false, moves: false, onFocus: focus }, true), 1, "a parent the core allows nothing on still has the page to focus");
  assert.equal(countActions({ add: true, moves: true }, true), 2, "no page to focus, no ⌖");
  assert.equal(countActions({ add: false, moves: false }, true), 0, "no button: no column");
  assert.equal(3 * ACTION_W, 54);
});
