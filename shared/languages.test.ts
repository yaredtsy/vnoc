import assert from "node:assert/strict";
import { test } from "node:test";

import { isInSkippedFolder, languageExtensions, loadingLanguages, loadsFirst, skippedFolderNames } from "./languages.ts";
import type { LanguageInfo } from "./messages.ts";

const language = (name: string, extensions: string[], over: Partial<LanguageInfo> = {}): LanguageInfo => ({ name, version: "0.3.0", path: `/d/vnoc-driver-${name}`, extensions, capabilities: { outline: true, callTree: true }, state: "running", ...over });

test("languageExtensions: every extension of a running driver, with the dot", () => {
  assert.deepEqual(languageExtensions([language("python", ["py"]), language("bend", ["bend"])]).all, [".bend", ".py"]);
  assert.deepEqual(languageExtensions([]), { all: [], callTree: [] });
});

test("languageExtensions: a failed driver has no files, and call trees follow the driver's own capability", () => {
  const got = languageExtensions([
    language("python", ["py"]),
    language("bend", ["bend"], { capabilities: { outline: true } }),
    language("ts", ["ts", "tsx"], { state: "failed", error: "not found" }),
  ]);
  assert.deepEqual(got.all, [".bend", ".py"]);
  assert.deepEqual(got.callTree, [".py"]);
});

test("skippedFolderNames: what every driver names, once, whether or not it runs; none named is none", () => {
  assert.deepEqual(skippedFolderNames([language("python", ["py"]), language("bend", ["bend"])]), []);
  assert.deepEqual(
    skippedFolderNames([language("ts", ["ts"], { skipDirs: ["node_modules", "dist"] }), language("py", ["py"]), language("js", ["js"], { skipDirs: ["dist"], state: "failed" })]),
    ["dist", "node_modules"],
  );
});

test("isInSkippedFolder: a component that is a skipped name, at any depth, exactly; the folder itself too", () => {
  const skipped = ["node_modules"];
  for (const yes of ["node_modules", "node_modules/pkg/index.ts", "a/node_modules/b.ts", "a\\node_modules\\b.ts", "src/deep/node_modules"]) assert.equal(isInSkippedFolder(yes, skipped), true, yes);
  for (const no of ["a.ts", "src/a.ts", "node_modules_x/a.ts", "src/my_node_modules/a.ts", "Node_Modules/a.ts", "node_modules.ts", "../node_modules/a.ts"]) assert.equal(isInSkippedFolder(no, skipped), false, no);
  assert.equal(isInSkippedFolder("node_modules/a.ts", []), false, "no driver names a folder: nothing is ignored");
});

test("the languages that load their project before a call tree, by extension, and which file is one's", () => {
  const loading = loadingLanguages([
    language("rust", ["rs"], { callTreeSeconds: 120 }),
    language("python", ["py"]),
    language("go", ["go"], { callTreeSeconds: 60, state: "failed" }),
    language("zig", ["zig"], { callTreeSeconds: 60, capabilities: {} }),
  ]);
  assert.deepEqual(loading, { ".rs": "Rust" });
  assert.equal(loadsFirst(loading, "src/a.rs"), "Rust");
  assert.equal(loadsFirst(loading, "src/a.rs::<S as T>::m"), "Rust");
  for (const other of ["src/a.py::f", "src/rs", ".rs", "", null]) assert.equal(loadsFirst(loading, other), null, String(other));
});
