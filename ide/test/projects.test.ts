import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { A, B, PretendLink, until } from "@vnoc/host/pretend.ts";
import { WebSocket } from "ws";

import { createStore } from "../server/editor/store.ts";
import { openHome } from "../server/home.ts";
import { listen } from "../server/main.ts";
import { createProjects, projectId } from "../server/projects.ts";
import type { ToShell } from "../wire.ts";

/** `node:test` runs a test's `after` hooks in the order they were added; what is added here is undone the last first. */
function inReverse(t: TestContext) {
  const undo: (() => unknown)[] = [];
  t.after(async () => {
    for (const one of undo.reverse()) await one();
  });
  return (one: () => unknown) => void undo.push(one);
}

/** A home folder and two project folders, and the projects over pretend cores, each made core recorded. */
function setUp(t: TestContext) {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-projects-")));
  const cleanUp = inReverse(t);
  cleanUp(() => fs.rmSync(tmp, { recursive: true, force: true }));
  const one = path.join(tmp, "one");
  const two = path.join(tmp, "two");
  for (const folder of [one, two]) fs.mkdirSync(folder);
  const home = openHome(path.join(tmp, "home"), () => {});
  const cores: { folder: string; link: PretendLink; stopped: boolean }[] = [];
  /** what a core's end waits for */
  let ending = Promise.resolve();
  const hold = () => {
    let release = () => {};
    ending = new Promise<void>((resolve) => (release = resolve));
    return release;
  };
  /** a server's run */
  const start = (idleMs?: number) => {
    const projects = createProjects({
      home,
      log: () => {},
      tell: () => {},
      idleMs,
      link: (folder, _trusted, log) => {
        const link = new PretendLink();
        log(`a core of ${path.basename(folder)}`);
        const core = { folder, link, stopped: false };
        link.stop = async () => {
          await ending;
          core.stopped = true;
        };
        cores.push(core);
        return link;
      },
    });
    cleanUp(() => projects.stop());
    return projects;
  };
  return { tmp, one, two, home, cores, start, hold, cleanUp };
}

function tab(projects: ReturnType<typeof createProjects>, id: string) {
  const project = projects.open(id);
  assert.ok(project && !("gone" in project));
  const got: ToShell[] = [];
  const line = project.front.connect((m) => got.push(m), []);
  let ids = 0;
  const ask = async (method: string, params?: object) => {
    const mine = ++ids;
    line.receive({ page: "canvas", message: { type: "req", id: mine, method, params } as never });
    const answer = () => got.find((m) => "to" in m && m.message.type === "res" && m.message.id === mine) as { message: { result?: unknown } } | undefined;
    await until(`the answer to ${method}`, () => answer() !== undefined);
    return answer()!.message.result;
  };
  const events = () => got.flatMap((m) => ("to" in m && m.message.type === "event" ? [[m.message.name, m.message.data]] : []));
  return { line, got, ask, events };
}

test("a folder has a row, and a core only when its tab connects", (t) => {
  const { one, two, home, cores, start } = setUp(t);
  const projects = start();
  const row = projects.add(one);
  projects.add(two);
  assert.deepEqual([row.id, row.path, row.trusted], [projectId(one), one, false]);
  assert.match(row.id, /^[0-9a-f]{12}$/);
  assert.equal(projects.open("000000000000"), undefined);
  assert.equal(cores.length, 0);

  const found = projects.open(row.id);
  assert.ok(found && !("gone" in found) && found.name === "one");
  assert.equal(cores.length, 0, "no core before a tab connects");
  tab(projects, row.id);
  assert.deepEqual(cores.map((c) => c.folder), [one], "never the other project's");
  tab(projects, row.id);
  assert.equal(cores.length, 1, "a reload keeps it");

  // opened again: one row still, with the new time
  projects.add(one);
  const kept = JSON.parse(fs.readFileSync(path.join(home.folder, "projects.json"), "utf8"));
  assert.equal(kept.version, 1);
  assert.deepEqual(kept.projects.map((r: { path: string }) => r.path), [one, two]);
  assert.ok(kept.projects[0].lastOpened >= row.lastOpened);
});

test("two projects: each its own core, and an event of one never reaches the other", async (t) => {
  const { one, two, cores, start } = setUp(t);
  const projects = start();
  const first = tab(projects, projects.add(one).id);
  const second = tab(projects, projects.add(two).id);
  await first.ask("structure");
  await second.ask("structure");
  assert.deepEqual(cores.map((c) => c.folder), [one, two]);
  const before = second.got.length;
  cores[0].link.send("vnoc/indexChanged", { revision: 7 });
  assert.ok(first.events().some(([name, data]) => name === "indexChanged" && (data as { revision: number }).revision === 7));
  assert.equal(second.got.length, before);
  await projects.stop();
  assert.deepEqual(cores.map((c) => c.stopped), [true, true]);
});

