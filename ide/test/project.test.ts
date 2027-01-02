import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { A, B, PretendLink, ROOT, STRUCTURE, until } from "@vnoc/host/pretend.ts";
import type { Notes, Requests } from "@vnoc/shared/messages";

import { BrowserPages } from "../server/editor/pages.ts";
import { createStore } from "../server/editor/store.ts";
import { openHome } from "../server/home.ts";
import { logLines } from "../server/logLines.ts";
import { type Places, createOpenIn } from "../server/openIn.ts";
import { NOT_YET } from "../server/notYet.ts";
import { createProject } from "../server/project.ts";
import { textDoc } from "../server/editor/files.ts";
import { createThemes } from "../server/themes.ts";
import type { WatcherOptions } from "../server/watch.ts";
import type { Frame, State, ToShell } from "../wire.ts";

/** A project over a pretend core, and a tab that records what it is sent. */
/** no editor of the computer is ever found, or started, by a test that does not bring its own */
const NOWHERE: Places = { env: {}, platform: process.platform, applications: path.join(os.tmpdir(), "vnoc-no-applications") };

function open(t: TestContext, folder: string = ROOT, places: Places = NOWHERE) {
  const link = new PretendLink();
  const lines: string[] = [];
  const home = fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-project-"));
  const opened = openHome(home, () => {});
  const store = createStore(opened, "windows/000000000000.json", () => {});
  const themes = createThemes(opened);
  /** the cores that were made: `link` is the first */
  const links = [link];
  let made = 0;
  let trusted = 0;
  /** the watchers that were made: pretend ones, as the folder is */
  const watchers: { options: WatcherOptions; asked: [string[], string[]][]; stopped: boolean }[] = [];
  /** what ended, in order */
  const ended: string[] = [];
  const kept = logLines();
  const project = createProject({
    folder,
    store,
    link: () => (made++ === 0 ? link : links[links.push(new PretendLink()) - 1]),
    trust: () => trusted++,
    trusted: () => trusted > 0,
    log: (line) => (lines.push(line), kept.add(line)),
    logText: kept.text,
    themes,
    openIn: createOpenIn(opened, places),
    watch: (options) => {
      const held = { options, asked: [] as [string[], string[]][], stopped: false };
      watchers.push(held);
      return {
        watch: (extensions, skipped) => void held.asked.push([extensions, skipped]),
        stop: async () => {
          if (!held.stopped) ended.push("watcher");
          held.stopped = true;
        },
      };
    },
  });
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
  return { link, links, lines, tab, project, store, themes, home: opened, trusted: () => trusted, watchers, ended };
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
  assert.equal((await first.ask("canvas", "tourImportFile")).error, NOT_YET);
  assert.equal((await first.ask("sidebar", "command", { name: "openFolder" })).error, NOT_YET);
  assert.ok(lines.includes("not in the browser yet: tourImportFile"));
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

/** The calls of a function are refused for trust once a person opens it, and the tab is told. */
async function refused(link: PretendLink, first: ReturnType<ReturnType<typeof open>["tab"]>) {
  link.refuse = true;
  await first.ask("canvas", "structure");
  first.note("canvas", { type: "intent", context: "main", intent: { type: "expand", ids: [A] } });
  await until("the notice", () => first.got.some((m) => "notice" in m));
}

const notices = (got: ToShell[]) => got.filter((m) => "notice" in m);

test("a folder that is not trusted: the tab is told, a later one too, and *Trust This Folder* starts the core again", async (t) => {
  const { link, tab, trusted } = open(t);
  let restarts = 0;
  const restart = link.restart.bind(link);
  link.restart = () => (restarts++, (link.refuse = false), restart());
  const first = tab();
  await refused(link, first);
  assert.deepEqual(notices(first.got), [{ notice: "untrusted", text: "Trust the folder to see its calls." }]);
  first.line.gone();
  const later = tab();
  assert.deepEqual(notices(later.got), notices(first.got));

  const asked = link.asked.length;
  later.line.receive({ trust: true });
  later.line.receive({ trust: true });
  assert.deepEqual([trusted(), restarts], [1, 1], "a second click is nothing");
  await until("the tree again, with no other click", () => link.asked.slice(asked).some((a) => a.method === "vnoc/callTree"));
  later.line.gone();
  assert.deepEqual(notices(tab().got), [], "it does not hold any more");
});

test("nothing that a page posts trusts a folder or starts a core", async (t) => {
  const { link, links, tab, trusted } = open(t);
  let restarts = 0;
  link.restart = async () => void restarts++;
  const first = tab();
  await refused(link, first);
  link.crash("The core stopped.");
  for (const message of [{ trust: true }, { tryAgain: true }, { type: "trust", trust: true }, { type: "tryAgain" }, { tourStatus: true }]) {
    for (const page of ["sidebar", "canvas", "docs"] as const) first.line.receive({ page, message } as never);
  }
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.deepEqual([trusted(), restarts, links.length], [0, 0, 1]);
});

test("only the shell answers: what a page posts does not answer a question", async (t) => {
  const { tab } = open(t);
  const first = tab();
  await first.ask("canvas", "structure");
  // what the browser cannot do yet says so, with a message that waits for an answer
  const refused = first.ask("canvas", "tourImportFile");
  assert.equal((await refused).error, NOT_YET);
  const asked = first.got.flatMap((m) => ("ask" in m && m.kind === "say" ? [m] : []));
  assert.deepEqual(asked.map((m) => m.text), [NOT_YET]);
  for (const message of [{ answer: asked[0].ask }, { command: "vnoc.collapseAll" }, { trust: true }, { typing: 1, value: "x", choice: 0 }]) {
    first.line.receive({ page: "canvas", message } as never);
  }
  assert.ok(first.got.every((m) => !("ask" in m) || m.kind === "say"), "nothing more was asked");
});

test("the shell is told the entries and the menus' keys; an entry runs by its name, and nothing else does", async (t) => {
  const { link, lines, tab } = open(t);
  const first = tab();
  await first.ask("sidebar", "structure");
  first.note("sidebar", { type: "intent", context: "main", intent: { type: "select", id: A } });
  const states = () => first.got.flatMap((m) => ("state" in m ? [m.state] : []));
  const names = states().find((s) => s.names)!.names!;
  assert.ok(names.includes("vnoc.collapseAll") && names.includes("vnoc.goToCode") && !names.includes("vnoc.tourExportJson"));
  const keys = () => Object.assign({}, ...states().map((s) => s.keys ?? {})) as Record<string, unknown>;
  assert.deepEqual([keys()["vnoc.hasSelection"], keys()["vnoc.focused"]], [true, false]);
  assert.deepEqual(keys()["vnoc.callTreeExtensions"], [".py"]);

  const selected = async () => (await first.ask("canvas", "session")).result!.contexts.main.selected;
  for (const command of ["constructor", "__proto__", "toString", "vnoc.tourExportJson", "vnoc.nothing", 5]) first.line.receive({ command, argument: { nodeKey: A } } as never);
  assert.equal(await selected(), A);
  assert.deepEqual(lines.filter((l) => l.startsWith("not an entry")).length, 6);
  first.line.receive({ command: "vnoc.clearSelection" });
  assert.equal(await selected(), null);
  // what only a side knows of a click is never taken from the argument
  first.line.receive({ command: "vnoc.openInCanvas", argument: { nodeKey: A, node: { id: B } } });
  await until("the node that was named", () => first.got.some((m) => "show" in m && m.show === "page"));
  assert.equal(await selected(), A);
  first.line.receive({ command: "vnoc.refreshStructure" });
  await until("the core is told", () => link.notified.some((n) => n.method === "vnoc/rebuild"));

  // a page cannot choose an entry
  first.line.receive({ page: "canvas", message: { command: "vnoc.clearSelection" } } as never);
  assert.equal(await selected(), A);
});

test("a core that stays down: the reason, to a later tab too, and *Try Again* makes a new core and new pages", async (t) => {
  const { link, links, tab } = open(t);
  let ended = 0;
  link.stop = async () => void ended++;
  const first = tab();
  await first.ask("canvas", "structure");
  first.note("canvas", { type: "intent", context: "main", intent: { type: "select", id: A } });
  link.crash("The core stopped.");
  assert.deepEqual(notices(first.got), [{ notice: "coreStopped", text: "The core stopped." }]);
  first.line.gone();
  const later = tab();
  assert.deepEqual(notices(later.got), notices(first.got));

  later.line.receive({ tryAgain: true });
  await until("new pages", () => later.got.some((m, at) => "project" in m && at > 0));
  assert.deepEqual([links.length, ended], [2, 1]);
  // the new window has what the old one remembered
  const session = (await later.ask("canvas", "session")).result!;
  assert.equal(session.contexts.main.selected, A);
  assert.ok((await later.ask("sidebar", "structure")).result);
  assert.equal(links[1].asked.filter((a) => a.method === "vnoc/structure").length, 1, "the new core is asked");
});

test("a project that is stopped while its core starts again leaves no core", async (t) => {
  const { link, tab, project } = open(t);
  let running = false;
  let release = () => {};
  link.restart = () =>
    new Promise<void>((resolve) => {
      release = () => ((running = true), resolve());
    });
  link.stop = async () => void (running = false);
  const first = tab();
  await refused(link, first);
  first.line.receive({ trust: true });
  const stopping = project.stop();
  await new Promise((resolve) => setTimeout(resolve, 10));
  release();
  await stopping;
  assert.equal(running, false);
});

test("the shell is told the rows of Needs Attention; a click and an entry send the row back", async (t) => {
  const { tab } = open(t);
  const first = tab();
  await first.ask("sidebar", "structure");
  const rows = () => first.got.flatMap((m) => ("state" in m && m.state.attention ? [m.state.attention] : [])).at(-1)!;
  const [group] = rows();
  assert.deepEqual([rows().length, group.drawn.label, group.drawn.context, group.rows!.length], [1, "Missing (1)", "missingGroup", 1]);
  const [row] = group.rows!;
  assert.deepEqual([row.drawn.label, row.drawn.context, row.drawn.open?.command], ["gone", "missing", "vnoc.openMissingDocs"]);
  // as it goes over the line
  first.line.receive({ command: row.drawn.open!.command, argument: JSON.parse(JSON.stringify(row.row)) });
  await until("the docs page", () => first.got.some((m) => "show" in m && m.show === "page" && m.page === "docs"));

  await first.ask("canvas", "focusAttention");
  assert.ok(first.got.some((m) => "show" in m && m.show === "attention"));
  // a tab that connects is told them again
  first.line.gone();
  const again = tab();
  assert.equal(again.got.flatMap((m) => ("state" in m && m.state.attention ? m.state.attention : []))[0].drawn.label, "Missing (1)");
});

const told = <K extends keyof State>(got: ToShell[], key: K) => got.flatMap((m) => ("state" in m && m.state[key] !== undefined ? [m.state[key]] : [])) as NonNullable<State[K]>[];

test("*Not trusted* is said from the start, and can be answered before anything was refused", async (t) => {
  const { link, tab, trusted } = open(t);
  let restarts = 0;
  link.restart = async () => void restarts++;
  const first = tab();
  assert.deepEqual(told(first.got, "trusted"), [false]);
  first.line.receive({ trust: true });
  assert.deepEqual([trusted(), restarts, told(first.got, "trusted")], [1, 1, [false, true]]);
  first.line.gone();
  assert.deepEqual(told(tab().got, "trusted"), [true]);
});

test("the foot has the tour's item, and a click on it offers what can be done to the tour", async (t) => {
  const { link, tab } = open(t);
  const first = tab();
  assert.deepEqual(told(first.got, "tour"), [null]);
  const stop = { id: "s1", key: "app.py::a", path: "app.py", planned: false, beats: ["s1"] };
  link.replies["vnoc/tour"] = { id: "t1", title: "One", state: "finished", quiet: false, folder: "private", written: 1, planned: 1, steps: 2, minutes: 1, pinned: false, writing: null, of: 2, offers: null, problems: [], stops: [stop], place: { at: "cover", stop: null, seen: [], back: [], open: true } };
  await first.ask("sidebar", "structure");
  first.note("sidebar", { type: "intent", context: "main", intent: { type: "tourOpen", id: "t1", title: "One" } });
  await until("the tour's item", () => /Tour/.test(told(first.got, "tour").at(-1) ?? ""));
  first.line.gone();
  const again = tab();
  assert.match(told(again.got, "tour")[0]!, /Tour/);

  again.line.receive({ tourStatus: true });
  const asked = () => again.got.find((m) => "ask" in m && m.kind === "pick") as { ask: number; items: { label: string }[] } | undefined;
  await until("the list", () => asked() !== undefined);
  assert.deepEqual(asked()!.items.map((i) => i.label), ["Show Tour", "Stop Playing"]);
  again.line.receive({ answer: asked()!.ask, value: 1 });
  await until("the item is gone", () => told(again.got, "tour").at(-1) === null);
});

test("the files are followed from the core's languages; what is heard reaches the core and the docs page", async (t) => {
  const { link, tab, watchers } = open(t);
  const first = tab();
  await first.ask("canvas", "structure");
  await until("the languages", () => watchers[0].asked.length > 0);
  assert.deepEqual(watchers[0].asked, [[[".py"], []]]);
  const told = (method: string) => link.notified.filter((n) => n.method === method).map((n) => n.params);
  watchers[0].options.report([]);
  watchers[0].options.report([`${ROOT}/a.py`]);
  assert.deepEqual(told("vnoc/filesChanged"), [{ paths: [] }, { paths: [`${ROOT}/a.py`] }]);
  // events were lost: the structure is read again, as *Refresh Structure* does
  watchers[0].options.lost();
  assert.deepEqual(told("vnoc/rebuild"), [undefined]);
});

test("when events were lost, and when the watcher begins, the tours and the docs that are shown are read again", async (t) => {
  const folder = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-lost-")));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true }));
  const doc = path.join(folder, ".vnoc", "nodes", "ab", "IN_TREE", "note.md");
  fs.mkdirSync(path.dirname(doc), { recursive: true });
  fs.writeFileSync(doc, "first\n");
  const { link, tab, watchers } = open(t, folder);
  link.replies["vnoc/structure"] = { ...STRUCTURE, git_root: folder };
  const first = tab();
  await first.ask("canvas", "structure");
  await until("the languages", () => watchers[0].asked.length > 0);
  await first.ask("canvas", "tours");
  assert.equal((await first.ask("canvas", "docText", { path: doc })).result, "first\n");
  first.note("canvas", { type: "intent", context: "main", intent: { type: "tourOpen", id: "t1" } });
  const asked = (method: string) => link.asked.filter((a) => a.method === method).length;
  await until("the tour", () => asked("vnoc/tour") > 0);
  const texts = () => first.got.flatMap((m) => ("to" in m && m.to === "canvas" && m.message.type === "event" && m.message.name === "docText" ? [(m.message.data as { text: string }).text] : []));

  for (const [words, said] of [
    ["lost", () => watchers[0].options.lost()],
    ["begun", () => watchers[0].options.report([])],
  ] as const) {
    const before = { tours: asked("vnoc/tours"), tour: asked("vnoc/tour") };
    fs.writeFileSync(doc, `${words}\n`);
    said();
    await until(`the doc, ${words}`, () => texts().at(-1) === `${words}\n`);
    await until(`the tours, ${words}`, () => asked("vnoc/tours") > before.tours && asked("vnoc/tour") > before.tour);
  }
  // a burst of files is the core's to tell of: nothing is asked for here
  const before = asked("vnoc/tours");
  watchers[0].options.report([path.join(folder, "app.py")]);
  await first.ask("canvas", "stageTicket");
  assert.equal(asked("vnoc/tours"), before);
});

test("a folder that cannot be followed is said once for the project, to a tab", async (t) => {
  const { link, tab, watchers } = open(t);
  const first = tab();
  await first.ask("canvas", "structure");
  const said = (got: ToShell[]) => got.flatMap((m) => ("ask" in m && m.kind === "say" ? [m.text] : []));
  // heard while no tab is there: the next one is told
  first.line.gone();
  watchers[0].options.failed("It cannot be followed.");
  const later = tab();
  assert.deepEqual(said(later.got), ["It cannot be followed."]);
  watchers[0].options.failed("It cannot be followed.");
  link.crash("The core stopped.");
  later.line.receive({ tryAgain: true });
  await until("a new window", () => watchers.length === 2);
  watchers[1].options.failed("It cannot be followed.");
  later.line.gone();
  assert.deepEqual([said(later.got), said(tab().got)], [["It cannot be followed."], []]);
});

test("the watcher ends before its core, at the end and at *Try Again*", async (t) => {
  const { link, tab, project, watchers, ended } = open(t);
  link.stop = async () => void ended.push("core");
  const first = tab();
  await first.ask("canvas", "structure");
  link.crash("The core stopped.");
  first.line.receive({ tryAgain: true });
  await until("a new window", () => watchers.length === 2);
  assert.deepEqual(ended, ["watcher", "core"]);
  await project.stop();
  assert.deepEqual(ended.slice(2), ["watcher"]);
});

test("*Show Log*, of a page and of the shell, sends the project's lines; nothing a page posts does", async (t) => {
  const { link, tab } = open(t);
  const first = tab();
  await first.ask("canvas", "structure");
  await until("the language line", () => link.asked.some((a) => a.method === "vnoc/languages"));
  first.note("canvas", { type: "error", message: "boom" });
  const shown = () => first.got.flatMap((m) => ("show" in m && m.show === "log" ? [m.text] : []));
  assert.equal((await first.ask("sidebar", "showLog")).error, undefined);
  assert.match(shown()[0], /python 1: \.py/);
  assert.match(shown()[0], /^\d\d:\d\d:\d\d a V-NOC page crashed while drawing: boom$/m);
  first.line.receive({ showLog: true });
  assert.equal(shown().length, 2);
  first.line.receive({ page: "canvas", message: { showLog: true } } as never);
  assert.equal(shown().length, 2);
});

test("the colours: a tab is told them, the button at the foot asks, and a choice is kept and told; a page cannot choose", async (t) => {
  const { tab, themes, home } = open(t);
  home.write("settings.json", { port: 4870, theme: "solarized" });
  const first = tab();
  const told = () => first.got.flatMap((m) => ("state" in m && m.state.theme ? [m.state.theme] : []));
  assert.deepEqual(told(), ["system"], "a value that is none is the computer's");
  await first.ask("canvas", "structure");

  const asked = () => first.got.flatMap((m) => ("ask" in m && m.kind === "pick" ? [m] : []));
  for (const page of ["sidebar", "canvas", "docs"] as const) first.line.receive({ page, message: { theme: "dark" } } as never);
  assert.deepEqual([asked().length, themes.current()], [0, "system"]);
  first.line.receive({ theme: true });
  const [question] = asked();
  assert.deepEqual([question.title, question.items.map((i) => [i.label, i.picked])], ["Colours", [["Same as the Computer", true], ["Dark", false], ["Light", false]]]);
  first.line.receive({ answer: question.ask, value: 2 });
  await until("the new colours", () => told().length === 2);
  assert.deepEqual([told()[1], themes.current(), home.read("settings.json", (v): v is object => true)], ["light", "light", { port: 4870, theme: "light" }]);

  // dismissed: nothing changes
  first.line.receive({ theme: true });
  first.line.receive({ answer: asked()[1].ask });
  await new Promise((resolve) => setImmediate(resolve));
  assert.deepEqual([told().length, themes.current()], [2, "light"]);
});

test("the code editor: opened by what asks for code, not by a click; a click is followed there; what it shows is read again", async (t) => {
  // the files that are asked for are there: one that is not is said, not opened
  const folder = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-code-")));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true }));
  fs.mkdirSync(path.join(folder, "lib"));
  for (const file of ["app.py", "lib/read.me"]) fs.writeFileSync(path.join(folder, file), "x = 1\n");
  const { link, tab, watchers } = open(t, folder);
  link.replies["vnoc/structure"] = { ...STRUCTURE, git_root: folder };
  const first = tab();
  await first.ask("sidebar", "structure");
  await first.ask("canvas", "session");
  const opened = () => first.got.flatMap((m) => ("show" in m && m.show === "page" && m.page === "code" ? [m.keepFocus ?? false] : []));
  const said = (name: string) => first.got.flatMap((m) => ("to" in m && m.to === "code" && m.message.type === "event" && m.message.name === name ? [m.message.data as unknown] : []));
  const at = { start: { line: 1, character: 0 }, end: { line: 1, character: 4 } };

  await first.ask("sidebar", "rowClick", { context: "main", id: A });
  assert.deepEqual(opened(), [], "a click never opens it");
  await first.ask("canvas", "openAt", { path: "app.py", range: at });
  assert.deepEqual(opened(), [false]);
  assert.deepEqual(said("showCode"), [], "it does not listen yet");
  await first.ask("code", "session");
  assert.deepEqual(said("showCode"), [{ path: "app.py", range: at }]);
  await first.ask("sidebar", "rowClick", { context: "main", id: B });
  assert.deepEqual([opened().length, said("showCode").length], [1, 2], "it follows, and is not brought to the front");
  // a link in a doc shows its file
  await first.ask("docs", "openLink", { href: "../../../lib/read.me#part", from: path.join(folder, ".vnoc", "nodes", "ab", "n.md") });
  assert.deepEqual([opened().length, said("showCode").at(-1)], [2, { path: "lib/read.me", range: null }]);

  // what it shows, when it is written; only its own page says what that is
  first.note("code", { type: "codeDrawn", node: A, path: "app.py", firstLine: 1, line: 1 });
  first.note("canvas", { type: "codeDrawn", node: null, path: "other.py", firstLine: 1, line: 1 });
  await first.ask("code", "code", { path: "app.py", range: null }).catch(() => {});
  watchers[0].options.report([path.join(folder, "other.py")]);
  await new Promise((resolve) => setImmediate(resolve));
  assert.deepEqual(said("codeChanged"), [], "no page was given that file");
  watchers[0].options.report([path.join(folder, "app.py")]);
  await until("the write", () => said("codeChanged").length === 1);
  // the code editor hears of it again at each write itself, not only after the core was told: its wait starts over
  watchers[0].options.touched!(path.join(folder, "other.py"));
  assert.equal(said("codeChanged").length, 1, "another file");
  watchers[0].options.touched!(path.join(folder, "app.py"));
  assert.equal(said("codeChanged").length, 2, "at once");
  first.line.receive({ codeFront: true });
  assert.deepEqual(said("codeChanged"), [{ path: "app.py" }, { path: "app.py" }, { path: "app.py" }]);

  first.line.receive({ closed: "code" });
  await first.ask("sidebar", "rowClick", { context: "main", id: A });
  first.line.receive({ codeFront: true });
  assert.deepEqual([opened().length, said("showCode").length, said("codeChanged").length], [2, 3, 3], "closed, it is told nothing");
});

test("*Open in …*: looked for with the code editor; only the shell starts one, on a file of the project", { skip: process.platform === "win32" }, async (t) => {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-elsewhere-")));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  const folder = path.join(tmp, "shop");
  fs.mkdirSync(folder);
  fs.writeFileSync(path.join(folder, "a file.py"), "def a():\n    return 1\n");
  fs.writeFileSync(path.join(tmp, "outside.py"), "x = 1\n");
  fs.symlinkSync(path.join(tmp, "outside.py"), path.join(folder, "link.py"));
  // a pretend VS Code, which writes down what it is given
  const said = path.join(tmp, "said");
  const bin = path.join(tmp, "bin");
  fs.mkdirSync(bin);
  fs.writeFileSync(path.join(bin, "code"), `#!/bin/sh\n{ echo start; for a in "$@"; do printf '%s\\n' "$a"; done; } >> '${said}'\n`, { mode: 0o755 });
  const { link, tab, lines } = open(t, folder, { env: { PATH: `${bin}:/bin:/usr/bin` }, platform: "linux", applications: "" });
  link.replies["vnoc/structure"] = { ...STRUCTURE, git_root: folder };
  const first = tab();
  const states = () => first.got.flatMap((m) => ("state" in m && m.state.openIn ? [m.state.openIn] : []));
  await first.ask("canvas", "structure");
  assert.deepEqual(states(), [], "nothing is looked for before the code editor is there");
  await first.ask("code", "session");
  await until("the editors", () => states().length > 0);
  assert.deepEqual(states()[0], { editors: [{ id: "vscode", name: "VS Code" }], last: undefined });

  const drawn = (file: string, line: number) => first.note("code", { type: "codeDrawn", node: null, path: file, firstLine: 1, line });
  drawn("a file.py", 2);
  // a page that says what only the shell says starts nothing
  first.line.receive({ page: "code", message: { openIn: "vscode" } } as never);
  first.line.receive({ openIn: "no-such-editor" });
  first.line.receive({ openIn: "vscode" });
  await until("the program", () => fs.existsSync(said) && fs.readFileSync(said, "utf8").endsWith(":2\n"));
  // once: neither the page's message nor the unknown name started anything
  const once = ["start", folder, "--goto", `${path.join(folder, "a file.py")}:2`, ""];
  assert.deepEqual(fs.readFileSync(said, "utf8").split("\n"), once);
  await until("it is remembered", () => states().at(-1)!.last === "vscode");
  assert.equal(lines.filter((line) => line.startsWith("no editor was found")).length, 1);

  // outside the project, by its name or by a link: nothing is started
  const refused = () => first.got.filter((m) => "ask" in m && m.kind === "say").length;
  for (const file of ["../outside.py", "link.py"]) {
    const before = refused();
    drawn(file, 1);
    first.line.receive({ openIn: "vscode" });
    await until(`${file} to be refused`, () => refused() > before);
  }
  assert.deepEqual(fs.readFileSync(said, "utf8").split("\n"), once);
});

test("a draft is saved to the disk, in a folder that is not trusted too; a file that is deleted or renamed is gone, one that cannot be read an error", { skip: process.platform === "win32" }, async (t) => {
  const folder = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-save-")));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true }));
  const file = path.join(folder, "app.py");
  const base = "def a():\n    return 1";
  fs.writeFileSync(file, `${base}\n`);
  const { link, tab, trusted } = open(t, folder);
  link.replies["vnoc/structure"] = { ...STRUCTURE, git_root: folder };
  const first = tab();
  await first.ask("sidebar", "structure");
  await first.ask("canvas", "session");
  const answer = await first.ask("canvas", "code", { path: "app.py", range: { start: { line: 0, character: 0 }, end: { line: 1, character: 12 } } });
  assert.equal(answer.error, undefined);
  const card = answer.result!;
  const draft = { key: A, path: "app.py", range: { start: { line: 0, character: 0 }, end: { line: 1, character: 12 } }, version: card.version, base: card.text, prefix: card.prefix, eol: card.eol, text: "def a():\n    return 2" };
  const save = () => first.ask("canvas", "editSave", draft);

  assert.deepEqual((await save()).result, { saved: true, version: textDoc("def a():\n    return 2\n").version, range: { start: { line: 0, character: 0 }, end: { line: 1, character: 12 } } });
  assert.equal(fs.readFileSync(file, "utf8"), "def a():\n    return 2\n");
  assert.equal(trusted(), 0, "nobody trusted the folder");

  fs.writeFileSync(file, `${base}\n`);
  fs.chmodSync(file, 0o000);
  assert.match((await save()).error!, /EACCES/);
  fs.chmodSync(file, 0o644);
  fs.renameSync(file, path.join(folder, "other.py"));
  assert.deepEqual((await save()).result, { gone: true });
  assert.deepEqual([fs.existsSync(file), fs.readFileSync(path.join(folder, "other.py"), "utf8")], [false, `${base}\n`]);
  fs.unlinkSync(path.join(folder, "other.py"));
  assert.deepEqual((await save()).result, { gone: true });
  assert.deepEqual(fs.readdirSync(folder).filter((name) => name !== ".vnoc"), []);
});

test("drafts: on disk at once, with who wrote them; closing the docs page asks nothing; the next tab has the docs page opened for a docs draft", async (t) => {
  const { tab, store } = open(t);
  const first = tab();
  await first.ask("sidebar", "structure");
  await first.ask("canvas", "session");
  await first.ask("docs", "session");
  const doc = path.join(ROOT, ".vnoc", "nodes", "ab", "n.md");
  const draft = { kind: "doc" as const, key: doc, card: A, path: doc, range: { start: { line: 0, character: 0 }, end: { line: 1, character: 0 } }, version: 1, base: "old", prefix: "", eol: "\n" as const, text: "new", state: "editing" as const };
  assert.deepEqual((await first.ask("docs", "drafts", { page: "docs" })).result, { drafts: [] });
  first.note("docs", { type: "drafts", page: "docs", drafts: [draft], by: "load-1" });
  assert.deepEqual((await first.ask("docs", "drafts", { page: "docs" })).result, { drafts: [draft], by: "load-1" });
  assert.deepEqual(store.get("vnoc.draftsBy"), { docs: "load-1" });

  first.line.receive({ closed: "docs" });
  await new Promise((resolve) => setImmediate(resolve));
  assert.ok(first.got.every((m) => !("ask" in m)), "nothing is asked");
  assert.deepEqual((await first.ask("canvas", "drafts", { page: "docs" })).result, { drafts: [draft], by: "load-1" });

  first.line.gone();
  const again = tab();
  assert.deepEqual(again.got.flatMap((m) => ("show" in m && m.show === "page" && m.page === "docs" ? [m.node] : [])), [A]);
  // a tab that comes back with the docs page still there is not told to open it
  const third = tab(["docs"]);
  assert.deepEqual(third.got.filter((m) => "show" in m), []);
});

test("the code editor is opened for a draft of its own, and is in front of the docs page that is opened for one", async (t) => {
  const { tab } = open(t);
  const first = tab();
  await first.ask("sidebar", "structure");
  await first.ask("canvas", "session");
  await first.ask("code", "session");
  const doc = path.join(ROOT, ".vnoc", "nodes", "ab", "n.md");
  const note = { kind: "doc" as const, key: doc, card: A, path: doc, range: { start: { line: 0, character: 0 }, end: { line: 1, character: 0 } }, version: 1, base: "old", prefix: "", eol: "\n" as const, text: "new", state: "editing" as const };
  const code = { key: "app.py::a", card: "app.py::a", path: "app.py", range: { start: { line: 0, character: 0 }, end: { line: 1, character: 12 } }, version: 1, base: "old", prefix: "", eol: "\n" as const, text: "new", state: "editing" as const };
  const pages = (got: ToShell[]) => got.flatMap((m) => ("show" in m && m.show === "page" ? [[m.page, m.keepFocus]] : []));
  first.note("code", { type: "drafts", page: "code", drafts: [code], by: "load-1" });

  first.line.gone();
  assert.deepEqual(pages(tab().got), [["code", true]]);
  assert.deepEqual(pages(tab(["code"]).got), [], "one that is there stays where it is");

  const third = tab(["code"]);
  await third.ask("docs", "session");
  third.note("docs", { type: "drafts", page: "docs", drafts: [note], by: "load-2" });
  third.line.gone();
  assert.deepEqual(pages(tab().got).map(([page]) => page), ["docs", "code"]);
  assert.deepEqual(pages(tab(["code"]).got).map(([page]) => page), ["docs", "code"], "the docs page that is opened would be in front of it");
  assert.deepEqual(pages(tab(["code", "docs"]).got), []);

  // an untouched one opens nothing
  const last = tab(["code", "docs"]);
  await last.ask("code", "session");
  await last.ask("docs", "session");
  last.note("docs", { type: "drafts", page: "docs", drafts: [], by: "load-3" });
  last.note("code", { type: "drafts", page: "code", drafts: [{ ...code, text: "old" }], by: "load-3" });
  last.line.gone();
  assert.deepEqual(pages(tab().got), []);
});

test("Show Diff: the dialog opens over the window and its page is told both texts; the file is not written; the page closes it", async (t) => {
  const folder = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-diff-")));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true }));
  const file = path.join(folder, "app.py");
  fs.writeFileSync(file, "def a():\n    return 1\n");
  const { link, tab } = open(t, folder);
  link.replies["vnoc/structure"] = { ...STRUCTURE, git_root: folder };
  link.replies["vnoc/locate"] = null;
  const first = tab();
  await first.ask("sidebar", "structure");
  await first.ask("canvas", "session");
  const range = { start: { line: 0, character: 0 }, end: { line: 1, character: 12 } };
  await first.ask("canvas", "editDiff", { key: A, path: "app.py", range, base: "def a():\n    return 1", prefix: "", eol: "\n", text: "def a():\n    return 2" });
  assert.deepEqual(first.got.filter((m) => "show" in m && m.show === "diff"), [{ show: "diff", title: "a: your draft ↔ app.py" }]);
  const texts = () => first.got.flatMap((m) => ("to" in m && m.to === "diff" && m.message.type === "event" ? [m.message.data] : []));
  assert.deepEqual(texts(), [], "its page does not listen yet");
  first.note("diff", { type: "diffReady" });
  assert.deepEqual(texts(), [{ title: "a: your draft ↔ app.py", path: file, left: "def a():\n    return 2\n", right: "def a():\n    return 1\n" }]);
  assert.equal(fs.readFileSync(file, "utf8"), "def a():\n    return 1\n");
  first.note("diff", { type: "close" });
  assert.deepEqual(first.got.at(-1), { show: "close", page: "diff" });
});
