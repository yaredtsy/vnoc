import assert from "node:assert/strict";
import { test } from "node:test";

import { PANEL_DEFAULT, PANEL_LEAST, listRoom, panelMost, panelWidthOf, readWidth } from "./panelWidth.ts";

// The panel's width is the page's own; the List keeps what it needs of the page whatever width was kept.

test("the List's room is the columns that cannot be hidden at their least, and the panel may be what is left of the page", () => {
  assert.equal(listRoom(), 56 + 180 + 104 + 6);
  assert.equal(panelMost(1200), 1200 - listRoom());
  assert.equal(panelMost(900), 900 - listRoom());
  // a page too narrow for both: the panel keeps its least (the page puts it under the rows long before)
  assert.equal(panelMost(500), PANEL_LEAST);
});

test("a width that was kept is held between the least and the most for this page, and none is the default", () => {
  assert.equal(panelWidthOf(null, 1400), PANEL_DEFAULT);
  assert.equal(panelWidthOf(600, 1400), 600);
  assert.equal(panelWidthOf(100, 1400), PANEL_LEAST, "dragged under its least");
  assert.equal(panelWidthOf(5000, 1400), panelMost(1400), "kept on a wide screen, shown on a narrower one: the List keeps its room");
  assert.equal(panelWidthOf(600, 900), 900 - listRoom());
  assert.ok(1400 - panelWidthOf(5000, 1400) >= listRoom());
});

test("only a number of a width is read back from what was kept", () => {
  assert.equal(readWidth(512), 512);
  assert.equal(readWidth(512.4), 512);
  for (const bad of [null, undefined, "512", NaN, Infinity, 10, 99999, {}]) assert.equal(readWidth(bad), null, String(bad));
});
