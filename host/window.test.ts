import assert from "node:assert/strict";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import type { Draft, Events, LanguageInfo, Page, StructureResult, TreeNode } from "@vnoc/shared/messages";
import type { Session } from "@vnoc/shared/session.ts";

import type { CoreLink, CoreNotifications } from "./core.ts";
import type { Editor } from "./editor.ts";
import { type WindowActions, createWindow } from "./window.ts";

// A window of V-NOC in no editor: a pretend one that records what it is told and answers dialogs from a list, and a pretend line to the core that answers from
// small data. A page's requests go to `handlers`, what it only says goes to `note`, and what it would be sent is read from the editor's record.

/** the opened folder and the git root, as this system writes a path */
const ROOT = path.resolve("/project");
const range = (line: number) => ({ start: { line, character: 0 }, end: { line: line + 1, character: 0 } });
const node = (id: string, kind: TreeNode["kind"], name: string, path: string, children: TreeNode[] = []): TreeNode => ({ id, kind, name, path, qualname: null, range: kind === "function" ? range(0) : null, syntax_error: false, node_id: null, docs: 0, link: null, children });
const A = "app.py::a";
const B = "app.py::b";
const STRUCTURE: StructureResult = {
  revision: 1,
  git_root: ROOT,
  capabilities: { callTree: true },
  root: node("/", "folder", "project", "", [node("app.py", "file", "app.py", "app.py", [node(A, "function", "a", "app.py"), node(B, "function", "b", "app.py")])]),
  stats: { folders: 1, files: 1, classes: 0, functions: 2 },
  truncated: false,
  failed: [],
  missing: [],
  problems: [],
};
const PYTHON: LanguageInfo = { name: "python", version: "1", path: "/driver", extensions: ["py"], capabilities: { callTree: true }, state: "running" };
const treeOf = (key: string) => ({ revision: 1, root: { key, name: key, qualname: key, path: "app.py", kind: "function", call_count: 1, call_sites: [], marks: [], children: [] } });

interface Asked {
  method: string;
  params: { key?: string } | undefined;
  signal: AbortSignal | undefined;
}

class PretendLink implements CoreLink {
  readonly asked: Asked[] = [];
  /** call trees are not answered: they wait until they are aborted */
  hold = false;
  /** what `later` named waits here, and is answered by `answerLater` whether or not it was cancelled */
  later: string[] = [];
  private readonly waiting: (() => void)[] = [];
  /** call trees are refused because the folder is not trusted */
  refuse = false;
  private readonly heard = new Map<string, (params: never) => void>();
  private running = () => {};
  private stopped = (_reason: string) => {};

  start(): Promise<void> {
    this.running();
    return Promise.resolve();
  }

  request<T>(method: string, params?: object, signal?: AbortSignal): Promise<T> {
    this.asked.push({ method, params: params as Asked["params"], signal });
    return this.answer(method, params as Asked["params"], signal) as Promise<T>;
  }

  answerLater(): void {
    this.later = [];
    this.waiting.splice(0).forEach((answer) => answer());
  }

  private async answer(method: string, params: Asked["params"], signal: AbortSignal | undefined): Promise<unknown> {
    if (this.later.includes(method)) await new Promise<void>((resolve) => this.waiting.push(resolve));
    if (method === "vnoc/structure") return STRUCTURE;
    if (method === "vnoc/languages") return [PYTHON];
    if (method === "vnoc/tours") return { tours: [] };
    if (method === "vnoc/tourCounts") return { counts: {} };
    if (method !== "vnoc/callTree") return {};
    if (this.refuse) throw Object.assign(new Error("Trust the folder to see its calls."), { data: { untrusted: true } });
    if (this.hold) return new Promise((_, reject) => signal!.addEventListener("abort", () => reject(new Error("cancelled"))));
    return treeOf(params!.key!);
  }

  notify(): Promise<void> {
    return Promise.resolve();
  }

  on<M extends keyof CoreNotifications>(method: M, run: (params: CoreNotifications[M]) => void): void {
    this.heard.set(method, run);
  }

  /** the core says something by itself */
  send<M extends keyof CoreNotifications>(method: M, params: CoreNotifications[M]): void {
    this.heard.get(method)!(params as never);
  }

  onRunning(run: () => void): void {
    this.running = run;
  }

  onStopped(run: (reason: string) => void): void {
    this.stopped = run;
  }

