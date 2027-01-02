import assert from "node:assert/strict";
import { test } from "node:test";

import { NO_TABS, type Tabs, closedTab, draftTabs, keptTab, modelOf, nameOf, renamedTab, restoreTabs, shownTab } from "./tabs.ts";

const node = (name: string) => ({ key: `a.py::${name}`, path: "a.py", name });

/** "a B [c]": the names in order, a capital is not kept, the brackets say which is in front. */
const drawn = (tabs: Tabs) => tabs.list.map((t) => (t.key === tabs.front ? `[${t.kept ? t.name : t.name.toUpperCase()}]` : t.kept ? t.name : t.name.toUpperCase())).join(" ");

/** `show a`, `keep a`, `close a`, `draft a` (a draft starts), `saved a` (it ends), `came a` (one from the server's copy), `rename a b`. */
function run(steps: string[]): { tabs: Tabs; drafts: Set<string> } {
  let tabs = NO_TABS;
  const drafts = new Set<string>();
  const drafted = (key: string) => drafts.has(key);
  for (const step of steps) {
    const [what, name, to] = step.split(" ");
    const key = `a.py::${name}`;
    if (what === "show") tabs = shownTab(tabs, node(name), drafted);
    else if (what === "keep") tabs = keptTab(tabs, key);
    else if (what === "close") tabs = closedTab(tabs, key, drafted);
    else if (what === "draft" || what === "came") {
      drafts.add(key);
      tabs = draftTabs(tabs, [{ key, path: "a.py" }]);
    } else if (what === "saved") drafts.delete(key);
    else {
      tabs = renamedTab(tabs, key, `a.py::${to}`, to, drafted);
      if (drafts.delete(key)) drafts.add(`a.py::${to}`);
    }
  }
  return { tabs, drafts };
}

const table: [string, string[], string][] = [
  ["the first node", ["show a"], "[A]"],
  ["the next takes its place", ["show a", "show b"], "[B]"],
  ["a kept one stays, the new one is beside it", ["show a", "keep a", "show b"], "a [B]"],
  ["a node that has a tab comes to the front", ["show a", "keep a", "show b", "show a"], "[a] B"],
  ["the one that is not kept is used again, wherever it is", ["show a", "keep a", "show b", "show a", "show c"], "a [C]"],
  ["beside the one in front, not at the end", ["show a", "keep a", "show b", "keep b", "show a", "show c"], "a [C] b"],
  ["typing keeps it", ["show a", "draft a", "show b"], "a [B]"],
  ["and it stays kept when the draft is gone", ["show a", "draft a", "saved a", "show b"], "a [B]"],
  ["a draft from the server's copy has a tab, behind the one in front", ["show a", "came z"], "[A] z"],
  ["one with a draft is not closed", ["show a", "draft a", "close a"], "[a]"],
  ["closed when the draft is gone", ["show a", "draft a", "saved a", "close a"], ""],
  ["the one used before it comes, not the one beside it", ["show a", "keep a", "show b", "keep b", "show c", "keep c", "show a", "close a"], "b [c]"],
  ["and then the one before that", ["show a", "keep a", "show b", "keep b", "show c", "keep c", "show a", "show c", "close c", "close a"], "[b]"],
  ["closing one that is not in front", ["show a", "keep a", "show b", "close a"], "[B]"],
  ["a renamed node keeps its place", ["show a", "draft a", "show b", "show a", "rename a x"], "[x] B"],
  ["renamed onto a tab that is open: one tab", ["show x", "keep x", "show a", "keep a", "rename a x"], "[x]"],
  ["renamed onto one with a draft: both stay", ["show x", "draft x", "show a", "draft a", "rename a x"], "x [a]"],
];

for (const [name, steps, want] of table) {
  test(`tabs: ${name}`, () => assert.equal(drawn(run(steps).tabs), want));
}

test("what was kept in the page's state is read as far as it can be", () => {
  const { tabs } = run(["show a", "keep a", "show b"]);
  assert.deepEqual(restoreTabs(JSON.parse(JSON.stringify(tabs))), tabs);
  assert.deepEqual(restoreTabs(undefined), NO_TABS);
  assert.deepEqual(restoreTabs({ list: [{ key: 1 }], used: ["gone"], front: "gone" }), NO_TABS);
});

test("the names and models of keys", () => {
  assert.equal(nameOf("src/a.py::Order.hold"), "hold");
  assert.equal(nameOf("src/lib.rs::impl::new"), "new");
  assert.equal(nameOf("src/a.py"), "a.py");
  assert.equal(modelOf("a.py::f"), "a.py::f");
  assert.equal(modelOf("a.py"), "file:a.py");
});
