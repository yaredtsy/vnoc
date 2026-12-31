import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { createFiles, textDoc } from "../server/editor/files.ts";

const at = (line: number, character: number) => ({ line, character });

test("a file as a document: its version, its lines, a range", () => {
  const doc = textDoc("\uFEFFclass A:\r\n    def f(self):\r\n        pass\r\n");
  assert.equal(doc.eol, "\r\n");
  assert.equal(doc.dirty, false);
  assert.equal(doc.line(1), "    def f(self):");
  assert.equal(doc.line(99), "", "a line past the last is the last");
  assert.equal(doc.text({ start: at(1, 4), end: at(2, 12) }), "def f(self):\r\n        pass");
  assert.equal(doc.text({ start: at(0, 0), end: at(0, 99) }), "class A:", "a character past the line's end is its end");
  assert.equal(doc.text({ start: at(2, 8), end: at(99, 0) }), "pass\r\n");
  assert.equal(doc.version, textDoc(doc.text()).version, "the same text has the same version");
  assert.notEqual(doc.version, textDoc("class B:\n").version);
  assert.ok(Number.isSafeInteger(doc.version));
});

/** A project folder and a folder beside it. */
function folders(t: TestContext) {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-files-")));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  const project = path.join(tmp, "project");
  const outside = path.join(tmp, "outside");
  for (const folder of [path.join(project, "src"), outside]) fs.mkdirSync(folder, { recursive: true });
  fs.writeFileSync(path.join(project, "src", "a.py"), "a = 1\n");
  fs.writeFileSync(path.join(outside, "secret"), "a secret\n");
  return { project, outside, files: createFiles(async () => [project]) };
}

test("a file of the project is read; one outside it is not", async (t) => {
  const { project, outside, files } = folders(t);
  assert.equal(await files.text(path.join(project, "src", "a.py")), "a = 1\n");
  assert.equal((await files.open(path.join(project, "src", "a.py"))).line(0), "a = 1");
  assert.equal(await files.exists(path.join(project, "src", "a.py")), true);
  assert.deepEqual(files.dirty(), []);
  await assert.rejects(files.text(path.join(outside, "secret")), /outside the project/);
  await assert.rejects(files.open(path.join(project, "..", "outside", "secret")), /outside the project/);
  assert.equal(await files.exists(path.join(outside, "secret")), false);
  await assert.rejects(files.text(path.join(project, "gone")));
});

test("a link in the project that points outside it is refused", async (t) => {
  const { project, outside, files } = folders(t);
  // a junction needs no right to make on Windows
  fs.symlinkSync(outside, path.join(project, "link"), "junction");
  await assert.rejects(files.text(path.join(project, "link", "secret")), /outside the project/);
  await assert.rejects(files.open(path.join(project, "link", "secret")), /outside the project/);
  assert.equal(await files.exists(path.join(project, "link", "secret")), false);
});

test("a link to a file outside the project is refused", { skip: process.platform === "win32" && "a file link needs a right on Windows" }, async (t) => {
  const { project, outside, files } = folders(t);
  fs.symlinkSync(path.join(outside, "secret"), path.join(project, "src", "s.py"));
  await assert.rejects(files.text(path.join(project, "src", "s.py")), /outside the project/);
});
