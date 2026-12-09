import assert from "node:assert/strict";
import test from "node:test";

import { addDocBox, otherKind, startLine } from "./addDocBox.ts";

test("the box says its kind in the title, and the button offers the other kind", () => {
  assert.deepEqual(addDocBox("md", "OrderService.place"), {
    title: "Add doc: Markdown note",
    prompt: "Title of the new doc for OrderService.place",
    tooltip: "Write an HTML page instead",
    icon: "browser",
  });
  assert.deepEqual(addDocBox("html", "OrderService.place"), {
    title: "Add doc: HTML page",
    prompt: "Title of the new HTML page for OrderService.place",
    tooltip: "Write a Markdown note instead",
    icon: "markdown",
  });
  assert.equal(otherKind("md"), "html");
  assert.equal(otherKind("html"), "md");
  // a click twice is where it started
  assert.equal(otherKind(otherKind("md")), "md");
});

const FRONT = "---\nnode: 0Q8V5W4T2F7KX9M3B6D1RZ4H7K\nhint: a.py::f\nauthor: claude\n---\n";

test("a note's cursor starts under its heading, as it always did", () => {
  assert.equal(startLine("md", `${FRONT}# Title\n\nbody\n`), 5);
  // a file with fewer lines than that is clamped to its last line
  assert.equal(startLine("md", "---\nnode: X\n---\n# T\n"), 4);
  assert.equal(startLine("md", ""), 0);
});

test("a page's cursor starts on the line after its first heading, else after the frontmatter", () => {
  const page = `${FRONT}<!doctype html>\n<html>\n<body>\n<h1>Flow</h1>\n<p>the lead</p>\n</body>\n</html>\n`;
  const lines = page.split("\n");
  assert.equal(lines[startLine("html", page)], "<p>the lead</p>");
  // a heading with attributes, and only the first heading counts
  const two = `${FRONT}<h1 class="x">A</h1>\n<p>one</p>\n<h1>B</h1>\n`;
  assert.equal(two.split("\n")[startLine("html", two)], "<p>one</p>");
  // no heading: the first line after the frontmatter
  const none = `${FRONT}<p>only</p>\n<p>more</p>\n`;
  assert.equal(none.split("\n")[startLine("html", none)], "<p>only</p>");
  // a heading that is the last line: clamped, never past the end
  assert.equal(startLine("html", `${FRONT}<h1>x</h1>`), 5);
  // no frontmatter, CRLF, an unclosed frontmatter
  assert.equal(startLine("html", "<h1>x</h1>\r\n<p>y</p>\r\n"), 1);
  assert.equal(startLine("html", "<p>x</p>"), 0);
  assert.equal(startLine("html", "---\nnode: X\n<h1>x</h1>\n<p>y</p>"), 3);
  assert.equal(startLine("html", "---\r\nnode: X\r\n---\r\n<h1>x</h1>\r\n<p>y</p>"), 4);
  assert.equal(startLine("html", ""), 0);
});

test("a heading inside the frontmatter does not count", () => {
  const text = "---\nnode: X\nhint: <h1> in a hint\n---\n<p>first</p>\n<h1>real</h1>\n<p>after</p>\n";
  assert.equal(text.split("\n")[startLine("html", text)], "<p>after</p>");
});
