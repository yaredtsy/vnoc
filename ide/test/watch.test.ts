import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

import { until } from "@vnoc/host/pretend.ts";

import { type Subscribe, type WatcherOptions, cannotWatch, createWatcher } from "../server/watch.ts";

// The watcher of a project's files, on real folders and with the system's watcher; how it starts and ends, with a pretend one. Nothing waits for a time:
// what should not be seen is written before something that is.

const CACHE = "Signature: 8a477f597d28d172789f06886806bc55\n";

function folderOf(t: TestContext): string {
  const folder = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-watch-")));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true, maxRetries: 5 }));
  return folder;
}

function watcherOf(t: TestContext, folder: string, more: Partial<WatcherOptions> = {}) {
  const touched = new Set<string>();
  const reports: string[][] = [];
  const failed: string[] = [];
  const lines: string[] = [];
  let lost = 0;
  const watcher = createWatcher({
    folder,
    touched: (file) => touched.add(file),
    report: (paths) => reports.push(paths),
    lost: () => lost++,
    failed: (words) => failed.push(words),
    log: (line) => lines.push(line),
    ...more,
  });
  t.after(() => watcher.stop());
  const reported = () => new Set(reports.flat());
  const at = (...parts: string[]) => path.join(folder, ...parts);
  return { watcher, touched, reports, reported, failed, lines, at, lost: () => lost };
}

const write = (file: string, text = "x\n") => {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
};

test("a file and a folder that are made, changed, renamed and deleted are heard", async (t) => {
  const folder = folderOf(t);
  const w = watcherOf(t, folder);
  w.watcher.watch([".py"], []);
  await until("the first report", () => w.reports.length > 0);
  assert.deepEqual(w.reports, [[]], "the core is told once to look again");

  const seen = async (what: string, ...files: string[]) => {
    await until(what, () => files.every((file) => w.reported().has(file)));
    w.reports.length = 0;
    w.touched.clear();
  };
  write(w.at("a.py"));
  await until("the new file, told at once", () => w.touched.has(w.at("a.py")));
  await seen("the new file", w.at("a.py"));
  write(w.at("a.py"), "y\n");
  await seen("the changed file", w.at("a.py"));
  fs.renameSync(w.at("a.py"), w.at("b.py"));
  await seen("both names", w.at("a.py"), w.at("b.py"));
  write(w.at("pkg", "inner", "c.py"));
  await seen("the new folder", w.at("pkg"));
  fs.renameSync(w.at("pkg"), w.at("moved"));
  await seen("the moved folder, both ways", w.at("pkg"), w.at("moved"));
  fs.rmSync(w.at("moved"), { recursive: true });
  await seen("the folder that is gone", w.at("moved"));
  write(w.at(".vnoc", "nodes", "n", "note.md"));
  await seen("a doc", w.at(".vnoc", "nodes", "n", "note.md"));
  assert.deepEqual(w.failed, []);
});

test("nothing is heard from .git, a folder that is skipped, a cache, or of a file that does not count", async (t) => {
  const folder = folderOf(t);
  const w = watcherOf(t, folder);
  for (const cache of ["target", path.join("crate", "target")]) write(w.at(cache, "CACHEDIR.TAG"), CACHE);
  write(w.at("not-a-cache", "CACHEDIR.TAG"), "something else\n");
  for (const made of [".git", "node_modules", path.join("pkg", "node_modules"), path.join("crate", "src")]) fs.mkdirSync(w.at(made), { recursive: true });
  w.watcher.watch([".py"], ["node_modules"]);
  await until("the first report", () => w.reports.length > 0);

  const hidden = [
    w.at(".git", "a.py"),
    w.at("node_modules", "x", "a.py"),
    w.at("pkg", "node_modules", "a.py"),
    w.at("target", "debug", "a.py"),
    w.at("crate", "target", "a.py"),
    w.at("README.md"),
  ];
  for (const file of hidden) write(file);
  const last = w.at("not-a-cache", "a.py");
  write(last);
  await until("the file that counts", () => w.touched.has(last) && w.reported().has(last));
  const heard = [...w.touched, ...w.reported()];
  assert.deepEqual(hidden.filter((file) => heard.includes(file)), []);
});

test("other folders to skip: it listens again, and the core is not told a second time", async (t) => {
  const folder = folderOf(t);
  const w = watcherOf(t, folder);
  w.watcher.watch([".py"], []);
  await until("the first report", () => w.reports.length > 0);
  w.watcher.watch([".py", ".rs"], ["out"]);
  w.watcher.watch([".py", ".rs"], ["out"]);
  // what the new list lets through: by then the new one listens
  await until("a Rust file", () => {
    write(w.at("a.rs"), `${Math.random()}\n`);
    return w.reported().has(w.at("a.rs"));
  });
  write(w.at("out", "b.py"));
  write(w.at("c.py"));
  await until("the file that counts", () => w.reported().has(w.at("c.py")));
  assert.ok(!w.reported().has(w.at("out", "b.py")));
  assert.equal(w.reports.filter((paths) => paths.length === 0).length, 1);
});

/** The system's watcher, pretended: what was subscribed and ended, in order, and a way to say something to each. */
function pretend() {
  const order: string[] = [];
  const heard: Parameters<Subscribe>[1][] = [];
  const ignored: unknown[] = [];
  let fail: Error | undefined;
  const subscribe: Subscribe = async (_folder, run, options) => {
    if (fail) throw fail;
    const mine = heard.push(run) - 1;
    ignored.push(options?.ignore);
    order.push(`start ${mine}`);
    return { unsubscribe: async () => void order.push(`end ${mine}`) };
  };
  return { subscribe, order, heard, ignored, failWith: (e: Error) => (fail = e) };
}

