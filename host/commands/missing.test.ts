import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";
import type { TestContext } from "node:test";

import { A, ROOT, STRUCTURE, open } from "../pretend.ts";

// Relink, Remove and Restore, and a Problem's click, with the pretend editor.

const FILE = path.join(ROOT, "app.py");
const MISSING = STRUCTURE.missing[0];
const plan = { from: path.join(ROOT, ".vnoc", "nodes", "MISSING"), to: path.join(ROOT, ".vnoc", "local", "trash", "MISSING") };

async function ready(t: TestContext) {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  w.documents.set(FILE, { content: "def b():\n    pass\n", version: 3, dirty: false });
  const asked = (method: string) => w.link.asked.filter((a) => a.method === method).map((a) => a.params as Record<string, unknown>);
  return { ...w, asked };
}

test("Relink: the places that can take the docs; the one picked gets them, and its file is saved when the ID went in", async (t) => {
  const w = await ready(t);
  w.link.replies["vnoc/relink"] = { written: "id", notice: null };
  w.choices.push("b");
  assert.equal(await w.vnoc.commands.relinkMissing(ROOT, MISSING, w.vnoc.core.tree!), true);
  assert.deepEqual([w.picks[0].options.title, w.picks[0].options.match, w.picks[0].items.map((i) => i.label)], ["Relink gone", ["description"], ["b"]]); // `a` has docs of its own
  assert.equal(w.asked("vnoc/relink")[0].to, "app.py::b");
  assert.deepEqual(w.saves, [FILE]);
  assert.deepEqual(w.said, [{ text: "V-NOC: the docs of gone are now on b.", buttons: [] }]);
  w.choices.push(undefined);
  assert.equal(await w.vnoc.commands.relinkMissing(ROOT, MISSING, w.vnoc.core.tree!), false);
  assert.equal(w.asked("vnoc/relink").length, 1);
});

test("Write ID: nothing is saved when the core wrote nothing", async (t) => {
  const w = await ready(t);
  w.link.replies["vnoc/writeId"] = { written: false, notice: "The ID is there." };
  assert.equal(await w.vnoc.commands.writeId(ROOT, w.vnoc.core.tree!.children[0].children[0]), false);
  assert.equal(w.asked("vnoc/writeId")[0].key, A);
  assert.deepEqual(w.saves, []);
  assert.deepEqual(w.said, [{ text: "V-NOC: The ID is there.", buttons: [] }]);
});

test("Remove asks with a warning that lists the doc files, moves them, and tells the core; Restore moves them back", async (t) => {
  const w = await ready(t);
  w.link.replies["vnoc/docs"] = [{ file: "Overview.md" }];
  w.link.replies["vnoc/trash"] = plan;
  assert.equal(await w.vnoc.commands.removeMissing(MISSING), false);
  assert.deepEqual([w.confirmed[0].text, w.confirmed[0].buttons, w.confirmed[0].warn], ["Remove the docs of gone?", ["Remove"], true]);
  assert.match(w.confirmed[0].detail!, /^• Overview\.md\n\nThe docs move to V-NOC's trash/);
  assert.deepEqual(w.moved, []);

  w.answers.push("Remove");
  assert.equal(await w.vnoc.commands.removeMissing(MISSING), true);
  assert.deepEqual(w.moved, [[plan]]);
  assert.deepEqual(w.link.notified.at(-1), { method: "vnoc/filesChanged", params: { paths: [plan.from, plan.to] } });

  w.link.replies["vnoc/trashList"] = [{ entry: "e1", name: "gone", docs: 1, removed_at: "2027-01-01T10:00:00Z" }];
  w.link.replies["vnoc/restorePlan"] = { from: plan.to, to: plan.from };
  w.choices.push("gone");
  assert.equal(await w.vnoc.commands.restoreRemoved(), true);
  assert.equal(w.picks[0].items[0].description, "1 doc · removed 2027-01-01 10:00:00 UTC");
  assert.deepEqual(w.moved.at(-1), [{ from: plan.to, to: plan.from }]);
});

test("Remove All Missing: one question for all, and one move", async (t) => {
  const w = await ready(t);
  w.link.replies["vnoc/trash"] = plan;
  w.answers.push("Remove");
  assert.equal(await w.vnoc.commands.removeAllMissing(), 1);
  assert.equal(w.confirmed[0].text, "Remove the docs of 1 Missing node?");
  assert.equal(w.moved.length, 1);
});

test("a Problem's click opens its line where the person is, shows a folder, and says when the file went", async (t) => {
  const w = await ready(t);
  w.folders.add(path.join(ROOT, "lib"));
  const at = { start: { line: 2, character: 0 }, end: { line: 2, character: 0 } };
  assert.equal(await w.vnoc.commands.openProblem({ text: "x", file: FILE, line: 2 }), "opened");
  assert.equal(await w.vnoc.commands.openProblem({ text: "x", file: path.join(ROOT, "lib"), line: null }), "revealed");
  assert.equal(await w.vnoc.commands.openProblem({ text: "x", file: null, line: null }), "nowhere");
  assert.deepEqual(w.shown, [["code", FILE, at, { here: true }], ["folder", path.join(ROOT, "lib")]]);
  await assert.rejects(w.vnoc.commands.openProblem({ text: "x", file: path.join(ROOT, "no.py"), line: null }), /is not there any more/);
});
