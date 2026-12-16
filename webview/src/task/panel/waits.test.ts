import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskRow, TaskSections, TaskWaitItem } from "@vnoc/shared/tasks.ts";
import { waitGroupKey } from "./waits.ts";

const row = (id: string, number: string) => ({ id, number }) as TaskRow;
const leaf = (id: string, number: string): TaskWaitItem => ({ kind: "row", row: row(id, number), reason: { words: "reads", node: null, more: 0 } });
const group = (id: string, number: string, items: TaskWaitItem[]): TaskWaitItem => ({ kind: "group", row: row(id, number), count: items.length, words: `${items.length} wait for this`, items });

const sections = (waits: TaskWaitItem[], waitedBy: TaskWaitItem[]) => ({ waits_for: { tree: waits, flat: [] }, waited_for_by: { tree: waitedBy, flat: [] } }) as unknown as TaskSections;

test("a group is found by its task's number, at any depth, in either block", () => {
  const s = sections([group("g1", "2", [leaf("a", "2.0.1")])], [leaf("r", "4.0.2"), group("g5", "5", [group("g50", "5.0", [leaf("x", "5.0.1")])])]);
  assert.equal(waitGroupKey(s, "2"), "waits-for:g1");
  assert.equal(waitGroupKey(s, "5"), "waited-for-by:g5");
  assert.equal(waitGroupKey(s, "5.0"), "waited-for-by:g50");
});

test("a row is no group, and a number nobody has is none", () => {
  const s = sections([], [leaf("r", "4.0.2"), group("g5", "5", [leaf("x", "5.0.1")])]);
  assert.equal(waitGroupKey(s, "4.0.2"), null);
  assert.equal(waitGroupKey(s, "5.0.1"), null);
  assert.equal(waitGroupKey(s, "9"), null);
});
