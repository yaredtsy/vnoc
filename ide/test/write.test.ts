import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { createFiles } from "../server/editor/files.ts";
import { writeFile } from "../server/editor/write.ts";

// A file of the project is written (`Doc.replace` on a disk): the bytes of one range and no others, and nothing when the file is not what was read.

const posix = { skip: process.platform === "win32" };
const BOM = "\uFEFF";

/** A project folder, with a folder beside it. Every write of a test is in there. */
function folders(t: TestContext) {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-write-")));
  assert.ok(fs.statSync(tmp).isDirectory() && tmp.includes("vnoc-write-"));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  const project = path.join(tmp, "project");
  const outside = path.join(tmp, "outside");
  for (const folder of [project, outside]) fs.mkdirSync(folder);
  const files = createFiles(async () => [project], async () => path.join(project, ".vnoc"));
  const put = (name: string, content: string | Buffer) => {
    const file = path.join(project, name);
    fs.writeFileSync(file, content);
    return file;
  };
  return { project, outside, files, put };
}

const range = (fromLine: number, fromCharacter: number, toLine: number, toCharacter: number) => ({ start: { line: fromLine, character: fromCharacter }, end: { line: toLine, character: toCharacter } });
const left = (folder: string) => fs.readdirSync(folder).filter((name) => name.endsWith(".vnoc-tmp"));

test("only the range's bytes change: CRLF, mixed endings, a byte order mark, no newline at the end, tabs, and characters of many bytes", async (t) => {
  const { project, files, put } = folders(t);
  for (const [name, content, at, text, after] of [
    ["crlf.py", "a = 1\r\ndef f():\r\n    return 1\r\nb = 2\r\n", range(1, 0, 2, 12), "def f():\r\n    return 20", "a = 1\r\ndef f():\r\n    return 20\r\nb = 2\r\n"],
    ["mixed.py", "a = 1\r\ndef f():\n    return 1\nb = 2\r\nc = 3\r", range(1, 0, 2, 12), "def f():\n    return 20", "a = 1\r\ndef f():\n    return 20\nb = 2\r\nc = 3\r"],
    ["bom.py", `${BOM}def f():\n    return 1\n`, range(0, 0, 1, 12), "def f():\n    return 20", `${BOM}def f():\n    return 20\n`],
    ["open.py", "x = 1\ndef f():\n\treturn 1", range(1, 0, 2, 9), "def f():\n\treturn 20", "x = 1\ndef f():\n\treturn 20"],
    ["wide.py", "π = '😀é'\ndef f():\n    return '日本'\nz = 'ß'\n", range(1, 0, 2, 15), "def f():\n    return '語'", "π = '😀é'\ndef f():\n    return '語'\nz = 'ß'\n"],
    ["same-line.py", `${BOM}é = 1; ß = 2; c = 3\n`, range(0, 7, 0, 12), "ß = 20", `${BOM}é = 1; ß = 20; c = 3\n`],
  ] as const) {
    const file = put(name, content);
    const doc = await files.open(file);
    assert.equal(doc.readOnly, undefined);
    assert.equal(await doc.replace(at, text), true, name);
    assert.ok(fs.readFileSync(file).equals(Buffer.from(after)), `${name}: ${JSON.stringify(fs.readFileSync(file, "utf8"))}`);
  }
  assert.deepEqual(left(project), []);
});

test("a file that is not what was read is not written: changed, only its byte order mark taken away, deleted", async (t) => {
  const { project, files, put } = folders(t);
  for (const [name, happen, after] of [
    ["changed.py", (file: string) => fs.writeFileSync(file, "x = 2\n"), "x = 2\n"],
    ["bom.py", (file: string) => fs.writeFileSync(file, "x = 1\n"), "x = 1\n"],
    ["deleted.py", (file: string) => fs.unlinkSync(file), undefined],
  ] as const) {
    const file = put(name, name === "bom.py" ? `${BOM}x = 1\n` : "x = 1\n");
    const doc = await files.open(file);
    happen(file);
    assert.equal(await doc.replace(range(0, 4, 0, 5), "9"), false, name);
    assert.equal(fs.existsSync(file) ? fs.readFileSync(file, "utf8") : undefined, after, name);
  }
  assert.deepEqual(left(project), []);
});

test("a change while the temporary file is written is seen before the rename", async (t) => {
  const { project, put } = folders(t);
  const file = put("a.py", "x = 1\n");
  const write = { file, real: file, read: Buffer.from("x = 1\n"), written: Buffer.from("x = 9\n") };
  const renamed = writeFile(write, (from, to, still) => {
    assert.equal(fs.readFileSync(from, "utf8"), "x = 9\n");
    fs.writeFileSync(to, "x = 2\n"); // another program, in the meantime
    return still();
  });
  assert.equal(renamed, false);
  assert.equal(fs.readFileSync(file, "utf8"), "x = 2\n");
  assert.deepEqual(left(project), []);
});

