import assert from "node:assert/strict";
import { test } from "node:test";

import type { Events } from "@vnoc/shared/messages";

import { Tasks, type TasksDeps } from "./tasks.ts";

// What the host's holder of tasks does that needs no VS Code: it asks the core and passes the answer as it is, holds the selection, tells the pages.

function holder(answers: ((method: string, params?: object) => unknown)[] = []) {
  const said: { name: string; data: unknown }[] = [];
  const asked: { method: string; params?: object }[] = [];
  let canvas = 0;
  let sections = 0;
  const pages: { focus?: string; turn?: boolean }[] = [];
  const bar: (number | null)[] = [];
  const deps: TasksDeps = {
    request: async (method, params) => {
      asked.push({ method, params });
      const answer = answers.shift();
      if (!answer) throw new Error("nothing was to be asked");
      return answer(method, params);
    },
    emit: <E extends "tasksChanged" | "taskSelected" | "tasksShow">(name: E, data: Events[E]) => void said.push({ name, data }),
    showCanvas: () => void canvas++,
    showPage: (opts) => void pages.push(opts),
    sleep: async () => {},
    statusBar: (count) => void bar.push(count),
    showSection: () => void sections++,
  };
  return { tasks: new Tasks(deps), said, asked, bar, pages, canvasCount: () => canvas, sectionCount: () => sections };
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

test("a selected task is told to the pages, and brings the canvas up; the same task clicked again outside the page is told again, for a panel that was closed; the task going is told", () => {
  const { tasks, said, canvasCount } = holder();
  assert.equal(tasks.selected(), null);
  tasks.select("ab12");
  tasks.select("ab12");
  assert.equal(tasks.selected(), "ab12");
  assert.deepEqual(said, [{ name: "taskSelected", data: { id: "ab12" } }, { name: "taskSelected", data: { id: "ab12" } }], "a panel's ✕ keeps the task selected: its row again is news to that panel");
  assert.equal(canvasCount(), 2, "the canvas comes up whenever a task is selected");
  // a click on the page selects and says where it was; the same task again there says nothing new
  tasks.select("cd34", "page");
  tasks.select("cd34", "page");
  assert.deepEqual(said.slice(2), [{ name: "taskSelected", data: { id: "cd34", from: "page" } }]);
  assert.equal(canvasCount(), 2, "a click on the page brings nothing up");
  tasks.select(null);
  assert.equal(tasks.selected(), null);
  assert.deepEqual(said.at(-1), { name: "taskSelected", data: { id: null } });
  assert.equal(canvasCount(), 2, "the task going opens nothing");
});

test("the store moved: the pages are told to ask again", () => {
  const { tasks, said } = holder();
  tasks.changed(7);
  assert.deepEqual(said, [{ name: "tasksChanged", data: { rev: 7 } }]);
});

const turn = (count: number) => ({ store: true, rev: 1, message: null, count, rows: [] });

test("the status bar has the core's count, and none when nothing waits for you", async () => {
  const { tasks, bar, asked } = holder([() => turn(3), () => turn(0), () => ({ ...turn(0), store: false })]);
  await tasks.refresh();
  assert.equal(tasks.count(), 3);
  await tasks.refresh();
  await tasks.refresh();
  assert.deepEqual(bar, [3, null, null]);
  assert.deepEqual(asked.map((a) => a.method), ["vnoc/tasksTurn", "vnoc/tasksTurn", "vnoc/tasksTurn"]);
});

test("a store that moved asks the count again, and the pages are told first", async () => {
  const { tasks, bar, said } = holder([() => turn(2)]);
  tasks.changed(7);
  assert.deepEqual(said, [{ name: "tasksChanged", data: { rev: 7 } }]);
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(bar, [2]);
});

test("a core that does not answer leaves the bar as it was", async () => {
  const { tasks, bar } = holder([() => Promise.reject(new Error("the core is not running"))]);
  await tasks.refresh();
  assert.deepEqual(bar, []);
});

test("a click in the status bar shows the section on Your turn", () => {
  const { tasks, said, sectionCount } = holder();
  tasks.showTurn();
  assert.equal(sectionCount(), 1);
  assert.deepEqual(said, [{ name: "tasksShow", data: { filter: "turn" } }]);
});

test("a click on the Tasks page selects and brings nothing else up; the status bar opens the page on Your turn", () => {
  const { tasks, said, canvasCount, pages } = holder();
  tasks.select("ab12", "page");
  assert.equal(tasks.selected(), "ab12");
  assert.equal(canvasCount(), 0, "nothing opens by itself: a click selects, and never moves you to another tab");
  assert.deepEqual(said, [{ name: "taskSelected", data: { id: "ab12", from: "page" } }], "the other surfaces are told, and where the click was");
  tasks.showTurnOnPage();
  tasks.openPage({ focus: "k1a0" });
  assert.deepEqual(pages, [{ turn: true }, { focus: "k1a0" }]);
});

test("the List is asked of the core with what the page asked, and handed back as it came", async () => {
  const view = { store: true, rev: 4, groups: [] };
  const { tasks, asked } = holder([() => view]);
  const got = await tasks.list({ focus: "k1a0", group: "file", show: "leaves" });
  assert.equal(got, view as never);
  assert.deepEqual(asked, [{ method: "vnoc/tasksList", params: { focus: "k1a0", group: "file", show: "leaves" } }]);
});

test("the Overview is asked of the core for where the page is, and handed back as it came; the core's ask again is asked again", async () => {
  const view = { store: true, rev: 4, head: { title: "Miniblog" } };
  const again = Object.assign(new Error("the index is being read"), { data: { askAgain: true } });
  const { tasks, asked } = holder([() => Promise.reject(again), () => view]);
  const got = await tasks.overview({ focus: "k1a0" });
  assert.equal(got, view as never);
  assert.deepEqual(asked, [
    { method: "vnoc/tasksOverview", params: { focus: "k1a0" } },
    { method: "vnoc/tasksOverview", params: { focus: "k1a0" } },
  ]);
});
