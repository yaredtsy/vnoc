import assert from "node:assert/strict";
import { test } from "node:test";

import { overtaken } from "./overtaken.ts";

test("an answer is overtaken only when a `tour` event of the tour came after the question", () => {
  assert.equal(overtaken(0, undefined), false, "no event for the tour yet");
  assert.equal(overtaken(3, 2), false, "the event was before the question");
  assert.equal(overtaken(3, 3), false, "the event the question was asked after");
  assert.equal(overtaken(3, 4), true, "an event came while the question was on its way");
  assert.equal(overtaken(0, 1), true);
});
