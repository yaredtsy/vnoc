import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";

import { ROOT, open, until } from "./pretend.ts";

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

test("a click on the tour's item: Show Tour brings it up, Stop Writing stops the agent while it writes, Stop Playing closes it; with no tour it does nothing", async (t) => {
  const w = open(t);
  await w.vnoc.tourStatusClick();
  assert.deepEqual([w.picks.length, w.opened.length], [0, 0]);

  const stop = { id: "s1", key: "app.py::a", path: "app.py", planned: false, beats: ["s1"] };
  w.link.replies["vnoc/tour"] = { id: "t1", title: "One", state: "writing", quiet: false, folder: "private", written: 1, planned: 1, steps: 2, minutes: 1, pinned: false, writing: null, of: 2, offers: null, problems: [], stops: [stop], place: { at: "cover", stop: null, seen: [], back: [], open: true } };
  await w.vnoc.handlers.structure();
  w.intent({ type: "tourOpen", id: "t1", title: "One" });
  await until("the tour is read", () => w.vnoc.tours.heldTour() !== null);
  assert.match(w.statuses.at(-1)!, /Tour/);
  const tour = w.vnoc.session.get().active;
  assert.notEqual(tour, "main");
  w.intent({ type: "activate", id: "main" });

  w.choices.push("Show Tour");
  await w.vnoc.tourStatusClick();
  assert.deepEqual(w.picks[0].items.map((i) => i.label), ["Show Tour", "Stop Writing", "Stop Playing"]);
  assert.equal(w.vnoc.session.get().active, tour);
  assert.deepEqual(w.opened.at(-1), { page: "canvas" });

  w.choices.push("Stop Writing");
  await w.vnoc.tourStatusClick();
  assert.deepEqual(w.link.asked.filter((a) => a.method === "vnoc/tourHalt").map((a) => a.params), [{ id: "t1" }]);

  w.choices.push("Stop Playing");
  await w.vnoc.tourStatusClick();
  assert.equal(w.vnoc.session.get().contexts[tour], undefined);
  assert.equal(w.statuses.at(-1), null);
});
