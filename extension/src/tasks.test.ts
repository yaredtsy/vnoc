import assert from "node:assert/strict";
import { test } from "node:test";

import type { Events } from "@vnoc/shared/messages";

import { Tasks, type TasksDeps } from "./tasks.ts";

// What the host's holder of tasks does that needs no VS Code: it asks the core and passes the answer as it is, holds the selection, tells the pages.

function holder(answers: ((method: string, params?: object) => unknown)[] | ((method: string, params?: object) => unknown) = [], planned = { shown: true }) {
  const kept: { focus: string | null } = { focus: null };
  const said: { name: string; data: unknown }[] = [];
  const asked: { method: string; params?: object }[] = [];
  let canvas = 0;
  let sections = 0;
  const pages: { focus?: string; turn?: boolean }[] = [];
  const bar: (number | null)[] = [];
  let recomposed = 0;
  const deps: TasksDeps = {
    request: async (method, params) => {
      asked.push({ method, params });
      const answer = typeof answers === "function" ? answers : answers.shift();
      if (!answer) throw new Error("nothing was to be asked");
      return answer(method, params);
    },
    emit: <E extends "tasksChanged" | "taskSelected" | "taskRevealed" | "taskFocused" | "tasksShow" | "onCodeChanged">(name: E, data: Events[E]) => void said.push({ name, data }),
    focus: { get: () => kept.focus, set: (focus) => void (kept.focus = focus) },
    plannedShown: { get: () => planned.shown, set: (on) => void (planned.shown = on) },
    recompose: () => void recomposed++,
    showCanvas: () => void canvas++,
    showPage: (opts) => void pages.push(opts),
    sleep: async () => {},
    statusBar: (count) => void bar.push(count),
    showSection: () => void sections++,
  };
  return { tasks: new Tasks(deps), said, asked, bar, pages, canvasCount: () => canvas, sectionCount: () => sections, recomposed: () => recomposed, planned };
}

test("the tree about a node is asked of the core with the node, and the whole tree with none", async () => {
  const tree = { store: true, rev: 3, message: null, rows: [], dropped: 0, problems: [] };
  const { tasks, asked } = holder([() => tree, () => tree]);
  await tasks.tree({ node: "blog/store" });
  await tasks.tree();
  assert.deepEqual(asked, [{ method: "vnoc/tasks", params: { node: "blog/store" } }, { method: "vnoc/tasks", params: undefined }]);
});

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

const told = (said: { name: string; data: unknown }[]) => said.filter((e) => e.name !== "taskRevealed");

test("a selected task is told to the pages, and brings the canvas up; the same task clicked again outside the page is told again, for a panel that was closed; the task going is told", () => {
  const { tasks, said, canvasCount } = holder();
  assert.equal(tasks.selected(), null);
  tasks.select("ab12");
  tasks.select("ab12");
  assert.equal(tasks.selected(), "ab12");
  assert.deepEqual(told(said), [{ name: "taskSelected", data: { id: "ab12" } }, { name: "taskSelected", data: { id: "ab12" } }], "a panel's ✕ keeps the task selected: its row again is news to that panel");
  assert.equal(canvasCount(), 2, "the canvas comes up whenever a task is selected");
  // a click on the page selects and says where it was; the same task again there says nothing new
  tasks.select("cd34", "page");
  tasks.select("cd34", "page");
  assert.deepEqual(told(said).slice(2), [{ name: "taskSelected", data: { id: "cd34", from: "page" } }]);
  assert.equal(canvasCount(), 2, "a click on the page brings nothing up");
  tasks.select(null);
  assert.equal(tasks.selected(), null);
  assert.deepEqual(told(said).at(-1), { name: "taskSelected", data: { id: null } });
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
  assert.deepEqual(told(said), [{ name: "taskSelected", data: { id: "ab12", from: "page" } }], "the other surfaces are told, and where the click was");
  tasks.showTurnOnPage();
  tasks.openPage({ focus: "k1a0" });
  assert.deepEqual(pages, [{ turn: true }, {}]);
  assert.equal(tasks.focus(), "k1a0", "the page is opened on the window's focus, moved there first");
});

test("the window has one focus: moving it keeps it and tells the pages, and moving it to where it is says nothing", () => {
  const { tasks, said, pages } = holder();
  assert.equal(tasks.focus(), null);
  tasks.setFocus("k1a0");
  tasks.setFocus("k1a0");
  tasks.openPage();
  assert.equal(tasks.focus(), "k1a0", "opening the page moves nothing");
  tasks.setFocus(null);
  assert.deepEqual(said, [{ name: "taskFocused", data: { focus: "k1a0" } }, { name: "taskFocused", data: { focus: null } }]);
  assert.deepEqual(pages, [{}]);
});

test("a selected task is shown in the tree: each time, a focus it is outside of moved to the top first; inside it, or the focused task itself, the focus stays", async () => {
  const at = (path: string[]) => () => ({ store: true, task: "ab12", path, mode: "ring", ring: null, nodes: [] });
  const settled = () => new Promise((resolve) => setImmediate(resolve));
  const { tasks, said, asked } = holder([at(["top", "k1a0"]), at(["top", "zz99"]), () => Promise.reject(new Error("the core is not running"))]);
  const seen = () => said.filter((e) => e.name !== "taskSelected").map((e) => `${e.name} ${JSON.stringify(e.data)}`);
  // no focus: nothing to ask, and every click shows the row again (one the user folded away since)
  tasks.select("ab12", "page");
  tasks.select("ab12", "page");
  assert.deepEqual(seen(), ['taskRevealed {"id":"ab12"}', 'taskRevealed {"id":"ab12"}']);
  assert.equal(asked.length, 0);
  tasks.setFocus("k1a0");
  said.length = 0;
  tasks.select("ab12");
  await settled();
  assert.deepEqual([tasks.focus(), seen()], ["k1a0", ['taskRevealed {"id":"ab12"}']], "under the focus: it stays");
  said.length = 0;
  tasks.select("ab12");
  await settled();
  assert.deepEqual([tasks.focus(), seen()], [null, ['taskFocused {"focus":null}', 'taskRevealed {"id":"ab12"}']], "outside it: the focus goes to the top, before the row is shown");
  assert.deepEqual(asked.map((a) => a.method), ["vnoc/taskNodes", "vnoc/taskNodes"]);
  tasks.setFocus("k1a0");
  said.length = 0;
  tasks.select("k1a0");
  await settled();
  assert.deepEqual([tasks.focus(), asked.length], ["k1a0", 2], "the focused task is not outside itself");
  tasks.select("cd34");
  await settled();
  assert.equal(tasks.focus(), "k1a0", "a core that cannot say leaves the focus");
});

