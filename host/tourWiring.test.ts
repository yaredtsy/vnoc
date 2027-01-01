import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";

import { ROOT, open } from "./pretend.ts";

// What the window gives the tour actions (`tourActions.ts` has its own tests).

const view = { title: "One", stops: [{ path: "app.py", planned: false }] };

test("Write IDs: a stop's unsaved file is saved through the editor, with one question, and one that cannot be saved stops it", async (t) => {
  const w = open(t);
  const app = path.join(ROOT, "app.py");
  w.documents.set(app, { content: "def a():\n", version: 1, dirty: true });
  w.link.replies["vnoc/tour"] = view;
  w.link.replies["vnoc/tourIds"] = { words: "Wrote.", changed: [] };
  w.answers.push("Save and Write IDs");
  await w.vnoc.handlers.tourWriteIds({ id: "t1" });
  assert.deepEqual(w.saves, [app]);
  assert.deepEqual(w.said.map((s) => s.text), ["Save 1 file first? The IDs are written into it.", "Wrote."]);

  w.documents.set(app, { content: "def a():\n", version: 2, dirty: true, readOnly: true });
  w.answers.push("Save and Write IDs");
  await w.vnoc.handlers.tourWriteIds({ id: "t1" });
  assert.equal(w.said.at(-1)!.text, "app.py could not be saved, so no ID was written. Save it (or revert it), then write the IDs.");
});

test("Commit and Pin… brings up the canvas; Rename… types in the box; Copy Tour ID copies", async (t) => {
  const w = open(t);
  w.link.replies["vnoc/tour"] = view;
  await w.vnoc.tourActions.commitAndPin("t1");
  assert.deepEqual(w.opened, [{ page: "canvas" }]);
  w.typed.push({ value: "Two" });
  w.link.replies["vnoc/tourEdit"] = { words: "Renamed." };
  assert.equal(await w.vnoc.tourActions.rename("t1"), "renamed");
  assert.deepEqual([w.inputs[0].value, w.inputs[0].words("One", 0)], ["One", { title: "Rename the Tour", prompt: "The title of the tour" }]);
  await w.vnoc.tourActions.copyId("t1");
  assert.deepEqual(w.copied, ["t1"]);
});
