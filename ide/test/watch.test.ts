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
  /** after folders in folders: Linux starts its watcher again, and what changes between the two is not said as itself */
  const listening = async (before: number) => {
    if (process.platform !== "linux") return;
    await until("it listens again", () => w.lost() > before);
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
  let lost = w.lost();
  write(w.at("pkg", "inner", "c.py"));
  await seen("the new folder", w.at("pkg"));
  await listening(lost);
  lost = w.lost();
  fs.renameSync(w.at("pkg"), w.at("moved"));
  await seen("the moved folder, both ways", w.at("pkg"), w.at("moved"));
  await listening(lost);
  fs.rmSync(w.at("moved"), { recursive: true });
  await seen("the folder that is gone", w.at("moved"));
  lost = w.lost();
  const note = w.at(".vnoc", "nodes", "n", "note.md");
  write(note);
  await seen("a doc", note);
  await listening(lost);
  write(note, "changed\n");
  await seen("the changed doc", note);
  const other = w.at(".vnoc", "nodes", "m", "other.md");
  write(other);
  await seen("a second doc, in a folder of its own", other);

  const outside = folderOf(t);
  write(path.join(outside, "tree", "a", "b", "deep.py"));
  lost = w.lost();
  fs.renameSync(path.join(outside, "tree"), w.at("tree"));
  await seen("the tree that was moved in", w.at("tree"));
  await listening(lost);
  write(w.at("tree", "a", "b", "deep.py"), "y\n");
  await seen("a file deep in it", w.at("tree", "a", "b", "deep.py"));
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
  // Linux ends the old one first, and says `lost` when the new one listens
  if (process.platform === "linux") await until("it listens again", () => w.lost() > 0);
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
  /** when each one started */
  const times: number[] = [];
  let fail: Error | undefined;
  let during: ((which: number) => void | Promise<void>) | undefined;
  const subscribe: Subscribe = async (_folder, run, options) => {
    if (fail) throw fail;
    const mine = heard.push(run) - 1;
    times.push(Date.now());
    ignored.push(options?.ignore);
    order.push(`start ${mine}`);
    await during?.(mine);
    return { unsubscribe: async () => void order.push(`end ${mine}`) };
  };
  return { subscribe, order, heard, ignored, times, failWith: (e: Error) => (fail = e), whileStarting: (run: typeof during) => (during = run) };
}

const settle = () => new Promise((resolve) => setImmediate(resolve));

test("the new one listens before the old one ends, and only a changed list starts one", async (t) => {
  const system = pretend();
  const folder = folderOf(t);
  const w = watcherOf(t, folder, { subscribe: system.subscribe, platform: "darwin" });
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
  const w = watcherOf(t, folder, { subscribe: system.subscribe, platform: "win32" });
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
  const second = watcherOf(t, folder, { subscribe: system.subscribe, platform: "darwin" });
  second.watcher.watch([".py"], []);
  await until("one", () => system.order.length === 1);
  system.failWith(new Error("no more"));
  second.watcher.watch([".rs"], []);
  await until("the log", () => second.lines.some((line) => line.includes("no more")));
  assert.deepEqual([second.failed, system.order], [[], ["start 0"]]);
});

/** A watcher as on Linux, over the pretended one, which has started; `say`: what it says of these paths. */
async function onLinux(t: TestContext, extensions = [".py", ".md"], skipped = ["node_modules"]) {
  const system = pretend();
  const folder = folderOf(t);
  const w = watcherOf(t, folder, { subscribe: system.subscribe, platform: "linux" });
  w.watcher.watch(extensions, skipped);
  await until("one", () => w.reports.length === 1);
  const say = (type: "create" | "update" | "delete", ...paths: string[]) => system.heard.at(-1)!(null, paths.map((path) => ({ path, type })));
  /** longer than a start for folders waits the first time, by the burst of files that is collected: nothing waits for a time of its own */
  let files = 0;
  const later = async (times = 2) => {
    for (let i = 0; i < times; i++) {
      const file = w.at(`later${++files}.py`);
      write(file);
      say("update", file);
      await until("the later file", () => w.reported().has(file));
    }
  };
  return { ...w, system, folder, say, later };
}

test("Linux: a new folder is read all the way down; its files count as made, and what is ignored is not entered", async (t) => {
  const w = await onLinux(t);
  const outside = folderOf(t);
  write(path.join(outside, "far.py"));
  const counted = [w.at("pkg", "a.py"), w.at("pkg", "inner", "deeper", "b.py")];
  const not = [
    w.at("pkg", "notes.txt"),
    w.at("pkg", ".git", "c.py"),
    w.at("pkg", "node_modules", "d.py"),
    w.at("pkg", "built", "e.py"),
    w.at("pkg", "linked", "far.py"),
  ];
  for (const file of [...counted, ...not.slice(0, -1)]) write(file);
  write(w.at("pkg", "built", "CACHEDIR.TAG"), CACHE);
  fs.symlinkSync(outside, w.at("pkg", "linked"), "junction");
  w.say("create", w.at("pkg"));
  await until("it starts again", () => w.lost() === 1);
  await until("the files", () => counted.every((file) => w.touched.has(file) && w.reported().has(file)));
  assert.deepEqual([...w.touched].sort(), counted.sort());
  assert.deepEqual(w.system.order, ["start 0", "end 0", "start 1"], "the old one ends first");
});

