import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";
import type { TestContext } from "node:test";

import type { EditSaveParams, Range } from "@vnoc/shared/messages";

import { SAVE_ANYWAY } from "../saveDraft.ts";
import { A, ROOT, open, outcome, until } from "../pretend.ts";

// Save on a draft, with the pretend editor: each row of docs/17-edit-in-canvas.md §6, what changes while the core or the person is asked, and Show Diff.

const FILE = path.join(ROOT, "app.py");
const DOC = path.join(ROOT, ".vnoc", "nodes", "X", "note.md");
const BASE = "def a():\n    return 1";
const TEXT = `${BASE}\n\n\ndef b():\n    return 2\n`;
const at = (from: number, to: number, end = 12): Range => ({ start: { line: from, character: 0 }, end: { line: to, character: end } });
const ADDED = "# above\n\n";

const draft = (over: Partial<EditSaveParams> = {}): EditSaveParams => ({ key: A, path: "app.py", range: at(0, 1), version: 7, base: BASE, prefix: "", eol: "\n", text: "def a():\n    return 10", ...over });

async function ready(t: TestContext, content = TEXT, version = 7) {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  const held = { content, version, dirty: false };
  w.documents.set(FILE, held);
  /** someone writes in the document */
  const edit = (from: string, to: string) => {
    held.content = held.content.replace(from, to);
    held.version++;
  };
  /** a `locate` that answers where `a` is now; `first`: what happens before it does */
  const found = (range: Range | null, first = () => {}) => async () => {
    first();
    return range;
  };
  const save = async (...asked: Parameters<typeof w.vnoc.commands.editSaveOf>) => outcome(await w.vnoc.commands.editSaveOf(...asked));
  return { ...w, held, edit, found, save };
}

test("the version is the draft's and the range holds what it started from: written at that range, and saved", async (t) => {
  const w = await ready(t);
  assert.deepEqual(await w.save(draft()), { saved: true });
  assert.equal(w.held.content, TEXT.replace("return 1", "return 10"));
  assert.deepEqual(w.saves, [FILE]);
});

test("the version is the draft's and the range holds what Save would write: saved already, nothing is written", async (t) => {
  const w = await ready(t, TEXT.replace("return 1", "return 10"));
  assert.deepEqual(await w.save(draft({ range: at(0, 1, 13) })), { saved: true });
  assert.deepEqual([w.held.version, w.saves], [7, []]);
  w.held.dirty = true; // in the buffer, not on disk
  assert.deepEqual(await w.save(draft({ range: at(0, 1, 13) })), { written: true });
});

test("the version is the draft's and the range holds something else: a conflict", async (t) => {
  const w = await ready(t, TEXT.replace("return 1", "return 3"));
  assert.deepEqual(await w.save(draft()), { conflict: true });
  assert.deepEqual([w.held.version, w.saves], [7, []]);
});

test("the document moved on: the core says where the function is, and it is written there; or it is gone, changed, or saved already", async (t) => {
  const moved = await ready(t, ADDED + TEXT, 8);
  assert.deepEqual(await moved.save(draft(), moved.found(at(2, 3))), { saved: true });
  assert.equal(moved.held.content, ADDED + TEXT.replace("return 1", "return 10"));

  for (const [content, range, answer] of [
    [TEXT.replace("def a():", "def z():"), null, { gone: true }],
    [ADDED + TEXT.replace("return 1", "return 3"), at(2, 3), { conflict: true }],
    [ADDED + TEXT.replace("return 1", "return 10"), at(2, 3, 13), { saved: true }],
  ] as const) {
    const w = await ready(t, content, 8);
    assert.deepEqual(await w.save(draft(), w.found(range)), answer);
    assert.deepEqual([w.held.content, w.saves], [content, []]);
  }
});

test("with no `locate` of a test's own the core is asked, with the document as it is", async (t) => {
  const w = await ready(t, ADDED + TEXT, 8);
  w.link.replies["vnoc/locate"] = { range: at(2, 3) };
  assert.deepEqual(await w.save(draft()), { saved: true });
  const asked = w.link.asked.filter((a) => a.method === "vnoc/locate").map((a) => a.params as unknown as { key: string; document: { version: number; text: string } });
  assert.deepEqual([asked[0].key, asked[0].document.version, asked[0].document.text], [A, 8, ADDED + TEXT]);
});

