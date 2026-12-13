import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskAnswer, TaskRow } from "@vnoc/shared/tasks.ts";

import { controlsOf, drawnOf } from "./drawn.ts";

// What the panel tells the suite it drew: the core's words, as they were drawn.

const row = (over: Partial<TaskRow>): TaskRow => ({ id: "ab12", number: "1.1.2", parent: "ab00", depth: 0, kind: "leaf", mark: "◐", state: "doing", role: "+", line: "save_like", right: null, done: null, all: null, dropped: 0, has_children: false, held_by: "claude-A", allows: { add: false, title: true, why: true, plan: true, moves: true }, ...over });
const answer = (over: Partial<NonNullable<TaskAnswer["task"]>> = {}): TaskAnswer => ({
  store: true,
  message: null,
  task: { row: row({}), under: "Miniblog › 1 Add likes", handover: "Work on task ab12: run `vnoc task show ab12` first", words: "keep one like", brief: {}, parts: [{ name: "WRITE", lines: ["+ blog/store/likes.py::save_like"] }], children: [], dropped: [], plan: null, widest: [], buttons: [], title: "", touches: [{ role: "creates", node: "blog/store/likes.py::save_like", why: "keep one like" }], log: [{ id: "e1", at: "2026-12-01T09:30:00Z", when: "2026-12-01 09:30", by: "you", kind: "made", text: "plan" }], log_problems: [], ...over },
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

test("a proposed task says its summary, its widest ripples and the buttons it has, in the order the core gave them", () => {
  const drawn = drawnOf(
    "ab00",
    answer({
      plan: { leaves: 4, changes: 6, creates: 1, adds: 0, removes: 0, reads: 3, text: "4 leaves · changes 6 nodes · creates 1 · reads 3" },
      widest: [{ id: "r1", number: "1.2.1↳", leaf: "1.2.1 save_like", nodes: 4, why: "what hangs on it", said: "a renamed field breaks every user at once" }],
      buttons: [
        { verb: "approve", label: "Approve", primary: true, ask: null },
        { verb: "send-back", label: "Send back", primary: false, ask: { kind: "line", prompt: "What should change?" } },
      ],
    }),
    "brief",
    false,
  );
  assert.equal(drawn.plan, "4 leaves · changes 6 nodes · creates 1 · reads 3");
  assert.deepEqual(drawn.widest, [{ number: "1.2.1↳", leaf: "1.2.1 save_like", nodes: 4, why: "what hangs on it", said: "a renamed field breaks every user at once" }]);
  assert.deepEqual(drawn.buttons, [{ verb: "approve", label: "Approve", primary: true }, { verb: "send-back", label: "Send back", primary: false }]);
  assert.deepEqual(drawnOf("ab12", answer(), "brief", false).buttons, [], "a task with no verbs draws no button");
});

test("the panel draws a control for each edit the core allows, and none for one it does not: a part has no why, a ripple no words", () => {
  const allows = (over: Partial<TaskRow["allows"]>): Partial<TaskRow> => ({ allows: { add: true, title: true, why: false, plan: true, moves: true, ...over } });
  assert.deepEqual(drawnOf("ab12", answer(), "brief", false).controls, ["title", "why", "plan"], "a leaf");
  assert.deepEqual(drawnOf("ab00", answer({ row: row(allows({})) }), "brief", false).controls, ["title", "plan"], "a part");
  assert.deepEqual(controlsOf(answer({ row: row(allows({ title: false, plan: false })) }).task), [], "a ripple");
  assert.deepEqual(controlsOf(null), []);
  const drawn = drawnOf("ab12", answer({ title: "Save a like" }), "brief", false);
  assert.equal(drawn.title, "Save a like");
  assert.deepEqual(drawn.touches, [{ role: "creates", node: "blog/store/likes.py::save_like", why: "keep one like" }]);
});
