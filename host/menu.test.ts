import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";

import type { Problem } from "@vnoc/shared/messages";

import { MENU_NAMES, type MenuName } from "./menu.ts";
import { A, B, ROOT, STRUCTURE, open, until } from "./pretend.ts";

// The table of the menus: each name does one thing, and an argument that is not what a menu says is refused with a sentence.

const problem: Problem = { text: "two files have the ID x", file: path.join(ROOT, "app.py"), line: 2 };
const missingRow = { row: "missing", node: STRUCTURE.missing[0] };
const CALL = `call:["${A}","${B}"]`;

/** A window whose pieces only record what the table asks of them, each as one line. */
async function recording(t: Parameters<typeof open>[0]) {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  w.vnoc.attention.update({ ...STRUCTURE, problems: [problem] });
  const did: string[] = [];
  const text = (value: unknown): string => (typeof value === "object" && value !== null && "children" in value ? (value as unknown as { id: string }).id : JSON.stringify(value));
  const record = (name: string) => async (...args: unknown[]) => void did.push([name, ...args.map(text)].join(" "));
  const spy = (of: object, names: string[], as: string) => {
    for (const name of names) (of as Record<string, unknown>)[name] = record(`${as}.${name}`);
  };
  spy(w.vnoc.commands, Object.keys(w.vnoc.commands).filter((name) => name !== "selectedKey"), "commands");
  spy(w.vnoc.tourActions, Object.getOwnPropertyNames(Object.getPrototypeOf(w.vnoc.tourActions)).filter((name) => name !== "constructor"), "actions");
  spy(w.vnoc.tours, ["go", "askForm"], "tours");
  w.vnoc.tours.get = async (id) => {
    did.push(`tours.get "${id}"`);
    return { stops: [{ key: A }] } as unknown as Awaited<ReturnType<typeof w.vnoc.tours.get>>;
  };
  const state = w.vnoc.session.get();
  const explore = { ...state.contexts.main, id: "explore:x", kind: "explore" as const, parent: "main" };
  const withExplore = { ...state, contexts: { ...state.contexts, "explore:x": explore }, order: [...state.order, "explore:x"] };
  w.vnoc.session.get = () => withExplore;
  w.vnoc.session.dispatch = (intent) => void did.push(`intent ${JSON.stringify(intent)}`);

  /** what one entry did, from what it was told */
  const run = async (name: MenuName, argument?: unknown): Promise<string[]> => {
    const from = { events: w.events.length, opened: w.opened.length, shown: w.shown.length, drew: w.sidebarDrew.length, copied: w.copied.length, notified: w.link.notified.length, did: did.length };
    await w.vnoc.menu[name](argument);
    return [
      ...did.slice(from.did),
      ...w.sidebarDrew.slice(from.drew).map(() => "sidebar drawn"),
      ...w.opened.slice(from.opened).map((o) => `open ${o.page}`),
      ...w.shown.slice(from.shown).map((s) => s.filter((part) => part !== undefined).join(" ")),
      ...w.events.slice(from.events).filter((e) => e.name === "viewCommand").map((e) => `view ${JSON.stringify(e.data)}`),
      ...w.copied.slice(from.copied).map((c) => `copy ${c}`),
      ...w.link.notified.slice(from.notified).map((n) => `notify ${n.method}`),
    ];
  };
  return { w, run, did };
}

const intent = (of: object) => `intent ${JSON.stringify(of)}`;
const view = (of: object) => `view ${JSON.stringify(of)}`;
const node = { nodeKey: A };
const tour = { tour: "t1", title: "T" };

