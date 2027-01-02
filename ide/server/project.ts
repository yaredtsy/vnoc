import * as fs from "node:fs/promises";
import * as path from "node:path";

import type { CoreLink } from "@vnoc/host/core.ts";
import type { Editor } from "@vnoc/host/editor.ts";
import { wordsOf } from "@vnoc/host/askAgain.ts";
import { type Handlers, serve } from "@vnoc/host/relay.ts";
import { type AttentionRow, drawRow } from "@vnoc/host/attention.ts";
import { type VnocWindow, createWindow } from "@vnoc/host/window.ts";
import { languageExtensions, skippedFolderNames } from "@vnoc/shared/languages.ts";
import { countingDrafts } from "@vnoc/shared/drafts.ts";
import type { Notes, RequestMessage } from "@vnoc/shared/messages";

import type { AttentionNode, Frame, NoticeKind, State, Theme, ToServer } from "../wire.ts";
import { createDialogs } from "./editor/dialogs.ts";
import { createFiles } from "./editor/files.ts";
import { BrowserPages } from "./editor/pages.ts";
import { createShow } from "./editor/show.ts";
import type { KeptStore } from "./editor/store.ts";
import { MENU, notYet, withNotYet } from "./notYet.ts";
import type { Found, OpenIn } from "./openIn.ts";
import type { Front } from "./socket.ts";
import type { Themes } from "./themes.ts";
import { type Watcher, createWatcher } from "./watch.ts";

// One open project: a core, a watcher of its files and a window of V-NOC over it (docs/38-standalone/03-the-server.md §4). The window is made when the first tab connects and
// stays when the tab goes, so a reload is where it was. What the person is told with a button (a folder that is not trusted, a core that stays down) is
// held here, so that a tab that connects later is told it too.

export interface ProjectOptions {
  /** the folder's real path */
  folder: string;
  /** what the window remembers */
  store: KeptStore;
  /** the line to a core, made when the first tab connects, and again by *Try Again* */
  link(): CoreLink;
  /** *Trust This Folder*: the folder's programs may run from the next start of its core on */
  trust(): void;
  /** whether they may already */
  trusted(): boolean;
  log(line: string): void;
  /** the lines of this project's log, for *Show Log* */
  logText(): string;
  /** the colours, the same for every project */
  themes: Themes;
  /** the editors of the computer */
  openIn: OpenIn;
  /** a test stands in for the watcher of the files */
  watch?: typeof createWatcher;
}

export interface Project extends Front {
  stop(): Promise<void>;
}

