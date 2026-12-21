import assert from "node:assert/strict";
import test from "node:test";

import { addDocBox, otherKind, resolveTitle, startLine } from "./addDocBox.ts";

test("the box says its kind in the title, and the button offers the other kind", () => {
  assert.deepEqual(addDocBox("md", "OrderService.place"), {
    title: "Add doc: Markdown note",
    prompt: "Title of the new doc for OrderService.place. End it with .html for an HTML page.",
    tooltip: "Write an HTML page instead",
    icon: "browser",
  });
  assert.deepEqual(addDocBox("html", "OrderService.place"), {
    title: "Add doc: HTML page",
    prompt: "Title of the new HTML page for OrderService.place.",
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

test("a title that ends in .html or .md decides the kind and loses the ending; without one the button decides", () => {
  // the table of docs/39 §1, whatever the button says
  for (const button of ["md", "html"] as const) {
    assert.deepEqual(resolveTitle("flow.html", button), { title: "flow", kind: "html", ending: true });
    assert.deepEqual(resolveTitle("flow.md", button), { title: "flow", kind: "md", ending: true });
    assert.deepEqual(resolveTitle("  Flow.HTML  ", button), { title: "Flow", kind: "html", ending: true });
    assert.deepEqual(resolveTitle("Flow.Md", button), { title: "Flow", kind: "md", ending: true });
  }
  assert.deepEqual(resolveTitle(" Flow ", "md"), { title: "Flow", kind: "md", ending: false });
  assert.deepEqual(resolveTitle(" Flow ", "html"), { title: "Flow", kind: "html", ending: false });
  assert.deepEqual(resolveTitle("Overview", "md"), { title: "Overview", kind: "md", ending: false });
  // one ending only, and what is left is trimmed again
  assert.deepEqual(resolveTitle("a.md.html", "md"), { title: "a.md", kind: "html", ending: true });
  assert.deepEqual(resolveTitle("a.html.md", "html"), { title: "a.html", kind: "md", ending: true });
  assert.deepEqual(resolveTitle("a .html", "md"), { title: "a", kind: "html", ending: true });
  // the word or a longer ending is a title
  assert.deepEqual(resolveTitle("html", "md"), { title: "html", kind: "md", ending: false });
  assert.deepEqual(resolveTitle("my.htmlx", "md"), { title: "my.htmlx", kind: "md", ending: false });
  // nothing left after the ending: an empty title, for the box to refuse
  for (const empty of ["", "  ", ".html", " .md ", ".HTML"]) assert.equal(resolveTitle(empty, "md").title, "", empty);
  assert.equal(resolveTitle(".html", "md").kind, "html");
});
