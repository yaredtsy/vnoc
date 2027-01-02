# The prompt for S7b

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S7b** of `docs/38-standalone/`: typing in the code editor of the browser. S7a is accepted: its saving code was read line by line and tried, and is right. Build on it, and do not make a second way to save.

**This step can lose a person's work too.** When a rule here and the code do not agree, stop and ask.

**Read first:** `docs/38-standalone/04-the-shell.md` §5, whole: it is the design, and this prompt does not repeat it. S7 in `06-steps.md`; "A rule of `Doc`" to "What each file" in `02-the-parts.md`; `docs/17-edit-in-canvas.md` §4 to §8. Then `webview/src/code/`, all of it; `webview/src/state/{edit,drafts,draftRules,draftFeed,showDraft,written,page,view}.ts`; `webview/src/node-card/{NodeCode,CodeEditor,DraftLines,monaco}`; `webview/src/canvas/layout.ts`; `shared/{drafts,indent,messages}.ts`; `host/commands/{code,edit}.ts`, `host/{draftCopy,window,relay}.ts`; `ide/server/{project,editor/pages}.ts`, `ide/shell/{main,frames,bridge}`; `ide/test/e2e/edit.test.ts` and the test of the code editor beside it.

**Before you start:** `git status --short` is empty or shows only files of `docs/38-standalone/`. If it shows more, stop and say so. Do not fetch, merge or rebase, and change no version number.

**The commits**, in this order. Each one typechecks and passes the unit tests of what it touches; run them before you commit (in S7a one commit failed alone). Stage files by path, never `git add .`. End each message with your own Co-Authored-By line. Changed files of `docs/38-standalone/` go in first, as `docs: …`.

1. `canvas: a card has room for the line above its code`.
2. `host: a comment at the end belongs to the function`.
3. `one draft for the same lines, across the pages`.
4. `host: a save says what it wrote`.
5. `host: a whole file is saved`.
6. `webview: the code editor takes typing`.
7. `webview: tabs in the code editor`.
8. `webview: the keys of VS Code`.
9. `ide: the code editor comes back with its drafts`.
10. `ide: typing in a real browser`: `test/e2e/type.test.ts`.

**1. The line.** `12-conflict.png` and `27-the-server-is-away.png` of S7a: the line says "Changed in…" and covers the code. The card grows by what the line needs, in the layout too, and the whole sentence can be read; the buttons go under it when they do not fit beside it. The canvas must not jump when a line comes or goes: the cards below move once. In VS Code the same.

**2. Comments at the end.** I saw it: `return a` edited to `return a  # note` and saved. The file is right and the card shows `return a`. The same with comment lines below. 04 §5 has the rule. One function in `host/`, pure, with a table test: behind the last statement; lines below it, with empty lines between; a comment at the column of the `def` is not its own; the last method of a class, and the class; tabs; `\r\n`; the end of the file; a `#` inside a string that is not a comment. Find out what the Bend driver does and whether Rust and TypeScript have a case of it. `codeOf` answers the range it really read, the page keeps that as its baseline, and a save puts the range that `locate` answers through the same function. The core does not change.

**3. One draft for the same lines.**
- `Page` and `PAGES` get `code`. Look at each place that means "the other page" (`busyWith`, `sourceOf`, the words, `readCopy`): docs stay a matter of the canvas and the docs page. A copy that an older version saved is still read.
- The host sends an event when the nodes that have a draft change: for each page, which. A page that starts asks for it. The first key of a draft is told at once, as today.
- What is inside or around what comes from the tree, not from the text of the ids: a method in Rust and one in Python are written in two ways. One pure function in `shared/`, with a table test.
- A card says *Being edited in the code editor*, the editor *Being edited in a card*, each with the name when it is another node (*`orders.py` is being edited in the code editor*). A click goes to it.
- Two drafts that are there all the same are both kept. Write a test that makes two, and shows that nothing is lost.

**4. What a save answers.** `saved` also says the version and the range of what was written. A card may go on as it does. A test for a file that a formatter changes right after: the next save finds it as today.

