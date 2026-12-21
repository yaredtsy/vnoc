import assert from "node:assert/strict";
import { test } from "node:test";

import type { TaskDocFile, TaskDocLink } from "@vnoc/shared/tasks.ts";
import { pageOfFile, pageOfLink } from "../task/panel/pages.ts";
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

test("Open on a file asks for the task the file is from, and on a link for the file of the task above or the path of the repository", () => {
  const own = { name: "likes-flow.html", file: "likes-flow.html", text: "", lines: 0, head: null, always: false, why: null, from: null, missing: false, page: true } satisfies TaskDocFile;
  const above = { ...own, name: "map.html", file: "map.html", always: true, from: { id: "m0a1", title: "Miniblog" } } satisfies TaskDocFile;
  assert.deepEqual(pageOfFile("k1a0", own), { id: "k1a0", file: "likes-flow.html" });
  assert.deepEqual(pageOfFile("k1a0", above), { id: "m0a1", file: "map.html" });
  const path = { kind: "path", at: "docs/flow/store.html", page: true, name: "the store flow", why: null, from: null } satisfies TaskDocLink;
  const pointed = { kind: "file", at: "flow.html", page: true, name: null, why: null, from: { id: "m0a1", title: "Miniblog" } } satisfies TaskDocLink;
  assert.deepEqual(pageOfLink("k1b0", path), { id: "k1b0", path: "docs/flow/store.html" });
  assert.deepEqual(pageOfLink("k1b0", pointed), { id: "m0a1", file: "flow.html" });
});
