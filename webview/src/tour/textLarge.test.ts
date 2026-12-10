import assert from "node:assert/strict";
import { test } from "node:test";

import type { StepView, TourStop } from "@vnoc/shared/tours.ts";
import { type Current, textLargeEscape, textLargeShows, textLargeStays } from "./layout.ts";

const stop = { id: "s1" } as TourStop;
const step = { id: "s1.b1" } as StepView;
const onStep: Current = { mode: "step", stop, step, parent: null };
const cover: Current = { mode: "cover", stop: null, step: null, parent: null };
const end: Current = { mode: "end", stop: null, step: null, parent: null };
const lost: Current = { mode: "step", stop: null, step: null, parent: null };

test("the ⤢ button is on every step the text pane shows, and never on the cover or the end card", () => {
  assert.equal(textLargeShows(onStep), true);
  assert.equal(textLargeShows({ ...onStep, step: { id: "s2", kind: "planned" } as StepView }), true, "a step not written has the text pane too");
  assert.equal(textLargeShows(cover), false);
  assert.equal(textLargeShows(end), false);
  assert.equal(textLargeShows(lost), false, "a place the view cannot find has no text pane");
  assert.equal(textLargeShows(null), false);
});

test("the large text stays open while a step is shown, and closes on the cover, the end card, a folded stage, or when it was never asked for", () => {
  assert.equal(textLargeStays(true, onStep, false), true);
  assert.equal(textLargeStays(true, { ...onStep, step: { id: "s1.b2" } as StepView }, false), true, "a move to another step keeps it");
  assert.equal(textLargeStays(true, cover, false), false);
  assert.equal(textLargeStays(true, end, false), false);
  assert.equal(textLargeStays(true, onStep, true), false);
  assert.equal(textLargeStays(false, onStep, false), false);
  assert.equal(textLargeStays(true, null, false), false);
});

test("Esc closes the large text, unless a diagram is open above it: that one closes first", () => {
  assert.equal(textLargeEscape(false), "close");
  assert.equal(textLargeEscape(true), "leave");
});
