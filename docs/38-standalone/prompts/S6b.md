# The prompt for S6b

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S6b** of `docs/38-standalone/`: the code editor of the browser, for reading. S6a is accepted; its review found three small faults, which are your first commits.

**Read first:** `docs/38-standalone/04-the-shell.md` §1 and §5 (all of it: it is the design), `03-the-server.md` §3 and §5, S6 in `06-steps.md`. Then `host/{editor,docs,window}.ts`, `host/commands/{nodes,calls,code,missing}.ts`, `ide/wire.ts`, `ide/server/{project,http,notYet,watch}.ts`, `ide/server/editor/{pages,show,files}.ts`, `ide/shell/{main,frames,bridge,widths}`, `ide/scripts/build.mjs`, `webview/vite.config.ts`, `webview/src/docs/DocsApp.tsx`, `webview/src/node-card/{NodeCode,CodeEditor,monaco}`, `shared/{docsFollow,indent,tree}.ts`.

**Before you start:** `git status --short` is empty or shows only files of `docs/38-standalone/`. If it shows more, stop and say so. Do not fetch, merge or rebase, and change no version number.

**The commits**, in this order. Each one typechecks and passes the unit tests of what it touches. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line. Changed files of `docs/38-standalone/` go in first, as `docs: …`.

1. `webview: a diagram is drawn right with Reduce Motion`.
2. `ide: an icon button has no border`.
3. `ide: tours and docs are read again when events were lost`.
4. `a whole file's code, and where to look in it`: `range: null`, `showCode` and `codeDrawn` in `shared/messages.ts`, and what answers them in `host/`.
5. `webview: the code page`, in `webview/src/code/`, with its bundle.
6. `ide: the code editor beside the canvas`: its frame, the two tabs, and `show.code` and `show.file`.
7. `ide: Go to Code and Go to Call Site`: they leave `notYet.ts`.
8. `ide: Open in …`.
9. `ide: the code editor in a real browser`: `test/e2e/`.

**The three faults**
- **The empty diagram you found.** The cause is `webview/src/style.css`, under `prefers-reduced-motion`: `transition-duration: 0.01ms !important` on everything. The browser test has Reduce Motion on, and Mermaid then measures its boxes in the middle of a transition and puts them about 1260 px apart. With `0s` it was right each time: first, in both themes, and after a reload. VS Code has the same CSS, so it is wrong there too for who has Reduce Motion on. Leave `animation-duration` as it is: the kit waits for `animationend`. `lib/motion.test.ts` holds the old text. The browser test gets a check of the diagram's size.
- **The border.** `button` in `shell.css` got a border with the themes, and the icon buttons beside the project's name and in Needs Attention now show it. They have none, in both themes.
- **Lost events.** After them, and at the first start, the structure is read again, but not the tours and not the docs that are shown. A test with a pretend watcher.

**The code page**
- What it shows is the last of two things: the selection when it *changes*, or a `showCode`. One click in the tree gives both, and the second changes nothing. `docsNode` in `shared/docsFollow.ts` already knows what a selected call card stands for; use it. A folder, or a call of code outside the project, leaves what is there.
- `showCode` has a file and a range. It is the node that begins exactly there, else the innermost one that holds it (compare the characters too: TypeScript has a class and its method on one line), else the whole file. A range that is not empty is selected, and in the middle. It does not change the selection.
- A crumb shows its node and selects it. Only the file, the classes and the functions are crumbs; the folders are text before them, and are cut first when there is no room.
- The text is a card's: the same `code`, `dedent` and line numbers. One Monaco model for each node, with its view state. Keep the last 20. New text from the disk goes in as an edit of the part that differs, also in a read-only editor, so that the cursor, the scroll and the folds stay.
- An answer that comes after the next click is thrown away. The code before stays until the new one is there: no flash of an empty page.
- A node that is gone: one sentence, with a button that shows the file. A file that is gone, is not text, or has more than 5 MB: one sentence. Nothing is ever blank.
- **Keys, read-only for now:** find, fold, the matching bracket, the same word marked, and our go-to-line. Take the parts of Monaco one by one from `editor/contrib/`, not `editor.all`. Of `languages/definitions/` only `conf`; for Bend write one (look at its grammar in `lib/highlighter.ts` and at `drivers/bend`). `⌃G` is a small box: a line of the file in the node goes there, a line outside it shows the file at that line, no such line says so. The keys work when the keyboard is anywhere in the page, and a click into the code is enough for that.
- It looks like VS Code's editor: 13 px, its font, the current line, indent guides. No minimap. The browser's own right-click menu stays, for Copy.
- Do not build a second `CodeEditor`: what both need (the theme, the line numbers, the languages) is one function that both use. A card must not change.
- Its bundle is `assets/code.js` and `code.css`, in an output folder of its own that `.gitignore` has. `ide/scripts/build.mjs` copies it beside the other pages. Show that the VSIX has no file of it and that `index.js` has not grown.
- `codeDrawn` says what is shown: the node, the file, the first line, the line of the cursor. The browser test and *Open in …* read it.

