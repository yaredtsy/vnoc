# The prompt for S3b

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S3b** of `docs/38-standalone/`: V-NOC's pages in a browser, over a Node server, for one project. New package `ide/`.

**Read first:** `docs/38-standalone/` whole: `README`, `01`, `02`, `03`, `04` §1 to §4, `06`. Then `host/{window,editor,core,ending,pretend}.ts`, `extension/src/{coreLink,surfaces}.ts`, the part of `extension/src/extension.ts` that makes `editor`,
`webview/src/host.ts`, `webview/vite.config.ts`, `shared/binaryChoice.ts`, `host/boundary.test.ts`, and in `06-steps.md` what S4 to S7 will do, so that you do not do it.

**Before you start:** `git status --short` shows only files of `docs/38-standalone/`. If it shows more, stop and say so.

**The commits**, in this order. Each one typechecks and passes the unit tests of what it touches. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line.

0. `docs: the prompt of S3b (38)`: the changed files of `docs/38-standalone/`, as they are.
1. `ide: the package, and the vnoc command`: `ide/package.json` (`@vnoc/ide`, private, `type: module`), its two `tsconfig`s (Node, and the DOM for `shell/`; both with `erasableSyntaxOnly`), the workspace entry, `scripts/build.mjs` (esbuild for all three
   bundles: launcher and server, shell, bridge; it copies the pages from `extension/media/webview` to `ide/dist/pages`). `launcher/vnoc.ts`: `ui [folder] [--no-open]` is ours, everything else goes to the Rust program with its arguments, streams, exit code
   and signals unchanged. `launcher/programs.ts`: the folder in `VNOC_PROGRAMS`, else a sentence that says so. `scripts/programs.mjs` fills `ide/.programs/` (git-ignored) from `target/debug` and `drivers/*/target/debug`: links, copies on Windows.
2. `ide: the line to the core`: `server/coreLink.ts`, a `CoreLink` over `vscode-jsonrpc`. `initialize` with what `coreLink.ts` of the extension sends, `trusted: false`. A core that dies is started again, at most 4 times in 3 minutes, then `onStopped`. `stop` is
   `shutdown` and `exit`, and a kill when it has not ended after 2 s. No parameters is no `params` member. A test drives it with a small pretend core, a Node script: a request, a cancel, a death, the fifth death, a core that does not end.
3. `ide: the server and its guard`: `server/{main,guard,http,socket}.ts`, `wire.ts` with the messages of 03 §6 that this step uses. Node's `http` and the package `ws`, no framework. 127.0.0.1 only. The port is 4870, or a free one when that is taken.
   `guard.ts` sees every request and every upgrade first: `Host`, and `Origin` on an upgrade, as in 03 §3. A test for each refusal, and one for `/assets/../`.
4. `ide: a window of V-NOC in the server`: `server/project.ts` and `server/editor/*`: `createWindow` over this side. Below.
5. `ide: the shell and the bridge`: `shell/{main.tsx,frames.ts,bridge.ts}` and its CSS. Below.
6. `ide: the pages in a real browser, as a test`: `test/e2e/`, below. `ci.yml`: the unit tests of `ide` on the three systems; the browser test on Ubuntu, after `pnpm -r build`, with its pictures kept as an artifact. `CONTRIBUTING.md`: `ide/`, how to run it, its tests.

**The server's side of the window** (`server/editor/`)
- `store.ts`: in memory. `files.ts`: from the disk. A `Doc`'s `version` is a number made from its text, so the same text has the same version; `dirty` is false. Every path is resolved with `realpath` and must stay inside the project, so a link in the project that points
  outside is refused. With a test.
- `pages.ts`: a page listens from its first message on. Events for a page of the open tab that does not listen yet are kept and then sent in order. `isRunning`: it listens. `isVisible`: it listens, its frame is shown, and the browser's tab is in front (the shell says
  so). `openSidebar` waits for `sidebarRendered`, at most 5 s. The tab goes away: `sidebarClosed()`, and the window stays, so a reload is where it was.
