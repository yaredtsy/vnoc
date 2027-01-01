import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { MENU_NAMES } from "@vnoc/host/menu.ts";

import { menusOf } from "../scripts/menus.mjs";
import { MENU } from "../server/notYet.ts";
import { contextOf } from "../shell/context.ts";
import { groupsOf, isButtons } from "../shell/entries.ts";
import { isSearchKey } from "../shell/keys.ts";
import { DEFAULTS, readWidths } from "../shell/widths.ts";

// The menus the shell draws: those of the extension, less what the browser cannot do.

const menus = menusOf(JSON.parse(readFileSync(new URL("../../extension/package.json", import.meta.url), "utf8")));

test("the entries that are left out are the table of S5 (docs/38-standalone/06-steps.md), and no other", () => {
  const named = new Set(Object.values(menus).flat().map((item) => item.command));
  const drawn = new Set<string>(MENU);
  assert.deepEqual([...named].filter((command) => !drawn.has(command)).sort(), [
    // until S6, the code editor
    "vnoc.goToCallSite",
    "vnoc.goToCode",
    "vnoc.tourGoToCode",
    // until S7
    "vnoc.editInCard",
    // until S10
    "vnoc.help",
    "vnoc.tourExportJson",
    "vnoc.tourOpenJson",
    // never: the browser has no Explorer, and its canvas is always there
    "vnoc.openCanvas",
    "vnoc.revealInExplorer",
  ].sort());
  assert.ok(MENU.every((name) => MENU_NAMES.includes(name)));
});

test("each entry has its title, and the icons of the extension", () => {
  assert.ok(Object.values(menus).flat().every((item) => item.title));
  assert.equal(menus["view/title"].find((item) => item.command === "vnoc.collapseAll")!.icon, "collapse-all");
});

test("the entries shown are those whose `when` is true and that the table has, a list for each group", () => {
  const node = { webviewId: "vnoc.canvas", webviewSection: "node", role: "node", surface: "canvas", kind: "function", hasChildren: false, hasCode: true, codeOpen: false, nodeKey: "a.py::f", fileExtname: ".py", byName: false, tours: 0, "vnoc.callTreeExtensions": [".py"] };
  const shown = groupsOf(menus["webview/context"], node, new Set(MENU)).map((group) => group.map((item) => item.command.replace("vnoc.", "")));
  assert.deepEqual(shown, [["focus", "revealInSidebar"], ["showCalls"], ["showCodeInCard"], ["showDocs", "addDoc"], ["tourAsk"], ["copyPath"]]);
  assert.deepEqual(groupsOf(menus["webview/context"], { webviewId: "vnoc.canvas" }, new Set(MENU)), []);
});

test("a right-click reads `data-vscode-context` from the element up, the nearest wins for each key", () => {
  const element = (context: string | null, parentElement: ReturnType<typeof element_> | null = null) => element_(context, parentElement);
  function element_(context: string | null, parentElement: unknown): { getAttribute(): string | null; parentElement: never } {
    return { getAttribute: () => context, parentElement: parentElement as never };
  }
  const pane = element('{"webviewSection":"pane","surface":"canvas","preventDefaultContextMenuItems":true}');
  const card = element('{"webviewSection":"node","nodeKey":"a"}', pane);
  assert.deepEqual(contextOf(element(null, card)), { webviewSection: "node", surface: "canvas", preventDefaultContextMenuItems: true, nodeKey: "a" });
  assert.deepEqual(contextOf(element("not JSON", pane))?.webviewSection, "pane");
  assert.equal(contextOf(element(null, element(null))), null);
});

test("Search is ⌘⌥N on a Mac and Ctrl+Alt+N elsewhere, by the key's place, and never with AltGraph", () => {
  const key = (over: object, graph = false) => ({ code: "KeyN", metaKey: false, ctrlKey: false, altKey: true, shiftKey: false, getModifierState: () => graph, ...over });
  assert.equal(isSearchKey(key({ metaKey: true }), true), true);
  assert.equal(isSearchKey(key({ ctrlKey: true }), true), false);
  assert.equal(isSearchKey(key({ ctrlKey: true }), false), true);
  assert.equal(isSearchKey(key({ metaKey: true }), false), false);
  assert.equal(isSearchKey(key({ ctrlKey: true }, true), false), false, "AltGraph types a letter on some keyboards");
  assert.equal(isSearchKey(key({ metaKey: true, shiftKey: true }), true), false);
  assert.equal(isSearchKey(key({ metaKey: true, code: "KeyB" }), true), false);
});

test("Needs Attention: the buttons of a row are its `inline` entries, and its menu has the others", () => {
  const row = (viewItem: string) => groupsOf(menus["view/item/context"], { view: "vnoc.attention", viewItem }, new Set(MENU));
  const named = (groups: ReturnType<typeof row>) => groups.flat().map((item) => item.command.replace("vnoc.", ""));
  assert.deepEqual([named(row("missing").filter(isButtons)), named(row("missing").filter((g) => !isButtons(g)))], [["openMissingDocs"], ["openMissingDocs", "relink", "removeMissing"]]);
  assert.deepEqual([named(row("lostId").filter(isButtons)), named(row("lostId").filter((g) => !isButtons(g)))], [["writeId"], ["writeId"]]);
  assert.deepEqual(row("problem"), []);
});

test("the sidebar's title: a button to collapse all, and the rest in the `⋯`", () => {
  const title = (view: string, keys = {}) => groupsOf(menus["view/title"], { view, ...keys }, new Set(MENU));
  const named = (groups: ReturnType<typeof title>) => groups.map((group) => group.map((item) => item.command.replace("vnoc.", "")));
  assert.deepEqual(named(title("vnoc.structure").filter(isButtons)), [["collapseAll"]]);
  assert.deepEqual(named(title("vnoc.structure").filter((g) => !isButtons(g))), [["refreshStructure", "search", "restoreRemoved"]]);
  assert.deepEqual(named(title("vnoc.attention", { "vnoc.hasMissing": true })), [["restoreRemoved", "removeAllMissing"]]);
  assert.deepEqual(named(title("vnoc.attention")), [["restoreRemoved"]]);
});

test("the widths that were kept; anything else is the pane's own width", () => {
  assert.deepEqual(readWidths(null), DEFAULTS);
  for (const broken of ["not JSON", "null", "3", '{"side":"9","docs":null}']) assert.deepEqual(readWidths(broken), DEFAULTS, broken);
  assert.deepEqual(readWidths('{"side":250.4,"docs":10}'), { side: 250, docs: 200 });
});
