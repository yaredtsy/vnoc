import assert from "node:assert/strict";
import * as path from "node:path";
import type { TestContext } from "node:test";
import { pathToFileURL } from "node:url";

import type { EditSaveResult, Events, LanguageInfo, Page, Range, StructureResult, TreeNode } from "@vnoc/shared/messages";

import type { CoreLink, CoreNotifications } from "./core.ts";
import type { Doc, Editor, InputOptions, PickItem, PickOptions } from "./editor.ts";
import { type WindowActions, createWindow } from "./window.ts";

// A window of V-NOC in no editor: a pretend one that records what it is told and answers dialogs from a list, and a pretend line to the core that answers from
// small data. A page's requests go to `handlers`, what it only says goes to `note`, and what it would be sent is read from the editor's record.

/** the opened folder and the git root, as this system writes a path */
export const ROOT = path.resolve("/project");
export const range = (line: number) => ({ start: { line, character: 0 }, end: { line: line + 1, character: 0 } });
export const node = (id: string, kind: TreeNode["kind"], name: string, path: string, children: TreeNode[] = []): TreeNode => ({ id, kind, name, path, qualname: null, range: kind === "function" ? range(0) : null, syntax_error: false, node_id: null, docs: 0, link: null, children });
export const A = "app.py::a";
export const B = "app.py::b";
export const STRUCTURE: StructureResult = {
  revision: 1,
  git_root: ROOT,
  capabilities: { callTree: true },
  root: node("/", "folder", "project", "", [node("app.py", "file", "app.py", "app.py", [{ ...node(A, "function", "a", "app.py"), node_id: "IN_TREE" }, node(B, "function", "b", "app.py")]), node("lib", "folder", "lib", "lib")]),
  stats: { folders: 2, files: 1, classes: 0, functions: 2 },
  truncated: false,
  failed: [],
  missing: [{ id: "MISSING", kind: "function", path: "old.py", qualname: "gone", docs: 1 }],
  problems: [],
};
export const PYTHON: LanguageInfo = { name: "python", version: "1", path: "/driver", extensions: ["py"], capabilities: { callTree: true }, state: "running" };
export const treeOf = (key: string) => ({ revision: 1, root: { key, name: key, qualname: key, path: "app.py", kind: "function", call_count: 1, call_sites: [], marks: [], children: [] } });

interface Asked {
  method: string;
  params: { key?: string } | undefined;
  signal: AbortSignal | undefined;
}

/** A file of the pretend editor: what the person has, and whether it is saved. */
export interface PretendDocument {
  content: string;
  version: number;
  dirty: boolean;
  /** a save of it fails */
  readOnly?: boolean;
  /** it is there and cannot be read: opening it fails */
  unreadable?: boolean;
  /** as a document read from a disk: it says what was there when it was opened, and `replace` writes only while that is there */
  onDisk?: boolean;
  /** a formatter that runs when it is saved */
  formats?: (content: string) => string;
}

/** What a Save answered, by its outcome alone: which version and where is for the tests that are about that. */
export const outcome = (answer: EditSaveResult) => ("saved" in answer ? { saved: true as const } : answer);

