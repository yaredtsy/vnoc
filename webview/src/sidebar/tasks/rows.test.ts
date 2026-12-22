import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskRow, TasksTree } from "@vnoc/shared/tasks.ts";

import { controlsOf, focusSteps, revealOf, rowsAbove, taskKey, unfolded, visibleRows } from "./rows.ts";

// What the page makes of the core's rows: which are on screen, and what a key does. The rows are the core's; a table of them is enough.

const row = (id: string, depth: number, parent: string | null, has_children: boolean): TaskRow => ({
  id, number: null, parent, depth, kind: has_children ? "parent" : "leaf", mark: "○", state: "ready", role: null, line: id, description: null, description_from: null, kind_icon: null, right: null, done: null, all: null, dropped: 0, has_children, node: null, bar: [], chips: [], held_by: null,
  allows: { add: !(depth > 0 && !has_children), title: true, description: true, why: depth > 0 && !has_children, assigned: true, no_code: true, documents: true, moves: depth > 0 },
});

// likes (store (like, save), show (rank)), follows (user)
const ROWS = [row("likes", 0, null, true), row("store", 1, "likes", true), row("like", 2, "store", false), row("save", 2, "store", false), row("show", 1, "likes", true), row("rank", 2, "show", false), row("follows", 0, null, true), row("user", 1, "follows", false)];
const ids = (rows: readonly TaskRow[]) => rows.map((r) => r.id);

test("folded, the tasks are what is on screen; unfolding shows one level at a time", () => {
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
  assert.equal(taskKey("ArrowLeft", 3, rows, open), null, "a task that is folded has no parent");
});

test("Enter and Space select the row that has the focus", () => {
  const rows = visibleRows(ROWS, new Set(["likes"]));
  assert.deepEqual(taskKey("Enter", 1, rows, new Set(["likes"])), { type: "select", id: "store" });
  assert.deepEqual(taskKey(" ", 0, rows, new Set(["likes"])), { type: "select", id: "likes" });
  assert.equal(taskKey("Enter", -1, rows, new Set(["likes"])), null);
  assert.equal(taskKey("a", 0, rows, new Set()), null);
  assert.equal(taskKey("Enter", 0, [], new Set()), null);
});

test("Enter on the selected parent focuses on it; on a leaf, and Space, only select", () => {
  const open = new Set(["likes"]);
  const rows = visibleRows(ROWS, open);
  assert.deepEqual(taskKey("Enter", 0, rows, open, "likes"), { type: "zoom", id: "likes" });
  assert.deepEqual(taskKey("Enter", 0, rows, open, "store"), { type: "select", id: "likes" });
  assert.deepEqual(taskKey(" ", 0, rows, open, "likes"), { type: "select", id: "likes" });
  const deep = new Set(["likes", "store"]);
  assert.deepEqual(taskKey("Enter", 2, visibleRows(ROWS, deep), deep, "like"), { type: "select", id: "like" });
});

test("the focus bar's path is the project, the way to all tasks, then the core's crumbs under it", () => {
  const crumb = (id: string, text: string, project: boolean) => ({ id, number: null, title: text, text, project });
  assert.deepEqual(focusSteps("Miniblog", [crumb("top", "Miniblog", true), crumb("likes", "1 Add likes", false), crumb("store", "1.1 Store likes", false)]).map((s) => [s.label, s.depth, s.to]), [["Miniblog", 0, null], ["1 Add likes", 1, "likes"], ["1.1 Store likes", 2, "store"]]);
  // a plan with several tops has no project crumb: the project's name is still the way back
  assert.deepEqual(focusSteps("shop", [crumb("likes", "1 Add likes", false)]).map((s) => [s.label, s.to]), [["shop", null], ["1 Add likes", "likes"]]);
});

test("`+` adds under a row that takes a child and `m` moves a row that moves; a row that does not has neither key and neither control", () => {
  assert.deepEqual(taskKey("+", 1, ROWS, new Set()), { type: "add", id: "store" });
  assert.equal(taskKey("+", 2, ROWS, new Set()), null, "a leaf takes no child");
  assert.deepEqual(taskKey("m", 2, ROWS, new Set()), { type: "moveTo", id: "like" });
  assert.equal(taskKey("m", 0, ROWS, new Set()), null, "a task does not move");
  assert.deepEqual(controlsOf(ROWS[1]), ["add", "move"]);
  assert.deepEqual(controlsOf(ROWS[2]), ["move"]);
  assert.deepEqual(controlsOf(ROWS[0]), ["add"]);
});

test("the rows above a row are the core's parents, from the top", () => {
  assert.deepEqual(rowsAbove(ROWS, "save"), ["likes", "store"]);
  assert.deepEqual(rowsAbove(ROWS, "likes"), []);
  assert.equal(rowsAbove(ROWS, "nowhere"), null);
  // under a focus the top rows name the focus as their parent: it is no row, and the walk stops there
  assert.deepEqual(rowsAbove([row("store", 0, "likes", true), row("like", 1, "store", false)], "like"), ["store"]);
});

test("a selected task is shown in the tree: its parents unfolded in the list on screen; a list that does not hold it gives way to All; the rows of another focus are waited for", () => {
  const tree = (rows: readonly TaskRow[], focus: string | null = null) => ({ rows, focus }) as TasksTree;
  const whole = tree(ROWS);
  const turn = { ids: ["user"], under: null };
  // the tasks on a node: the ones that touch it, with their parents
  const about = tree(ROWS.filter((r) => ["likes", "store", "save"].includes(r.id)));
  assert.deepEqual(revealOf("save", null, "all", whole, null, null, null), { type: "show", above: ["likes", "store"] });
  assert.deepEqual(revealOf("save", null, "turn", whole, turn, null, null), { type: "all" });
  assert.deepEqual(revealOf("user", null, "turn", whole, turn, null, null), { type: "show", above: [] });
  assert.deepEqual(revealOf("save", null, "node", whole, null, "blog", about), { type: "show", above: ["likes", "store"] });
  assert.deepEqual(revealOf("rank", null, "node", whole, null, "blog", about), { type: "all" });
  assert.deepEqual(revealOf("save", null, "node", whole, null, null, null), { type: "all" }, "no node is selected: the list holds nothing");
  // not there yet: the tree, the list of the filter, and the rows of the focus it now has
  assert.deepEqual(revealOf("save", null, "all", null, null, null, null), { type: "wait" });
  assert.deepEqual(revealOf("save", null, "all", tree(ROWS, "follows"), null, null, null), { type: "wait" }, "the focus was cleared: its whole tree is on the way");
  assert.deepEqual(revealOf("save", null, "turn", whole, { ids: [], under: "follows" }, null, null), { type: "wait" });
  assert.deepEqual(revealOf("save", null, "node", whole, null, "blog", null), { type: "wait" });
  // no row anywhere: dropped, gone, or the focused task itself
  assert.deepEqual(revealOf("gone", null, "turn", whole, turn, null, null), { type: "none" });
});