  /** the core stops, and will not come back by itself */
  crash(reason: string): void {
    this.stopped(reason);
  }

  version(): string {
    return "1.0.0";
  }

  canRestart(): boolean {
    return true;
  }

  restart(): Promise<void> {
    this.running();
    return Promise.resolve();
  }

  stop(): Promise<void> {
    return Promise.resolve();
  }
}

/** A window and its pretend editor. `saved` is the project's store: hand the same one to a second window. */
function open(t: TestContext, saved = new Map<string, string>()) {
  const events: { name: keyof Events; data: unknown }[] = [];
  const said: { text: string; buttons: string[] }[] = [];
  const answers: (string | Promise<string> | undefined)[] = [];
  const untrusted: string[] = [];
  const stopped: { reason: string; restart: boolean }[] = [];
  const opened: Page[] = [];
  const pagesOpen = new Set<Page>();
  const keys = new Map<string, unknown>();
  const edits: string[] = [];
  const editor: Editor = {
    folder: ROOT,
    // through JSON, as an editor keeps it
    store: {
      get: (key) => (saved.has(key) ? JSON.parse(saved.get(key)!) : undefined),
      set: (key, value) => void (value === undefined ? saved.delete(key) : saved.set(key, JSON.stringify(value))),
    },
    files: {
      text: async () => "",
      dirty: () => [],
      open: async () => {
        throw new Error("this test does not do that");
      },
      exists: async () => false,
    },
    dialogs: {
      say: async (_level, text, buttons = []) => {
        said.push({ text, buttons });
        return answers.shift();
      },
      progress: (_title, run) => run(),
    },
    show: { file: async () => {}, url: async () => {}, code: async () => {}, folder: async () => {} },
    pages: {
      emit: (name, data) => void events.push({ name, data }),
      open: (page) => void opened.push(page),
      openDocs: () => {},
      openSidebar: async () => {},
      isOpen: (page) => pagesOpen.has(page),
      isRunning: (page) => pagesOpen.has(page),
      isVisible: () => false,
    },
    setKey: (key, value) => void keys.set(key, value),
    log: () => {},
    treeClick: () => "auto",
    copy: async () => {},
    tourStatus: () => {},
    untrusted: (message) => void untrusted.push(message),
    coreStopped: (reason, restart) => void stopped.push({ reason, restart: restart !== undefined }),
  };
  const unused = async (): Promise<never> => {
    throw new Error("this test does not do that");
  };
  const actions: WindowActions = {
    addDoc: unused,
    code: unused,
    editStartDoc: async (path) => {
      edits.push(path);
      return { text: "old", version: 1, prefix: "", eol: "\n", range: range(0) };
    },
    editSave: unused,
    editDiff: unused,
    goToCode: unused,
    openAt: unused,
    pickCallSite: unused,
    rowClick: unused,
    showTours: unused,
    showDoc: unused,
    showDocLink: unused,
    focusAttention: unused,
    showLog: unused,
    reportIssue: unused,
    openTour: unused,
    openChange: unused,
    command: unused,
    tourActions: { writeIds: unused, settings: unused, delete: unused, undo: unused, deleteFinished: unused, share: unused, importFile: unused, checkAll: unused, ask: unused },
    stageTicket: () => 0,
    openTourById: unused,
  };
  const link = new PretendLink();
  const vnoc = createWindow({ editor, link, actions });
  t.after(() => {
    vnoc.dispose();
    return vnoc.stop();
  });
  /** the data of every event of that name the pages were sent, in order */
  const sent = <E extends keyof Events>(name: E) => events.filter((e) => e.name === name).map((e) => e.data as Events[E]);
  const intent = (intent: Parameters<typeof vnoc.session.dispatch>[0]) => vnoc.note({ type: "intent", context: "main", intent });
  return { vnoc, link, saved, events, sent, intent, said, answers, untrusted, stopped, opened, pagesOpen, keys, edits };
}

async function until(what: string, check: () => boolean): Promise<void> {
  for (const end = Date.now() + 5000; !check(); await new Promise((resolve) => setTimeout(resolve, 5))) {
    assert.ok(Date.now() < end, `timed out waiting for ${what}`);
  }
}

const calls = (link: PretendLink) => link.asked.filter((a) => a.method === "vnoc/callTree");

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
  assert.deepEqual(w.edits, []);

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
