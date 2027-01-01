import assert from "node:assert/strict";
import { test } from "node:test";

import { logLines } from "../server/logLines.ts";

const now = () => new Date(2027, 0, 1, 14, 3, 5);

test("the last lines are kept, each with its time; what is said in many lines is many", () => {
  const log = logLines(3, now);
  assert.equal(log.text(), "");
  log.add("one");
  log.add("two\r\nthree\n");
  log.add("four");
  assert.equal(log.text(), "14:03:05 two\n14:03:05 three\n14:03:05 four");
});

test("a line with no end is cut", () => {
  const log = logLines(3, now);
  log.add("x".repeat(5000));
  assert.equal(log.text(), `14:03:05 ${"x".repeat(2000)}…`);
});