const settle = () => new Promise((resolve) => setImmediate(resolve));

test("the new one listens before the old one ends, and only a changed list starts one", async (t) => {
  const system = pretend();
  const folder = folderOf(t);
  const w = watcherOf(t, folder, { subscribe: system.subscribe });
  w.watcher.watch([".py"], []);
  await until("one", () => system.order.length === 1);
  w.watcher.watch([".py"], []);
  w.watcher.watch([".py"], ["node_modules"]);
  await until("the next", () => system.order.length === 3);
  assert.deepEqual(system.order, ["start 0", "start 1", "end 0"]);
  assert.deepEqual(system.ignored, [["**/.git/**"], ["**/.git/**", "**/node_modules/**"]]);
  assert.deepEqual(w.reports, [[]]);
  await w.watcher.stop();
  assert.deepEqual(system.order.slice(3), ["end 1"]);
  // what comes after the stop is not heard, and nothing starts
  system.heard[1](null, [{ path: w.at("a.py"), type: "create" }]);
  w.watcher.watch([".rs"], []);
  await settle();
  assert.deepEqual([w.touched.size, system.order.length], [0, 4]);
});

test("lost events: it is said, and it listens again; another error ends it", async (t) => {
  const system = pretend();
  const folder = folderOf(t);
  const w = watcherOf(t, folder, { subscribe: system.subscribe });
  w.watcher.watch([".py"], []);
  await until("one", () => system.order.length === 1);
  system.heard[0](new Error("Events were dropped by the kernel. File system must be re-scanned."), [{ path: w.at("a.py"), type: "update" }]);
  await until("again", () => system.order.length === 3);
  assert.deepEqual([w.lost(), w.failed, [...w.touched]], [1, [], [w.at("a.py")]]);
  system.heard[1](new Error("Buffer overflow. Some events may have been lost."), []);
  await until("once more", () => system.order.length === 5);
  assert.equal(w.lost(), 2);

  system.heard[2](new Error("Failed to read changes"), []);
  await until("ended", () => system.order.length === 6);
  assert.deepEqual(w.failed, [cannotWatch("Failed to read changes")]);
  assert.equal(system.order.at(-1), "end 2");
  assert.equal(w.lost(), 2);
});

test("one that cannot start says so; one that cannot start again goes on with the first", async (t) => {
  const folder = folderOf(t);
  const none = pretend();
  none.failWith(new Error("no such system"));
  const first = watcherOf(t, folder, { subscribe: none.subscribe });
  first.watcher.watch([".py"], []);
  await until("it says so", () => first.failed.length > 0);
  assert.deepEqual([first.failed, first.reports], [[cannotWatch("no such system")], []]);

  const system = pretend();
  const second = watcherOf(t, folder, { subscribe: system.subscribe });
  second.watcher.watch([".py"], []);
  await until("one", () => system.order.length === 1);
  system.failWith(new Error("no more"));
  second.watcher.watch([".rs"], []);
  await until("the log", () => second.lines.some((line) => line.includes("no more")));
  assert.deepEqual([second.failed, system.order], [[], ["start 0"]]);
});

test("a folder that is not there cannot be followed", async (t) => {
  const folder = path.join(folderOf(t), "gone");
  const w = watcherOf(t, folder);
  w.watcher.watch([".py"], []);
  await until("it says so", () => w.failed.length > 0);
});

test("the words of what cannot be followed: on Linux with no watches left, the command that raises the limit", () => {
  const message = "inotify_add_watch on '/p/a' failed: No space left on device";
  assert.match(cannotWatch(message, "linux"), /sudo sysctl fs\.inotify\.max_user_watches=524288/);
  assert.match(cannotWatch(message, "linux"), /Refresh Structure/);
  assert.ok(cannotWatch("something else", "linux").endsWith("something else"));
  assert.ok(!cannotWatch(message, "darwin").includes("sysctl"));
});

test("after a stop nothing of it keeps Node alive", async (t) => {
  const folder = folderOf(t);
  const script = `
    import { createWatcher } from ${JSON.stringify(pathToFileURL(fileURLToPath(new URL("../server/watch.ts", import.meta.url))).href)};
    import * as fs from "node:fs";
    const watcher = createWatcher({
      folder: ${JSON.stringify(folder)},
      touched: () => {},
      report: async (paths) => {
        if (paths.length === 0) return void fs.writeFileSync(${JSON.stringify(path.join(folder, "a.py"))}, "x");
        await watcher.stop();
        console.log("stopped");
      },
      lost: () => {},
      failed: (words) => { throw new Error(words); },
      log: () => {},
    });
    watcher.watch([".py"], []);
  `;
  const file = path.join(folderOf(t), "stop.mjs");
  fs.writeFileSync(file, script);
  const said = await new Promise<string>((resolve, reject) => {
    // the time is only how long a failure takes
    execFile(process.execPath, ["--experimental-strip-types", "--no-warnings", file], { timeout: 30_000 }, (error, stdout, stderr) => (error ? reject(new Error(`${error.message}\n${stderr}`)) : resolve(stdout)));
  });
  assert.equal(said.trim(), "stopped");
});
