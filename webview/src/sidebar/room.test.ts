import assert from "node:assert/strict";
import { test } from "node:test";

import { BUTTON_W, keptRoom, rowButtons } from "./room.ts";

const RANGE = { start: { line: 0, character: 0 }, end: { line: 3, character: 0 } };
const node = (kind: "folder" | "file" | "class" | "function", id: string = kind) => ({ id, kind, range: kind === "class" || kind === "function" ? RANGE : null, role: "node" as const, key: id });

test("a row keeps room for exactly the buttons it can show: a folder two, a file or a definition three", () => {
  assert.equal(rowButtons(node("folder"), false, false), 2);
  assert.equal(rowButtons(node("file"), false, false), 3);
  assert.equal(rowButtons(node("class"), false, false), 3);
  assert.equal(rowButtons(node("function"), false, false), 3);
  assert.equal(keptRoom(3), 66);
  assert.equal(BUTTON_W, 22);
});

test("the opened folder and a ghost have no button, so no column", () => {
  assert.equal(rowButtons(node("folder", "/"), false, false), 0);
  assert.equal(rowButtons(node("function"), false, true), 0, "a ghost: no buttons, no menu (TK25)");
  assert.equal(keptRoom(0), 0);
});

test("the focused row keeps its Focus button (it does nothing there, and it is drawn)", () => {
  assert.equal(rowButtons(node("file"), true, false), 3);
});
