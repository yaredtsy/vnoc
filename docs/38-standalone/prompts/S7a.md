# The prompt for S7a

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S7a** of `docs/38-standalone/`: a file is written. In the browser the cards of the canvas and the docs take typing and are saved, as in VS Code. S6b is accepted; its review found one fault, which is your first commit.

**This step can lose a person's work, so it goes slowly.** When a rule here and the code do not agree, stop and ask.

**Read first:** `docs/17-edit-in-canvas.md` §4 to §8, `docs/38-standalone/02-the-parts.md` from "A rule of `Doc`", S7 in `06-steps.md`. Then `extension/src/{commands,draftDocs}.ts`, `host/{saveDraft,draftCopy,window,editor,docs,ending}.ts`, `shared/{drafts,indent}.ts`, `webview/src/state/{edit,drafts,draftRules,draftFeed}.ts`, `webview/src/node-card/NodeCode.tsx`, `webview/src/tour/stage/useCode.ts`, `ide/server/editor/files.ts`, `ide/server/{project,home,notYet}.ts`, `ide/shell/{main,bridge,frames}`, `crates/vnoc/src/userdata/atomic.rs`, and the suite `extension/src/test/suite/edit.test.ts`.

**Before you start:** `git status --short` is empty or shows only files of `docs/38-standalone/`. If it shows more, stop and say so. Do not fetch, merge or rebase, and change no version number.

**The commits**, in this order. Each one typechecks and passes the unit tests of what it touches. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line. Changed files of `docs/38-standalone/` go in first, as `docs: …`.

1. `webview: the code editor comes back to the node it showed`.
2. `ide: an editor that fails at once says so`.
3. `a card reads a written file again`, in the browser and in VS Code.
4. `host: saving a draft, for both sides`: `host/commands/edit.ts`. The extension uses it.
5. `ide: a file is written`: `replace` in `ide/server/editor/files.ts`.
6. `ide: cards and docs take typing`: they leave `notYet.ts`, with *Edit in Card*.
7. `ide: drafts come back`.
8. `ide: Show Diff`.
9. `ide: editing in a real browser`: `test/e2e/edit.test.ts`.

**1. The fault.** Show `three` with a click in the tree, write two functions above it on disk, and load the tab again: the editor shows `one`. I saw it. The page keeps the target as a place, with the range of the click, and after a reload looks for it in a file that has moved. What is kept must say which node it was. The same after the server was restarted. A test in the browser.

**2. *Open in …*.** A program that starts and ends with an error within a few seconds is a failure: say it as one that could not be started. Wait for that without holding anything up. Windsurf leaves the table: we could not check what it is called now or what it takes.

**3. Cards.** A change inside a function gives no new revision, so a card, and the code pane of a tour, keep the old text. In the browser that was seen; find out if VS Code does it too for a file that is not open in a tab, and say so. `codeChanged` goes to every page, from both sides' watchers, for a file whose code is shown. A card with a draft does not read again. Look also at `indexCaughtUp` in `edit.ts`: a save that moves nothing seems to wait its whole 3 seconds. Measure it, in both; if it is so, `codeChanged` ends the wait, but only when the index has nothing to say, or the card shows the wrong lines.

**4. The move.** `editStartDocOf`, `editSaveOf`, `editDiffOf`, `askToDropId` and `locateInCore` go to `host/`, as they are. No `await` comes between the last read and the write. What VS Code alone does stays in `extension/`: `applyEdit`, the save, the document of the diff, the modal. `Doc` gets `replace(range, text)`, as 02 says. `edit.test.ts` of the window suite does not change, and passes. A test in `host/` runs each row of §6 with the pretend editor, the change during the core's answer and during the question too.

