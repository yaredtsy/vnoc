import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskRow } from "@vnoc/shared/tasks.ts";

import { controlsOf, taskKey, unfolded, visibleRows } from "./rows.ts";

// What the page makes of the core's rows: which are on screen, and what a key does. The rows are the core's; a table of them is enough.

const row = (id: string, depth: number, parent: string | null, has_children: boolean): TaskRow => ({
  id, number: null, parent, depth, kind: depth === 0 ? "unit" : has_children ? "part" : "leaf", mark: "○", state: "ready", role: null, line: id, description: null, description_from: null, right: null, done: null, all: null, dropped: 0, has_children, node: null, bar: [], chips: [], held_by: null,
  allows: { add: !(depth > 0 && !has_children), title: true, description: true, why: depth > 0 && !has_children, assigned: true, no_code: true, plan: true, rules: true, moves: depth > 0 },
});

// likes (store (like, save), show (rank)), follows (user)
const ROWS = [row("likes", 0, null, true), row("store", 1, "likes", true), row("like", 2, "store", false), row("save", 2, "store", false), row("show", 1, "likes", true), row("rank", 2, "show", false), row("follows", 0, null, true), row("user", 1, "follows", false)];
const ids = (rows: readonly TaskRow[]) => rows.map((r) => r.id);

test("folded, the units are what is on screen; unfolding shows one level at a time", () => {
  assert.deepEqual(ids(visibleRows(ROWS, new Set())), ["likes", "follows"]);
  assert.deepEqual(ids(visibleRows(ROWS, new Set(["likes"]))), ["likes", "store", "show", "follows"]);
  assert.deepEqual(ids(visibleRows(ROWS, new Set(["likes", "store"]))), ["likes", "store", "like", "save", "show", "follows"]);
});

test("an answer about a node is all unfolded but what you folded", () => {
  assert.deepEqual(ids(visibleRows(ROWS, unfolded(ROWS, new Set()))), ids(ROWS));
  assert.deepEqual(ids(visibleRows(ROWS, unfolded(ROWS, new Set(["store"])))), ["likes", "store", "show", "rank", "follows", "user"]);
});

test("a row unfolded under a folded one stays hidden until what is above it is unfolded", () => {
  assert.deepEqual(ids(visibleRows(ROWS, new Set(["store", "show"]))), ["likes", "follows"]);
  assert.deepEqual(ids(visibleRows(ROWS, new Set(["follows"]))), ["likes", "follows", "user"]);
});

test("no rows is no rows", () => {
  assert.deepEqual(visibleRows([], new Set()), []);
});

test("the arrows move the focus and never leave the list; Home and End go to the ends", () => {
  const rows = visibleRows(ROWS, new Set(["likes"]));
  assert.deepEqual(taskKey("ArrowDown", 0, rows, new Set(["likes"])), { type: "focus", index: 1 });
  assert.deepEqual(taskKey("ArrowDown", rows.length - 1, rows, new Set(["likes"])), { type: "focus", index: rows.length - 1 });
  assert.deepEqual(taskKey("ArrowUp", 0, rows, new Set(["likes"])), { type: "focus", index: 0 });
  assert.deepEqual(taskKey("ArrowDown", -1, rows, new Set(["likes"])), { type: "focus", index: 0 }, "no focus yet: the first row");
  assert.deepEqual(taskKey("Home", 2, rows, new Set(["likes"])), { type: "focus", index: 0 });
  assert.deepEqual(taskKey("End", 0, rows, new Set(["likes"])), { type: "focus", index: rows.length - 1 });
});

test("→ unfolds a folded row and goes into an unfolded one; ← folds an unfolded row and goes up from a folded one", () => {
  const open = new Set(["likes"]);
  const rows = visibleRows(ROWS, open);
  assert.deepEqual(taskKey("ArrowRight", 0, rows, new Set()), { type: "open", id: "likes" });
  assert.deepEqual(taskKey("ArrowRight", 0, rows, open), { type: "focus", index: 1 });
  const deep = new Set(["likes", "store"]);
  assert.equal(taskKey("ArrowRight", 2, visibleRows(ROWS, deep), deep), null, "a leaf has nothing to unfold");
  assert.deepEqual(taskKey("ArrowLeft", 0, rows, open), { type: "shut", id: "likes" });
  assert.deepEqual(taskKey("ArrowLeft", 1, rows, open), { type: "focus", index: 0 }, "a folded row goes to its parent");
  assert.equal(taskKey("ArrowLeft", 3, rows, open), null, "a unit that is folded has no parent");
});

test("Enter and Space select the row that has the focus", () => {
  const rows = visibleRows(ROWS, new Set(["likes"]));
  assert.deepEqual(taskKey("Enter", 1, rows, new Set(["likes"])), { type: "select", id: "store" });
  assert.deepEqual(taskKey(" ", 0, rows, new Set(["likes"])), { type: "select", id: "likes" });
  assert.equal(taskKey("Enter", -1, rows, new Set(["likes"])), null);
  assert.equal(taskKey("a", 0, rows, new Set()), null);
  assert.equal(taskKey("Enter", 0, [], new Set()), null);
});

test("`+` adds under a row that takes a child and `m` moves a row that moves; a row that does not has neither key and neither control", () => {
  assert.deepEqual(taskKey("+", 1, ROWS, new Set()), { type: "add", id: "store" });
  assert.equal(taskKey("+", 2, ROWS, new Set()), null, "a leaf takes no child");
  assert.deepEqual(taskKey("m", 2, ROWS, new Set()), { type: "moveTo", id: "like" });
  assert.equal(taskKey("m", 0, ROWS, new Set()), null, "a unit does not move");
  assert.deepEqual(controlsOf(ROWS[1]), ["add", "move"]);
  assert.deepEqual(controlsOf(ROWS[2]), ["move"]);
  assert.deepEqual(controlsOf(ROWS[0]), ["add"]);
});
