import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";
import type { TestContext } from "node:test";
import { pathToFileURL } from "node:url";

import { A, ROOT, open } from "../pretend.ts";

// A doc added, moved, removed and brought back, with the pretend editor: what is asked of the person, what of the core, and when a file is saved.

const FILE = path.join(ROOT, "app.py");
const DOC = path.join(ROOT, ".vnoc", "nodes", "X", "Overview.md");

/** A window with its structure read, the file of `a` open, and a core that attaches a doc. */
async function ready(t: TestContext, dirty = false) {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  w.documents.set(FILE, { content: "def a():\n    pass\n", version: 7, dirty });
  w.documents.set(DOC, { content: "---\ntitle: Overview\n---\n# Overview\n\n", version: 1, dirty: false });
  w.link.replies["vnoc/projectInfo"] = { initialized: true, markers: true };
  w.link.replies["vnoc/attach"] = { id: "X", doc: DOC, id_in_code: true, notice: null };
  const asked = (method: string) => w.link.asked.filter((a) => a.method === method).map((a) => a.params as Record<string, unknown>);
  return { ...w, asked };
}

test("Add Doc: the title box says what each kind is, and the core is given the file as the person has it", async (t) => {
  const w = await ready(t);
  w.typed.push({ value: "Overview" });
  assert.deepEqual(await w.vnoc.handlers.addDoc({ key: A }), { added: true });

  const { value, words } = w.inputs[0];
  assert.equal(value, "Overview", "the first doc of a node is pre-filled; a later one starts empty");
  assert.deepEqual([words("", 0).title, words("", 0).problem, words("", 0).button?.icon], ["Add doc: Markdown note", "A doc needs a title", "browser"]);
  assert.deepEqual([words("Page", 1).title, words("Page", 1).problem, words("Page", 1).button?.icon], ["Add doc: HTML page", undefined, "markdown"]);
  assert.equal(words("Page.html", 0).title, "Add doc: HTML page", "the ending decides over the button");
  assert.equal(words("Page", 2).title, "Add doc: Markdown note");

  assert.deepEqual(w.asked("vnoc/attach"), [{ key: A, title: "Overview", markers: undefined, document: { uri: pathToFileURL(FILE).href, version: 7, text: "def a():\n    pass\n" } }]);
  assert.deepEqual(w.saves, [FILE], "the ID is in the buffer: it is saved");
  assert.deepEqual(w.shown, [["newDoc", A, DOC, 5]]);
  assert.deepEqual(w.added, [true]);
});

test("Add Doc: a page by the button; a file with unsaved work of the person's own is not saved", async (t) => {
  const w = await ready(t, true);
  w.typed.push({ value: "Page", choice: 1 });
  await w.vnoc.handlers.addDoc({ key: A });
  assert.equal(w.asked("vnoc/attach")[0].format, "html");
  assert.deepEqual(w.saves, []);
});

test("Add Doc: the first doc of a project asks, with two buttons, and Cancel writes nothing", async (t) => {
  const w = await ready(t);
  w.link.replies["vnoc/projectInfo"] = { initialized: false, markers: true };
  w.typed.push({ value: "One" });
  assert.deepEqual(await w.vnoc.handlers.addDoc({ key: A }), { added: false });
  assert.deepEqual(w.confirmed, [{ text: "V-NOC will add an ID line in a's code and create a .vnoc/ folder in this repository.", buttons: ["Add doc", "Add without ID"], detail: undefined, warn: undefined }]);
  assert.deepEqual([w.asked("vnoc/attach"), w.saves, w.added], [[], [], []]);

  w.typed.push({ value: "Two" });
  w.answers.push("Add without ID");
  await w.vnoc.handlers.addDoc({ key: A });
  assert.equal(w.asked("vnoc/attach")[0].markers, false);
});

test("Add Doc: a dismissed box writes nothing; what the core refuses is said, and no doc was added", async (t) => {
  const w = await ready(t);
  w.typed.push(undefined);
  assert.deepEqual(await w.vnoc.handlers.addDoc({ key: A }), { added: false });
  assert.deepEqual([w.asked("vnoc/projectInfo"), w.asked("vnoc/attach")], [[], []]);
  w.typed.push({ value: "One" });
  w.link.replies["vnoc/attach"] = new Error("no");
  assert.deepEqual(await w.vnoc.handlers.addDoc({ key: A }), { added: false });
  assert.deepEqual(w.said, [{ text: "V-NOC: no", buttons: [] }]);
  await assert.rejects(w.vnoc.handlers.addDoc({ key: "gone.py::x" }), { message: "That node is not in the structure any more." });
});