export function createProject({ folder, store, link, trust, trusted, log, logText, themes, openIn, watch = createWatcher }: ProjectOptions): Project {
  const pages = new BrowserPages();
  const tellState = (state: State) => pages.tell({ state });
  const showLog = () => pages.tell({ show: "log", text: logText() });
  // a choice in any project is this one's too
  const offTheme = themes.onChange((theme) => tellState({ theme }));
  const dialogs = createDialogs({ tell: (message) => pages.tell(message), there: () => pages.hasTab(), log, busy: (busy) => tellState({ busy }) });
  /** the menus' keys, as the window has set them */
  const keys = new Map<string, unknown>();
  let window: VnocWindow | undefined;
  /** the files as that window reads them */
  let files: Editor["files"] | undefined;
  /** that of the window's files */
  let watcher: Watcher | undefined;
  /** that the folder is not followed was said, or waits for a tab to be said to: once for a project */
  let unwatched: { words: string; said: boolean } | undefined;
  /** what its pages ask goes to these */
  let handlers: Handlers;
  /** there is a tab */
  let there = false;
  /** the tour's item at the foot */
  let tour: string | null = null;
  /** what the code editor shows, as it said last */
  let drawn: Extract<Notes, { type: "codeDrawn" }> | undefined;
  /** the editors for *Open in …*: looked for when the code editor is first there */
  let editors: Promise<Found[]> | undefined;
  /** the same, when they were found */
  let found: Found[] | undefined;
  /** what still holds */
  const notices = new Map<NoticeKind, string>();
  /** a start of the core that was asked for by a button */
  let busy: Promise<void> = Promise.resolve();
  let stopped = false;

  const notice = (kind: NoticeKind, text: string) => {
    log(text);
    notices.set(kind, text);
    pages.tell({ notice: kind, text });
  };

  const tellUnwatched = () => {
    if (!unwatched || unwatched.said || !there) return;
    unwatched.said = true;
    void dialogs.say("error", unwatched.words);
  };

  /** The file that the code editor shows may be other now: it reads it again. */
  const codeChanged = () => {
    if (drawn) pages.toCode("codeChanged", { path: drawn.path });
  };

  const openState = () => (found ? { openIn: { editors: found.map(({ id, name }) => ({ id, name })), last: openIn.last() } } : {});
  const lookForEditors = () =>
    (editors = openIn.find(folder).then((all) => {
      found = all;
      tellState(openState());
      return all;
    }));

  /** *Open in …*: what the code editor shows, at its line, in one of the editors that were found. The file is checked as for a read. */
  async function openElsewhere(id: unknown): Promise<void> {
    const editor = found?.find((one) => one.id === id);
    if (!editor) return log(`no editor was found of this name: ${String(id)}`);
    const file = drawn && path.join(folder, drawn.path);
    if (file !== undefined && !(await files!.exists(file))) return void dialogs.say("error", `${drawn!.path} is not there any more.`);
    try {
      await openIn.open(editor, folder, file, Math.max(1, Math.floor(Number(drawn?.line)) || 1));
    } catch (e) {
      log(`${editor.program} could not be started: ${wordsOf(e)}`);
      void dialogs.say("error", `${editor.name} could not be started: ${wordsOf(e)}`);
      await lookForEditors();
      return;
    }
    tellState(openState());
  }

  /** The files of the window's folder, as far as its core reads them: followed from when the core has said its languages. */
  function follow(vnoc: VnocWindow): Watcher {
    /** What was read of the tours and the docs may be old: nothing said what changed */
    const reread = () => {
      const open = vnoc.tours.openId();
      vnoc.tours.toursChanged(open === null ? [] : [open]);
      vnoc.docs.reread();
    };
    const files = watch({
      folder,
      touched: (file) => {
        vnoc.docs.changed(file);
        // The code editor hears of a write at once, each time: its wait for the index starts over, so a read that still waits from the write before never takes the
        // new file by the old lines, which would lose the cursor and the scroll. The other pages are told with `written`, below.
        if (drawn && file === path.join(folder, drawn.path)) codeChanged();
      },
      // a core that stays down reads the folder when it is started again
      report: (paths) => {
        void vnoc.core
          .notify("vnoc/filesChanged", { paths })
          .catch((e) => log(`the core was not told of changes: ${wordsOf(e)}`))
          // after the core was told: its new index is on the way when a page reads the file again
          .then(() => vnoc.commands.written(paths));
        // "look again" is said once, when the watcher has just begun: what changed before that was not heard
        if (paths.length === 0) reread();
      },
      lost: () => {
        void Promise.resolve(vnoc.menu["vnoc.refreshStructure"]()).catch((e) => log(`the structure was not read again: ${wordsOf(e)}`));
        reread();
        vnoc.commands.written([]);
      },
      failed: (words) => {
        unwatched ??= { words, said: false };
        tellUnwatched();
      },
      log,
    });
    vnoc.core.onLanguages((languages) => files.watch(languageExtensions(languages).all, skippedFolderNames(languages)));
    return files;
  }

  /** V-NOC's own folder, which is at the git root: above the folder when a folder inside a repository was opened */
  const vnocFolder = async () => {
    const gitRoot = window?.core.gitRoot;
    return gitRoot === undefined ? undefined : path.join(await fs.realpath(gitRoot), ".vnoc");
  };

  const attentionOf = (vnoc: VnocWindow): AttentionNode[] => {
    const draw = (row: AttentionRow): AttentionNode => {
      const drawn = drawRow(row);
      return drawn.group ? { row, drawn, rows: vnoc.attention.children(row).map(draw) } : { row, drawn };
    };
    return vnoc.attention.children().map(draw);
  };

  /** all of it, for a tab that connects */
  const whole = (): State => ({ keys: Object.fromEntries(keys), names: [...MENU], busy: dialogs.isBusy(), attention: attentionOf(window!), tour, trusted: trusted(), theme: themes.current(), ...openState() });

  const open = (): VnocWindow => {
    keys.clear();
    tour = null;
    files = createFiles(async () => [folder, (await vnocFolder()) ?? folder], vnocFolder);
    const editor: Editor = {
      folder,
      store,
      files,
      dialogs,
      show: createShow(folder, pages, (message) => pages.tell(message), dialogs.say, (file) => files!.text(file)),
      pages,
      setKey: (key, value) => {
        keys.set(key, value);
        tellState({ keys: { [key]: value } });
      },
      log,
      treeClick: () => "auto",
      copy: async (text) => pages.tell({ show: "copy", text }),
      tourStatus: (text) => tellState({ tour: (tour = text) }),
      untrusted: (message) => notice("untrusted", message),
      coreStopped: (reason) => notice("coreStopped", reason),
    };
    const actions = { ...notYet(log, dialogs.say), showLog: async () => showLog() };
    const noCommand = actions.command;
    // the button of the sidebar's states; there is always a folder here, so *Open Folder* is never asked
    actions.command = async (name) => {
      if (name !== "refreshStructure") return noCommand(name);
      await window!.menu["vnoc.refreshStructure"]();
    };
    actions.focusAttention = async () => pages.tell({ show: "attention" });
    const made = createWindow({ editor, link: link(), actions });
    made.attention.onChange(() => tellState({ attention: attentionOf(made) }));
    watcher = follow(made);
    handlers = withNotYet(made.handlers, log, dialogs.say);
    made.start();
    return made;
  };

  /** An entry of a menu. Only a name that the table has and the browser draws; what only a side knows of a click (`How`) is not the shell's to say. */
  function choose(vnoc: VnocWindow, name: unknown, argument: unknown): void {
    const known = MENU.find((entry) => entry === name);
    if (known) void vnoc.menu[known](argument);
    else log(`not an entry of a menu: ${String(name)}`);
  }

  const THEMES: [Theme, string][] = [
    ["system", "Same as the Computer"],
    ["dark", "Dark"],
    ["light", "Light"],
  ];
  /** The colours at the foot were clicked. */
  async function chooseTheme(): Promise<void> {
    const now = themes.current();
    const chosen = await dialogs.pick(
      THEMES.map(([theme, label]) => ({ label, theme, picked: theme === now })),
      { title: "Colours" },
    );
    if (chosen) themes.choose(chosen.theme);
  }

  /** The core is started again, and hears at `initialize` that the folder is trusted. A call tree that was refused is asked for again by itself. */
  function trustFolder(): void {
    if (trusted()) return;
    notices.delete("untrusted");
    notices.delete("coreStopped");
    trust();
    tellState({ trusted: true });
    busy = window!.core.restart().catch((e) => notice("coreStopped", wordsOf(e)));
  }

  /** A new window, with a new core: what the old one remembers is in the store, and the shell loads its pages again. */
  function tryAgain(): void {
    if (!notices.delete("coreStopped")) return;
    const old = window!;
    const oldWatcher = watcher;
    dialogs.close();
    busy = (async () => {
      // the watcher ends before its core
      await oldWatcher?.stop();
      old.dispose();
      await old.stop();
      if (stopped) return;
      window = open();
      if (!there) return;
      pages.anew();
      pages.tell({ project: path.basename(folder) });
      tellState(whole());
    })().catch((e) => notice("coreStopped", wordsOf(e)));
  }

  function receive(message: ToServer): void {
    const vnoc = window!;
    // first, and whole: what a page posted is in `message`, whatever it names itself
    if ("page" in message) return fromPage(vnoc, message.page, message.message);
    if ("front" in message) return pages.setFront(message.front);
    if ("answer" in message || "typing" in message || "active" in message) return dialogs.receive(message);
    if ("command" in message) return choose(vnoc, message.command, message.argument);
    if ("tourStatus" in message) return void vnoc.tourStatusClick().catch((e) => log(`the tour's item: ${wordsOf(e)}`));
    if ("closed" in message) {
      pages.closed(message.closed);
      if (message.closed === "code") drawn = undefined;
      // nothing is asked about the drafts of a page that is closed, as VS Code does: they stay in the store, and the page has them when it is opened again
      return;
    }
    // what nothing watches (a README) may have changed while the other tab was in front
    if ("codeFront" in message) return codeChanged();
    if ("openIn" in message) return void openElsewhere(message.openIn).catch((e) => log(`*Open in*: ${wordsOf(e)}`));
    if ("trust" in message) return trustFolder();
    if ("tryAgain" in message) return tryAgain();
    if ("showLog" in message) return showLog();
    if ("theme" in message) return void chooseTheme().catch((e) => log(`the colours: ${wordsOf(e)}`));
  }

  function fromPage(vnoc: VnocWindow, page: Frame, said: RequestMessage | Notes): void {
    pages.heard(page);
    if (page === "code" && !editors) void lookForEditors().catch((e) => log(`the editors were not looked for: ${wordsOf(e)}`));
    if (said.type === "req") {
      const answer = pages.answerTo(page);
      void serve(handlers, said).then(answer);
    } else if (said.type === "close") {
      // the shell takes the frame away and says `closed`
      if (page === "canvas" || page === "docs" || page === "diff") pages.tell({ show: "close", page });
    } else if (said.type === "codeDrawn") {
      // only the code editor says what it shows: *Open in …* starts at that
      if (page === "code") drawn = said;
    } else {
      if (said.type === "sidebarRendered") pages.sidebarDrew();
      vnoc.note(said);
      // what was typed is on disk at once: the page has waited before it sent, and a server that is killed must not add its own wait to that
      if (said.type === "drafts") store.flush();
    }
  }

  return {
    connect(send, frames) {
      // what the tab before was asked is not answered by this one
      dialogs.close();
      pages.connect(send, frames);
      there = true;
      window ??= open();
      tellState(whole());
      // the canvas is always there and takes its drafts when it is made. A draft of a doc is on the docs page, which is opened for it, and so is the code
      // editor for its own: asked for last, so it is the one in front
      const [held] = countingDrafts(window.drafts.drafts("docs"));
      const docs = held !== undefined && !frames.includes("docs");
      if (docs) pages.openDocs(held.card);
      if (countingDrafts(window.drafts.drafts("code")).length > 0 && (docs || !frames.includes("code"))) pages.openCode(true);
      for (const [kind, text] of notices) pages.tell({ notice: kind, text });
      dialogs.reopen();
      tellUnwatched();
      return {
        receive,
        gone: () => {
          there = false;
          pages.gone();
          dialogs.close();
          window?.sidebarClosed();
        },
      };
    },
    async stop() {
      stopped = true;
      offTheme();
      dialogs.close();
      await watcher?.stop();
      window?.dispose();
      await window?.stop();
      // a restart that was under way may have started a core after that
      await busy;
      await watcher?.stop();
      window?.dispose();
      await window?.stop();
      store.close();
    },
  };
}
