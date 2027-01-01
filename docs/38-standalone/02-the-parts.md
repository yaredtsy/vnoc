# 38.02 How the code is cut

## The picture

```
                    webview/     the pages: sidebar, canvas, docs
                       │         they post messages; they do not know who answers
                       │  shared/messages.ts
                       ▼
                     host/       one window of V-NOC: session, call trees, tours, drafts, commands
                       │         it does not know what it runs in
          ┌────────────┴─────────────┐
          │ host/editor.ts           │ host/core.ts (CoreLink)
          ▼                          ▼
   extension/   VS Code        vnoc   the Rust core, one process for each project
   ide/         a browser
```

## Four rules

1. **`host/` imports no `vscode`, no `ws`, no DOM.** What it needs from outside is in `host/editor.ts`. A test reads every import and fails on a wrong one.
2. **`extension/` and `ide/` do not import each other.** What both need goes into `host/` or `shared/`. The same test checks it.
3. **A decision is in `host/` or in the core. A side only does what it is told:** it shows a message, writes a file, opens a page. A side with an
   `if` about V-NOC's rules has a bug.
4. **The pages do not ask where they run.** No `if (standalone)` in `webview/`. When a page must differ, the host tells it what is there.

So, how is a thing added or changed?

| Change | Where | Sides to touch |
|---|---|---|
| a new button that asks the core something | `shared/messages.ts`, `host/relay.ts`, the page | none |
| a new menu entry | `extension/package.json`, `host/menu.ts` | none |
| a new page (Tasks) | the page in `webview/`, its name in `host/editor.ts` | one entry in each |
| a new kind of dialog | `host/editor.ts` | one function in each. TypeScript names both places until it is done |

## The folders

```
host/                          package @vnoc/host, private
  editor.ts                    the interfaces (below). Types only
  window.ts                    createWindow({ editor, link, actions, trail }): wires the pieces. `actions`: what the side still answers itself. Smaller with each step
  core.ts                      the running core and its last structure, over a CoreLink
  session.ts  callTree.ts  draftCopy.ts  docs.ts  dirtyFiles.ts
  signal.ts                    an event with listeners, as VS Code's EventEmitter delivers it
  ending.ts                    after `dispose()` a window says nothing: the side and the core are reached through this
  watchRules.ts                which files that changed the core is told of
  relay.ts  tours.ts  tourActions.ts  saveDraft.ts  askAgain.ts  trustNotice.ts  addDocBox.ts
  commands/                    one file for each group, as the menus are grouped
    nodes.ts  calls.ts  code.ts  edit.ts  docs.ts  tours.ts  missing.ts
    inFolder.ts                a path that a page sends stays inside the opened folder
  menu.ts                      the table of the menus: a command's name → function (04 §3)
  attention.ts                 the rows of Needs Attention, as data
  boundary.test.ts             rules 1 and 2
  pretend.ts                   for the tests: a window in a pretend editor, over a pretend core

ide/                           package @vnoc/ide, private. What is published is made by scripts/npm.mjs
  wire.ts                      every message between the server and the shell, declared once
  launcher/                    the `vnoc` that npm installs
    vnoc.ts                    `ui` → ours; anything else → the Rust program
    programs.ts                finds the package with the programs for this system
    ui.ts                      start, attach, status, stop
    browser.ts                 opens the browser
  server/
    main.ts                    the process: starts, stops, says where it is
    home.ts                    ~/.config/vnoc: projects.json, server.json, settings.json, windows/
    guard.ts                   who may connect. Every request passes here first
    http.ts                    the pages and their files
    socket.ts                  one tab: messages in, messages out, taking over
    projects.ts                the list, and which are open
    project.ts                 one open project: a core, a watcher, a window
    coreLink.ts                starts `vnoc --stdio`, restarts it
    watch.ts                   files that changed → the core
    notYet.ts                  what a page can ask for and the browser cannot do yet. Gone after S10
    editor/                    host/editor.ts, for a browser: files.ts dialogs.ts show.ts store.ts pages.ts
  shell/                       the page around the pages (React)
    main.tsx  frames.ts  menu.tsx  dialogs.tsx  attention.tsx  projects.tsx  theme.css
    bridge.ts                  the script inside each frame: acquireVsCodeApi, right-click, the window's keys, theme
  test/                        server tests (node --test) and e2e/ (Playwright)

extension/src/
  extension.ts                 activate(): makes the VS Code side, calls createWindow, registers. And the suite's test API, as now
  editor/                      host/editor.ts, for VS Code: files.ts dialogs.ts show.ts store.ts pages.ts (today: surfaces.ts)
  coreLink.ts                  LanguageClient
  watch.ts  arguments.ts       the file watcher; a Uri or a cursor → a node
  attentionView.ts  cliSetup.ts  help.ts  report.ts     only VS Code has them
```

`shared/` stays what it is: types and rules that both the pages and the host use. `host/` is what only the host side uses.

## The interfaces

A step writes only the members it uses: S2 those marked S2, S3a those marked S3a, S5 the rest. When the code needs another shape, the step changes this block in the same commit.