test("the document changes while the core is looking: a conflict, and nothing is written", async (t) => {
  const w = await ready(t, ADDED + TEXT, 8);
  assert.deepEqual(await w.save(draft(), w.found(at(2, 3), () => w.edit("return 2", "return 22"))), { conflict: true });
  assert.deepEqual([w.held.content, w.saves], [ADDED + TEXT.replace("return 2", "return 22"), []]);
});

test("a document with unsaved changes is written in the buffer, and not saved for the person", async (t) => {
  const w = await ready(t);
  w.held.dirty = true;
  assert.deepEqual(await w.save(draft()), { written: true });
  assert.deepEqual([w.held.content.includes("return 10"), w.saves], [true, []]);
});

const ID_BASE = 'def a():\n    """ID: 0Q8V5W4T2F7KX9M3B6D1RZ4H7K"""';
const ID_TEXT = `${ID_BASE}\n\n\ndef b():\n    return 2\n`;
const ID_RANGE: Range = { start: { line: 0, character: 0 }, end: { line: 1, character: ID_BASE.split("\n")[1].length } };
const noId = () => draft({ base: ID_BASE, range: ID_RANGE, text: 'def a():\n    """."""' });

test("a draft that takes the ID away asks first: Cancel writes nothing, Save Anyway writes", async (t) => {
  const w = await ready(t, ID_TEXT);
  assert.deepEqual(await w.save(noId()), { cancelled: true });
  assert.deepEqual(w.confirmed, [{ text: "This removes a's ID: its docs will be Missing.", buttons: [SAVE_ANYWAY], detail: undefined, warn: true }]);
  assert.deepEqual([w.held.version, w.saves], [7, []]);
  w.answers.push(SAVE_ANYWAY);
  assert.deepEqual(await w.save(noId()), { saved: true });
  assert.equal(w.held.content, ID_TEXT.replace('"""ID: 0Q8V5W4T2F7KX9M3B6D1RZ4H7K"""', '"""."""'));
});

test("the document changes while the question is open: the rows are run again on what is there, and it is asked once", async (t) => {
  for (const [change, range, answer] of [
    [["def a", "# above\n\ndef a"], { start: { line: 2, character: 0 }, end: { line: 3, character: ID_RANGE.end.character } }, { saved: true }],
    [['"""ID', '"""Changed. ID'], ID_RANGE, { conflict: true }],
    [["def a():", "def z():"], null, { gone: true }],
  ] as const) {
    const w = await ready(t, ID_TEXT);
    let answered!: (button: string) => void;
    w.answers.push(new Promise<string>((resolve) => (answered = resolve)));
    const saving = w.save(noId(), w.found(range));
    await until("the question", () => w.confirmed.length === 1);
    w.edit(change[0], change[1]);
    const before = w.held.content;
    answered(SAVE_ANYWAY);
    assert.deepEqual(await saving, answer);
    assert.equal(w.confirmed.length, 1);
    assert.equal(w.held.content, "saved" in answer ? before.replace('"""ID: 0Q8V5W4T2F7KX9M3B6D1RZ4H7K"""', '"""."""') : before);
  }
});

test("Show Diff: the file, and beside it the file with the draft where the function is now; nothing is written", async (t) => {
  const w = await ready(t, ADDED + TEXT, 8);
  w.link.replies["vnoc/locate"] = { range: at(2, 3) };
  await w.vnoc.handlers.editDiff(draft());
  assert.deepEqual(w.shown, [["diff", FILE, { title: "a: your draft ↔ app.py", text: ADDED + TEXT.replace("return 1", "return 10") }]]);
  assert.deepEqual([w.held.version, w.saves], [8, []]);
  // where the core finds nothing, where the draft started
  w.link.replies["vnoc/locate"] = null;
  await w.vnoc.handlers.editDiff(draft({ range: at(2, 3) }));
  assert.equal((w.shown[1][2] as { text: string }).text, ADDED + TEXT.replace("return 1", "return 10"));
});

