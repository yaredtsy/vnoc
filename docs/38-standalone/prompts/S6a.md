# The prompt for S6a

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S6a** of `docs/38-standalone/`: the browser follows the files on disk, has a light and a dark theme, and shows its log. S5b is accepted.

**Read first:** `docs/38-standalone/03-the-server.md` §5 and §6, `04-the-shell.md` §2 and §4, S6 in `06-steps.md`. Then `host/{watchRules,window,core,docs}.ts`, `extension/src/watch.ts`, `ide/server/{main,project,projects,http,home,notYet}.ts`, `ide/shell/{main,bridge,frames,notice}`, `webview/src/tokens.css`, `webview/src/docs/HtmlDoc.tsx`, `webview/src/node-card/monaco.ts`.

**Before you start:** `git status --short` is empty or shows only files of `docs/38-standalone/`. If it shows more, stop and say so. Do not fetch, merge or rebase, and change no version number.

**The commits**, in this order. Each one typechecks and passes the unit tests of what it touches. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line. Changed files of `docs/38-standalone/` go in first, as `docs: …`.

1. `webview: a renamed tour has its new title in both lists`: in `ToursSection.tsx` the signature that asks for the second list again leaves the title out. With a test.
2. `host: which files are watched, as a function`: a path and the extensions → whether it counts. Beside `watchGlob`, which VS Code keeps; a test gives both the same paths and wants the same answers.
3. `ide: it follows the files`: `ide/server/watch.ts`, with `@parcel/watcher`.
4. `ide: the log`.
5. `tools: the colours of VS Code`: `tools/theme/read.mjs`, and the `ide/shell/theme.css` it writes.
6. `ide: a light and a dark theme`.
7. `ide: the files and the colours in a real browser`: `test/e2e/`.

**The watcher**
- `@parcel/watcher` is the one new package, at an exact version, in `ide/` only. Its install script does nothing for us: do not allow it in pnpm. The build leaves it outside the bundle. Look at its licence, and at what `node_modules` gets on this Mac.
- It starts when the core has said its languages, and again when the folders to skip or the extensions changed: the new one first, then the old one ends. After the first start the core is told once. Find out what that costs when nothing changed, and say it.
- What to ignore is 03 §5's list. The tags are looked for when the watcher starts, in the project's folder and one level below.
- What it sees goes through `watchRules`: a file that counts to `file`, anything made or deleted to `folder`. `touched` is `docs.changed`.
- When it says that events were lost, the structure is read again, as *Refresh Structure* does. When it cannot start, the project works without it: one message, once for a project. For `ENOSPC` on Linux it has the command that raises the limit.
- It ends with the project, and before its core. *Try Again* makes a new one. After a stop nothing is left that keeps Node alive.
- The server itself writes files (an ID line, a move in `.vnoc/`), and is then told of them by the watcher. Check that this asks for nothing twice that the person can see: no flicker, no message.
- A test uses real folders and waits for what it wants to see, never for a time. It also runs on Windows and Linux.

**The log**
- Each project keeps its own last 200 lines in memory. A page's *Show Log* shows only those: a line of another project is never in it. No key, token or ticket is in any line; look at what is logged today.
- A dialog with the lines as text, at the end of them, with *Copy* and *Close*. The notice of a core that stopped gets *Show Log* beside *Try Again*.

**The colours**
- `read.mjs` opens VS Code, so **tell me before you run it**, and again before a second time. It uses the VS Code that the window suite has downloaded, with its own empty profile, and closes it. It reads the names in `webview/src` and `ide/shell` by itself. The file says which VS Code it came from.
- A name that VS Code leaves empty in a theme (`contrastBorder`) is written down as empty, in a list in the file, so the test knows it from a forgotten one. Fonts stay `http.ts`'s.
- The values are on `<html>`, the class is on `<body>`. Nothing is drawn in the wrong colours first, in the shell or in a frame: the right ones are there before the first paint, for all three choices.
- The change is live in the shell, every frame, the code of a card, the canvas, and an HTML doc, and in every open project: no page is loaded again. The list at `/` has the theme too, when it is loaded.
- Only the shell can change the theme. What a page or a doc posts cannot, and a frame believes only its parent.
- A wrong value in `settings.json` is *Same as the Computer*. Its other keys stay.
- The shell's own colours come from the same names: look for any that `shell.css` writes itself.

**Do not** build S6b or later: no code editor, no *Open in …*. Of `webview/` only commit 1, and a colour that is wrong in the light theme, which goes in a commit of its own, because VS Code draws it too.

**In the browser, with a picture of each** where there is something to see:
- a function renamed on disk, a file made, a folder moved, a folder deleted: the tree follows with no click;
- a doc changed on disk, a note and a page, while it is shown;
- a tour written with `vnoc tour start`, `vnoc tour add` and `vnoc tour finish` in a terminal: it is in TOURS, grows, and plays to its end, and nothing was clicked for it. This is the one that did not work in S5b;
- `git checkout` of a branch with many other files;
- each page, the menu, a question, a list, a message, Needs Attention and the log, in both themes. A check reads the computed colours: none of the other theme is left;
- the theme changed by the button, and by the computer (Playwright can play that).

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `shared`, `webview`, `extension`, `host`, `ide`; `pnpm -r build`; `cargo build -p vnoc` and `node ide/scripts/programs.mjs`; the browser test, twice, one after the other; the window suite once, under `caffeinate` (`env -u ELECTRON_RUN_AS_NODE caffeinate -dims pnpm --filter vnoc test`), because `host/` and `webview/` changed. Tell me before it opens windows. No Rust
file changes, so no Rust test. The four drivers are in `drivers/*/target/debug` already: do not build one. The disk is small: no release build, and delete nothing of mine. Never look for processes by the name `vnoc`: my editor runs some.

**Do not push.** Leave no server, core, watcher or browser running.

**Report:** the commits with `git show --stat`; the test numbers; the pictures, by path, after you looked at each one yourself; how long a rename on disk takes to be on the page; what the first `filesChanged` costs; what only Windows or Linux can show; anything the plan has wrong or does not say.
