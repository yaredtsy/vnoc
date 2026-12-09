import assert from "node:assert/strict";
import test from "node:test";

import { docFormat } from "./docFormat.ts";

test("a doc is a .md or a .html, with exact lower-case endings", () => {
  assert.equal(docFormat("a.md"), "md");
  assert.equal(docFormat("a.html"), "html");
  assert.equal(docFormat("why-we-parse-twice-2.md"), "md");
  assert.equal(docFormat("flow.html"), "html");
  for (const not of ["a.htm", "a.MD", "a.HTML", "a.Html", "x.html.bak", "a.md.html.bak", "a.txt", "html", "md", "a.md ", "", "node.toml", ".vnoc/nodes/ab/ID/"]) {
    assert.equal(docFormat(not), null, JSON.stringify(not));
  }
});

test("a path is read by its end, with / or with a Windows \\", () => {
  assert.equal(docFormat("C:\\x\\.vnoc\\nodes\\ab\\ID\\flow.html"), "html");
  assert.equal(docFormat("C:\\x\\.vnoc\\nodes\\ab\\ID\\flow.md"), "md");
  assert.equal(docFormat("C:\\x\\.vnoc\\nodes\\ab\\ID\\node.toml"), null);
  assert.equal(docFormat("/repo/.vnoc/nodes/ab/ID/flow.html"), "html");
  assert.equal(docFormat("/repo/.vnoc/nodes/ab/ID/flow.html/"), null);
});

test("a file called only by its ending is a doc, as the core says", () => {
  assert.equal(docFormat(".md"), "md");
  assert.equal(docFormat(".html"), "html");
});
