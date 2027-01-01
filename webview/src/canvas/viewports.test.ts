import assert from "node:assert/strict";
import test from "node:test";

import { type Viewports, forgetClosed, fromSaved, moved, toSave, viewportFor } from "./viewports.ts";

const none: Viewports = {};
const a = { x: 10, y: 20, zoom: 0.5 };
const b = { x: -5, y: 0, zoom: 1.2 };

test("a context seen for the first time has no viewport: the canvas fits its view", () => {
  assert.equal(viewportFor(none, "main", "0:app"), null);
});

test("leaving a context saved its viewport, and coming back restores it; the other context's is its own", () => {
  let held = moved(none, "main", "0:app", a);
  held = moved(held, "explore:x", "0:reserve", b);
  assert.deepEqual(viewportFor(held, "main", "0:app"), a);
  assert.deepEqual(viewportFor(held, "explore:x", "0:reserve"), b);
});

test("panning again replaces it; the same viewport is the same object", () => {
  const held = moved(none, "main", "0:app", a);
  assert.equal(moved(held, "main", "0:app", { ...a }), held);
  assert.deepEqual(viewportFor(moved(held, "main", "0:app", b), "main", "0:app"), b);
});

test("a context that was refocused, or whose structure was read again, is fitted: its old pan means another drawing", () => {
  const held = moved(none, "main", "0:app", a);
  assert.equal(viewportFor(held, "main", "0:other"), null, "another root");
  assert.equal(viewportFor(held, "main", "1:app"), null, "another load");
});

test("a closed context's viewport is forgotten; one that is open is kept; nothing to forget is the same object", () => {
  const held = moved(moved(none, "main", "0:app", a), "explore:x", "0:reserve", b);
  const after = forgetClosed(held, ["main"]);
  assert.equal(viewportFor(after, "explore:x", "0:reserve"), null);
  assert.deepEqual(viewportFor(after, "main", "0:app"), a);
  assert.equal(forgetClosed(after, ["main", "explore:x"]), after);
  // opened again later: it is new, so it fits
  assert.equal(viewportFor(forgetClosed(held, ["main"]), "explore:x", "0:reserve"), null);
});

test("a page that was loaded again keeps the pan and zoom: a saved one is compared by the drawn root alone, whatever the load", () => {
  const saved = JSON.parse(JSON.stringify(toSave(moved(moved(none, "main", "3:app.py::f", a), "tour:t", "t-1", b))));
  const held = fromSaved(saved);
  assert.deepEqual(viewportFor(held, "main", "0:app.py::f"), a);
  assert.deepEqual(viewportFor(held, "tour:t", "t-1"), b, "a tour's drawing is named by the tour");
  assert.equal(viewportFor(held, "main", "0:app.py::g"), null, "another root");
  // once the canvas has drawn it, it is of this load like any other: a structure read again fits
  const drawn = moved(held, "main", "0:app.py::f", a);
  assert.deepEqual(viewportFor(drawn, "main", "0:app.py::f"), a);
  assert.equal(viewportFor(drawn, "main", "1:app.py::f"), null);
});

test("what is saved has no mark, a closed context is not in it, and a saved state that is not viewports is dropped", () => {
  const held = fromSaved({ main: { at: "0:app", viewport: a }, "explore:x": { at: "0:reserve", viewport: b } });
  assert.deepEqual(toSave(forgetClosed(held, ["main"])), { main: { at: "0:app", viewport: a } });
  for (const junk of [undefined, null, 3, "x", { main: null }, { main: { at: 1, viewport: a } }, { main: { at: "0:app" } }, { main: { at: "0:app", viewport: { x: 1, y: 2, zoom: null } } }]) assert.deepEqual(fromSaved(junk), {});
});
