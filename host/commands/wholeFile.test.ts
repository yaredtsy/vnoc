import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";
import type { TestContext } from "node:test";

import type { EditSaveParams, Range } from "@vnoc/shared/messages";

import { ROOT, open, outcome } from "../pretend.ts";
import { SAVE_ANYWAY, WHOLE_EDIT_BYTES, rangeOfWritten } from "../saveDraft.ts";

// A whole file in the code editor (docs/38-standalone/04-the-shell.md §5): what may be edited, and its Save, with the pretend editor.

const TEXT = '"""ID: 0Q8V5W4T2F7KX9M3B6D1RZ4H7K"""\n\n\ndef a():\n    """ID: 1Q8V5W4T2F7KX9M3B6D1RZ4H7K"""\n    return 1\n';
const APP = path.join(ROOT, "app.py");
const README = path.join(ROOT, "README.md");

const whole = (content: string): Range => rangeOfWritten({ line: 0, character: 0 }, content);

async function ready(t: TestContext, relative: string, content: string) {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  const held = { content, version: 7, dirty: false };
  w.documents.set(path.join(ROOT, relative), held);
  const got = await w.vnoc.handlers.code({ path: relative, range: null });
  const draft = (text: string, over: Partial<EditSaveParams> = {}): EditSaveParams => ({ kind: "file", key: relative, path: relative, range: whole(got.text), version: got.version, base: got.text, prefix: "", eol: got.eol, text, ...over });
  return { ...w, held, got, draft, save: async (text: string) => outcome(await w.vnoc.handlers.editSave(draft(text))) };
}

for (const eol of ["\n", "\r\n"]) {
  test(`a whole file is saved as a whole, with its tabs and its line ends (${eol === "\n" ? "LF" : "CRLF"})`, async (t) => {
    const as = (text: string) => text.replace(/\n/g, eol);
    const w = await ready(t, "README.md", as("# V\n\n\titem\n"));
    const answer = await w.vnoc.handlers.editSave(w.draft("# V\n\n\titem\n\ttwo\n\nend"));
    assert.equal(w.held.content, as("# V\n\n\titem\n\ttwo\n\nend"));
    assert.deepEqual(answer, { saved: true, version: 8, range: whole(w.held.content) });
    assert.ok(!w.link.asked.some((a) => a.method === "vnoc/locate"));
  });
}

test("a change anywhere in the file since the draft started is a conflict, and the core is not asked", async (t) => {
  const w = await ready(t, "app.py", TEXT);
  w.held.content = `${TEXT}\nx = 1\n`;
  w.held.version++;
  assert.deepEqual(await w.save(TEXT.replace("return 1", "return 2")), { conflict: true });
  assert.equal(w.held.content, `${TEXT}\nx = 1\n`);
  assert.ok(!w.link.asked.some((a) => a.method === "vnoc/locate"));
});

test("every ID that goes is counted and asked for once: Cancel writes nothing, Save Anyway writes", async (t) => {
  const w = await ready(t, "app.py", TEXT);
  assert.deepEqual(await w.save("def a():\n    return 1\n"), { cancelled: true });
  assert.deepEqual(w.confirmed, [{ text: "This removes 2 IDs from app.py: their docs will be Missing.", buttons: [SAVE_ANYWAY], detail: undefined, warn: true }]);
  assert.equal(w.held.content, TEXT);
  w.answers.push(SAVE_ANYWAY);
  assert.deepEqual(await w.save(TEXT.replace('    """ID: 1Q8V5W4T2F7KX9M3B6D1RZ4H7K"""\n', "")), { saved: true });
  assert.equal(w.confirmed[1].text, "This removes an ID from app.py: its docs will be Missing.");
  assert.equal(w.confirmed.length, 2);
});

test("a file that no driver reads has no IDs to ask about", async (t) => {
  const w = await ready(t, "README.md", "ID: 12\n");
  assert.deepEqual(await w.save("nothing\n"), { saved: true });
  assert.deepEqual(w.confirmed, []);
});

test("read only, each in its words: a file of V-NOC's own, and one above 500 KB", async (t) => {
  const own = await ready(t, ".vnoc/nodes/X/note.md", "# note\n");
  assert.equal(own.got.readOnly, "note.md is one of V-NOC's own files, so it can be read here and not edited. A doc is edited on the docs page.");
  await assert.rejects(own.vnoc.handlers.editSave(own.draft("changed\n")), { message: own.got.readOnly });
  assert.equal(own.held.content, "# note\n");

  const large = await ready(t, "README.md", "x".repeat(WHOLE_EDIT_BYTES + 1));
  assert.equal(large.got.readOnly, "README.md has more than 500 KB, so it can be read here and not edited.");
  large.documents.set(README, { content: "é".repeat(WHOLE_EDIT_BYTES / 2), version: 1, dirty: false });
  assert.equal((await large.vnoc.handlers.code({ path: "README.md", range: null })).readOnly, undefined, "500 KB itself, counted in bytes");
});

test("a whole file that is gone is not made again", async (t) => {
  const w = await ready(t, "app.py", TEXT);
  w.documents.delete(APP);
  assert.deepEqual(await w.save("new\n"), { gone: true });
  assert.ok(!w.documents.has(APP));
});

test("Show Diff on a whole file: the file, and beside it the draft", async (t) => {
  const w = await ready(t, "app.py", TEXT);
  await w.vnoc.handlers.editDiff(w.draft("new\n"));
  assert.deepEqual(w.shown.at(-1), ["diff", APP, { title: "app.py: your draft ↔ app.py", text: "new\n" }]);
});
