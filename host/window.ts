import * as path from "node:path";

import { callLookup } from "@vnoc/shared/calls.ts";
import { languageExtensions, loadingLanguages } from "@vnoc/shared/languages.ts";
import type { EditStartParams, EditStartResult, Notes, PanelPage } from "@vnoc/shared/messages";
import type { Intent } from "@vnoc/shared/session.ts";
import type { TourId } from "@vnoc/shared/tours.ts";
import { stoppable } from "@vnoc/shared/tourWriting.ts";

import { Attention } from "./attention.ts";
import { CallTrees } from "./callTree.ts";
import { createCommands } from "./commands/index.ts";
import { Core, type CoreLink } from "./core.ts";
import { Docs } from "./docs.ts";
import { DraftCopy } from "./draftCopy.ts";
import type { Dialogs, Editor } from "./editor.ts";
import { editorUntil, linkUntil } from "./ending.ts";
import { createMenu } from "./menu.ts";
import { type Deps, createHandlers } from "./relay.ts";
import { saying } from "./saying.ts";
import { SessionStore } from "./session.ts";
import { type ActionDeps, TourActions } from "./tourActions.ts";
import { Signal } from "./signal.ts";
import { Tours, type ToursDeps, tourContext, vnocIsAbove } from "./tours.ts";

// One window of V-NOC: the pieces, and how they are wired to each other. It does not know what it runs in: what it needs from outside is `editor` (`editor.ts`),
// the line to the core `link` (`core.ts`), and the few things it cannot answer yet `actions`. Nothing here decides anything about V-NOC that a piece does not.

/** The intents by which a person opens something: the call trees they make wanted were asked for by that person (`TrustNotice`). The host sends none of these by itself. */
const OPENS: ReadonlySet<Intent["type"]> = new Set<Intent["type"]>(["toggle", "expand", "focus", "reveal", "explore"]);

/** What the window cannot answer itself yet: the part of the relay's `Deps` that the side's commands do, and what the drafts need of them. */
export type WindowActions = Pick<
  Deps,
  | "focusAttention"
  | "showLog"
  | "reportIssue"
  | "openChange"
  | "command"
  | "stageTicket"
> & {
  /** a doc was added: the first in a workspace is when to offer the coding agents' files (07 §3), a favour, not awaited */
  docAdded(): void;
  /** what the tour actions do with JSON files and with the source control view (`tourActions.ts`) */
  tourFiles: Pick<ActionDeps, "saveJson" | "openJson" | "pickJson" | "showRefusals" | "clearRefusals" | "showChanges">;
};

export interface WindowOptions {
  editor: Editor;
  link: CoreLink;
  actions: WindowActions;
  /** the suite's trail of what the tour holder asked the core and told the pages */
  trail?: ToursDeps["trail"];
  /**
   * The window suite's alone: it cannot click, so the list of **Open Tour…** and the tour actions are given dialogs of their own, which it records and answers. Nothing else asks
   * through them, so no other message is in its records.
   */
  suiteDialogs?: { openTour: Pick<Dialogs, "pick">; tourActions: Pick<Dialogs, "say" | "pick" | "input"> };
}

export type VnocWindow = ReturnType<typeof createWindow>;

/**
 * Makes the pieces of a window and wires them. It sends nothing to a page and awaits nothing: the pages are made after it, from its `handlers`, and `start()`
 * is called when they can be made. A side that listens to a piece here listens after the window does.
 */
