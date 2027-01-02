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
  // the core reads it as an i32
  for (const text of ["", "a = 1\n", "b", "c", "d", "e"]) assert.ok(textDoc(text).version >= 0 && textDoc(text).version < 2 ** 31);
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
  return { project, outside, files: createFiles(async () => [project], async () => path.join(project, ".vnoc")) };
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

test("a file that is larger than asked for is not read", async (t) => {
  const { project, files } = folders(t);
  const file = path.join(project, "src", "a.py");
  assert.equal((await files.open(file, 6)).line(0), "a = 1");
  await assert.rejects(files.open(file, 5), { code: "EFBIG" });
  await assert.rejects(files.open(path.join(project, "gone"), 5), { code: "ENOENT" });
  await assert.rejects(files.open(path.join(project, "src"), 1 << 20), { code: "EISDIR" });
});

test("a document holds what it wrote: its version is the file's as written, and it can write again", async (t) => {
  const { project, files } = folders(t);
  const file = path.join(project, "src", "a.py");
  const doc = await files.open(file);
  const line = (end: number) => ({ start: { line: 0, character: 0 }, end: { line: 0, character: end } });
  assert.equal(await doc.replace(line(5), "a = 22"), true);
  assert.equal(doc.version, (await files.open(file)).version);
  assert.equal(doc.text(), "a = 22\n");
  // a formatter: the document still says what it wrote, and writes no more over what is there
  fs.writeFileSync(file, "a = (22)\n");
  assert.equal(doc.version, textDoc("a = 22\n").version);
  assert.equal(await doc.replace(line(6), "a = 3"), false);
  assert.equal(fs.readFileSync(file, "utf8"), "a = (22)\n");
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

test("what a path is: a file, a folder, or nothing; nothing outside the project either", async (t) => {
  const { project, outside, files } = folders(t);
  assert.equal(await files.kind(path.join(project, "src", "a.py")), "file");
  assert.equal(await files.kind(path.join(project, "src")), "folder");
  assert.equal(await files.kind(project), "folder");
  assert.equal(await files.kind(path.join(project, "gone")), undefined);
  assert.equal(await files.kind(path.join(outside, "secret")), undefined);
});

/** A node folder under `.vnoc/`, with one file. */
function node(project: string, name: string): string {
  const folder = path.join(project, ".vnoc", "nodes", name);
  fs.mkdirSync(folder, { recursive: true });
  fs.writeFileSync(path.join(folder, "node.toml"), name);
  return folder;
}
const text = (folder: string) => fs.readFileSync(path.join(folder, "node.toml"), "utf8");

test("node folders are moved inside `.vnoc/`, with the folder above made", async (t) => {
  const { project, files } = folders(t);
  const [a, b] = [node(project, "a"), node(project, "b")];
  const trash = path.join(project, ".vnoc", "local", "trash", "x", "nodes");
  await files.move([{ from: a, to: path.join(trash, "a") }, { from: b, to: path.join(trash, "b") }]);
  assert.deepEqual([text(path.join(trash, "a")), text(path.join(trash, "b")), fs.existsSync(a), fs.existsSync(b)], ["a", "b", false, false]);
});

test("nothing is written over, and when one move fails those before it are taken back", async (t) => {
  const { project, files } = folders(t);
  const [a, b, c] = [node(project, "a"), node(project, "b"), node(project, "c")];
  const to = (name: string) => path.join(project, ".vnoc", "to", name);
  // an empty folder too: a rename by the system would take its place
  fs.mkdirSync(to("b"), { recursive: true });
  await assert.rejects(files.move([{ from: a, to: to("a") }, { from: b, to: to("b") }]), /written over/);
  assert.deepEqual([text(a), text(b), fs.existsSync(to("a")), fs.readdirSync(to("b"))], ["a", "b", false, []]);
  await assert.rejects(files.move([{ from: a, to: to("a") }, { from: c, to: to("a") }]), /written over/);
  await assert.rejects(files.move([{ from: a, to: to("a") }, { from: path.join(project, ".vnoc", "gone"), to: to("g") }]));
  assert.deepEqual([text(a), text(c), fs.existsSync(to("a"))], ["a", "c", false]);
});

test("nothing is moved out of `.vnoc/` or into it, by `..` or by a link either", async (t) => {
  const { project, outside, files } = folders(t);
  const a = node(project, "a");
  const vnoc = path.join(project, ".vnoc");
  fs.symlinkSync(outside, path.join(vnoc, "link"), "junction");
  const refused = [
    { from: path.join(project, "src", "a.py"), to: path.join(vnoc, "a.py") },
    { from: a, to: path.join(project, "src", "a") },
    { from: a, to: `${vnoc}${path.sep}..${path.sep}escaped` },
    { from: a, to: path.join(vnoc, "link", "a") },
    { from: a, to: path.join(vnoc, "link", "new", "a") },
    { from: path.join(vnoc, "link", "secret"), to: path.join(vnoc, "secret") },
    { from: vnoc, to: path.join(vnoc, "self") },
  ];
  for (const one of refused) await assert.rejects(files.move([one]), /nothing is moved/, `${one.from} -> ${one.to}`);
  assert.deepEqual([text(a), fs.readdirSync(outside), fs.existsSync(path.join(project, "src", "a.py"))], ["a", ["secret"], true]);
  await assert.rejects(createFiles(async () => [project]).move([{ from: a, to: path.join(vnoc, "b") }]), /does not know its folder/);
});

test("only a file that is not there is missing: a deleted or renamed one, not one that cannot be read", { skip: process.platform === "win32" }, async (t) => {
  const { project, files } = folders(t);
  const file = path.join(project, "src", "a.py");
  assert.equal(await files.missing(file), false);
  assert.equal(await files.missing(path.join(project, "gone")), true);
  assert.equal(await files.missing(path.join(file, "below-a-file")), true);

  fs.chmodSync(file, 0o000);
  t.after(() => fs.existsSync(file) && fs.chmodSync(file, 0o644));
  assert.equal(await files.missing(file), false);
  await assert.rejects(files.open(file), { code: "EACCES" });
  // a folder that cannot be looked into: the file may well be there
  fs.chmodSync(path.join(project, "src"), 0o000);
  try {
    assert.equal(await files.missing(file), false);
  } finally {
    fs.chmodSync(path.join(project, "src"), 0o755);
  }

  fs.renameSync(file, path.join(project, "src", "b.py"));
  assert.equal(await files.missing(file), true);
});