**5. A whole file** is a third `kind`, beside a function and a doc: below the opened folder, by the path, no question to the core. The `ID:` question counts every ID that goes, and asks once. 500 KB, `.vnoc/`, not UTF-8 and no permission are read only, each with its words. A file with no node (a README) can be edited the same way.

**6. Typing.**
- Our own text that goes into a model (a read from the disk, *Reload*, *Discard*) is not typing. A read that was asked for before a key was pressed is thrown away when it comes after it.
- **No key is lost during a save.** What is typed between `⌘S` and the answer is a draft on top of what was written: its `base` is the written text, its version and range are the answer's. A second `⌘S` while one runs is done after it. When the save ends in a conflict, *gone* or an error, the draft is as it was, with the new keys in it.
- A save with no change after it leaves the text, the cursor, the scroll and the undo as they are.
- Undo after a save is a new draft. Undo back to what the file holds is none.
- A node renamed by its own save, and text that is more than the node: 04 §5.
- *Save* and *Discard* stand at the right of the path while there is a draft. `⌘S` never opens the browser's own box, with the keyboard anywhere in the window.
- `sessionStorage` holds about 5 MB for all the frames. A page that cannot keep its drafts there goes on, and the server's copy has them. See what the bridge does today when it is full.

**7. Tabs** are as 04 §5 has them, in the page. The rules (open, reuse, keep, close, which one comes next) are one pure file with a table test. Each tab is a button with its name as a word for a screen reader, and the arrows move between them. A tab with a draft is never the one that falls out of the 20 models.

**8. The keys.** The parts of Monaco, one by one, in the bundle of the code page only. Say how large `dist-code` and the canvas' bundle are, before and after. `Tab` indents, and there must be a way out of the editor by the keyboard: Monaco has one. The right-click menu stays the browser's own, for *Cut*, *Copy* and *Paste*.

**9. Coming back.** The editor opens by itself when it has a draft that counts. If the docs page has one too, both open, and the editor is in front. A reload brings the tabs, which one was in front, and the drafts. The tests of S7a for two tabs, a closed tab and a server that stopped are done for the editor too.

**In the browser, with a picture of each** where there is something to see:
- a function, a class and a whole file edited and saved, in Python, TypeScript and Rust, with the bytes of the file before and after; a file with `\r\n` and tabs;
- keys typed without a pause while `⌘S` is pressed three times: every one is in the file or in the draft, in order;
- an import typed in the file while a card of it is open; a card's draft while the editor shows the class around it;
- conflict, *gone*, read only and away in the editor; *Reload* and *Show Diff*;
- a function renamed in its own tab; a second function typed below the first;
- a comment at the end, in a card and in the editor;
- undo after a visit to another node, after a save, and after both;
- the tabs: italic, kept, with a dot, closed, too many; after a reload;
- each key of the table, as a Mac, and again in a context whose browser says it is on Linux;
- both themes.

**Do not** build completions, errors under the code, rename or formatting. Do not split the editor. Do not change how the core finds the end of a function.

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `shared`, `webview`, `extension`, `host`, `ide`; `pnpm -r build`; the browser test, twice, one after the other; the window suite once, under `caffeinate` (`env -u ELECTRON_RUN_AS_NODE caffeinate -dims pnpm --filter vnoc test`). Tell me before it opens windows. A test of the window suite changes only if it says the opposite of a rule here: name it. One suite at a time, and nothing that loads the whole machine: no run with all cores busy. No Rust file changes, so no Rust test and no driver build; `ide/.programs/` is as you need it. The disk is small: no release build, and delete nothing of mine. Never look for processes by the name `vnoc`: my editor runs some. Every test writes only in a temporary folder of its own, and checks that it is there before the first write.

**Do not push.** Leave no server, core, watcher or browser running.

**Report:** the commits with `git show --stat`; the test numbers; the pictures, by path, after you looked at each one yourself; the sizes of the two bundles; every case you found in which a key, a draft or a file could be lost or written wrong, and what holds it now; what VS Code's users will see change; what only Windows or Linux can show; anything the plan has wrong or does not say.