test("the tree and Your turn are asked under a focus when one is given", async () => {
  const { tasks, asked } = holder([() => ({}), () => ({}), () => ({})]);
  await tasks.tree({ focus: "k1a0" });
  await tasks.tree({ node: "blog", focus: "k1a0" });
  await tasks.turn({ focus: "k1a0" });
  assert.deepEqual(asked, [{ method: "vnoc/tasks", params: { focus: "k1a0" } }, { method: "vnoc/tasks", params: { node: "blog", focus: "k1a0" } }, { method: "vnoc/tasksTurn", params: { focus: "k1a0" } }]);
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

test("the Order and the Backlog are asked of the core for where the page is, and handed back as they came", async () => {
  const order = { store: true, rev: 4, head: { chain_length: 4 } };
  const backlog = { store: true, rev: 4, lists: [] };
  const { tasks, asked } = holder([() => order, () => backlog]);
  assert.equal(await tasks.order({ focus: "k1a0" }), order as never);
  assert.equal(await tasks.backlog({}), backlog as never);
  assert.deepEqual(asked, [
    { method: "vnoc/tasksOrder", params: { focus: "k1a0" } },
    { method: "vnoc/tasksBacklog", params: {} },
  ]);
});

// ---------------------------------------------------------------------------------------------------------------------------------- tasks on the code (TK25)

const ghost = (id: string, parent: string) => ({ id, parent, kind: "function", name: id.split("::").pop()!, path: id.split("::")[0], qualname: null, state: "planned", number: "1.1", words: "planned · 1.1", who: null, description: null, task: "abcd", implied: false, read_by: [], waited_by: [] });
const onCode = (ghosts: ReturnType<typeof ghost>[]) => ({ store: true, rev: 1, ghosts, marks: [{ id: "blog/feed.py::rank", count: 1, tasks: [], changes: [], removed: false, planned: 0, planned_words: null }] });
const structure = (): any => ({ root: { id: "/", kind: "folder", name: "r", path: "", qualname: null, range: null, syntax_error: false, node_id: null, docs: 0, link: null, children: [{ id: "blog/feed.py", kind: "file", name: "feed.py", path: "blog/feed.py", qualname: null, range: null, syntax_error: false, node_id: null, docs: 0, link: null, children: [] }] }, revision: 1 });

test("the structure is made with the ghosts laid in, and the core is asked once for them until the store or the code moves", async () => {
  const { tasks, asked } = holder([() => onCode([ghost("blog/feed.py::new_one", "blog/feed.py")])]);
  const composed = await tasks.compose(structure());
  assert.deepEqual(composed.root.children[0].children.map((c: any) => c.id), ["blog/feed.py::new_one"]);
  await tasks.compose(structure());
  assert.equal(asked.length, 1, "held: nothing moved");
  assert.equal((await tasks.onCode()).ghosts.length, 1);
  assert.equal(asked.length, 1);
});

test("Show Planned Nodes off: the structure is the code's, and the pages are given no ghost and no mark; on again, the structure is made again and the pages told", async () => {
  const { tasks, said, recomposed, planned } = holder([() => onCode([ghost("blog/feed.py::new_one", "blog/feed.py")])]);
  assert.equal((await tasks.onCode()).ghosts.length, 1);
  tasks.setShown(false);
  assert.equal(planned.shown, false);
  assert.equal(recomposed(), 1, "the structure the host holds is made again");
  assert.deepEqual(said.at(-1), { name: "onCodeChanged", data: { shown: false } });
  const s = structure();
  assert.equal(await tasks.compose(s), s, "no graft: the same structure");
  const off = await tasks.onCode();
  assert.deepEqual([off.ghosts, off.marks], [[], []]);
  tasks.setShown(true);
  assert.equal(recomposed(), 2);
  assert.equal((await tasks.compose(structure())).root.children[0].children.length, 1);
});

test("a move of the store that puts a ghost somewhere else makes the structure again, and one that does not, does not", async () => {
  let ghosts = [ghost("blog/feed.py::a", "blog/feed.py")];
  const { tasks, recomposed, said } = holder((method) => (method === "vnoc/tasksOnCode" ? onCode(ghosts) : { store: true, count: 0, rows: [] }));
  await tasks.compose(structure());
  tasks.changed(2);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(recomposed(), 0, "the same ghosts in the same places");
  ghosts = [ghost("blog/feed.py::a", "blog/feed.py"), ghost("blog/feed.py::b", "blog/feed.py")];
  tasks.changed(3);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(recomposed(), 1);
  assert.ok(said.some((m) => m.name === "onCodeChanged"));
});

test("a core that cannot say leaves the structure as the code has it", async () => {
  const { tasks } = holder([() => Promise.reject(new Error("the core is not running"))]);
  const s = structure();
  assert.equal(await tasks.compose(s), s);
});
