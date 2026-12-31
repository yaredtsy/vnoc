import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { A, PretendLink, ROOT, until } from "@vnoc/host/pretend.ts";
import type { Notes, Requests } from "@vnoc/shared/messages";

import { BrowserPages } from "../server/editor/pages.ts";
import { createStore } from "../server/editor/store.ts";
import { openHome } from "../server/home.ts";
import { NOT_YET } from "../server/notYet.ts";
import { createProject } from "../server/project.ts";
import type { Frame, ToShell } from "../wire.ts";

/** A project over a pretend core, and a tab that records what it is sent. */
function open(t: TestContext) {
  const link = new PretendLink();
  const lines: string[] = [];
  const home = fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-project-"));
  const store = createStore(openHome(home, () => {}), "windows/000000000000.json", () => {});
  const project = createProject({ folder: ROOT, store, link: () => link, log: (line) => lines.push(line) });
  t.after(async () => {
    await project.stop();
    fs.rmSync(home, { recursive: true, force: true });
  });
  const tab = (frames: Frame[] = []) => {
    const got: ToShell[] = [];
    const line = project.connect((m) => got.push(m), frames);
    let id = 0;
    const note = (page: Frame, message: Notes) => line.receive({ page, message });
    const ask = async <M extends keyof Requests>(page: Frame, method: M, params?: Requests[M]["params"]) => {
      const mine = ++id;
      line.receive({ page, message: { type: "req", id: mine, method, params } as never });
      const answer = () => got.find((m) => "to" in m && m.to === page && m.message.type === "res" && m.message.id === mine);
      await until(`the answer to ${method}`, () => answer() !== undefined);
      return (answer() as { message: { result?: Requests[M]["result"]; error?: string } }).message;
    };
    const events = (page: Frame) => got.flatMap((m) => ("to" in m && m.to === page && m.message.type === "event" ? [m.message.name] : []));
    return { line, got, note, ask, events };
  };
  return { link, lines, tab };
}

test("a page asks and is answered, and hears what happens", async (t) => {
  const { link, tab } = open(t);
  const first = tab();
  const structure = await first.ask("canvas", "structure");
  assert.equal(structure.result?.git_root, ROOT);
  link.send("vnoc/indexChanged", { revision: 2 });
  assert.ok(first.events("canvas").includes("indexChanged"));
  // the sidebar has said nothing yet: what it would hear waits, and comes with its first message, in order
  assert.deepEqual(first.events("sidebar"), []);
  await first.ask("sidebar", "session");
  assert.deepEqual(first.events("sidebar").slice(-1), ["indexChanged"]);
  assert.deepEqual(first.events("docs"), [], "a page with no frame is told nothing");
});

test("a reload is where it was; the search's words are gone with the sidebar", async (t) => {
  const { tab } = open(t);
  const first = tab();
  await first.ask("sidebar", "structure");
  first.note("sidebar", { type: "intent", context: "main", intent: { type: "select", id: A } });
  first.note("sidebar", { type: "intent", context: "main", intent: { type: "search", query: "a" } });
  first.line.gone();
  const again = tab();
  const session = (await again.ask("sidebar", "session")).result!;
  assert.equal(session.contexts.main.selected, A);
  assert.equal(session.search, null);
});

test("what the browser cannot do yet says so", async (t) => {
  const { lines, tab } = open(t);
  const first = tab();
  assert.equal((await first.ask("canvas", "addDoc", { key: A })).error, NOT_YET);
  assert.equal((await first.ask("sidebar", "command", { name: "refreshStructure" })).error, NOT_YET);
  assert.ok(lines.includes("not in the browser yet: addDoc"));
  assert.equal((await first.ask("canvas", "stageTicket")).result, 0);
});

test("a doc from a search row opens the docs page, pinned", async (t) => {
  const { tab } = open(t);
  const first = tab();
  await first.ask("sidebar", "structure");
  await first.ask("sidebar", "showDoc", { node: A, nodeId: "x", missing: false, path: "/p/a.md" });
  assert.deepEqual(first.got.filter((m) => "show" in m), [{ show: "page", page: "docs", keepFocus: true, node: A, doc: "/p/a.md" }]);
  // the page that is there is told by an event
  await first.ask("docs", "session");
  await first.ask("sidebar", "showDoc", { node: A, nodeId: "x", missing: false, path: "/p/b.md" });
  assert.ok(first.events("docs").includes("showNode"));
  // the page's own ✕: the shell is asked to take the frame away
  first.note("docs", { type: "close" });
  assert.deepEqual(first.got.at(-1), { show: "close", page: "docs" });
});

test("a tab that comes back with a docs page: a doc opened before that page speaks is told to it", async (t) => {
  const { tab } = open(t);
  const back = tab(["sidebar", "canvas", "docs"]);
  await back.ask("sidebar", "structure");
  await back.ask("sidebar", "showDoc", { node: A, nodeId: "x", missing: false, path: "/p/a.md" });
  assert.deepEqual(back.events("docs"), [], "it does not listen yet");
  await back.ask("docs", "session");
  assert.ok(back.events("docs").includes("showNode"));
});

test("an answer for a frame that is gone is not sent to the next one", () => {
  const pages = new BrowserPages();
  const got: ToShell[] = [];
  pages.connect((m) => got.push(m));
  pages.open("docs");
  const answer = pages.answerTo("docs");
  pages.closed("docs");
  pages.open("docs");
  answer({ type: "res", id: 1, result: null });
  assert.deepEqual(got.filter((m) => "to" in m), []);
});

test("which page is open, runs and can be seen", async () => {
  const pages = new BrowserPages(20);
  assert.equal(pages.isOpen("canvas"), false);
  pages.connect(() => {});
  assert.deepEqual([pages.isOpen("canvas"), pages.isRunning("canvas"), pages.isOpen("docs")], [true, false, false]);
  pages.heard("canvas");
  assert.deepEqual([pages.isRunning("canvas"), pages.isVisible("canvas")], [true, true]);
  pages.setFront(false);
  assert.equal(pages.isVisible("canvas"), false);
  pages.gone();
  assert.deepEqual([pages.isOpen("canvas"), pages.isRunning("canvas")], [false, false]);

  // a docs page the shell still has after a broken line speaks, and is open again
  pages.connect(() => {});
  assert.equal(pages.isOpen("docs"), false);
  pages.heard("docs");
  assert.deepEqual([pages.isOpen("docs"), pages.isRunning("docs")], [true, true]);

  // openSidebar ends when the sidebar draws, or by itself
  await pages.openSidebar();
  let done = false;
  const waiting = new BrowserPages();
  const opened = waiting.openSidebar().then(() => (done = true));
  assert.equal(done, false);
  waiting.sidebarDrew();
  await opened;
});