**5. On disk**
- `replace` is the one way a file of the project is written. Synchronous from the second read to the rename: read the bytes, compare them with those the draft was checked against, splice, write beside, rename. What differs is `false`, and nothing was written.
- When the file changed elsewhere in the meantime, the rows are run again on the new text, at most three times; after that it is a conflict.
- All the bytes outside the range are the same after it: `\r\n`, mixed endings, a byte order mark, no newline at the end, tabs. A file that is not valid UTF-8 is read only, and the card says why. So is one the person may not write.
- The temporary file has a name that neither the watcher nor the core takes for code, and is gone after an error, also after one of the rename. `home.ts` has the retry for Windows; use that one.
- A link is written through, when what it leads to is inside the project. A file with a second hard link keeps it: say how.
- The mode stays. The path is checked with `realpath`, again, at the write.
- Saving works in a folder that is not trusted, as VS Code's editor does there: it runs nothing.

**6 and 7. Drafts**
- In the browser the canvas is always there, so it takes its drafts when it is made. The docs page is opened by itself when it has a draft that counts. Nothing is asked and nothing is offered: the draft is where it was, and the bar says how many there are.
- **The server's copy is the one that counts.** Today a page prefers the drafts of its own `sessionStorage`. So: tab A has a draft; tab B takes the project, saves that draft or drops it, or makes another; A says *Use Here*, and its old draft comes back over B's. That must not happen. Nor may a reload lose what was typed just before it. Say how you decide which is newer.
- A tab that is closed, a browser that is killed, a server that is stopped or killed, a core that crashes: after each, at most the last half second of typing is gone. Measure it. The store writes 500 ms after a change and the page sends 500 ms after a key: if the two add up, mend it.
- While the server is away a card says so and cannot be saved; its text stays and can be typed in, and it is saved when the server is back.
- *Use Here*, *Close* of the docs page with a draft, and a folder that is gone each end well. Write in the report what each does.

**8. Show Diff** is a dialog over the window with a frame in it: Monaco's diff, from the bundle of the code page with a mode of its own, so that the canvas does not grow. Your draft is left, the file right, read only, `Escape` closes it and the keyboard is where it was. It works without a worker, or say what it needs. The real file is never written for it.

**Do not** build S7b: the code editor takes no typing yet, has no tabs, and `Page` stays as it is. While a card has a draft of the node that the code editor shows, the editor shows the file as it is on disk.

**In the browser, with a picture of each** where there is something to see:
- a function and a method edited in a card and saved with `⌘S` and with the button, in Python, TypeScript and Rust; a note and an HTML doc; the bytes of the file before and after;
- the file changed above the function, in the function, and the function deleted, each while the draft is open: saved at its new place, conflict, *gone*; *Reload*, *Copy Draft*, *Open in Editor* and *Show Diff*;
- the `ID:` line taken out: the question, *Cancel* and *Save Anyway*;
- a formatter that writes the file again at each save (a small watcher of the test's own): no loop, and no false conflict at the next edit;
- the tab closed with a draft and opened again; two tabs, as above; the server stopped and started with a draft;
- both themes of the diff.

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `shared`, `webview`, `extension`, `host`, `ide`; `pnpm -r build`; `cargo build -p vnoc` and `node ide/scripts/programs.mjs`; the browser test, twice, one after the other; the window suite once, under `caffeinate` (`env -u ELECTRON_RUN_AS_NODE caffeinate -dims pnpm --filter vnoc test`). Tell me before it opens windows. One suite at a time, and nothing that loads the whole machine: no run with all cores busy. No Rust file changes, so no Rust test, and no driver build. The disk is small: no release build, and delete nothing of mine. Never look for processes by the name `vnoc`: my editor runs some. Every test writes only in a temporary folder of its own, and checks that it is there before the first write.

**Do not push.** Leave no server, core, watcher or browser running.

**Report:** the commits with `git show --stat`; the test numbers; the pictures, by path, after you looked at each one yourself; how long a save takes until the card is writable again, before and after; what is lost at each kind of end, in milliseconds of typing; every case you found in which a file could be written wrong, and what holds it now; what only Windows or Linux can show; anything the plan has wrong or does not say.