test("what a window remembers is there in the next run of the server", async (t) => {
  const { one, two, home, start } = setUp(t);
  const projects = start();
  const id = projects.add(one).id;
  const other = projects.add(two).id;
  const first = tab(projects, id);
  await first.ask("structure");
  first.line.receive({ page: "canvas", message: { type: "intent", context: "main", intent: { type: "select", id: A } } as never });
  await projects.stop(); // long before the 500 ms
  assert.ok(fs.existsSync(path.join(home.folder, "windows", `${id}.json`)));

  const again = start();
  const session = (await tab(again, id).ask("session")) as { contexts: { main: { selected: string } } };
  assert.equal(session.contexts.main.selected, A);
  const elsewhere = (await tab(again, other).ask("session")) as { contexts: { main: { selected: string | null } } };
  assert.notEqual(elsewhere.contexts.main.selected, A);
  assert.notEqual(elsewhere.contexts.main.selected, B);
});

test("a folder that is gone is said, its core is stopped, and its row stays", async (t) => {
  const { one, home, cores, start } = setUp(t);
  const projects = start();
  const id = projects.add(one).id;
  tab(projects, id);
  fs.rmSync(one, { recursive: true });
  assert.deepEqual(projects.open(id), { gone: one });
  await projects.stop();
  assert.equal(cores[0].stopped, true);
  assert.equal(JSON.parse(fs.readFileSync(path.join(home.folder, "projects.json"), "utf8")).projects.length, 1);
});

test("a broken projects.json is moved aside, and the server goes on with an empty one", (t) => {
  const { one, home, start } = setUp(t);
  const file = path.join(home.folder, "projects.json");
  for (const text of ["{", '{"version":2,"projects":[]}', '{"version":1,"projects":[{"id":"../x","path":"/","lastOpened":"","trusted":true}]}']) {
    fs.writeFileSync(file, text);
    const projects = start();
    assert.equal(projects.open(projectId(one)), undefined);
    assert.equal(fs.readFileSync(`${file}.broken`, "utf8"), text);
    projects.add(one);
    assert.ok(projects.open(projectId(one)));
  }
});

test("a store writes its changes together, at most half a second later", async (t) => {
  const { home } = setUp(t);
  let writes = 0;
  const counting = { ...home, write: (name: string, value: unknown) => (writes++, home.write(name, value)) };
  const store = createStore(counting, "windows/a.json", () => {}, 30);
  const value = { a: [1] };
  store.set("x", value);
  value.a.push(2);
  store.set("y", 2);
  assert.deepEqual(store.get("x"), { a: [1] }, "a copy, as VS Code keeps it");
  assert.equal(writes, 0);
  await until("the write", () => writes === 1);
  assert.deepEqual(home.read("windows/a.json", (v): v is object => true), { x: { a: [1] }, y: 2 });
  store.set("x", undefined);
  store.flush();
  store.flush();
  assert.equal(writes, 2);
  assert.equal(createStore(home, "windows/a.json", () => {}).get("x"), undefined);
  assert.equal(createStore(home, "windows/a.json", () => {}).get("y"), 2);

  const told: string[] = [];
  const failing = createStore({ ...home, write: () => { throw new Error("no room"); } }, "windows/b.json", (line) => told.push(line));
  failing.set("x", 1);
  failing.flush();
  assert.match(told[0], /could not save.*no room/);
});

test("a project that no tab looks at is closed, and the next tab opens it from what its window remembered", async (t) => {
  const { one, home, cores, start } = setUp(t);
  const projects = start(30);
  const id = projects.add(one).id;
  const first = tab(projects, id);
  await first.ask("structure");
  first.line.receive({ page: "canvas", message: { type: "intent", context: "main", intent: { type: "select", id: A } } as never });
  // a reload is not an end: the next tab is there before the time is over
  first.line.gone();
  const reload = tab(projects, id);
  await new Promise((resolve) => setTimeout(resolve, 80));
  assert.deepEqual([cores.length, cores[0].stopped, projects.ending(id)], [1, false, undefined]);

  reload.line.gone();
  await until("the core's end", () => cores[0].stopped);
  await until("the end", () => projects.ending(id) === undefined);
  assert.ok(fs.existsSync(path.join(home.folder, "windows", `${id}.json`)), "written before the 500 ms of a store");
  const session = (await tab(projects, id).ask("session")) as { contexts: { main: { selected: string } } };
  assert.equal(session.contexts.main.selected, A);
  assert.equal(cores.length, 2);
});

