import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";

import type { Draft } from "@vnoc/shared/messages";
import type { Session } from "@vnoc/shared/session.ts";
import { MISSING_PIN } from "@vnoc/shared/tree.ts";

import { A, B, ROOT, calls, open, outcome, range, until } from "./pretend.ts";

const APP = path.join(ROOT, "app.py");
/** the first character of a definition that starts on this line */
const at = (line: number) => ({ start: range(line).start, end: range(line).start });

test("createWindow alone has sent nothing to a page", (t) => {
  const w = open(t);
  assert.deepEqual([w.events, w.opened, w.said], [[], [], []]);
});

test("a click on a node: the page gets the session with it selected, the store holds it, a second window starts with it", async (t) => {
  const w = open(t);
  assert.equal((await w.vnoc.handlers.structure(undefined)).epoch, 1);
  w.intent({ type: "select", id: A });
  assert.equal(w.sent("session").at(-1)!.contexts.main.selected, A);
  assert.equal(w.keys.get("vnoc.hasSelection"), true);
  assert.equal((JSON.parse(w.saved.get("vnoc.session.v1")!) as Session).contexts.main.selected, A);

  const second = open(t, w.saved);
  assert.equal(second.vnoc.session.get().contexts.main.selected, A);
});

test("opening a function's calls asks for its tree; after a restart of the core the page drops it and it is asked for again", async (t) => {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  w.intent({ type: "expand", ids: [A] });
  await until("the tree", () => w.sent("callTree").length === 1);
  assert.deepEqual([w.sent("callTree")[0].key, w.sent("callTree")[0].result.epoch], [A, 1]);

  const before = w.events.length;
  await w.vnoc.core.restart();
  await until("the tree from the new core", () => w.sent("callTree").length === 2);
  const after = w.events.slice(before).map((e) => e.name);
  assert.ok(after.indexOf("callTreesReset") >= 0 && after.indexOf("callTreesReset") < after.indexOf("callTree"), after.join());
  assert.equal(w.sent("callTree")[1].result.epoch, 2);
  assert.equal(calls(w.link).length, 2);
});

test("a function closed before its tree arrives: the request is aborted", async (t) => {
  const w = open(t);
  w.link.hold = true;
  await w.vnoc.handlers.structure(undefined);
  w.intent({ type: "expand", ids: [A] });
  await until("the request", () => calls(w.link).length === 1);
  assert.equal(calls(w.link)[0].signal!.aborted, false);
  w.intent({ type: "toggle", id: A });
  assert.equal(calls(w.link)[0].signal!.aborted, true);
  assert.deepEqual(w.sent("callTree"), []);
});

test("a tree refused for trust: said once for one click, and not for a tree nobody clicked", async (t) => {
  const w = open(t);
  w.link.refuse = true;
  await w.vnoc.handlers.structure(undefined);
  const failed = () => w.sent("callTreeState").filter((s) => s.state === "failed").length;
  w.intent({ type: "expand", ids: [A, B] });
  await until("both refusals", () => failed() === 2);
  assert.deepEqual(w.untrusted, ["Trust the folder to see its calls."]);

  w.link.send("vnoc/indexChanged", { revision: 2 }); // the code changed: what failed and is still wanted is asked again
  await until("both refused again", () => failed() === 4);
  assert.equal(w.untrusted.length, 1);

  w.intent({ type: "toggle", id: A });
  w.intent({ type: "toggle", id: A }); // a person opens it again: that click is answered
  await until("the refusal of the new click", () => failed() === 5);
  assert.equal(w.untrusted.length, 2);
});

test("a doc the canvas has a draft of is busy for the docs page; the canvas closed with the draft asks, and Discard empties the store", async (t) => {
  const w = open(t);
  const doc = "/project/.vnoc/nodes/X/note.md";
  const draft: Draft = { kind: "doc", key: doc, card: A, path: doc, range: range(0), version: 1, base: "old", prefix: "", eol: "\n", text: "new", state: "editing" };
  w.pagesOpen.add("canvas");
  w.vnoc.note({ type: "drafts", page: "canvas", drafts: [draft] });
  assert.ok(w.saved.has("vnoc.drafts"));
  assert.deepEqual(await w.vnoc.handlers.editStart({ kind: "doc", path: doc, page: "docs" }), { busy: true });

  w.pagesOpen.delete("canvas");
  w.answers.push("Discard");
  w.vnoc.pageClosed("canvas");
  await until("the drafts to be dropped", () => !w.saved.has("vnoc.drafts"));
  assert.equal(w.said.length, 1);
  assert.deepEqual(w.said[0].buttons, ["Save All", "Reopen Canvas", "Discard"]);
});