const CASES: [MenuName, unknown, string[]][] = [
  ["vnoc.focus", node, [intent({ type: "focus", id: A }), "sidebar"]],
  ["vnoc.focusBack", undefined, [intent({ type: "focusBack" })]],
  ["vnoc.openInCanvas", node, [intent({ type: "reveal", id: A, canvas: true }), "open canvas"]],
  ["vnoc.revealInSidebar", node, [intent({ type: "reveal", id: A, canvas: false }), "sidebar drawn"]],
  ["vnoc.expand", node, [intent({ type: "expand", ids: [A] })]],
  ["vnoc.expand", { role: "call", callId: CALL, nodeKey: B }, [intent({ type: "expand", ids: [CALL] })]],
  ["vnoc.collapse", node, [intent({ type: "toggle", id: A })]],
  ["vnoc.expandAll", { nodeKey: "app.py" }, [intent({ type: "expand", ids: ["app.py"] })]],
  ["vnoc.showCalls", node, [intent({ type: "reveal", id: A, canvas: true }), intent({ type: "expand", ids: [A] }), "open canvas"]],
  ["vnoc.goToCode", node, [`commands.goToCode ${A}`]],
  ["vnoc.showCodeInCard", node, [view({ name: "showCode", key: A })]],
  ["vnoc.hideCodeInCard", node, [view({ name: "hideCode", key: A })]],
  ["vnoc.editInCard", node, [view({ name: "edit", key: A })]],
  ["vnoc.showDocs", node, [`docs ${A}`]],
  ["vnoc.showDocs", undefined, ["open docs"]],
  ["vnoc.addDoc", node, [`commands.addDocTo "${A}"`]],
  ["vnoc.attachMissingDocHere", { nodeKey: B }, [`commands.attachMissingHere ${JSON.stringify(ROOT)} ${B}`]],
  ["vnoc.writeId", node, [`commands.writeId ${JSON.stringify(ROOT)} ${A}`]],
  ["vnoc.copyPath", node, ["copy app.py:1"]],
  ["vnoc.showTours", node, [`commands.showToursOf "${A}" "main"`]],
  ["vnoc.tourAsk", node, [`tours.askForm {"key":"${A}"}`, "open canvas"]],
  ["vnoc.explore", { callId: CALL }, [intent({ type: "explore", call: CALL, activate: true })]],
  ["vnoc.goToCallSite", { callId: CALL }, ["commands.goToCallSite "]],
  ["vnoc.fitView", undefined, [view({ name: "fitView" })]],
  ["vnoc.collapseAll", undefined, [intent({ type: "collapseAll" })]],
  ["vnoc.focusClear", undefined, [intent({ type: "focusJump", depth: 0 })]],
  ["vnoc.clearSelection", undefined, [intent({ type: "select", id: null })]],
  ["vnoc.closeContext", { contextId: "explore:x" }, [intent({ type: "closeContext", id: "explore:x" })]],
  ["vnoc.closeOtherContexts", { contextId: "main" }, [intent({ type: "closeContext", id: "explore:x" })]],
  ["vnoc.refreshStructure", undefined, ["notify vnoc/rebuild"]],
  ["vnoc.search", "abc", ["sidebar drawn", view({ name: "focusSearch", text: "abc" })]],
  ["vnoc.restoreRemoved", undefined, ["commands.restoreRemoved"]],
  ["vnoc.removeAllMissing", undefined, ["commands.removeAllMissing"]],
  ["vnoc.open", { row: "lostId", item: { key: A } }, [`commands.rowClick "main" "${A}"`]],
  ["vnoc.openMissingDocs", missingRow, ["docs missing:MISSING"]],
  ["vnoc.relink", missingRow, [`commands.relinkMissing ${JSON.stringify(ROOT)} ${JSON.stringify(STRUCTURE.missing[0])} /`]],
  ["vnoc.removeMissing", missingRow, [`commands.removeMissing ${JSON.stringify(STRUCTURE.missing[0])}`]],
  ["vnoc.openNotRead", { row: "notRead", item: { kind: "file", path: "x.py" } }, [`commands.openAt "x.py" ${JSON.stringify({ start: { line: 0, character: 0 }, end: { line: 0, character: 0 } })}`]],
  ["vnoc.openNotRead", { row: "notRead", item: { kind: "truncated" } }, []],
  ["vnoc.openProblem", { row: "problem", problem }, [`commands.openProblem ${JSON.stringify(problem)}`]],
  ["vnoc.tourGoToCode", node, [`commands.goToCodeOf "${A}"`]],
  ["vnoc.tourRevealInMain", node, [intent({ type: "reveal", id: A, canvas: true }), intent({ type: "activate", id: "main" })]],
  ["vnoc.tourShowDocs", node, ["open canvas", view({ name: "showDocPanel" })]],
  ["vnoc.tourOpen", tour, ['commands.openTourById "t1" "T"']],
  ["vnoc.tourStartAgain", tour, ['tours.go "t1" "cover"', 'commands.openTourById "t1" "T"']],
  ["vnoc.tourRevealRoot", tour, ['tours.get "t1"', `commands.revealTourRoot "${A}"`]],
  ["vnoc.tourPin", tour, ['actions.pin "t1"']],
  ["vnoc.tourCommitAndPin", tour, ['actions.commitAndPin "t1"']],
  ["vnoc.tourWriteIds", tour, ['actions.writeIds "t1"']],
  ["vnoc.tourRename", tour, ['actions.rename "t1"']],
  ["vnoc.tourShare", tour, ['actions.share "t1" true']],
  ["vnoc.tourMakePrivate", tour, ['actions.share "t1" false']],
  ["vnoc.tourExportJson", tour, ['actions.exportJson "t1"']],
  ["vnoc.tourOpenJson", tour, ['actions.openJson "t1"']],
  ["vnoc.tourCopyId", tour, ['actions.copyId "t1"']],
  ["vnoc.tourAskAgain", tour, ['tours.askForm {"tour":"t1"}', "open canvas"]],
  ["vnoc.tourDelete", tour, ['actions.delete "t1"']],
];

