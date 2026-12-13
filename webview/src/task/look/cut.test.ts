import assert from "node:assert/strict";
import { test } from "node:test";

import { cutEnd, cutMiddle } from "./cut.ts";

test("an address that fits is whole", () => {
  assert.equal(cutMiddle("blog/store/likes.py::save_like", 40), "blog/store/likes.py::save_like");
});

test("a long address is cut in the middle: its first folder and its end stay", () => {
  assert.equal(cutMiddle("blog/store/deep/er/likes.py::save_like", 26), "blog/…/likes.py::save_like");
  assert.equal(cutMiddle("blog/store/deep/er/likes.py::save_like", 32), "blog/…/er/likes.py::save_like");
});

test("an address with no folders to drop is cut by its characters, never longer than the limit", () => {
  const cut = cutMiddle("averyveryverylongfilename.py::a_very_long_function_name", 24);
  assert.ok(cut.length <= 24, cut);
  assert.ok(cut.includes("…") && cut.endsWith("name"), cut);
});

test("a title is cut at its end", () => {
  assert.equal(cutEnd("Rename Post.body to text", 40), "Rename Post.body to text");
  assert.equal(cutEnd("Rename Post.body to text", 10), "Rename Po…");
});