test("the file is deleted or renamed: gone; one that cannot be read is an error; nothing is written in any", async (t) => {
  for (const [what, happen] of [
    ["deleted", (w: Awaited<ReturnType<typeof ready>>) => void w.documents.delete(FILE)],
    ["renamed", (w: Awaited<ReturnType<typeof ready>>) => void (w.documents.delete(FILE), w.documents.set(path.join(ROOT, "other.py"), w.held))],
    ["unreadable", (w: Awaited<ReturnType<typeof ready>>) => void Object.assign(w.held, { unreadable: true })],
  ] as const) {
    const w = await ready(t);
    happen(w);
    if (what === "unreadable") await assert.rejects(w.save(draft()), /EACCES/);
    else assert.deepEqual(await w.save(draft()), { gone: true }, what);
    assert.deepEqual([w.held.content, w.held.version, w.saves], [TEXT, 7, []], what);
  }
});

test("the file goes while the core is looking, or while the question is open: gone, though the editor still holds it", async (t) => {
  const looking = await ready(t, ADDED + TEXT, 8);
  assert.deepEqual(await looking.save(draft(), looking.found(at(2, 3), () => looking.documents.delete(FILE))), { gone: true });
  assert.deepEqual([looking.held.content, looking.saves], [ADDED + TEXT, []]);

  const asking = await ready(t, ID_TEXT);
  let answered!: (button: string) => void;
  asking.answers.push(new Promise<string>((resolve) => (answered = resolve)));
  const saving = asking.save(noId());
  await until("the question", () => asking.confirmed.length === 1);
  asking.documents.delete(FILE);
  answered(SAVE_ANYWAY);
  assert.deepEqual(await saving, { gone: true });
  assert.deepEqual([asking.held.content, asking.saves], [ID_TEXT, []]);
});

test("Open in Editor and Show Diff on a file that is not there any more say so, and open nothing", async (t) => {
  const w = await ready(t);
  w.documents.delete(FILE);
  await w.vnoc.handlers.openAt({ path: "app.py", range: at(0, 1) });
  await w.vnoc.handlers.openDoc({ path: DOC });
  await w.vnoc.handlers.editDiff(draft());
  assert.deepEqual(w.said.map((s) => s.text), ["app.py is not there any more.", "note.md is not there any more.", "app.py is not there any more."]);
  assert.deepEqual(w.shown, []);
});

test("a document read from a disk: the file changed while the core was looking, so the rows run again on what is there", async (t) => {
  // elsewhere in the file: written where the function is by then
  const moved = await ready(t, ADDED + TEXT, 8);
  Object.assign(moved.held, { onDisk: true });
  let looked = 0;
  const locate = async (_key: string, document: { text: string }) => {
    if (looked++ === 0) moved.edit("# above", "# above\n# more");
    const line = document.text.split("\n").indexOf("def a():");
    return at(line, line + 1);
  };
  assert.deepEqual(await moved.save(draft(), locate), { saved: true });
  assert.equal(looked, 2);
  assert.equal(moved.held.content, `# above\n# more\n\n${TEXT.replace("return 1", "return 10")}`);

  // in the function: judged again, a conflict
  const changed = await ready(t, ADDED + TEXT, 8);
  Object.assign(changed.held, { onDisk: true });
  assert.deepEqual(await changed.save(draft(), changed.found(at(2, 3), () => changed.held.content.includes("return 3") || changed.edit("return 1", "return 3"))), { conflict: true });
  assert.equal(changed.held.content, ADDED + TEXT.replace("return 1", "return 3"));

  // the version is the draft's and the file changes between the read and the write: `replace` says no, and the core is asked
  const late = await ready(t);
  Object.assign(late.held, { onDisk: true });
  const { files } = late.editor;
  const open = files.open;
  let opened = 0;
  files.open = async (file) => {
    const doc = await open(file);
    if (opened++ === 0) late.edit("def a():", "# new\ndef a():");
    return doc;
  };
  assert.deepEqual(await late.save(draft(), late.found(at(1, 2))), { saved: true });
  assert.equal(late.held.content, `# new\n${TEXT.replace("return 1", "return 10")}`);
});

