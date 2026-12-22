import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskAnswer, TaskRow, TaskSections } from "@vnoc/shared/tasks.ts";

import { controlsOf, drawnOf } from "./drawn.ts";

// What the panel tells the suite it drew: the core's words, as they were drawn.

const row = (over: Partial<TaskRow>): TaskRow => ({ id: "ab12", number: "1.1.2", parent: "ab00", depth: 0, kind: "leaf", mark: "◐", state: "doing", role: "+", line: "save_like", description: "keep one like", description_from: null, kind_icon: null, right: null, done: null, all: null, dropped: 0, has_children: false, node: { address: "blog/store/likes.py::save_like", name: "save_like", kind: "function" }, bar: [], chips: [], held_by: "claude-A", allows: { add: false, title: true, description: true, why: true, assigned: true, no_code: true, documents: true, moves: true }, ...over });
const sections = (over: Partial<TaskSections> = {}): TaskSections => ({
  proposed: [],
  started: null,
  sent_back: null,
  handoff: null,
  changed_since: [],
  description: "keep one like",
  description_from: null,
  write: [{ role: "creates", word: "creates", mark: "+", node: { address: "blog/store/likes.py::save_like", name: "save_like", kind: "function" }, file: "blog/store/likes.py", why: null, place: { kind: "planned", text: "planned" }, implied: [], edit: false }],
  reads: [{ role: "reads", word: "reads", mark: "·", node: { address: "blog/models/like.py::Like", name: "Like", kind: "class" }, file: "blog/models/like.py", why: "what a like holds", place: { kind: "planned", text: "planned 1.1.1 · waits for it" }, implied: [], edit: true }],
  about: [],
  waits_for: { tree: [{ kind: "row", row: row({ id: "c0", number: "1.0.1", line: "likes.py", mark: "○", state: "ready", held_by: null }), reason: { words: "creates its file", node: null, more: 0 } }], flat: [{ row: row({ id: "c0", number: "1.0.1", line: "likes.py", mark: "○", state: "ready", held_by: null }), reason: { words: "creates its file", node: null, more: 0 } }] },
  waited_for_by: { tree: [], flat: [] },
  meets: [],
  check: null,
  rules: [{ lines: ["stage files by path"], from: "the project", source: { kind: "task", id: "m0a1" } }],
  documents: { docs: [], unknown: [] },
  fields: { id: "ab12", kind: null, labels: [], made: { by: "you", when: "2026-12-01 09:30", how: "plan" }, skills: [], assigned: null, assigned_from: null, no_code: false, no_code_from: null, kind_icon: null, kind_description: null, assigned_kind: null, no_code_kind: null, lines: [], instructions: [] },
  ...over,
});
const answer = (over: Partial<NonNullable<TaskAnswer["task"]>> = {}): TaskAnswer => ({
  store: true,
  message: null,
  task: { row: row({}), under: "Miniblog › 1 Add likes", handover: "Work on task ab12: run `vnoc task show ab12` first", holder: "claude-A has it", brief: {}, sections: sections(), counts: { write: 1, reads: 1, about: 0, waits_for: 1, waited_for_by: 0, meets: 0, under: 0, dropped: 0, rules: 1, documents: 0 }, agent_brief: " 1.1.2  + save_like\n", agent_size: "5 tokens (est.)", children: [], dropped: [], plan: null, buttons: [], title: "", log: [{ id: "e1", at: "2026-12-01T09:30:00Z", when: "2026-12-01 09:30", by: "you", kind: "made", text: "plan" }], log_problems: [], ...over },
});

test("a panel says its head, its sections and its log as the core gave them", () => {
  const drawn = drawnOf("ab12", answer(), "brief", false, []);
  assert.deepEqual(drawn.head, { number: "1.1.2", mark: "◐", role: "+", line: "save_like", state: "doing", held: "claude-A", node: "blog/store/likes.py::save_like" });
  assert.equal(drawn.holder, "claude-A has it");
  assert.equal(drawn.sections?.description, "keep one like");
  assert.equal(drawn.sections?.descriptionFrom, null, "its own");
  assert.deepEqual(drawn.sections?.write.map((t) => [t.word, t.name, t.kind, t.file, t.place, t.edit]), [["creates", "save_like", "function", "blog/store/likes.py", "planned", false]]);
  assert.deepEqual(drawn.sections?.reads.map((t) => [t.word, t.name, t.why, t.place, t.edit]), [["reads", "Like", "what a like holds", "planned 1.1.1 · waits for it", true]]);
  assert.deepEqual(drawn.sections?.about, []);
  assert.deepEqual(drawn.sections?.waitsFor, [{ number: "1.0.1", line: "likes.py", mark: "○", named: "save_like", reason: "creates its file", node: null, more: 0 }]);
  assert.deepEqual(drawn.sections?.rules, [{ lines: ["stage files by path"], from: "the project", source: "task:m0a1" }]);
  assert.deepEqual(drawn.log, [{ when: "2026-12-01 09:30", by: "you", kind: "made", text: "plan" }]);
  assert.equal(drawn.gone, null);
  assert.equal(drawn.tab, "brief");
});