```ts
/** What a window of V-NOC needs from the program it runs in. */
export interface Editor {
  /** the opened folder, absolute. undefined: VS Code with no folder open */
  folder: string | undefined;                                                    // S2
  store: Store;                                                                  // S2
  files: Files;
  dialogs: Dialogs;
  show: Show;
  pages: Pages;
  /** a key that the menus' `when` reads (`vnoc.hasMissing`) */
  setKey(key: string, value: unknown): void;                                     // S2
  log(line: string): void;                                                       // S2
  /** where a click in the tree shows the node: the setting `vnoc.sidebar.click` */
  treeClick(): "auto" | "code" | "canvas";                                       // S3a
  copy(text: string): Promise<void>;                                             // S2
  /** the tour's item at the foot (`▶ Tour 3/10`); null hides it */
  tourStatus(text: string | null): void;                                         // S2
  /** the core refused a call tree because the folder is not trusted. Each side has its own way to trust one */
  untrusted(message: string): void;                                              // S2
  /** the core does not run and will not come back by itself. `restart` is there when it can be tried */
  coreStopped(reason: string, restart?: () => Promise<void>): void;              // S2
}

/** What is remembered for this project: the session, the drafts. `undefined` removes the key. */
export interface Store { get<T>(key: string): T | undefined; set(key: string, value: unknown): void }   // S2

export interface Files {
  /** the text as the person sees it: with the unsaved typing, where there is an editor */
  text(path: string): Promise<string>;                                           // S2
  /** the files with unsaved changes. Always [] where there is no editor */
  dirty(): string[];                                                             // S2
  open(path: string): Promise<Doc>;                                              // S3a
  exists(path: string): Promise<boolean>;                                        // S3a
  kind(path: string): Promise<"file" | "folder" | undefined>;                    // S5a
  /** all of them, or none. Nothing is written over */
  move(moves: { from: string; to: string }[]): Promise<void>;                    // S5a
}

export interface Doc {                                                           // S3a, but `replace`
  /** `file://…` of the path that was asked for, not of what a link leads to: the core compares it */
  readonly uri: string;                                                          // S5a
  /** fits in 31 bits: the core reads it as an i32 */
  readonly version: number;
  readonly dirty: boolean;
  readonly eol: "\n" | "\r\n";
  text(range?: Range): string;
  /** one line, without its end. A line past the last is the last */
  line(n: number): string;
  /** false: the text is not what was read, and nothing was written */
  replace(range: Range, text: string): Promise<boolean>;
  save(): Promise<boolean>;
}

export interface Dialogs {
  say(level: "info" | "warn" | "error", text: string, buttons?: string[]): Promise<string | undefined>;   // S2
  /** title null: the thin line above the tree */
  progress<T>(title: string | null, run: () => Promise<T>): Promise<T>;          // S2
  /** stops everything until it is answered: the button, or undefined for Cancel, which each side adds. `warn`: it is shown as a warning */
  confirm(text: string, buttons: string[], detail?: string, warn?: boolean): Promise<string | undefined>;  // S5a
  pick<T extends PickItem>(items: T[], options: PickOptions<T>): Promise<T | undefined>;                 // S5a
  input(options: InputOptions): Promise<{ value: string; choice: number } | undefined>;                  // S5a
}

/** `heading`: a line between the items, which cannot be picked. `icon`: a codicon's name */
export interface PickItem { label: string; description?: string; detail?: string; icon?: string; heading?: boolean; picked?: boolean }
export interface PickOptions<T> {
  title: string;
  placeholder?: string;
  /** what the typed text is looked for in, beside the label */
  match?: ("description" | "detail")[];
  /** the row the person is on, before it is picked */
  onActive?(item: T): void;
}
export interface InputOptions {
  value: string;
  /** what the box says for this text. `problem`: it cannot be accepted; shown once the text was changed or Enter was pressed, not when the box opens. `button`: pressed, `choice` is one more. Asked at the start and after each change */
  words(value: string, choice: number): { title: string; prompt: string; problem?: string; button?: { icon: string; tooltip: string } };
}

export interface Show {
  /** a file, to read or edit. `beside`: next to the canvas */
  file(path: string, how?: { beside?: boolean }): Promise<void>;                 // S2
  url(url: string): Promise<void>;                                               // S2
  /** code, with `range` selected. `glance`: a click in the tree, which takes neither the keyboard nor a tab for good. `follow`: only where code is in view beside the canvas already. `keepFocus`: the keyboard stays where it is. `here`: where the person is, over a canvas too (a Problem's click, S5a). Without `glance`, `follow` and `here` it opens beside a canvas that is in front */
  code(path: string, range: Range | null, how?: { glance?: boolean; follow?: boolean; keepFocus?: boolean; here?: boolean }): Promise<void>;   // S3a, `here` S5a
  /** a folder, where the side shows folders */
  folder(path: string): Promise<void>;                                           // S3a
  /** two texts beside each other */
  diff(left: { title: string; text: string }, path: string): Promise<void>;
  /** a doc that was just made, to write in: an editor at that line, or the docs page */
  newDoc(node: string, file: string, line: number): Promise<void>;               // S5a
  /** the file against the last commit */
  changes(path: string): Promise<void>;
}