test("the core stops: said once, with a way to restart it", async (t) => {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  w.link.crash("the core closed the connection.");
  w.link.crash("the core closed the connection.");
  assert.deepEqual(w.stopped, [{ reason: "the core closed the connection.", restart: true }]);
});

test("an ended window says nothing: a call tree on its way, a doc change that waits, and what the core says after", async (t) => {
  const w = open(t);
  const doc = path.join(ROOT, ".vnoc", "nodes", "X", "note.md");
  await w.vnoc.handlers.structure(undefined);
  w.vnoc.docs.changed(doc);
  await until("the doc's text, while the window lives", () => w.sent("docText").length === 1);

  w.link.later = ["vnoc/callTree", "vnoc/structure"];
  w.intent({ type: "expand", ids: [A] });
  await until("the request", () => calls(w.link).length === 1);
  const read = w.vnoc.handlers.structure(undefined);
  w.vnoc.docs.changed(doc);
  w.link.send("vnoc/indexChanged", { revision: 2 }); // the trees are looked at again 800 ms from now
  w.vnoc.dispose();
  assert.equal(calls(w.link)[0].signal!.aborted, true);

  const before = [w.events.length, w.link.asked.length, w.said.length];
  w.link.answerLater();
  await assert.rejects(read, /the window has ended/);
  w.link.send("vnoc/indexChanged", { revision: 3 });
  w.link.send("vnoc/toursChanged", { ids: ["t"] });
  w.link.crash("gone");
  w.intent({ type: "expand", ids: [B] });
  w.vnoc.note({ type: "cardsDrawn", keys: [B], onScreen: [B] });
  await assert.rejects(w.vnoc.handlers.search({ query: "a" } as never), /the window has ended/);
  await new Promise((resolve) => setTimeout(resolve, 1000)); // past the doc's 150 ms and the trees' 800 ms
  assert.deepEqual([w.events.length, w.link.asked.length, w.said.length], before);
  assert.deepEqual([w.untrusted, w.stopped], [[], []]);
});

test("a question answered after its window ended is not acted on", async (t) => {
  const w = open(t);
  let answer: (button: string) => void = () => {};
  w.answers.push(new Promise<string>((resolve) => (answer = resolve)));
  w.pagesOpen.add("canvas");
  const draft: Draft = { kind: "doc", key: "k", card: A, path: "k", range: range(0), version: 1, base: "old", prefix: "", eol: "\n", text: "new", state: "editing" };
  w.vnoc.note({ type: "drafts", page: "canvas", drafts: [draft] });
  w.pagesOpen.delete("canvas");
  w.vnoc.pageClosed("canvas");
  await until("the question", () => w.said.length === 1);
  w.vnoc.dispose();
  answer("Discard");
  await new Promise((resolve) => setTimeout(resolve, 5));
  assert.ok(w.saved.has("vnoc.drafts"), "the drafts are kept");
});

for (const mode of ["auto", "canvas", "code"] as const) {
  for (const running of [false, true]) {
    test(`a click on a row: treeClick ${mode}, the canvas ${running ? "running" : "not running"}`, async (t) => {
      const w = open(t);
      w.setting.treeClick = mode;
      w.pagesOpen.add("canvas"); // a tab of it that waits is not a canvas that runs
      if (running) w.pagesRunning.add("canvas");
      await w.vnoc.handlers.rowClick({ context: "main", id: B });
      assert.equal(w.vnoc.session.get().contexts.main.selected, B);
      const onCanvas = mode === "canvas" || (mode === "auto" && running);
      assert.equal(w.vnoc.session.get().reveal !== null, onCanvas);
      assert.deepEqual(w.opened, onCanvas ? [{ page: "canvas", keepFocus: true }] : []);
      assert.deepEqual(w.shown, [["code", APP, at(0), onCanvas ? { glance: true, follow: true } : { glance: true }]]);
    });
  }
}

test("a click on a folder's row shows no code; on a node that went it says so", async (t) => {
  const w = open(t);
  await w.vnoc.handlers.rowClick({ context: "main", id: "lib" });
  assert.deepEqual(w.shown, []);
  await assert.rejects(w.vnoc.handlers.rowClick({ context: "main", id: "gone" }), { message: "That node is not in the structure any more." });
});

