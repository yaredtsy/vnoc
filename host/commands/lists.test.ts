import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";

import { A, ROOT, open, range, until } from "../pretend.ts";

// The lists: Open Tour…, Go to Call Site…, Attach a Missing Doc Here….

const row = (id: string, title: string, on?: string) => ({ id, title, words: "finished", question: "why?", readable: true, ...(on ? { on: { words: on } } : {}) });

test("Open Tour…: with a node selected its tours come first, under a heading; the one picked opens", async (t) => {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  w.link.replies["vnoc/tours"] = { tours: [row("t1", "On a", "starts here"), row("t2", "Other")] };
  w.intent({ type: "select", id: A });
  w.choices.push("Other");
  await w.vnoc.handlers.openTour(undefined);
  assert.deepEqual(w.picks[0].items.map((i) => [i.label, i.heading ?? false, i.description]), [["on a", true, undefined], ["On a", false, "starts here · finished"], ["other tours", true, undefined], ["Other", false, "finished"]]);
  assert.deepEqual([w.picks[0].options.title, w.picks[0].options.match], ["Open Tour", ["description", "detail"]]);
  assert.equal(w.vnoc.session.get().active, "tour:t2");
});

test("Open Tour…: with an id it asks nothing; with no tour it says so; an unknown id is a message", async (t) => {
  const w = open(t);
  w.link.replies["vnoc/tours"] = { tours: [row("t1", "One")] };
  await w.vnoc.commands.openTour("t1");
  assert.deepEqual([w.picks.length, w.vnoc.session.get().active], [0, "tour:t1"]);
  await assert.rejects(w.vnoc.commands.openTour("no"), { message: "There is no tour with the id no." });
  w.link.replies["vnoc/tours"] = { tours: [] };
  await w.vnoc.handlers.openTour(undefined);
  assert.match(w.said.at(-1)!.text, /^There are no tours yet/);
});

test("Go to Call Site…: the sites with their lines; the row the person is on is previewed, the keyboard stays, and the one picked opens", async (t) => {
  const w = open(t);
  const app = path.join(ROOT, "app.py");
  w.documents.set(app, { content: "zero\n  a()\n  b()\n", version: 1, dirty: false });
  const sites = [{ path: "app.py", range: range(1) }, { path: "app.py", range: range(2) }];
  w.choices.push("line 3");
  await w.vnoc.handlers.pickCallSite({ sites });
  assert.deepEqual([w.picks[0].options.title, w.picks[0].options.match], ["Go to Call Site", ["detail"]]);
  assert.deepEqual(w.picks[0].items.map((i) => i.detail), ["a()", "b()"]);
  await until("the picked site", () => w.shown.length === 1);
  w.picks[0].options.onActive!(w.picks[0].items[0]);
  await until("the preview", () => w.shown.length === 2);
  assert.deepEqual(w.shown, [["code", app, range(2), undefined], ["code", app, range(1), { keepFocus: true }]]);
});

test("Attach a Missing Doc Here…: the Missing docs of the node's kind; the one picked moves to it", async (t) => {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  w.documents.set(path.join(ROOT, "app.py"), { content: "def b():\n", version: 1, dirty: false });
  w.link.replies["vnoc/relink"] = { written: "id", notice: null };
  const b = w.vnoc.core.tree!.children[0].children[1];
  w.choices.push("gone");
  assert.equal(await w.vnoc.commands.attachMissingHere(ROOT, b), true);
  assert.deepEqual([w.picks[0].options.title, w.picks[0].items[0].description, w.picks[0].items[0].icon], ["Attach a Missing doc to b", "old.py · 1 doc", "symbol-function"]);
  await assert.rejects(w.vnoc.commands.attachMissingHere(ROOT, w.vnoc.core.tree!.children[0].children[0]), { message: "a already has its own docs." });
});