test("Linux: nothing is read for a link, a folder that is ignored, or the project's own folder", async (t) => {
  const w = await onLinux(t);
  const outside = folderOf(t);
  write(path.join(outside, "inner", "far.py"));
  fs.symlinkSync(outside, w.at("linked"), "junction");
  write(w.at("node_modules", "x", "inner", "a.py"));
  write(w.at("built", "inner", "b.py"));
  write(w.at("built", "CACHEDIR.TAG"), CACHE);
  w.say("create", w.at("linked"), w.at("node_modules", "x"), w.at("built"));
  w.say("update", w.folder);
  await w.later();
  assert.deepEqual([...w.touched].filter((file) => !path.basename(file).startsWith("later")), []);
  assert.deepEqual(w.system.order, ["start 0"]);
});

test("Linux: a new folder of files only starts nothing, also one that was removed and made at once", async (t) => {
  const w = await onLinux(t);
  const doc = w.at(".vnoc", "nodes", "n", "note.md");
  const remade = w.at("again", "a.py");
  write(doc);
  write(remade);
  w.say("create", path.dirname(doc));
  w.say("update", path.dirname(remade));
  await until("both", () => w.reported().has(doc) && w.reported().has(remade));
  await w.later();
  assert.deepEqual([w.system.order, w.lost()], [["start 0"], 0]);
});

test("Linux: one start for a burst of folders, then `lost`", async (t) => {
  const w = await onLinux(t);
  for (const name of ["a", "b", "c"]) write(w.at(name, "inner", "x.py"));
  w.say("create", w.at("a"), w.at("b"));
  w.say("create", w.at("c"));
  await until("it starts again", () => w.lost() === 1);
  await w.later(3);
  assert.deepEqual([w.system.order, w.lost()], [["start 0", "end 0", "start 1"], 1]);
});

test("Linux: folders that appear while it starts: it starts again, later each time, until a start sees none", async (t) => {
  const w = await onLinux(t);
  w.system.whileStarting((which) => {
    if (which < 3) fs.mkdirSync(w.at(`during${which}`));
  });
  write(w.at("a", "inner", "x.py"));
  w.say("create", w.at("a"));
  await until("the third", () => w.lost() === 3);
  await w.later(3);
  assert.deepEqual(w.system.order, ["start 0", "end 0", "start 1", "end 1", "start 2", "end 2", "start 3"]);
  const [, first, second, third] = w.system.times;
  // 400 ms, then 800: a little less, as a timer and the clock are not one
  assert.ok(second - first >= 350 && third - second >= 750, `${second - first} ms, ${third - second} ms`);
});

test("Linux: other extensions or folders to skip: the old one ends first, and `lost`", async (t) => {
  const w = await onLinux(t);
  w.watcher.watch([".py"], []);
  await until("again", () => w.lost() === 1);
  assert.deepEqual(w.system.order, ["start 0", "end 0", "start 1"]);
  assert.deepEqual(w.system.ignored.at(-1), ["**/.git/**"]);
});

test("Linux: a stop ends everything, also while a folder is read or while it starts again", async (t) => {
  const reading = await onLinux(t);
  write(reading.at("a", "inner", "x.py"));
  reading.say("create", reading.at("a"));
  await reading.watcher.stop();

  const starting = await onLinux(t);
  let go!: () => void;
  starting.system.whileStarting(() => new Promise<void>((resolve) => (go = resolve)));
  write(starting.at("a", "inner", "x.py"));
  starting.say("create", starting.at("a"));
  await until("the next one starts", () => starting.system.order.length === 3);
  const stopped = starting.watcher.stop();
  go();
  await stopped;
  assert.deepEqual([starting.system.order, starting.lost()], [["start 0", "end 0", "start 1", "end 1"], 0]);
  assert.deepEqual([reading.system.order, [...reading.touched], reading.lost()], [["start 0", "end 0"], [], 0]);
});

test("Linux: one that cannot start again says so, as the first has ended", async (t) => {
  const w = await onLinux(t);
  const full = "inotify_add_watch on '/p/a' failed: No space left on device";
  w.system.failWith(new Error(full));
  write(w.at("a", "inner", "x.py"));
  w.say("create", w.at("a"));
  await until("it says so", () => w.failed.length > 0);
  assert.deepEqual([w.failed, w.lost()], [[cannotWatch(full, "linux")], 0]);
});

test("macOS and Windows: a new folder is not read, and nothing starts again", async (t) => {
  for (const platform of ["darwin", "win32"] as const) {
    const system = pretend();
    const w = watcherOf(t, folderOf(t), { subscribe: system.subscribe, platform });
    w.watcher.watch([".py"], []);
    await until("one", () => w.reports.length === 1);
    write(w.at("pkg", "inner", "a.py"));
    system.heard[0](null, [{ path: w.at("pkg"), type: "create" }]);
    await until("the folder", () => w.reported().has(w.at("pkg")));
    w.watcher.watch([".py"], ["out"]);
    await until("the new one", () => system.order.length === 3);
    assert.deepEqual([[...w.touched], system.order, w.lost()], [[], ["start 0", "start 1", "end 0"], 0]);
  }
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