export function createWindow({ editor: side, link: line, actions, trail, suiteDialogs }: WindowOptions) {
  // after `dispose()` the pieces say nothing: they are given the side and the core only through these (`ending.ts`)
  let ended = false;
  const editor = editorUntil(side, () => ended);
  const link = linkUntil(line, () => ended);

  const emit: Editor["pages"]["emit"] = (name, data) => editor.pages.emit(name, data);

  /** The core has a new index: every open page asks for the new structure. */
  const core = new Core(link, editor, (revision) => {
    callTrees.indexChanged(revision); // stale trees are fetched again 800 ms after the last change
    emit("indexChanged", { revision });
    tours.indexChanged(); // `▶ N` is by the structure's keys
  });

  /** What the session has open or selected, or a tree that arrived, changes which call trees are wanted. */
  const wantCalls = (byPerson = false) => {
    if (core.tree && !ended) callTrees.update(session.get(), core.tree, byPerson);
  };

  // the call trees first: the session's lookup of what a call id points at reads them
  const callTrees = new CallTrees(core, editor.dialogs, {
    tree: (key, result) => {
      emit("callTree", { key, result });
      session.dispatch({ type: "callsChanged", owner: key }); // what no longer resolves in the new tree is dropped from the session
      wantCalls(); // a cut call node may now want its callee's tree
    },
    probe: (key, count, revision, epoch) => emit("callProbe", { key, count, revision, epoch }),
    probeDropped: (key) => emit("callProbeDropped", { key }),
    state: (key, state, message) => emit("callTreeState", { key, state, message }),
    dropped: (key) => emit("callTreeDropped", { key }),
    reset: () => emit("callTreesReset", {}),
    untrusted: (message) => editor.untrusted(message),
  });

  const session = new SessionStore(
    editor.store,
    (key, value) => editor.setKey(key, value),
    () => core.tree,
    (call) => callLookup(callTrees.all())(call),
  );

  // the host's copy of the pages' drafts: fed by the pages, acted on only when a page is closed or at start (docs/17 E6, §7)
  const drafts = new DraftCopy(editor.store, editor.dialogs, {
    save: (params) => commands.editSaveOf(params),
    reopen: (page) => editor.pages.open(page),
    pageOpen: (page) => editor.pages.isOpen(page),
    nodesChanged: (nodes) => emit("draftNodes", nodes),
  });
  // the pencil of a doc (§8): a doc the other page has a draft of is `busy`, and the window is the only one that can say so
  const editStart = (p: EditStartParams): Promise<EditStartResult> => (drafts.busy(p.path, p.page) ? Promise.resolve({ busy: true as const }) : commands.editStartDocOf(p.path, p.saveFirst === true));

  const docs = new Docs(() => core.gitRoot, editor.files, editor.show, emit, (level, text, buttons) => editor.dialogs.say(level, text, buttons));
  const commands = createCommands({ editor, core, session, docs, docAdded: () => actions.docAdded(), openTourDialogs: suiteDialogs?.openTour ?? editor.dialogs });

  /** a tour that is being written was announced (W11): its id, and what **Open Tour** of the message does */
  const announced = new Signal<{ id: TourId; open: () => Promise<void> }>();
  // the tours: the host asks the core, holds the open tour with its place, and sets the tour context's selection from it (`tours.ts`)
  const tours = new Tours({
    request: (method, params) => core.request(method, params as object | undefined),
    statusBar: (text) => editor.tourStatus(text),
    // the one notification (W11): a tour started being written and the canvas is not showing a tour. Nothing opens by itself
    announce: (row) => {
      const open = () => commands.openTourById(row.id, row.title);
      announced.fire({ id: row.id, open });
      void editor.dialogs.say("info", `A tour is being written: “${row.title ?? row.id}”.`, ["Open Tour"]).then((pick) => (pick === "Open Tour" ? open() : undefined));
    },
    canvasVisible: () => editor.pages.isVisible("canvas"),
    // W11: the canvas is visible and no tour is open: the tour opens at its cover
    open: (row) => void commands.openTourById(row.id, row.title),
    session: () => session.get(),
    dispatch: (intent, context) => session.dispatch(intent, context),
    emit,
    vnocAbove: () => vnocIsAbove(editor.folder, core.gitRoot),
    sleep: (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
    every: (ms, run) => {
      const timer = setInterval(run, ms);
      return { stop: () => clearInterval(timer) };
    },
    log: (text) => editor.log(text),
    trail,
  });

  // **Ask for a Tour…** is a dialog of the canvas page: the host tells it where it was chosen, and the canvas comes up if it was not open
  const openAsk = (from: { key?: string; tour?: TourId }) => {
    tours.askForm(from);
    editor.pages.open("canvas");
  };

  // what the user does to a tour from a menu or a button: the messages say what the core answered (`tourActions.ts`)
  const tourDialogs = suiteDialogs?.tourActions ?? editor.dialogs;
  const tourActions = new TourActions({
    ...actions.tourFiles,
    request: (method, params) => core.request(method, params as object | undefined),
    view: (id) => tours.get(id),
    dirtyFiles: () => editor.files.dirty(),
    save: async (paths) => {
      for (const p of paths) {
        const doc = await editor.files.open(path.join(editor.folder ?? "", p));
        // a save that did not happen (the file changed on disk meanwhile) stops it: the IDs are written into the file on disk, and the buffer would then disagree with it
        if (!(await doc.save())) throw new Error(`${p} could not be saved, so no ID was written. Save it (or revert it), then write the IDs.`);
      }
    },
    say: (level, text, buttons) => tourDialogs.say(level, text, buttons),
    pick: (items, { title, placeHolder }) => tourDialogs.pick(items, { title, placeholder: placeHolder }),
    input: async ({ title, prompt, value }) => (await tourDialogs.input({ value, words: () => ({ title, prompt }) }))?.value,
    // the dialog is the canvas page's: the host tells it, and the canvas comes up if it was not open
    openDialog: (id, title) => {
      tours.askDialog(id, title);
      editor.pages.open("canvas");
    },
    // a tour that went to the trash cannot stay open: its context closes
    closeIfOpen: (id) => {
      const open = tourContext(session.get());
      if (open && open.tour === id) session.dispatch({ type: "closeContext", id: open.id }, open.id);
    },
    deleted: (ids, tokens, words) => emit("tourDeleted", { ids, tokens, words }),
    refreshList: () => void tours.list().catch((e) => editor.log(`vnoc/tours: ${String((e as Error).message ?? e)}`)),
    checkAll: async () => (await editor.dialogs.progress("Checking tours…", () => tours.checkAll())).words,
    copy: (text) => editor.copy(text),
  });

  // what a page may ask of the host (`shared/messages.ts` lists it, `relay.ts` serves it)
  const handlers = createHandlers({
    ...actions,
    tourActions,
    openAsk,
    addDoc: commands.addDocTo,
    rowClick: commands.rowClick,
    goToCode: commands.goToCodeOf,
    codeTab: commands.codeTab,
    openAt: commands.openAt,
    pickCallSite: commands.pickCallSite,
    openTour: async () => void (await saying(editor.dialogs, commands.openTour)()),
    code: commands.codeOf,
    showDoc: commands.showDoc,
    showDocLink: commands.showDocLink,
    showTours: commands.showToursOf,
    // the first read has the progress line; a read after rows are drawn (the index changed) is quiet
    structure: () => {
      const read = async () => ({ ...(await core.loadStructure()), epoch: core.epoch });
      return core.tree === undefined ? editor.dialogs.progress(null, read) : read();
    },
    core: (method, params) => core.request(method, params),
    docs,
    editStart,
    editSave: (params) => commands.editSaveOf(params),
    editDiff: commands.editDiffOf,
    copyText: (text) => editor.copy(text),
    dirtyFiles: () => editor.files.dirty(),
    drafts: (page) => drafts.drafts(page),
    draftsBy: (page) => drafts.writtenBy(page),
    draftNodes: () => drafts.nodes(),
    callTrees: () => callTrees.all(),
    loadingLanguages: () => loadingLanguages(core.languages),
    session: () => session.get(),
    retryCalls: async (key) => callTrees.retry(key),
    tours,
  });

  const attention = new Attention();
  /**
   * The files whose menus carry V-NOC's entries, and those whose drivers have call trees (Show Calls is offered only there): both come from the core, which says them once it has read its
   * drivers' handshakes, and again after a restart. No file is a V-NOC file until then.
   */
  let extensions = { extensions: [] as string[], callTreeExtensions: [] as string[] };
  const setExtensions = (languages: Parameters<typeof languageExtensions>[0]) => {
    const { all, callTree } = languageExtensions(languages);
    extensions = { extensions: all, callTreeExtensions: callTree };
    editor.setKey("vnoc.extensions", all);
    editor.setKey("vnoc.callTreeExtensions", callTree);
  };
  setExtensions([]);

  // every change of the session goes to the open pages, whole: the canvas, the docs tab and the sidebar each draw what they need of it
  session.onChange(({ next, intent }) => {
    if (ended) return; // `tours.sync()` would start its timers again
    emit("session", next);
    wantCalls(OPENS.has(intent.type));
    tours.sync(); // a tour became this window's tour context, or its context closed
  });
  // a tour's file changed, or another process moved a place: the open tour and the list are asked for again, or the place is taken
  core.onToursChanged(({ ids }) => tours.toursChanged(ids));
  core.onTourPlaceChanged(({ id, place }) => tours.placeChanged(id, place));
  // what the session points at may be gone (a focused node you deleted: you are one step back, not looking at nothing)
  core.onStructure(() => {
    session.dispatch({ type: "treeChanged" });
    wantCalls();
    tours.recheck(); // the git root is known now: is `.vnoc/` above the opened folder?
  });
  core.onStructure((structure) => {
    if (!attention.update(structure)) return;
    editor.setKey("vnoc.hasAttention", attention.hasAttention);
    editor.setKey("vnoc.hasMissing", attention.hasMissing);
  });
  // every call tree came from the old core, and its revisions mean nothing against the new one: drop them all, fetch what is open again
  core.onRestarted(() => {
    callTrees.restarted();
    tours.restarted(); // the new core does not know a window shows a tour
  });
  // the pages draw the cards of a language that loads first differently, and what is prefetched depends on it
  core.onLanguages((languages) => {
    emit("loadingLanguages", loadingLanguages(languages));
    wantCalls();
    setExtensions(languages);
  });

  /** what the menus of the pages and of Needs Attention do, by name */
  const menu = createMenu({ core, editor, session, callTrees, tours, tourActions, commands, attention, openAsk });

  /** **Show Tour**: the canvas comes up, with the tour that is open active. */
  function showTour(): void {
    const open = tourContext(session.get());
    if (open) session.dispatch({ type: "activate", id: open.id }, open.id);
    editor.pages.open("canvas");
  }

  /** A click on the tour's item at the foot (`▶ Tour 3/10`): what can be done to the open tour; **Show Tour** is what the click was before. */
  async function tourStatusClick(): Promise<void> {
    const open = tourContext(session.get());
    if (!open) return;
    const held = tours.heldTour();
    const writing = held !== null && "stops" in held && stoppable(held);
    const chosen = await tourActions.statusPick(writing);
    if (chosen === "show") showTour();
    else if (chosen === "stopWriting" && open.tour) await tours.halt(open.tour).catch((e) => editor.log(`vnoc/tourHalt: ${String((e as Error).message ?? e)}`));
    else if (chosen === "stopPlaying") session.dispatch({ type: "closeContext", id: open.id }, open.id);
  }

  return {
    menu,
    core,
    session,
    callTrees,
    drafts,
    docs,
    tours,
    handlers,
    commands,
    attention,
    tourActions,
    /** what `vnoc.extensions` and `vnoc.callTreeExtensions` hold now */
    languageContexts: () => extensions,
    onTourAnnounced: announced.on,
    openAsk,
    showTour,
    tourStatusClick,

    /** What a page says that needs no answer, as far as it means something to V-NOC. (`close` is the side's: it closes the page.) */
    note(note: Notes): void {
      switch (note.type) {
        case "intent":
          session.dispatch(note.intent, note.context);
          if (note.intent.type === "tourOpen") editor.pages.open("canvas"); // a click on a tour's row is the request to read it: the canvas comes up beside the editor
          break;
        case "rendered":
          editor.log(`webview drew ${note.visible} nodes (${note.hidden} hidden, ${note.callCards} call cards)`);
          break;
        case "cardsDrawn":
          callTrees.setDrawn(note.keys, note.onScreen); // what is on screen is probed, and the selected one is prefetched
          wantCalls();
          break;
        case "drafts":
          drafts.replace(note.page, note.drafts, note.by);
          break;
        case "error":
          editor.log(`a V-NOC page crashed while drawing: ${note.message}`);
          break;
      }
    },

    /** The canvas or the docs page was closed (not hidden): it cannot veto its own close, so the host asks after its drafts (docs/17 §7, 9.5c, §8). */
    pageClosed(page: PanelPage): void {
      void drafts.onPageClosed(page);
    },

    /** The sidebar's page is gone and cannot say its search box is empty: the canvas undims and nothing is pointed at. */
    sidebarClosed(): void {
      session.dispatch({ type: "search", query: null });
      session.dispatch({ type: "highlight", id: null });
    },

    /** The set of files with unsaved changes changed: the cards that show their code mark it (docs/17 step 9.1). */
    dirtyChanged(paths: string[]): void {
      emit("dirtyFiles", { paths });
    },

    /** Called once, when the pages can be made. */
    start(): void {
      tours.sync(); // a tour context the session was restored with
      tours.start(); // the list, so that a tour that appears later is known as new
    },

    /** The window is going: the core is told the tour is not shown any more, and after that the window says nothing. Called before `stop()`. */
    dispose(): void {
      tours.dispose(); // first: its goodbye to the core is still sent
      callTrees.dispose();
      docs.dispose();
      ended = true;
    },

    /** Stops the core. */
    stop(): Promise<void> {
      return core.stop();
    },
  };
}
