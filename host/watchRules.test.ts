import assert from "node:assert/strict";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { CHANGE_DEBOUNCE_MS, isWatched, watchGlob, watchRules } from "./watchRules.ts";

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

// `watchGlob` read as VS Code reads it, for the three forms it has: `**/` is any folders, `*x` is a name that ends in x (one with a dot in front too), and
// `x/**` is x and all below it.
function globMatches(glob: string, file: string): boolean {
  const forms = /^\*\*\/\{(.*)\}$/.exec(glob)![1].split(",");
  const literal = (text: string) => text.replace(/[.+?^${}()|[\]\\]/g, "\\$&");
  const source = forms.map((form) => (form.endsWith("/**") ? `${literal(form.slice(0, -3))}(?:/.*)?` : form.split("*").map(literal).join("[^/]*")));
  return new RegExp(`(?:^|/)(?:${source.join("|")})$`).test(file.replaceAll("\\", "/"));
}

const PATHS = [
  "a.py", "pkg/a.py", ".hidden.py", "pkg/.venv/a.py", ".git/hooks/a.py", "a.pyc", "a.PY", "a.py.bak", "a.rs", "a.d.ts", "a.ts", "x.tsx", "py", "pkg/.py",
  ".gitignore", "pkg/.gitignore", ".gitignore.bak", "my.gitignore", ".vnoc-id", "pkg/.vnoc-id", "a.vnoc-id", ".vnoc", ".vnoc/nodes/n/note.md", "pkg/.vnoc/x",
  ".vnocx/a", "x.vnoc/a", ".vnoc-old/a.md", "README.md", "pkg", "Makefile",
];

test("isWatched says what the glob says, for the same paths", () => {
  for (const extensions of [[], [".py"], [".py", ".d.ts", ".rs"]]) {
    const glob = watchGlob(extensions);
    for (const file of PATHS.flatMap((p) => [p, `/work/project/${p}`, `C:\\work\\${p.replaceAll("/", "\\")}`])) {
      assert.equal(isWatched(file, extensions), globMatches(glob, file), `${file} with ${glob}`);
    }
  }
  assert.ok(isWatched("/work/project/a.py", [".py"]) && !isWatched("/work/project/README.md", [".py"]), "the two do not merely agree on no");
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