test("a pick from the search: the canvas that runs is asked to show it; with none it is revealed for the sidebar and its code opens", async (t) => {
  const w = open(t);
  w.pagesRunning.add("canvas");
  await w.vnoc.handlers.rowClick({ context: "main", id: B, pick: true });
  assert.deepEqual([w.vnoc.session.get().reveal?.id, w.vnoc.session.get().reveal?.pick], [B, true]);
  assert.equal(w.vnoc.session.get().contexts.main.selected, null); // the canvas says which card is selected

  const asked = w.vnoc.session.get().reveal;
  w.pagesRunning.delete("canvas");
  await w.vnoc.handlers.rowClick({ context: "main", id: A, pick: true });
  assert.deepEqual(w.vnoc.session.get().reveal, asked); // nothing more is asked of a canvas
  assert.equal(w.vnoc.session.get().contexts.main.selected, A);
  assert.deepEqual(w.shown.at(-1), ["code", APP, at(0), { glance: true }]);
});

test("Go to Code: a definition at its first character, a folder where folders are shown", async (t) => {
  const w = open(t);
  await w.vnoc.handlers.goToCode({ key: B });
  await w.vnoc.handlers.goToCode({ key: "app.py" });
  await w.vnoc.handlers.goToCode({ key: "lib" });
  assert.deepEqual(w.shown, [
    ["code", APP, at(0), undefined],
    ["code", APP, null, undefined],
    ["folder", path.join(ROOT, "lib")],
  ]);
});

/** `a` of app.py, from its `def` to the end of its body */
const BODY = { start: { line: 1, character: 4 }, end: { line: 2, character: 12 } };
const SOURCE = "class C:\r\n    def a(self):\r\n        pass\r\n";

test("the code of a card: the range's text, its version, the indent of its first line, the line ends", async (t) => {
  const w = open(t);
  w.documents.set(APP, { content: SOURCE, version: 7, dirty: true });
  assert.deepEqual(await w.vnoc.handlers.code({ path: "app.py", range: BODY }), { text: "def a(self):\r\n        pass", range: BODY, version: 7, prefix: "    ", eol: "\r\n", dirty: true });
  assert.deepEqual(w.saves, []);
  w.documents.set(APP, { content: "a = 1\n", version: 2, dirty: false });
  const one = { start: { line: 0, character: 4 }, end: { line: 0, character: 5 } };
  assert.deepEqual(await w.vnoc.handlers.code({ path: "app.py", range: one }), { text: "1", range: one, version: 2, prefix: "", eol: "\n", dirty: false });
});

test("the code of a whole file: all of it; one that is gone or not text says so in a sentence", async (t) => {
  const w = open(t);
  w.documents.set(APP, { content: SOURCE, version: 7, dirty: false });
  assert.deepEqual(await w.vnoc.handlers.code({ path: "app.py", range: null }), { text: SOURCE, range: { start: { line: 0, character: 0 }, end: { line: 3, character: 0 } }, version: 7, prefix: "", eol: "\r\n", dirty: false });
  w.documents.set(APP, { content: "a\0b", version: 1, dirty: false });
  await assert.rejects(w.vnoc.handlers.code({ path: "app.py", range: null }), { message: "app.py is not a text file." });
  await assert.rejects(w.vnoc.handlers.code({ path: "../outside", range: null }), /outside the opened folder/);
});

test("the code of a card with `saveFirst`: a dirty file is saved first, and one that cannot be saved says so", async (t) => {
  const w = open(t);
  w.documents.set(APP, { content: SOURCE, version: 7, dirty: true });
  assert.equal((await w.vnoc.handlers.code({ path: "app.py", range: BODY, saveFirst: true })).dirty, false);
  await w.vnoc.handlers.code({ path: "app.py", range: BODY, saveFirst: true }); // nothing left to save
  assert.deepEqual(w.saves, [APP]);

  w.documents.set(APP, { content: SOURCE, version: 7, dirty: true, readOnly: true });
  await assert.rejects(w.vnoc.handlers.code({ path: "app.py", range: BODY, saveFirst: true }), { message: "app.py could not be saved." });
});

const docOf = (id: string) => path.join(ROOT, ".vnoc", "nodes", id, "note.md");
const link = (id: string) => `.vnoc/nodes/${id}/note.md`;