test("a tab that comes while its project is closing waits for that end, and then it is opened new", async (t) => {
  const { tmp, one, cores, start, hold, cleanUp } = setUp(t);
  const projects = start(20);
  const id = projects.add(one).id;
  const server = await listen({ dist: tmp, projects, token: "a".repeat(43), key: "k".repeat(43), log: () => {}, port: 0 });
  cleanUp(() => server.stop());
  const line = () => {
    const socket = new WebSocket(`ws://127.0.0.1:${server.port}/p/${id}/socket`, { origin: `http://127.0.0.1:${server.port}` });
    const got: ToShell[] = [];
    socket.on("message", (data) => got.push(JSON.parse(String(data)) as ToShell));
    socket.once("open", () => socket.send(JSON.stringify({ key: "k".repeat(43), frames: [] })));
    return { socket, got };
  };
  const release = hold();
  cleanUp(release);
  const first = line();
  await until("the project", () => first.got.length > 0);
  first.socket.close();
  await until("the close", () => projects.ending(id) !== undefined);

  const second = line();
  await new Promise((resolve) => setTimeout(resolve, 100));
  assert.deepEqual([second.got.length, cores.length, cores[0].stopped], [0, 1, false]);
  release();
  await until("the project again", () => second.got.length > 0);
  assert.deepEqual(second.got[0], { project: "one" });
  assert.deepEqual([cores.length, cores[0].stopped, cores[1].stopped], [2, true, false]);
});

test("the list: the newest first, *not found* for a folder that is gone, and *Remove* only for such a row", async (t) => {
  const { one, two, home, cores, start } = setUp(t);
  const projects = start();
  let changes = 0;
  const off = projects.onChange(() => changes++);
  const first = projects.add(one).id;
  await new Promise((resolve) => setTimeout(resolve, 5));
  const second = projects.add(two).id;
  assert.deepEqual(projects.list().map((r) => [r.name, r.found]), [["two", true], ["one", true]]);
  assert.equal(projects.list()[1].path, one.startsWith(os.homedir() + path.sep) ? `~${one.slice(os.homedir().length)}` : one);
  assert.equal(changes, 2);

  const file = path.join(home.folder, "windows", `${first}.json`);
  tab(projects, first).line.receive({ page: "canvas", message: { type: "intent", context: "main", intent: { type: "select", id: A } } as never });
  await projects.remove(first);
  assert.deepEqual([projects.list().length, cores[0].stopped, changes], [2, false, 2], "its folder is there");

  fs.rmSync(one, { recursive: true });
  assert.deepEqual(projects.list().map((r) => [r.name, r.found]), [["two", true], ["one", false]]);
  await projects.remove(first);
  await projects.remove("000000000000");
  assert.deepEqual(projects.list().map((r) => r.id), [second]);
  assert.deepEqual([cores[0].stopped, changes], [true, 3]);
  await new Promise((resolve) => setTimeout(resolve, 600));
  assert.ok(!fs.existsSync(file), "no write of its window brings it back");

  // a row with a draft goes too, and what was typed is kept for the folder
  const kept = path.join(home.folder, "windows", `${second}.json`);
  const draft = { key: A, card: A, path: "app.py", range: { start: { line: 0, character: 0 }, end: { line: 1, character: 0 } }, version: 1, base: "a", prefix: "", eol: "\n", text: "b", state: "editing" };
  tab(projects, second).line.receive({ page: "canvas", message: { type: "drafts", page: "canvas", drafts: [draft], by: "p1" } as never });
  assert.ok(fs.readFileSync(kept, "utf8").includes('"text": "b"'), "on disk at once");
  fs.rmSync(two, { recursive: true });
  await projects.remove(second);
  assert.deepEqual(projects.list(), []);
  assert.ok(fs.readFileSync(kept, "utf8").includes('"text": "b"'));
  off();
  fs.mkdirSync(two);
  projects.add(two);
  assert.equal(changes, 4);
});

test("each project keeps its own log, when it is closed and opened again too", async (t) => {
  const { one, two, start } = setUp(t);
  const projects = start();
  const [first, second] = [projects.add(one).id, projects.add(two).id];
  const log = async (project: ReturnType<typeof tab>) => {
    await project.ask("showLog");
    return project.got.flatMap((m) => ("show" in m && m.show === "log" ? [m.text] : [])).at(-1)!;
  };
  const mine = tab(projects, first);
  const other = tab(projects, second);
  assert.match(await log(mine), /a core of one/);
  assert.match(await log(other), /a core of two/);
  assert.doesNotMatch(await log(mine), /two/);
  assert.doesNotMatch(await log(other), /one/);
});