- `show.ts`: `url` and `copy` are messages to the shell, which opens an `http(s)` address in a new tab with `noopener`. `code`, `file`, `folder` do nothing yet but a line in the log (S6).
- `dialogs.ts`: `say` writes a line in the log and answers `undefined`, `progress` runs what it is given (S5). `treeClick` is `"auto"`.
- `notYet.ts`: the `actions` of `createWindow`. Each fails with "This is not in the browser yet." `stageTicket` is 0.
- A second tab gets the project, and the first one's line is closed with a reason; the first shell says "This project is open in another tab." (*Use Here* is S4.)

**The shell**
- `/p/<id>/` is the shell; `id` is as in 03 §1. Its frames are `/p/<id>/frame/<page>`, with the HTML of `surfaces.ts` (the same policy, a nonce from `crypto`, `data-mode`, `data-folder`, `data-hover-delay`, `data-node`, `data-doc`) and the bridge's script before the page's.
- The policy of the shell: `default-src 'none'`, scripts by nonce, styles and images from us, `connect-src 'self'`, `frame-src 'self'`, `frame-ancestors 'none'`. A page's frame has `frame-ancestors 'self'`.
- The shell takes a message only when `event.source` is the window of one of its frames, and posts to a frame with our own origin as the target. `bridge.ts` takes nothing from a frame inside its page.
- Sidebar left, canvas in the middle, docs on the right when it is opened, with a button that closes it. Fixed widths. Dark only: `vscode-dark` on `<body>` (04 §4 is S6). No menu, no message box, no foot: S5.
- The line breaks: the shell says so, tries again after 0.5, 1, 2 and then every 5 s, and loads its frames again when it is back.
- **The pages of `webview/` do not change.** If one must, stop and say why.

**The test in a browser** uses `playwright-core` with the installed Chrome (`channel: "chrome"`), headless, on a copy of the fixture that the window suite uses, with a note, an HTML doc with a script, and a tour of three stops, made with the command line (`vnoc` in `VNOC_PROGRAMS`).
It starts `node ide/dist/vnoc.js ui <copy> --no-open`, opens the address that was printed, and does each with a picture: the tree and the canvas are drawn; a search, and Enter shows its node; a function's calls open; a card shows its code in colour; a note is read; the HTML doc is
read, and its script ran; the tour is played from its cover to its end; a reload is where it was; Ctrl+C ends the server and its core, and no process is left. It fails on any error in the browser's console. It waits for things, never for a time.

**Do not** touch `host/` or `extension/` but for the workspace and what is named above. If `host/` is missing something, add the smallest thing there and say so. Do not write to the person's home folder, and nothing into the project.
New packages only: `ws`, `vscode-jsonrpc` (8.2.0, in the lockfile already), `react` and `react-dom` in `webview`'s versions, `esbuild` in `extension`'s, `playwright-core`, and their types.

**Tests, once, after the last commit:**
- `pnpm typecheck`, and the unit tests of `shared`, `host`, `webview`, `extension` and `ide`, with the numbers (they were 439, 188, 981, 203);
- `pnpm -r build`, then the browser test, twice, one after the other;
- the window suite only if a file of `host/`, `extension/src/` or `shared/` changed: `env -u ELECTRON_RUN_AS_NODE pnpm --filter vnoc test` (216 + 2).
The core and the drivers are built and no Rust changed: do not run cargo.

**Do not push.** Leave no server, core or browser running.

**Report:** the commits with `git show --stat`; the test numbers; **the pictures, by path; look at each one yourself first and say what is wrong in it**; the exact command to try it on another project; the size of `ide/dist`; the time from the command to the drawn canvas; what the pages ask for that
`notYet.ts` refuses; what looks or behaves differently from VS Code; anything the plan has wrong or does not say.