export interface Pages {
  /** to every open page */
  emit<E extends keyof Events>(name: E, data: Events[E]): void;                  // S2
  open(page: Page, how?: { keepFocus?: boolean; beside?: boolean }): void;       // S2, `how` S3a, `beside` S5a
  /** the docs page, pinned to a node, with one doc of it chosen */
  openDocs(node: string, doc?: string): void;                                    // S3a
  /** the sidebar comes up. Resolves when its page has drawn, so that an event sent then is heard */
  openSidebar(): Promise<void>;                                                  // S3a
  /** V-NOC's side bar comes up, as a click on its icon does: nothing waits for it */
  showSidebar(): Promise<void>;                                                  // S5a
  /** open, or a tab of it waits to be shown */
  isOpen(page: Page): boolean;                                                   // S2
  /** its page runs. A tab that waits to be shown does not */
  isRunning(page: Page): boolean;                                                // S3a
  isVisible(page: Page): boolean;                                                // S2
}

/** What the core says by itself. */
export type CoreNotifications = TourCoreNotifications & { "vnoc/indexChanged": { revision: number } };   // S2

/** The line to the core. VS Code's is a LanguageClient, the server's a vscode-jsonrpc connection. `host/core.ts` holds what came over it. */
export interface CoreLink {                                                      // S2
  /** called once, after every `on`. Rejects when the core cannot start */
  start(): Promise<void>;
  /** waits for the start. Aborting `signal` cancels the work in the core too */
  request<T>(method: string, params?: object, signal?: AbortSignal): Promise<T>;
  notify(method: string, params?: object): Promise<void>;
  on<M extends keyof CoreNotifications>(method: M, run: (params: CoreNotifications[M]) => void): void;
  /** each time the core runs, the first time too */
  onRunning(run: () => void): void;
  /** it stopped, and the link will not start it again by itself */
  onStopped(run: (reason: string) => void): void;
  /** the core's version while it runs */
  version(): string | undefined;
  /** whether there is anything to restart: not when the programs were not found. `restart` of `coreStopped` is there only then */
  canRestart(): boolean;
  restart(): Promise<void>;
  stop(): Promise<void>;
}
```

**A rule of `Doc` that must not be lost.** Save reads the version and the text, then writes, with no `await` between (`commands.ts`, `editSaveOf`).
The function is `host/commands/edit.ts`, for both sides. In VS Code `replace` is `applyEdit`. On disk, `replace` reads the file again, compares,
and writes, all with the synchronous calls, and answers `false` when the text is not what was read.

**A file on disk is written as `write_atomic` of the core does it:** a temporary file beside it, then a rename over it. So a full disk or a crash leaves the old file whole. A link stays a link, and the
permissions stay. Nothing but the node's own lines changes: not a line ending, not a byte order mark, not the last line's end. A file that is not UTF-8 can be read and not edited, because what could not be
read would be written back wrong.

- From the second read to the rename nothing waits, and the bytes are compared once more right before the rename. What another program writes in the instant between those two is lost: no system lets us
  close that gap, and VS Code has a wider one.
- A file with a second hard link, or one that belongs to another user, is written in place, because a rename would cut it loose. Its old bytes lie beside it (`.vnoc-tmp`) until it is done; a server killed in that
  moment leaves them there.
- A rename does not keep what the system hangs on a file beside its mode: Finder tags, ACLs.

## What each file of `extension/src/` becomes

| Today | Becomes | Step |
|---|---|---|
| `relay` `tours` `tourActions` `saveDraft` `askAgain` `trustNotice` `dirtyFiles` `addDocBox` (no `vscode` in them now) | `host/`, moved as they are, with their tests | S1 |
| `session` `callTree` `draftCopy` `docs` | `host/`, over `Store`, `Files`, `Show`, an `AbortSignal` and a small emitter | S2 |
| `core` | `host/core.ts` (what is held), `extension/src/coreLink.ts` (the client), `extension/src/watch.ts` (the watcher) | S2 |
| `extension` | the wiring goes to `host/window.ts`. `activate()` and the test API stay | S2 |
| `commands` | the functions go to `host/commands/`: what a page asks for in S3a, the menus in S5a, Save in S7. Reading a `Uri` and the cursor stays, in `extension/src/arguments.ts` | S3a, S5a, S7 |
| `addDoc` `relink` `trash` `writeId` | `host/commands/`, over `Dialogs` and `Files`. *Empty Trash* stays: it needs the system's trash | S5a |
| `attentionView` | the rows go to `host/attention.ts`; the tree view stays | S5a |
| `surfaces` `sidebarSlot` `sidebarView` `dirtyWatch` `draftDocs` `files` `progress` | `extension/src/editor/`, as VS Code's side | when `tasks-plan` is on `main` |
| `cliInstall` `cliSetup` `agentsJson` `help` `report` `links` | stay | |

**The window suite is the safety net.** The extension must behave the same after S1, S2, S3a and S5a, and the suite's test API keeps its names. A step
that has to change a window test (other than an import) stops and says why.
