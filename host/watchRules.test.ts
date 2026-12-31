import assert from "node:assert/strict";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { CHANGE_DEBOUNCE_MS, watchGlob, watchRules } from "./watchRules.ts";

const root = path.join(path.sep, "work", "project");
const at = (...parts: string[]) => path.join(root, ...parts);

function watched(t: TestContext) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const touched: string[] = [];
  const reports: string[][] = [];
  const rules = watchRules({ root: () => root, skipped: () => ["node_modules", "target"], touched: (f) => touched.push(f), report: (p) => reports.push(p) });
  return { rules, touched, reports, tick: (ms: number) => t.mock.timers.tick(ms) };
}

test("the glob: the extensions the core reads, and the files that change what is in scope", () => {
  assert.equal(watchGlob([]), "**/{.gitignore,.vnoc-id,.vnoc/**}");
  assert.equal(watchGlob([".py", ".rs"]), "**/{*.py,*.rs,.gitignore,.vnoc-id,.vnoc/**}");
});

test("a file is told at once, and reported once after a burst has been quiet for 200 ms", (t) => {
  const w = watched(t);
  w.rules.file(at("a.py"));
  w.tick(CHANGE_DEBOUNCE_MS - 1);
  w.rules.file(at("b.py"));
  w.rules.file(at("a.py"));
  assert.deepEqual(w.touched, [at("a.py"), at("b.py"), at("a.py")]);
  w.tick(CHANGE_DEBOUNCE_MS - 1);
  assert.deepEqual(w.reports, []);
  w.tick(1);
  assert.deepEqual(w.reports, [[at("a.py"), at("b.py")]]);
  assert.equal(CHANGE_DEBOUNCE_MS, 200);
});

test("what is in a skipped folder, or is one, is neither told nor reported; the opened folder's own name never counts", (t) => {
  const w = watched(t);
  w.rules.file(at("node_modules", "x", "a.ts"));
  w.rules.folder(at("target"));
  w.tick(CHANGE_DEBOUNCE_MS);
  assert.deepEqual([w.touched, w.reports], [[], []]);
  w.rules.file(path.join(path.sep, "target", "outside.py")); // outside the opened folder: not skipped
  w.tick(CHANGE_DEBOUNCE_MS);
  assert.equal(w.reports.length, 1);
});

test("a folder is a path with no extension, outside .git: it is reported and not told", (t) => {
  const w = watched(t);
  w.rules.folder(at("pkg"));
  w.rules.folder(at("a.py"));
  w.rules.folder(at(".git", "objects", "ab"));
  w.tick(CHANGE_DEBOUNCE_MS);
  assert.deepEqual([w.touched, w.reports], [[], [[at("pkg")]]]);
});

test("a disposed watcher reports nothing", (t) => {
  const w = watched(t);
  w.rules.file(at("a.py"));
  w.rules.dispose();
  w.tick(CHANGE_DEBOUNCE_MS);
  assert.deepEqual(w.reports, []);
});
