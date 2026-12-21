import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskDocRow } from "@vnoc/shared/tasks.ts";
import { pageOfDoc } from "../task/panel/pages.ts";
import { pageKey, pageRefOf } from "./taskPageRef.ts";

// A tab of a task's page for people knows which page it is from the element the host made it with; **Open** asks for the task the page is from.

test("a tab's root names a page by a file of a task's folder or by a path of the repository, and nothing else is a page", () => {
  assert.deepEqual(pageRefOf({ mode: "page", pageId: "k1a0", pageFile: "likes-flow.html" }), { id: "k1a0", file: "likes-flow.html" });
  assert.deepEqual(pageRefOf({ mode: "page", pageId: "k1a0", pagePath: "docs/flow/likes.html" }), { id: "k1a0", path: "docs/flow/likes.html" });
  assert.equal(pageRefOf({ mode: "page", pageId: "k1a0" }), null);
  assert.equal(pageRefOf({ mode: "page", pageFile: "a.html" }), null);
  assert.equal(pageRefOf({ mode: "docs" }), null);
});

test("the viewer's key for a page is its own for each task and file or path, and a file and a path of one name are two pages", () => {
  const keys = [pageKey({ id: "k1a0", file: "a.html" }), pageKey({ id: "k1a0", path: "a.html" }), pageKey({ id: "k1b0", file: "a.html" })];
  assert.equal(new Set(keys).size, 3, keys.join(" · "));
  assert.equal(keys[0], "vnoc-task:/k1a0/documents/a.html");
});

test("Open on a document asks for the task the file is from, and on a path for the path of the repository", () => {
  const own = { n: 1, kind: "file", name: "likes-flow.html", at: "likes-flow.html", doc: "likes-flow.html", text: "", lines: 0, always: false, why: null, from: null, missing: false, page: true } satisfies TaskDocRow;
  const above = { ...own, n: null, doc: null, name: "map.html", at: "map.html", always: true, from: { id: "m0a1", title: "Miniblog" } } satisfies TaskDocRow;
  assert.deepEqual(pageOfDoc("k1a0", own), { id: "k1a0", file: "likes-flow.html" });
  assert.deepEqual(pageOfDoc("k1a0", above), { id: "m0a1", file: "map.html" });
  const path = { ...own, kind: "path", at: "docs/flow/store.html", name: "the store flow", doc: "the store flow", text: null } satisfies TaskDocRow;
  assert.deepEqual(pageOfDoc("k1b0", path), { id: "k1b0", path: "docs/flow/store.html" });
});