test("a doc picked in the search: of a node, of a Missing node, and of neither", async (t) => {
  const w = open(t);
  await w.vnoc.handlers.structure(undefined);
  w.documents.set(docOf("OTHER"), { content: "", version: 1, dirty: false });
  await w.vnoc.handlers.showDoc({ node: A, nodeId: "IN_TREE", missing: false, path: docOf("IN_TREE") });
  await w.vnoc.handlers.showDoc({ node: null, nodeId: "MISSING", missing: true, path: docOf("MISSING") });
  await w.vnoc.handlers.showDoc({ node: null, nodeId: "OTHER", missing: false, path: docOf("OTHER") });
  assert.deepEqual(w.shown, [
    ["docs", A, docOf("IN_TREE")],
    ["docs", `${MISSING_PIN}MISSING`, docOf("MISSING")],
    ["file", docOf("OTHER"), { beside: true }],
  ]);
});

test("a doc link of a tour's step, before the first structure: the same three; one whose file is gone is a warning and nothing opens", async (t) => {
  const w = open(t);
  for (const id of ["IN_TREE", "MISSING", "OTHER"]) w.documents.set(docOf(id), { content: "", version: 1, dirty: false });
  for (const id of ["IN_TREE", "MISSING", "OTHER"]) await w.vnoc.handlers.showDocLink({ path: link(id) });
  assert.deepEqual(w.shown, [
    ["docs", A, docOf("IN_TREE")],
    ["docs", `${MISSING_PIN}MISSING`, docOf("MISSING")],
    ["file", docOf("OTHER"), { beside: true }],
  ]);
  await w.vnoc.handlers.showDocLink({ path: link("GONE") });
  assert.equal(w.shown.length, 3);
  assert.deepEqual(w.said, [{ text: `V-NOC: the doc this tour links to is gone: ${link("GONE")}`, buttons: [] }]);
});

const tourContextOf = (s: Session) => s.order.map((id) => s.contexts[id]).find((c) => c.kind === "tour");

test("a tour opened before the first structure: the structure is read, the tour is the window's context, the canvas comes up", async (t) => {
  const w = open(t);
  await w.vnoc.commands.openTourById("T1", "How it works");
  assert.ok(w.link.asked.some((a) => a.method === "vnoc/structure"));
  assert.equal(tourContextOf(w.vnoc.session.get())?.tour, "T1");
  assert.deepEqual(w.opened, [{ page: "canvas" }]);
});

test("Show Tours from a tour's own context goes to MAIN; the sidebar is told after it has drawn", async (t) => {
  const w = open(t);
  await w.vnoc.commands.openTourById("T1", undefined);
  const tour = tourContextOf(w.vnoc.session.get())!.id;
  await w.vnoc.handlers.showTours({ key: B, context: tour });
  const session = w.vnoc.session.get();
  assert.deepEqual([session.active, session.contexts.main.selected, session.tourList.view], ["main", B, "onSelection"]);
  assert.equal(w.sidebarDrew.length, 1);
  assert.deepEqual(w.events.slice(w.sidebarDrew[0]).filter((e) => e.name === "viewCommand").map((e) => e.data), [{ name: "showTours" }]);
});

test("Reveal Root in Main: the tour stays, MAIN is asked to show its first stop; a root that went says so", async (t) => {
  const w = open(t);
  await w.vnoc.commands.openTourById("T1", undefined);
  await w.vnoc.commands.revealTourRoot(B);
  const session = w.vnoc.session.get();
  assert.deepEqual([session.active, session.reveal?.id, tourContextOf(session)?.tour], ["main", B, "T1"]);
  assert.deepEqual(w.opened, [{ page: "canvas" }, { page: "canvas" }]);
  await assert.rejects(w.vnoc.commands.revealTourRoot(null), { message: "That tour's first stop is not in the structure any more." });
});

test("the rows of Needs Attention are the window's: it says what is Missing and sets the menus' keys", async (t) => {
  const w = open(t);
  assert.deepEqual([w.keys.get("vnoc.extensions"), w.keys.get("vnoc.hasAttention")], [[], undefined]);
  let drawn = 0;
  w.vnoc.attention.onChange(() => drawn++);
  await w.vnoc.handlers.structure(undefined);
  assert.deepEqual([w.keys.get("vnoc.hasAttention"), w.keys.get("vnoc.hasMissing"), drawn], [true, true, 1]);
  assert.deepEqual(w.vnoc.attention.snapshot().groups, { "Missing (1)": ["gone"] });
  await until("the languages", () => (w.keys.get("vnoc.extensions") as string[]).length > 0);
  assert.deepEqual([w.keys.get("vnoc.extensions"), w.keys.get("vnoc.callTreeExtensions")], [[".py"], [".py"]]);
  await w.vnoc.handlers.structure(undefined);
  assert.equal(drawn, 1, "the same rows are not drawn again");
});

