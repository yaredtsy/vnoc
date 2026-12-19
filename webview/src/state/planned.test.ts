import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskGhost, TaskMarkRow, TaskNodeMarks, TaskNodes } from "@vnoc/shared/tasks.ts";
import { canvasNote, ghostTip, lensOf, markLine, markParts, sidebarNote } from "./planned.ts";

const row = (over: Partial<TaskMarkRow>): TaskMarkRow => ({ task: "t", number: "1.2.2", role: "changes", mark: "✎", how: "writes", state: "waiting", state_mark: "⊘", line: "rank by the count of likes", ...over });
const marks = (over: Partial<TaskNodeMarks>): TaskNodeMarks => ({ id: "blog/feed.py::rank_posts", count: 2, tasks: [row({}), row({ number: "3.1", how: "ripple", state: "proposed", line: null })], changes: [{ mark: "✎", number: "1.2.2", task: "t" }], removed: false, planned: 0, planned_words: null, ...over });
const ghost = (id: string): TaskGhost => ({ id, parent: "blog/store", kind: "file", name: id.split("/").pop()!, path: id, qualname: null, state: "planned", number: "1.0.1", words: "planned · 1.0.1", who: null, description: "holds save_like", task: "abcd", implied: false, read_by: [], waited_by: [] });

test("a mark's line leads with the role, `·` for a read and `↳` for a ripple, then the number, the state and the line (the leaf's description, or a read's why)", () => {
  assert.equal(markLine(row({})), "✎ 1.2.2 · waiting — rank by the count of likes");
  assert.equal(markLine(row({ how: "ripple", number: "3.1", line: null, state: "proposed" })), "↳ 3.1 · proposed");
  assert.equal(markLine(row({ how: "reads", mark: "·", number: "1.1.1", state: "review", line: "a like points at a post" })), "· 1.1.1 · review — a like points at a post");
});

test("a node's marks are `▣ n`, what changes it, what is planned in it and its tooltip of lines; a node with nothing says nothing", () => {
  const parts = markParts(marks({}))!;
  assert.deepEqual([parts.chip, parts.changes, parts.planned, parts.removed], ["▣ 2", "✎ 1.2.2", null, false]);
  assert.ok(parts.tip.startsWith("2 open tasks\n✎ 1.2.2 · waiting"));
  const folder = markParts(marks({ count: 0, tasks: [], changes: [], planned: 1, planned_words: "+1 planned" }))!;
  assert.deepEqual([folder.chip, folder.changes, folder.planned], [null, null, "+1 planned"]);
  assert.equal(markParts(undefined), null);
  assert.equal(markParts(marks({ count: 0, tasks: [], changes: [] })), null);
  assert.equal(markParts(marks({ count: 1, tasks: [row({})], removed: true, changes: [{ mark: "−", number: "2.1", task: "x" }] }))!.removed, true);
  assert.ok(markParts(marks({ count: 1, tasks: [row({})] }))!.tip.startsWith("1 open task\n"));
});

test("the lens lights its nodes, rings the one to look at, and dims the rest; a task that lights nothing dims nothing", () => {
  const lit = new Set(["a", "b"]);
  assert.deepEqual(["a", "b", "c"].map((id) => lensOf(lit, "a", id)), ["ring", "lit", "dim"]);
  assert.deepEqual(["a", "c"].map((id) => lensOf(new Set(), null, id)), ["off", "off"]);
  assert.equal(lensOf(lit, null, "a"), "lit");
});

test("a ghost's tooltip says what it is, who makes it, what it is for, and that it is not written", () => {
  assert.equal(ghostTip(ghost("blog/store/likes.py")), "likes.py · file · planned · 1.0.1\nholds save_like\nnot written yet");
});

test("the sidebar's note lists its ghost rows in the list's order and the marks of the rows it has", () => {
  const rows = [{ id: "blog/store", depth: 1 }, { id: "blog/store/likes.py", depth: 2 }, { id: "blog/feed.py::rank_posts", depth: 2 }];
  const note = sidebarNote(rows, new Map([["blog/store/likes.py", ghost("blog/store/likes.py")]]), new Map([["blog/feed.py::rank_posts", marks({})]]));
  assert.deepEqual(note.ghosts, [{ id: "blog/store/likes.py", depth: 2, words: "planned · 1.0.1" }]);
  assert.deepEqual(note.marks, [{ id: "blog/feed.py::rank_posts", count: 2, removed: false, changes: ["✎ 1.2.2"], planned: null, lines: [] }]);
  assert.equal(note.lens, null);
});

test("the canvas's note has the lines of the marks that are open and the lens as it dimmed and ringed the cards it has", () => {
  const cards = [{ id: "a", depth: 0 }, { id: "blog/feed.py::rank_posts", depth: 1 }, { id: "c", depth: 1 }];
  const lit: TaskNodes = { store: true, task: "t1", mode: "ring", ring: "c", nodes: [{ id: "c", kind: "function", ghost: false, mark: "✎", ripple: false, task: "t1", number: "1.1" }, { id: "gone", kind: "function", ghost: true, mark: "+", ripple: false, task: "t1", number: "1.2" }] };
  const m = new Map([["blog/feed.py::rank_posts", marks({})]]);
  const closed = canvasNote(cards, new Map(), m, new Set(), lit, new Set(["c", "gone"]));
  assert.deepEqual(closed.marks[0].lines, []);
  assert.deepEqual(closed.lens, { task: "t1", mode: "ring", lit: ["c"], ringed: "c", dimmed: ["a", "blog/feed.py::rank_posts"] });
  const opened = canvasNote(cards, new Map(), m, new Set(["blog/feed.py::rank_posts"]), null, new Set());
  assert.equal(opened.marks[0].lines.length, 2);
  assert.equal(opened.lens, null);
});