test("a rename that fails leaves the file as it was, and no temporary file", async (t) => {
  const { project, put } = folders(t);
  const file = put("a.py", "x = 1\n");
  const write = { file, real: file, read: Buffer.from("x = 1\n"), written: Buffer.from("x = 9\n") };
  assert.throws(() => writeFile(write, () => {
    throw Object.assign(new Error("ENOSPC"), { code: "ENOSPC" });
  }), /ENOSPC/);
  assert.equal(fs.readFileSync(file, "utf8"), "x = 1\n");
  assert.deepEqual(left(project), []);
});

test("a file that is not UTF-8, and one that may not be written, say so and are not written", posix, async (t) => {
  const { files, put } = folders(t);
  const latin = put("latin.py", Buffer.from([0x78, 0x20, 0x3d, 0x20, 0x27, 0xe9, 0x27, 0x0a])); // x = 'é' in Latin-1
  const locked = put("locked.py", "x = 1\n");
  fs.chmodSync(locked, 0o444);
  for (const [file, why] of [
    [latin, "latin.py is not valid UTF-8, so it can be read here and not edited."],
    [locked, "locked.py is read-only, so it can be read here and not edited."],
  ]) {
    const before = fs.readFileSync(file);
    const doc = await files.open(file);
    assert.equal(doc.readOnly, why);
    await assert.rejects(doc.replace(range(0, 0, 0, 1), "y"), { message: why });
    assert.ok(fs.readFileSync(file).equals(before));
  }
  // made read-only after it was read
  const late = put("late.py", "x = 1\n");
  const doc = await files.open(late);
  assert.equal(doc.readOnly, undefined);
  fs.chmodSync(late, 0o444);
  assert.equal((await files.open(late)).readOnly, "late.py is read-only, so it can be read here and not edited.");
});

test("half of a character is not written", async (t) => {
  const { files, put } = folders(t);
  const file = put("a.py", "x = 1\n");
  const doc = await files.open(file);
  await assert.rejects(doc.replace(range(0, 4, 0, 5), "'\uD800'"), /half of a character/);
  assert.equal(fs.readFileSync(file, "utf8"), "x = 1\n");
});

test("the mode stays", posix, async (t) => {
  const { files, put } = folders(t);
  for (const mode of [0o755, 0o640, 0o600, 0o666]) {
    const file = put(`a${mode}.py`, "x = 1\n");
    fs.chmodSync(file, mode);
    assert.equal(await (await files.open(file)).replace(range(0, 4, 0, 5), "9"), true);
    assert.equal(fs.statSync(file).mode & 0o7777, mode);
  }
});

test("a link is written through and stays a link; one that leads elsewhere by then, or out of the project, is not written", posix, async (t) => {
  const { project, outside, files, put } = folders(t);
  const target = put("target.py", "x = 1\n");
  const link = path.join(project, "link.py");
  fs.symlinkSync(target, link);
  assert.equal(await (await files.open(link)).replace(range(0, 4, 0, 5), "9"), true);
  assert.ok(fs.lstatSync(link).isSymbolicLink());
  assert.equal(fs.readFileSync(target, "utf8"), "x = 9\n");

  const doc = await files.open(link);
  const away = path.join(outside, "away.py");
  fs.writeFileSync(away, "x = 9\n"); // the same text, out of the project
  fs.unlinkSync(link);
  fs.symlinkSync(away, link);
  assert.equal(await doc.replace(range(0, 4, 0, 5), "7"), false);
  assert.equal(fs.readFileSync(away, "utf8"), "x = 9\n");
  assert.equal(fs.readFileSync(target, "utf8"), "x = 9\n");
  await assert.rejects(files.open(link), /outside the project/);
});

test("a file with a second name keeps it: both have the new text, and it is the same file", posix, async (t) => {
  const { project, files, put } = folders(t);
  const file = put("a.py", "x = 1\nlonger = 'text'\n");
  const other = path.join(project, "b.py");
  fs.linkSync(file, other);
  const inode = fs.statSync(file).ino;
  assert.equal(await (await files.open(file)).replace(range(1, 0, 1, 15), "y = 2"), true);
  assert.equal(fs.readFileSync(other, "utf8"), "x = 1\ny = 2\n");
  assert.deepEqual([fs.statSync(file).ino, fs.statSync(other).ino, fs.statSync(file).nlink], [inode, inode, 2]);
  assert.deepEqual(left(project), []);
});