test("a file that changes each time it is judged is a conflict after three more tries, and is not written", async (t) => {
  const w = await ready(t, ADDED + TEXT, 8);
  Object.assign(w.held, { onDisk: true });
  let looked = 0;
  assert.deepEqual(await w.save(draft(), w.found(at(2, 3), () => w.edit("return 2", `return 2${looked++}`))), { conflict: true });
  assert.equal(looked, 4);
  assert.ok(w.held.content.includes("return 1\n"));
});

test("a file that cannot be edited says why: to a card with its code, and to the pencil of a doc", async (t) => {
  const w = await ready(t);
  const why = "app.py is read-only, so it can be read here and not edited.";
  const open = w.editor.files.open;
  w.editor.files.open = async (file) => ({ ...(await open(file)), readOnly: why });
  assert.equal((await w.vnoc.handlers.code({ path: "app.py", range: at(0, 1) })).readOnly, why);
  assert.equal((await w.vnoc.handlers.code({ path: "app.py", range: null })).readOnly, why);
  w.documents.set(DOC, { content: "# n\n", version: 1, dirty: false });
  assert.deepEqual(await w.vnoc.handlers.editStart({ kind: "doc", path: DOC, page: "docs" }), { readOnly: why });
});


for (const eol of ["\n", "\r\n"] as const) {
  test(`saved says the version and where the written text is: the next draft starts on it, and no core is asked (${eol === "\n" ? "LF" : "CRLF"})`, async (t) => {
    const as = (text: string) => text.replace(/\n/g, eol);
    const w = await ready(t, as(TEXT));
    const first = draft({ base: as(BASE), eol, text: "def a():\n    x = 1\n\n    return x" });
    const answer = await w.vnoc.commands.editSaveOf(first);
    assert.deepEqual(answer, { saved: true, version: 8, range: { start: { line: 0, character: 0 }, end: { line: 3, character: 12 } } });
    assert.ok("saved" in answer);
    const asked = w.link.asked.length;
    const next = { ...first, version: answer.version, range: answer.range, base: as(first.text), text: "def a():\n    return 3" };
    assert.deepEqual(await w.vnoc.commands.editSaveOf(next), { saved: true, version: 9, range: at(0, 1) });
    assert.equal(w.held.content, as(TEXT.replace("return 1", "return 3")));
    assert.equal(w.link.asked.length, asked);
    // saved already: the same answer, and nothing is written
    assert.deepEqual(await w.vnoc.commands.editSaveOf({ ...next, range: at(0, 1) , version: 9}), { saved: true, version: 9, range: at(0, 1) });
    assert.equal(w.held.version, 9);
  });
}

test("one line: the range starts where the draft's did", async (t) => {
  const w = await ready(t, "x = 1; y = lambda: 2\n");
  const range = { start: { line: 0, character: 11 }, end: { line: 0, character: 20 } };
  assert.deepEqual(await w.vnoc.commands.editSaveOf(draft({ range, base: "lambda: 2", text: "lambda: 200" })), { saved: true, version: 8, range: { start: range.start, end: { line: 0, character: 22 } } });
});

for (const [name, formats, second, after] of [
  ["above the function", (text: string) => (text.startsWith("# top") ? text : `# top\n${text}`), { saved: true }, "# top\ndef a():\n    return 11\n"],
  ["of the function itself", (text: string) => text.replace("return 10", "return (10)"), { conflict: true }, "def a():\n    return (10)\n"],
] as const) {
  test(`a formatter changes the file right after a save, ${name}: the answer's version is not the file's, so the next save looks again`, async (t) => {
    const w = await ready(t, `${BASE}\n`);
    Object.assign(w.held, { formats });
    const answer = await w.vnoc.commands.editSaveOf(draft());
    assert.ok("saved" in answer);
    assert.equal(answer.version, 8, "of what was written, not of what the formatter made of it");
    assert.equal(w.held.version, 9);
    const line = w.held.content.startsWith("# top") ? 1 : 0;
    w.link.replies["vnoc/locate"] = { range: { start: { line, character: 0 }, end: { line: line + 1, character: w.held.content.split("\n")[line + 1].length } } };
    const next = draft({ version: answer.version, range: answer.range, base: "def a():\n    return 10", text: "def a():\n    return 11" });
    assert.deepEqual(outcome(await w.vnoc.commands.editSaveOf(next)), second);
    assert.equal(w.held.content, after);
  });
}