test("what is set in the editor's font is what the page says it drew", () => {
  assert.deepEqual(drawnOf("ab12", answer(), "brief", false, ["save_like", "blog/store/likes.py"]).mono, ["save_like", "blog/store/likes.py"]);
});

test("a parent's children and the ones dropped under it are rows with their counts and their bars", () => {
  const child = row({ id: "c1", number: "1.1", kind: "parent", line: "Store likes", mark: "◎", state: "review", done: 1, all: 3, node: null, bar: [{ state: "done", mark: "✓", count: 1 }, { state: "review", mark: "◎", count: 2 }], right: { kind: "needs", text: "needs 1.0.1" } });
  const gone = row({ id: "c2", number: "1.2", line: "Show them", mark: "✕", state: "dropped", node: null });
  const drawn = drawnOf("ab00", answer({ children: [child], dropped: [gone] }), "brief", false, []);
  assert.deepEqual(drawn.children, [{ id: "c1", number: "1.1", mark: "◎", line: "Store likes", state: "review", count: "1/3", right: "needs 1.0.1", bar: ["1 done", "2 review"] }]);
  assert.deepEqual(drawn.dropped.map((r) => [r.line, r.mark, r.count]), [["Show them", "✕", null]]);
});

test("no panel: nothing is open, nothing has answered, or the task is gone", () => {
  assert.equal(drawnOf(null, null, "brief", false, []).head, null);
  assert.equal(drawnOf("ab12", null, "brief", false, []).gone, null, "no answer yet is not a gone task");
  assert.equal(drawnOf("ab12", null, "brief", false, []).sections, null);
  const gone = drawnOf("ab12", { store: true, message: "no task ab12", task: null }, "log", false, []);
  assert.equal(gone.gone, "no task ab12");
  assert.equal(gone.head, null);
  assert.equal(gone.tab, "log");
  assert.equal(drawnOf("ab12", answer(), "brief", true, []).copied, true);
});

test("a proposed task says its summary and the buttons it has, in the order the core gave them", () => {
  const drawn = drawnOf(
    "ab00",
    answer({
      plan: { leaves: 4, changes: 6, creates: 1, adds: 0, removes: 0, reads: 3, text: "4 leaves · changes 6 nodes · creates 1 · reads 3" },
      buttons: [
        { verb: "approve", label: "Approve", primary: true, ask: null },
        { verb: "send-back", label: "Send back", primary: false, ask: { kind: "line", prompt: "What should change?" } },
      ],
    }),
    "brief",
    false,
    [],
  );
  assert.equal(drawn.plan, "4 leaves · changes 6 nodes · creates 1 · reads 3");
  assert.deepEqual(drawn.buttons, [{ verb: "approve", label: "Approve", primary: true }, { verb: "send-back", label: "Send back", primary: false }]);
  assert.deepEqual(drawnOf("ab12", answer(), "brief", false, []).buttons, [], "a task with no verbs draws no button");
});

test("a description that is the one above is said with the task it is from; the task's own is from no one", () => {
  const above = sections({ description: "where a like lives, and how it is counted", description_from: { id: "ab00", title: "Store likes" } });
  const drawn = drawnOf("ab12", answer({ sections: above }), "brief", false, []);
  assert.equal(drawn.sections?.description, "where a like lives, and how it is counted");
  assert.equal(drawn.sections?.descriptionFrom, "Store likes");
  assert.equal(drawnOf("ab12", answer({ sections: sections({ description: null }) }), "brief", false, []).sections?.description, null, "none anywhere above: none");
});

test("who it is assigned to, and that it writes no code, are said with the task each is from; the task's own is from no one", () => {
  const fields = { id: "ab12", kind: null, labels: [], made: null, skills: [], assigned: "claude", assigned_from: { id: "ab00", title: "Miniblog" }, no_code: true, no_code_from: null, kind_icon: null, kind_description: null, assigned_kind: null, no_code_kind: null, lines: [], instructions: [] };
  const drawn = drawnOf("ab12", answer({ sections: sections({ fields }) }), "brief", false, []);
  assert.deepEqual([drawn.sections?.fields.assigned, drawn.sections?.fields.assignedFrom], ["claude", "Miniblog"]);
  assert.deepEqual([drawn.sections?.fields.noCode, drawn.sections?.fields.noCodeFrom], [true, null]);
});