export class PretendLink implements CoreLink {
  readonly asked: Asked[] = [];
  /** call trees are not answered: they wait until they are aborted */
  hold = false;
  /** what `later` named waits here, and is answered by `answerLater` whether or not it was cancelled */
  later: string[] = [];
  private readonly waiting: (() => void)[] = [];
  /** what a method is answered with, before the small data below; an `Error` is thrown */
  replies: Record<string, unknown> = {};
  readonly notified: { method: string; params: object | undefined }[] = [];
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
    if (method in this.replies) {
      const reply = this.replies[method];
      if (reply instanceof Error) throw reply;
      return reply;
    }
    if (method === "vnoc/structure") return STRUCTURE;
    if (method === "vnoc/languages") return [PYTHON];
    if (method === "vnoc/tours") return { tours: [] };
    if (method === "vnoc/tourCounts") return { counts: {} };
    if (method !== "vnoc/callTree") return {};
    if (this.refuse) throw Object.assign(new Error("Trust the folder to see its calls."), { data: { untrusted: true } });
    if (this.hold) return new Promise((_, reject) => signal!.addEventListener("abort", () => reject(new Error("cancelled"))));
    return treeOf(params!.key!);
  }

  notify(method: string, params?: object): Promise<void> {
    this.notified.push({ method, params });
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
export function open(t: TestContext, saved = new Map<string, string>()) {
  const events: { name: keyof Events; data: unknown }[] = [];
  const said: { text: string; buttons: string[] }[] = [];
  const answers: (string | Promise<string> | undefined)[] = [];
  const untrusted: string[] = [];
  const stopped: { reason: string; restart: boolean }[] = [];
  const opened: { page: Page; keepFocus?: boolean }[] = [];
  /** open, or a tab of it waits; and whose page runs */
  const pagesOpen = new Set<Page>();
  const pagesRunning = new Set<Page>();
  /** the questions of `confirm`, and each list and input box that was shown; they are answered from `answers` too */
  const confirmed: { text: string; buttons: string[]; detail?: string; warn?: boolean }[] = [];
  const picks: { options: PickOptions<PickItem>; items: PickItem[] }[] = [];
  /** what is picked: the label. `typed`: what is typed in each input box (`choice`: how often its button was pressed). `undefined`: dismissed */
  const choices: (string | undefined)[] = [];
  const typed: ({ value: string; choice?: number } | undefined)[] = [];
  const inputs: InputOptions[] = [];
  const moved: { from: string; to: string }[][] = [];
  const copied: string[] = [];
  /** what the tour's item at the foot was told to say, in order */
  const statuses: (string | null)[] = [];
  /** the folders, by path: a file is what `documents` has */
  const folders = new Set<string>();
  /** what was shown, one line each, in order */
  const shown: unknown[][] = [];
  /** how many events had been sent when the sidebar had drawn, once for each time it was brought up */
  const sidebarDrew: number[] = [];
  const setting: { treeClick: ReturnType<Editor["treeClick"]> } = { treeClick: "auto" };
  const keys = new Map<string, unknown>();
  /** the files that can be opened, by path; `saves` is each save asked of one */
  const documents = new Map<string, PretendDocument>();
  const saves: string[] = [];
  const openDocument = (file: string): Doc => {
    const held = documents.get(file);
    if (!held) throw new Error(`there is no ${file}`);
    if (held.unreadable) throw Object.assign(new Error(`EACCES: ${file}`), { code: "EACCES" });
    let opened = { content: held.content, version: held.version };
    const now = () => (held.onDisk ? opened : held);
    const eol = () => (now().content.includes("\r\n") ? "\r\n" : "\n");
    const lines = () => now().content.split(eol());
    const offset = ({ line, character }: Range["start"]) => lines().slice(0, line).reduce((sum, l) => sum + l.length + eol().length, 0) + character;
    return {
      uri: pathToFileURL(file).href,
      // live, as VS Code's documents are: what is read is what is there now
      get version() {
        return now().version;
      },
      get dirty() {
        return held.dirty;
      },
      get eol() {
        return eol();
      },
      text: (at) => (at ? now().content.slice(offset(at.start), offset(at.end)) : now().content),
      line: (n) => lines()[Math.min(n, lines().length - 1)],
      replace: async (at, text) => {
        if (held.onDisk && held.content !== opened.content) return false;
        held.content = held.content.slice(0, offset(at.start)) + text + held.content.slice(offset(at.end));
        held.version++;
        held.dirty = !held.onDisk;
        opened = { content: held.content, version: held.version }; // a document of the disk holds what it wrote
        return true;
      },
      save: async () => {
        saves.push(file);
        if (!held.readOnly) held.dirty = false;
        if (!held.readOnly && held.formats) {
          held.content = held.formats(held.content);
          held.version++;
        }
        return !held.readOnly;
      },
    };
  };
  const editor: Editor = {
    folder: ROOT,
    // through JSON, as an editor keeps it
    store: {
      get: (key) => (saved.has(key) ? JSON.parse(saved.get(key)!) : undefined),
      set: (key, value) => void (value === undefined ? saved.delete(key) : saved.set(key, JSON.stringify(value))),
    },
    files: {
      text: async (file) => documents.get(file)?.content ?? "",
      dirty: () => [...documents].filter(([, held]) => held.dirty).map(([file]) => path.relative(ROOT, file)),
      open: async (file) => openDocument(file),
      exists: async (file) => documents.has(file),
      missing: async (file) => !documents.has(file) && !folders.has(file),
      kind: async (file) => (documents.has(file) ? "file" : folders.has(file) ? "folder" : undefined),
      move: async (moves) => void moved.push(moves),
    },
    dialogs: {
      say: async (_level, text, buttons = []) => {
        said.push({ text, buttons });
        return answers.shift();
      },
      progress: (_title, run) => run(),
      confirm: async (text, buttons, detail, warn) => {
        confirmed.push({ text, buttons, detail, warn });
        return answers.shift();
      },
      pick: async <T extends PickItem>(items: T[], options: PickOptions<T>) => {
        picks.push({ items, options: options as PickOptions<PickItem> });
        const want = choices.shift();
        return items.find((i) => !i.heading && i.label === want);
      },
      input: async (options) => {
        inputs.push(options);
        const answer = typed.shift();
        return answer && { value: answer.value, choice: answer.choice ?? 0 };
      },
    },
    show: {
      file: async (file, how) => void shown.push(["file", file, how]),
      url: async (url) => void shown.push(["url", url]),
      code: async (file, at, how) => void shown.push(["code", file, at, how]),
      folder: async (folder) => void shown.push(["folder", folder]),
      newDoc: async (node, file, line) => void shown.push(["newDoc", node, file, line]),
      diff: async (left, file) => void shown.push(["diff", file, left]),
    },
    pages: {
      emit: (name, data) => void events.push({ name, data }),
      open: (page, how) => void opened.push({ page, ...how }),
      openDocs: (node, doc) => void shown.push(["docs", node, doc]),
      openSidebar: async () => void sidebarDrew.push(events.length),
      showSidebar: async () => void shown.push(["sidebar"]),
      isOpen: (page) => pagesOpen.has(page),
      isRunning: (page) => pagesRunning.has(page),
      isVisible: () => false,
    },
    setKey: (key, value) => void keys.set(key, value),
    log: () => {},
    treeClick: () => setting.treeClick,
    copy: async (text) => void copied.push(text),
    tourStatus: (text) => void statuses.push(text),
    untrusted: (message) => void untrusted.push(message),
    coreStopped: (reason, restart) => void stopped.push({ reason, restart: restart !== undefined }),
  };
  const unused = async (): Promise<never> => {
    throw new Error("this test does not do that");
  };
  /** how often a doc was added */
  const added: true[] = [];
  const actions: WindowActions = {
    docAdded: () => void added.push(true),
    focusAttention: unused,
    showLog: unused,
    reportIssue: unused,
    openChange: unused,
    command: unused,
    tourFiles: { saveJson: unused, openJson: unused, pickJson: unused, showRefusals: unused, clearRefusals: () => {}, showChanges: () => {} },
    stageTicket: () => 0,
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
  return { vnoc, editor, link, saved, events, sent, intent, said, answers, untrusted, stopped, opened, pagesOpen, pagesRunning, shown, sidebarDrew, setting, documents, saves, keys, confirmed, picks, choices, inputs, typed, moved, copied, folders, added, statuses };
}

export async function until(what: string, check: () => boolean): Promise<void> {
  for (const end = Date.now() + 5000; !check(); await new Promise((resolve) => setTimeout(resolve, 5))) {
    assert.ok(Date.now() < end, `timed out waiting for ${what}`);
  }
}

export const calls = (link: PretendLink) => link.asked.filter((a) => a.method === "vnoc/callTree");
