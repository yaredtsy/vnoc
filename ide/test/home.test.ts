import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { homeFolder, isObject, isServerFile, openHome, openLog, peek } from "../server/home.ts";

const windows = process.platform === "win32";

/** A folder that is not there yet, in a temporary one: what `VNOC_HOME` names in a test. */
function temporary(t: TestContext) {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-home-")));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  return path.join(tmp, "home");
}

const mode = (file: string) => fs.statSync(file).mode & 0o777;

test("VNOC_HOME, else the system's place", () => {
  assert.equal(homeFolder({ VNOC_HOME: "somewhere" }), path.resolve("somewhere"));
  const config = path.resolve("cfg");
  assert.equal(homeFolder({ XDG_CONFIG_HOME: config }, "linux"), path.join(config, "vnoc"));
  assert.equal(homeFolder({}, "darwin"), path.join(os.homedir(), ".config", "vnoc"));
  assert.equal(homeFolder({ XDG_CONFIG_HOME: "relative" }, "linux"), path.join(os.homedir(), ".config", "vnoc"));
  assert.equal(homeFolder({ APPDATA: config }, "win32"), path.join(config, "vnoc"));
});

test("a file is written whole and read back; the folder and the files are their owner's", (t) => {
  const folder = temporary(t);
  const home = openHome(folder, () => {});
  assert.equal(home.read("settings.json", isObject), undefined);
  home.write("settings.json", { port: 1 });
  home.write("windows/abc.json", { a: [1] });
  assert.deepEqual(home.read("settings.json", isObject), { port: 1 });
  assert.deepEqual(peek(folder, "windows/abc.json", isObject), { a: [1] });
  assert.deepEqual(fs.readdirSync(folder).sort(), ["settings.json", "windows"], "no temporary file is left");
  if (!windows) assert.deepEqual([mode(folder), mode(path.join(folder, "windows")), mode(path.join(folder, "settings.json"))], [0o700, 0o700, 0o600]);
  home.remove("settings.json");
  home.remove("settings.json");
  assert.equal(home.read("settings.json", isObject), undefined);
});

test("a folder that was open to others is closed", { skip: windows && "modes" }, (t) => {
  const folder = temporary(t);
  fs.mkdirSync(folder, { mode: 0o755 });
  openHome(folder, () => {});
  assert.equal(mode(folder), 0o700);
});

test("a file is its owner's from the moment it is there, whatever the umask", { skip: windows && "modes" }, (t) => {
  const folder = temporary(t);
  const umask = process.umask(0);
  t.after(() => process.umask(umask));
  const before: number[] = [];
  const home = openHome(folder, () => {}, (from, to) => {
    before.push(mode(from));
    fs.renameSync(from, to);
  });
  home.write("server.json", { token: "t" });
  assert.deepEqual([before, mode(path.join(folder, "server.json"))], [[0o600], 0o600]);
});

test("a write that stops between the file and its rename leaves the old file", (t) => {
  const folder = temporary(t);
  openHome(folder, () => {}).write("projects.json", { old: true });
  const stopped = openHome(folder, () => {}, (from, to) => {
    assert.equal(path.dirname(from), path.dirname(to), "beside it, so that the rename is one step");
    throw new Error("stopped here");
  });
  assert.throws(() => stopped.write("projects.json", { new: true }), /stopped here/);
  assert.deepEqual(stopped.read("projects.json", isObject), { old: true });
  assert.deepEqual(fs.readdirSync(folder), ["projects.json"]);

  // a process that died there leaves its temporary file, open to all: it is not read, and the next write is not it
  const left = path.join(folder, `projects.json.${process.pid}.tmp`);
  fs.writeFileSync(left, "{ half", { mode: 0o644 });
  const home = openHome(folder, () => {});
  assert.deepEqual(home.read("projects.json", isObject), { old: true });
  home.write("projects.json", { newer: true });
  assert.deepEqual(home.read("projects.json", isObject), { newer: true });
  if (!windows) assert.equal(mode(path.join(folder, "projects.json")), 0o600);
});

test("a broken file is moved aside and said in the log, without its text, and is not written over", (t) => {
  const folder = temporary(t);
  const lines: string[] = [];
  const home = openHome(folder, (line) => lines.push(line));
  const file = path.join(folder, "server.json");
  for (const text of ["{ SECRET-TEXT", '"SECRET-TEXT"']) {
    fs.writeFileSync(file, text);
    assert.equal(peek(folder, "server.json", isServerFile), undefined, "a process that only looks moves nothing");
    assert.equal(fs.readFileSync(file, "utf8"), text);
    assert.equal(home.read("server.json", isObject), undefined);
    assert.ok(!fs.existsSync(file));
    assert.equal(fs.readFileSync(`${file}.broken`, "utf8"), text);
  }
  assert.equal(lines.length, 2);
  assert.match(lines[0], /server\.json could not be read/);
  assert.ok(!lines.join().includes("SECRET"));

  // one that cannot even be opened as a file
  fs.mkdirSync(path.join(folder, "settings.json"));
  assert.equal(home.read("settings.json", isObject), undefined);
  home.write("settings.json", { port: 2 });
  assert.deepEqual(home.read("settings.json", isObject), { port: 2 });
});

test("the log is of the last run; at its size it becomes `.old` and a new one starts", (t) => {
  const folder = temporary(t);
  openHome(folder, () => {});
  const file = path.join(folder, "server.log");
  fs.writeFileSync(file, "the run before\n");
  const log = openLog(file, 200);
  log.line("one");
  assert.match(fs.readFileSync(file, "utf8"), /^\d{4}-\d\d-\d\dT[\d:.]+Z one\n$/);
  assert.ok(!fs.existsSync(`${file}.old`));
  for (let i = 0; i < 20; i++) log.line(`line ${i}`);
  log.close();
  log.line("after the end");
  const [old, text] = [fs.readFileSync(`${file}.old`, "utf8"), fs.readFileSync(file, "utf8")];
  assert.ok(old.length <= 200 && text.length <= 200, `${old.length} ${text.length}`);
  assert.ok(text.endsWith("line 19\n") && !text.includes("after the end"), text);
  // the two files hold the newest lines, and none is missing between them
  const numbers = `${old}${text}`.match(/line \d+/g)!.map((l) => Number(l.slice(5)));
  assert.deepEqual(numbers, Array.from({ length: numbers.length }, (_, i) => 20 - numbers.length + i));
  // a line that is longer than the file may be is written all the same
  const long = openLog(file, 10);
  long.line("x".repeat(50));
  long.close();
  assert.match(fs.readFileSync(file, "utf8"), /x{50}\n$/);
  if (!windows) assert.deepEqual([mode(file), mode(`${file}.old`)], [0o600, 0o600]);
});
