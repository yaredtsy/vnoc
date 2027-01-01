import assert from "node:assert/strict";
import { test } from "node:test";

import { evalWhen, shownEntries } from "./when.ts";

const c = { webviewId: "vnoc.structure", webviewSection: "node", kind: "file", "vnoc.callTreeExtensions": [".py"], ext: ".py", open: false, sites: 2 };

test("the evaluator reads the clauses it is asked to (so a test of the menus cannot pass by reading nothing)", () => {
  assert.equal(evalWhen("webviewId =~ /^vnoc\\.(canvas|structure)$/ && webviewSection == 'node'", c), true);
  assert.equal(evalWhen("webviewId =~ /^vnoc\\.(canvas|structure)$/", { ...c, webviewId: "vnoc.docs" }), false);
  assert.equal(evalWhen("(kind == file || kind == folder) && !open", c), true);
  assert.equal(evalWhen("kind != file", c), false);
  assert.equal(evalWhen("vnoc.callTreeExtensions && open", c), false);
  assert.equal(evalWhen("ext in vnoc.callTreeExtensions", c), true);
  assert.equal(evalWhen("ext in vnoc.callTreeExtensions", { ...c, ext: ".bend" }), false);
  assert.equal(evalWhen("kind == file && ext in vnoc.callTreeExtensions", { ...c, "vnoc.callTreeExtensions": undefined }), false);
});

test("each operator", () => {
  const says = (clause: string, expected: boolean) => assert.equal(evalWhen(clause, c), expected, clause);
  // a bare key
  says("kind", true);
  says("open", false);
  says("missing", false);
  // `!`, and twice
  says("!open", true);
  says("!!open", false);
  // `&&` binds closer than `||`; parentheses change it
  says("kind || open && missing", true);
  says("(kind || open) && missing", false);
  says("open && missing || kind", true);
  says("!(open || missing) && kind", true);
  // `==` and `!=`: a bare word, a quoted one, true and false
  says("kind == file", true);
  says("kind == 'file'", true);
  says("kind != folder", true);
  says("open == false", true);
  says("open == true", false);
  says("missing == false", false);
  // `=~`
  says("kind =~ /^f/", true);
  says("missing =~ /^f/", false);
  // `>` and `<`
  says("sites > 0", true);
  says("sites > 2", false);
  says("sites < 3", true);
  says("missing > 0", false);
  // `in`
  says("ext in vnoc.callTreeExtensions", true);
  says("kind in vnoc.callTreeExtensions", false);
});

test("a clause it cannot read throws", () => {
  for (const clause of ["", "  ", "(kind", "kind)", "kind open", "kind &&", "|| kind", "kind ==", "kind == )", "kind =~ file", "kind =~ /unclosed", "kind & open", "kind = file", "sites >= 2", "!"]) {
    assert.throws(() => evalWhen(clause, c), /could not read the whole clause/, JSON.stringify(clause));
  }
});

test("a menu's entries: the ones that are true and those with no `when`, by group and then position, numbers as numbers", () => {
  const menu = [
    { command: "c", group: "2_b@1" },
    { command: "b", group: "1_a@10", when: "kind == file" },
    { command: "a", group: "1_a@2" },
    { command: "gone", group: "1_a@1", when: "open" },
    { submenu: "x", group: "0" },
  ];
  assert.deepEqual(shownEntries(menu, c).map((e) => e.command), ["a", "b", "c"]);
  assert.equal(menu[0].command, "c", "the menu itself is not sorted");
});