**The shell**
- `Frame` gets `code`; `Page` stays as it is (S7 changes it, with the drafts). `BrowserPages` treats it as the docs page: made when first asked for, told when it listens, there again after a reload of the tab with what it showed.
- Docs and code are two tabs in one place, with one width. Both pages stay loaded; the one behind keeps its scroll. Look at Firefox's rule that a hidden frame has no computed style, and choose the way to hide it with that in mind.
- *Go to Code* brings the code to the front and gives it the keyboard; *Show Docs* brings the docs. A click in the tree brings neither to the front and takes no keyboard. The list of *Go to Call Site…* keeps the keyboard while it is moved through.
- A doc's link to a file, and *Open in Editor* of a doc, show the file in the code editor.
- A folder still gets its message.

**Open in …**
- `ide/server/openIn.ts`: one table, and for each editor how it is found and what it is given (the folder, the file, the line). Find out each one's arguments from its own documentation, and say in the report which ones you ran. On this Mac: VS Code and Cursor.
- `spawn` with a list of arguments, `shell: false`, always. On Windows never a `.cmd` or `.bat`: the `.exe`, or the editor is not offered. Without `ELECTRON_RUN_AS_NODE` and `VSCODE_*` in its environment. It lives on when the server stops, and holds no handle of ours.
- The message from the shell has the editor's short name and nothing else. An unknown name is refused. The file is the last `codeDrawn` of that project's page, through the same `realpath` check as a read. A page that posts the message itself starts nothing; a test does that.
- It finds the editors when the code editor is first opened, not at the start, and looks again when one cannot be started. The one used last is in `settings.json`, whose other keys stay.
- The tests use a pretend program that writes down its arguments: a path with a space, quotes, `$()`, `;`, `&`, and on Windows `%PATH%`. **Running the real VS Code or Cursor opens a window on my screen: ask me before, once.**

**Do not** build S7: no typing, no undo, no save, no replace, no tabs for nodes, no drafts. Nothing in `extension/src` changes, but for a type that `shared/messages.ts` asks for.

**In the browser, with a picture of each** where there is something to see:
- a function, a method, a class, a file, in Python, TypeScript and Rust, from the tree, a card, a call card, a search, and a tour's stop: only its code, with the file's line numbers;
- the crumbs; a folder clicked; a call with one site and with several, moved through with the arrows and then dismissed;
- a function that is open changed on disk above it, in it, and deleted; renamed. The cursor and the scroll before and after;
- find, fold, brackets, the same word, go to line: inside, outside, no such line;
- Docs and code together, each in front; the tab loaded again; the server stopped and started;
- both themes, with the find box and the go-to-line box open. Reduce Motion on and off for the diagram;
- clicks on 20 functions quickly: the last one is what is shown.

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `shared`, `webview`, `extension`, `host`, `ide`; `pnpm -r build`; `cargo build -p vnoc` and `node ide/scripts/programs.mjs`; the browser test, twice, one after the other; the window suite once, under `caffeinate` (`env -u ELECTRON_RUN_AS_NODE caffeinate -dims pnpm --filter vnoc test`), because `host/` and `webview/` changed. Tell me before it opens windows. No Rust file changes, so no Rust test. The four drivers are in `drivers/*/target/debug` already: do not build one. The disk is small: no release build, and delete nothing of mine. Never look for processes by the name `vnoc`: my editor runs some.

**Do not push.** Leave no server, core, watcher or browser running.

**Report:** the commits with `git show --stat`; the test numbers; the pictures, by path, after you looked at each one yourself; the sizes of `code.js`, `index.js` and the VSIX, before and after; how long a click takes to show its code, the first time and after that; what only Windows, Linux or Firefox can show; anything the plan has wrong or does not say.
