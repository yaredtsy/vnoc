import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskAnswer, TaskRow } from "@vnoc/shared/tasks.ts";

import { drawnOf } from "./drawn.ts";

// What the panel tells the suite it drew: the core's words, as they were drawn.

const row = (over: Partial<TaskRow>): TaskRow => ({ id: "ab12", number: "1.1.2", parent: "ab00", depth: 0, kind: "leaf", mark: "◐", state: "doing", role: "+", line: "save_like", right: null, done: null, all: null, dropped: 0, has_children: false, held_by: "claude-A", ...over });
const answer = (over: Partial<NonNullable<TaskAnswer["task"]>> = {}): TaskAnswer => ({
  store: true,
  message: null,
  task: { row: row({}), under: "Miniblog › 1 Add likes", handover: "Work on task ab12: run `vnoc task show ab12` first", words: "keep one like", brief: {}, parts: [{ name: "WRITE", lines: ["+ blog/store/likes.py::save_like"] }], children: [], dropped: [], log: [{ id: "e1", at: "2026-12-01T09:30:00Z", when: "2026-12-01 09:30", by: "you", kind: "made", text: "plan" }], log_problems: [], ...over },
});

test("a panel says its head, its words, its parts and its log as the core gave them", () => {
  const drawn = drawnOf("ab12", answer(), "brief", false);
  assert.deepEqual(drawn.head, { number: "1.1.2", mark: "◐", role: "+", line: "save_like", state: "doing", held: "claude-A" });
  assert.equal(drawn.words, "keep one like");
  assert.deepEqual(drawn.parts, [{ name: "WRITE", lines: ["+ blog/store/likes.py::save_like"] }]);
  assert.deepEqual(drawn.log, [{ when: "2026-12-01 09:30", by: "you", kind: "made", text: "plan" }]);
  assert.equal(drawn.gone, null);
  assert.equal(drawn.tab, "brief");
});

test("a parent's children and the ones dropped under it are rows with their counts", () => {
  const child = row({ id: "c1", number: "1.1", kind: "part", line: "Store likes", mark: "◎", state: "review", done: 1, all: 3, right: { kind: "needs", text: "needs 1.0.1" } });
  const gone = row({ id: "c2", number: "1.2", line: "Show them", mark: "✕", state: "dropped" });
  const drawn = drawnOf("ab00", answer({ children: [child], dropped: [gone] }), "brief", false);
  assert.deepEqual(drawn.children, [{ id: "c1", number: "1.1", mark: "◎", line: "Store likes", state: "review", count: "1/3", right: "needs 1.0.1" }]);
  assert.deepEqual(drawn.dropped.map((r) => [r.line, r.mark, r.count]), [["Show them", "✕", null]]);
});

test("no panel: nothing is open, nothing has answered, or the task is gone", () => {
  assert.equal(drawnOf(null, null, "brief", false).head, null);
  assert.equal(drawnOf("ab12", null, "brief", false).gone, null, "no answer yet is not a gone task");
  const gone = drawnOf("ab12", { store: true, message: "no task ab12", task: null }, "log", false);
  assert.equal(gone.gone, "no task ab12");
  assert.equal(gone.head, null);
  assert.equal(gone.tab, "log");
  assert.equal(drawnOf("ab12", answer(), "brief", true).copied, true);
});
