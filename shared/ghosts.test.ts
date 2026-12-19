import assert from "node:assert/strict";
import { test } from "node:test";

import type { TreeNode } from "./messages.ts";
import { graftGhosts } from "./ghosts.ts";
import { findNode } from "./tree.ts";
import type { TaskGhost } from "./tasks.ts";

const node = (id: string, kind: TreeNode["kind"], children: TreeNode[] = []): TreeNode => ({ id, kind, name: id.split(/::|\//).pop()!, path: id.split("::")[0], qualname: null, range: null, syntax_error: false, node_id: null, docs: 0, link: null, children });
const ghost = (id: string, parent: string, kind = "function"): TaskGhost => ({
  id,
  parent,
  kind,
  name: id.split(/::|\//).pop()!,
  path: id.split("::")[0],
  qualname: null,
  state: "planned",
  number: "1.1",
  words: "planned · 1.1",
  who: null,
  description: null,
  task: "abcd",
  implied: false,
  read_by: [],
  waited_by: [],
});

const root = node("/", "folder", [node("blog", "folder", [node("blog/store", "folder", [node("blog/store/base.py", "file", [node("blog/store/base.py::Store", "class")])]), node("blog/feed.py", "file")])]);

test("a ghost hangs under its parent after the real children, in the order given, and a ghost under a ghost under that", () => {
  const grafted = graftGhosts(root, [ghost("blog/store/likes.py", "blog/store", "file"), ghost("blog/store/likes.py::save_like", "blog/store/likes.py"), ghost("blog/store/likes.py::count_likes", "blog/store/likes.py")]);
  const store = findNode(grafted, "blog/store")!;
  assert.deepEqual(store.children.map((c) => c.id), ["blog/store/base.py", "blog/store/likes.py"]);
  assert.deepEqual(findNode(grafted, "blog/store/likes.py")!.children.map((c) => c.id), ["blog/store/likes.py::save_like", "blog/store/likes.py::count_likes"]);
  // a ghost is not code: no range, no docs, no id of its own
  const one = findNode(grafted, "blog/store/likes.py::save_like")!;
  assert.deepEqual([one.range, one.docs, one.node_id, one.syntax_error], [null, 0, null, false]);
  assert.equal(one.planned, true, "marked: it has no calls to ask for");
});

test("what has no ghost under it is the same object, and the tree that was given is not changed", () => {
  const before = JSON.stringify(root);
  const grafted = graftGhosts(root, [ghost("blog/feed.py::rank", "blog/feed.py")]);
  assert.equal(findNode(grafted, "blog/store"), findNode(root, "blog/store"));
  assert.notEqual(grafted, root);
  assert.equal(JSON.stringify(root), before);
  assert.equal(graftGhosts(root, []), root);
});

test("a ghost whose parent is nowhere is left out, and the opened folder is `/`", () => {
  const grafted = graftGhosts(root, [ghost("nowhere/x.py::f", "nowhere/x.py"), ghost("top.py", "/", "file")]);
  assert.equal(findNode(grafted, "nowhere/x.py::f"), undefined);
  assert.equal(grafted.children.at(-1)!.id, "top.py");
});