test("the copy says who wrote each page's list last: the page's load, or the host; it is kept while the list is empty, and with the window", async (t) => {
  const saved = new Map<string, string>();
  const w = open(t, saved);
  const doc = "/project/.vnoc/nodes/X/note.md";
  const draft: Draft = { kind: "doc", key: doc, card: A, path: doc, range: range(0), version: 1, base: "old", prefix: "", eol: "\n", text: "new", state: "editing" };
  assert.deepEqual(await w.vnoc.handlers.drafts({ page: "canvas" }), { drafts: [] });
  w.vnoc.note({ type: "drafts", page: "canvas", drafts: [draft], by: "load-1" });
  assert.deepEqual(await w.vnoc.handlers.drafts({ page: "canvas" }), { drafts: [draft], by: "load-1" });
  w.vnoc.note({ type: "drafts", page: "canvas", drafts: [], by: "load-2" });
  assert.deepEqual(await open(t, saved).vnoc.handlers.drafts({ page: "canvas" }), { drafts: [], by: "load-2" });

  w.vnoc.note({ type: "drafts", page: "canvas", drafts: [draft], by: "load-2" });
  w.answers.push("Discard");
  w.vnoc.pageClosed("canvas");
  await until("the drafts to be dropped", () => !w.saved.has("vnoc.drafts"));
  assert.deepEqual(await w.vnoc.handlers.drafts({ page: "canvas" }), { drafts: [], by: "host" });
});

test("the pages are told which nodes each has a draft of, when that changes and when they ask; a doc's draft is not among them", async (t) => {
  const w = open(t);
  const draft: Draft = { key: "app.py", card: "app.py", path: "app.py", range: range(0), version: 1, base: "old", prefix: "", eol: "\n", text: "new", state: "editing" };
  assert.deepEqual(await w.vnoc.handlers.draftNodes(undefined), { canvas: [], docs: [], code: [] });
  w.vnoc.note({ type: "drafts", page: "code", drafts: [draft] });
  w.vnoc.note({ type: "drafts", page: "code", drafts: [{ ...draft, text: "newer" }] }); // typing on: the same nodes, nothing to say
  w.vnoc.note({ type: "drafts", page: "docs", drafts: [{ ...draft, kind: "doc", key: "/project/.vnoc/x.md", path: "/project/.vnoc/x.md" }] });
  assert.deepEqual(w.sent("draftNodes"), [{ canvas: [], docs: [], code: [{ key: "app.py", card: "app.py" }] }]);
  w.vnoc.note({ type: "drafts", page: "code", drafts: [] });
  assert.deepEqual(w.sent("draftNodes").at(-1), { canvas: [], docs: [], code: [] });
});

test("two drafts of one function, as two keys in the same moment make them: both are kept, the first save writes, the second is a conflict and keeps its text", async (t) => {
  const w = open(t);
  w.documents.set(APP, { content: SOURCE, version: 7, dirty: false });
  w.link.replies["vnoc/locate"] = { range: BODY };
  const got = await w.vnoc.handlers.code({ path: "app.py", range: BODY });
  const draft = (text: string): Draft => ({ key: B, card: B, path: "app.py", range: BODY, version: 7, base: got.text, prefix: got.prefix, eol: got.eol, text, state: "editing" });
  const inCard = draft("def a(self):\n    return 1");
  const inEditor = draft("def a(self):\n    return 2");
  w.vnoc.note({ type: "drafts", page: "canvas", drafts: [inCard] });
  w.vnoc.note({ type: "drafts", page: "code", drafts: [inEditor] });
  assert.deepEqual([(await w.vnoc.handlers.drafts({ page: "canvas" })).drafts, (await w.vnoc.handlers.drafts({ page: "code" })).drafts], [[inCard], [inEditor]]);

  assert.deepEqual(outcome(await w.vnoc.handlers.editSave(inCard)), { saved: true });
  assert.deepEqual(await w.vnoc.handlers.editSave(inEditor), { conflict: true });
  assert.equal(w.documents.get(APP)!.content, SOURCE.replace("        pass", "        return 1"), "the first save, and nothing of it written over");
  assert.deepEqual((await w.vnoc.handlers.drafts({ page: "code" })).drafts, [inEditor], "the text that was not written is still held");
});