test("the panel draws a control for each edit the core allows, and none for one it does not: a part reads nothing so has no why", () => {
  const allows = (over: Partial<TaskRow["allows"]>): Partial<TaskRow> => ({ allows: { add: true, title: true, description: true, why: false, assigned: true, no_code: true, documents: true, moves: true, ...over } });
  assert.deepEqual(drawnOf("ab12", answer(), "brief", false, []).controls, ["title", "description", "why", "documents"], "a leaf that reads");
  assert.deepEqual(drawnOf("ab00", answer({ row: row(allows({})) }), "brief", false, []).controls, ["title", "description", "documents"], "a part");
  assert.deepEqual(controlsOf(answer({ row: row(allows({ title: false, description: false, documents: false })) }).task), [], "a task the core allows no edit of");
  assert.deepEqual(controlsOf(null), []);
  const drawn = drawnOf("ab12", answer({ title: "Save a like" }), "brief", false, []);
  assert.equal(drawn.title, "Save a like");
});

test("the lines a kind brings are said with the kind and the task each is from, and the instructions with theirs", () => {
  const fields = {
    id: "ab12", kind: "bug", kind_icon: "bug", kind_description: "something is wrong, and is put right", labels: [], made: null, skills: [], assigned: null, assigned_from: null, assigned_kind: null, no_code: false, no_code_from: null, no_code_kind: null,
    lines: [
      { name: "review", text: "reviewed when it closes", from: { id: "ab00", title: "Fix likes" }, kind: "bug" },
      { name: "branch", text: "fix-likes", from: { id: "ab00", title: "Fix likes" }, kind: null },
    ],
    instructions: [{ text: "Write the failing test first.", kind: "bug", from: { id: "ab00", title: "Fix likes" } }],
  };
  const drawn = drawnOf("ab12", answer({ sections: sections({ fields }) }), "brief", false, []);
  assert.equal(drawn.sections?.fields.kindIcon, "bug");
  assert.deepEqual(drawn.sections?.fields.lines, [
    { name: "review", text: "reviewed when it closes", from: "Fix likes", kind: "bug" },
    { name: "branch", text: "fix-likes", from: "Fix likes", kind: null },
  ]);
  assert.deepEqual(drawn.sections?.fields.instructions, [{ text: "Write the failing test first.", kind: "bug", from: "Fix likes" }]);
});

test("the documents block is drawn as the core gave it: one list in the core's order, each with its place and where it is from, and the control is the core's allow", () => {
  const docs = [
    { n: 1, kind: "file" as const, name: "plan.md", at: "plan.md", doc: "plan.md", text: "the words", lines: 1, always: false, why: null, from: null, missing: false, page: false },
    { n: 2, kind: "path" as const, name: "the store flow", at: "docs/flow/store.html", doc: "the store flow", text: null, lines: 0, always: false, why: null, from: null, missing: false, page: true },
    { n: 3, kind: "file" as const, name: "likes-flow.html", at: "likes-flow.html", doc: "likes-flow.html", text: "<p>the path of a like</p>", lines: 1, always: false, why: null, from: null, missing: false, page: true },
    { n: null, kind: "file" as const, name: "rules.md", at: "rules.md", doc: null, text: "stage files by path", lines: 1, always: true, why: null, from: { id: "m0a1", title: "Miniblog" }, missing: false, page: false },
    { n: null, kind: "path" as const, name: "style", at: "docs/style.md", doc: null, text: null, lines: 0, always: false, why: "how it is written", from: { id: "m0a1", title: "Miniblog" }, missing: false, page: false },
  ];
  const drawn = drawnOf("ab12", answer({ sections: sections({ documents: { docs, unknown: ["nowhere"] } }) }), "brief", false, [], { blocks: [], docsShown: [{ file: "plan.md", lines: 8 }], viewer: null, notShown: [] });
  assert.deepEqual(drawn.sections?.documents.docs.map((d) => [d.n, d.at, d.doc, d.always, d.from, d.page]), [
    [1, "plan.md", "plan.md", false, null, false],
    [2, "docs/flow/store.html", "the store flow", false, null, true],
    [3, "likes-flow.html", "likes-flow.html", false, null, true],
    [null, "rules.md", null, true, "Miniblog", false],
    [null, "docs/style.md", null, false, "Miniblog", false],
  ]);
  assert.deepEqual(drawn.sections?.documents.unknown, ["nowhere"]);
  assert.deepEqual(drawn.docsShown, [{ file: "plan.md", lines: 8 }]);
  assert.ok(drawn.controls.includes("documents"));
});