test("every name of the table does one thing", async (t) => {
  const { w, run } = await recording(t);
  for (const [name, argument, expected] of CASES) assert.deepEqual(await run(name, argument), expected, name);
  assert.deepEqual([...new Set(CASES.map(([name]) => name))].sort(), [...MENU_NAMES].sort(), "every name has a case");
  assert.deepEqual(w.said, []);
});

const NO_NODE = "That is not a node.";
const GONE = "That node is not in the structure any more.";
const NO_CALL = "That is not a call.";
const NO_TOUR = "Pick a tour first.";
const NO_STOP = "That stop's code is not in the structure any more.";
const NO_MISSING = "That is not a Missing doc.";

/** what each entry that reads a field says to `{}`: every other name takes no field, or does without it */
const NEEDS: Partial<Record<MenuName, string>> = {
  ...Object.fromEntries(
    ["focus", "openInCanvas", "revealInSidebar", "expand", "collapse", "expandAll", "showCalls", "goToCode", "showCodeInCard", "hideCodeInCard", "editInCard", "showDocs", "addDoc", "attachMissingDocHere", "writeId", "copyPath", "showTours", "open"].map((n) => [`vnoc.${n}`, NO_NODE]),
  ),
  ...Object.fromEntries(["tourOpen", "tourStartAgain", "tourRevealRoot", "tourPin", "tourCommitAndPin", "tourWriteIds", "tourRename", "tourShare", "tourMakePrivate", "tourExportJson", "tourOpenJson", "tourCopyId", "tourAskAgain", "tourDelete"].map((n) => [`vnoc.${n}`, NO_TOUR])),
  "vnoc.explore": NO_CALL,
  "vnoc.goToCallSite": NO_CALL,
  "vnoc.openMissingDocs": NO_MISSING,
  "vnoc.relink": NO_MISSING,
  "vnoc.removeMissing": NO_MISSING,
  "vnoc.openNotRead": "That is not something V-NOC did not read.",
  "vnoc.openProblem": "That problem is not in the list any more.",
  "vnoc.tourGoToCode": NO_STOP,
  "vnoc.tourRevealInMain": NO_STOP,
};

test("an argument with a wrong or a missing field is refused with a sentence", async (t) => {
  const { w, run } = await recording(t);
  const refused = async (name: MenuName, argument: unknown, sentence: string) => {
    assert.deepEqual(await run(name, argument), [], `${name} did something`);
    await until(`${name} says it`, () => w.said.length > 0);
    assert.deepEqual(w.said.splice(0).map((s) => s.text), [`V-NOC: ${sentence}`], `${name} ${JSON.stringify(argument)}`);
  };
  for (const [name, sentence] of Object.entries(NEEDS)) await refused(name as MenuName, {}, sentence!);
  await refused("vnoc.focus", { nodeKey: "nothing" }, GONE);
  await refused("vnoc.focus", { nodeKey: null }, GONE);
  await refused("vnoc.addDoc", { nodeKey: "/" }, "Docs go on a folder inside the opened folder, not on the opened folder itself.");
  await refused("vnoc.writeId", { nodeKey: B }, "b has no docs, so there is no ID to write.");
  await refused("vnoc.showCalls", { nodeKey: "app.py" }, "Calls start at a function or a class.");
  await refused("vnoc.expand", { role: "call", nodeKey: B }, NO_CALL);
  await refused("vnoc.explore", { callId: "app.py::a" }, NO_CALL);
  await refused("vnoc.tourPin", { tour: 3 }, NO_TOUR);
  await refused("vnoc.removeMissing", { row: "missing", node: { id: "x" } }, NO_MISSING);
  await refused("vnoc.openProblem", { row: "problem", problem: { text: "made up", file: "/etc/passwd", line: 0 } }, "That problem is not in the list any more.");
});

test("a problem is opened when the host holds it or when the side drew its row, never because a page says so", async (t) => {
  const { w, run, did } = await recording(t);
  const other: Problem = { text: "not in the list", file: "/elsewhere/x.py", line: 4 };
  assert.deepEqual(await run("vnoc.openProblem", { row: "problem", problem: other }), []);
  assert.deepEqual(await run("vnoc.openProblem", { row: "problem", problem: other, how: { problem: other } }), [], "a page cannot say that the side drew it");
  await w.vnoc.menu["vnoc.openProblem"]({ row: "problem", problem: other }, { problem: other });
  assert.equal(did.at(-1), `commands.openProblem ${JSON.stringify(other)}`);
  assert.deepEqual(w.said.map((s) => s.text), Array(2).fill("V-NOC: That problem is not in the list any more."));
});
