import assert from "node:assert/strict";
import { test } from "node:test";

import type { ContextState } from "@vnoc/shared/session.ts";

import { focusedNode, selectedNode } from "./codeNode.ts";

const context = (over: Partial<ContextState>): ContextState => ({ id: "main", title: "Main", kind: "main", parent: null, call: null, tour: null, preview: false, focus: [], selected: null, open: {}, recent: [], ...over });
const seen = (c: ContextState) => ({ contexts: { [c.id]: c }, active: c.id });

test("the selected node is the active context's selection: not a call, not the root, not a tour's", () => {
  assert.equal(selectedNode(seen(context({ selected: "blog/feed.py::rank_posts" }))), "blog/feed.py::rank_posts");
  assert.equal(selectedNode(seen(context({ selected: null }))), null);
  assert.equal(selectedNode(seen(context({ selected: "/" }))), null);
  assert.equal(selectedNode(seen(context({ selected: "call:abc" }))), null);
  assert.equal(selectedNode(seen(context({ kind: "tour", selected: "blog/feed.py" }))), null);
  assert.equal(selectedNode({ contexts: {}, active: "gone" }), null);
});

test("the focused node is the last of the focus path; none with no focus", () => {
  assert.equal(focusedNode(seen(context({ focus: ["blog", "blog/store"] }))), "blog/store");
  assert.equal(focusedNode(seen(context({ focus: [] }))), null);
  assert.equal(focusedNode(seen(context({ kind: "tour", focus: ["blog"] }))), null);
});
