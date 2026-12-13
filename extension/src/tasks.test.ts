import assert from "node:assert/strict";
import { test } from "node:test";

import type { Events } from "@vnoc/shared/messages";

import { Tasks, type TasksDeps } from "./tasks.ts";

// What the host's holder of tasks does that needs no VS Code: it asks the core and passes the answer as it is, holds the selection, tells the pages.

function holder(answers: ((method: string, params?: object) => unknown)[] = []) {
  const said: { name: string; data: unknown }[] = [];
  const asked: { method: string; params?: object }[] = [];
  let canvas = 0;
  const deps: TasksDeps = {
    request: async (method, params) => {
      asked.push({ method, params });
      const answer = answers.shift();
      if (!answer) throw new Error("nothing was to be asked");
      return answer(method, params);
    },
    emit: <E extends "tasksChanged" | "taskSelected">(name: E, data: Events[E]) => void said.push({ name, data }),
    showCanvas: () => void canvas++,
    sleep: async () => {},
  };
  return { tasks: new Tasks(deps), said, asked, canvasCount: () => canvas };
}

test("the tree and a panel are the core's answers as they come, asked of the methods that give them", async () => {
  const tree = { store: true, rev: 3, message: null, rows: [], dropped: 0, problems: [] };
  const answer = { store: true, message: null, task: null };
  const { tasks, asked } = holder([() => tree, () => answer]);
  assert.equal(await tasks.tree(), tree);
  assert.equal(await tasks.panel("ab12"), answer);
  assert.deepEqual(asked, [{ method: "vnoc/tasks", params: undefined }, { method: "vnoc/task", params: { id: "ab12" } }]);
});

test("the core's ask again is asked again, and any other refusal is the caller's", async () => {
  const again = Object.assign(new Error("the index is being read"), { data: { askAgain: true } });
  const { tasks, asked } = holder([() => Promise.reject(again), () => ({ store: false, rev: 0, message: "no tasks yet", rows: [], dropped: 0, problems: [] })]);
  assert.equal((await tasks.tree()).store, false);
  assert.equal(asked.length, 2);
  const refused = holder([() => Promise.reject(new Error("the core is not running"))]);
  await assert.rejects(refused.tasks.tree(), /not running/);
});

test("a selected task is told to the pages once, and brings the canvas up; the ✕ closes it", () => {
  const { tasks, said, canvasCount } = holder();
  assert.equal(tasks.selected(), null);
  tasks.select("ab12");
  tasks.select("ab12");
  assert.equal(tasks.selected(), "ab12");
  assert.deepEqual(said, [{ name: "taskSelected", data: { id: "ab12" } }], "the same task is not news");
  assert.equal(canvasCount(), 2, "the canvas comes up whenever a task is selected, as the click on a selected row wants the panel back");
  tasks.select(null);
  assert.equal(tasks.selected(), null);
  assert.equal(said.length, 2);
  assert.deepEqual(said[1], { name: "taskSelected", data: { id: null } });
  assert.equal(canvasCount(), 2, "closing does not open anything");
});

test("the store moved: the pages are told to ask again", () => {
  const { tasks, said } = holder();
  tasks.changed(7);
  assert.deepEqual(said, [{ name: "tasksChanged", data: { rev: 7 } }]);
});
