# The prompt for S5b

Paste it into a new coding session, after S5a was reviewed. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S5b** of `docs/38-standalone/`: the browser gets the menus, the messages and questions, Needs Attention, the foot, and dividers that move. S5a is accepted, and the branch stands on 0.7.1 (rebased, so the hashes
in older reports are gone).

**Read first:** `docs/38-standalone/04-the-shell.md` §1 to §3, `03-the-server.md` §4 and §6, `01-for-the-user.md` (the picture of the window), S5 in `06-steps.md`. Then all of `ide/` but `dist/`, `host/{menu,attention,editor,window}.ts`, `shared/when.ts`, `crates/vnoc/src/identity/edits.rs` and `crates/vnoc/src/server/{mod,docs}.rs`.

**Before you start:** `git status --short` is empty or shows only files of `docs/38-standalone/`. If it shows more, stop and say so.

**The commits**, in this order. Each one typechecks and passes the tests of what it touches. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line. Changed files of `docs/38-standalone/` go in first, as `docs: …`.

1. `core: a client that cannot edit gets its ID lines on disk`: `initialize` reads `capabilities.workspace.applyEdit`. It is `true`: `EditSink::Editor`, as now. Else `EditSink::Disk`, in the three places of `server/docs.rs`. VS Code's client says `true` by itself. The tests that play an editor must say it too.
2. `host: a click on the tour's item`: what `vnoc.tourStatus` and `vnoc.showTour` do in `extension.ts` moves to the window, with a test in `host/`. VS Code registers the two names and calls it; the
   foot calls the same. Nothing changes in VS Code.
3. `ide: messages, questions and lists`: `ask` and `answer` (03 §6), `say`, `confirm`, `pick`, `input`, `progress`. `shell/dialogs.tsx`.
4. `ide: the right-click menu`: `menus.json` from the build, `shell/menu.tsx`, the bridge's part, `{ state }` with the keys and the names, `{ command }`.
5. `ide: a doc added, moved, removed and brought back`: `Files.move`, `newDoc`.
6. `ide: Needs Attention, and the ⋯ of the sidebar`.
7. `ide: the foot`: the tour's item and *Not trusted*.
8. `ide: dividers that move`.
9. `ide: the menus in a real browser`: `test/e2e/`.

**The files**
- **`versionOf` is too large.** The core reads a document's version as an i32, and ours has 48 bits, so *Add Doc* fails before anything is written. Make it 31 bits. A test sends a real one to a real core.
- `Doc.uri` is made with `pathToFileURL` from the path that was asked for, not from what a link leads to.
- `move` is inside `.vnoc/` only, on both ends, by `realpath` of the folder that is there. It makes the folder above, never writes over anything, and when one move fails it takes back those before it.
- `newDoc` opens the docs page with the new doc chosen. It can be written in from S7 on.

**The dialogs**
- A question waits for its number. The tab goes, or the project closes: every open one is `undefined`. No tab is there: `say` is a line in the log and `undefined`.
- **Only the shell answers.** What a page posts is always `{ page, message }`. A test posts an `answer`, a `command` and a `trust` from a page, and nothing happens.
- Everything shown is text, never HTML: names of files and functions come from the folder.
- `words` of an input is the server's, asked on each change. An answer to an older text is not drawn, and Enter waits for the answer to the text that is there.
- The keyboard: a dialog takes it and gives it back to the frame it came from. Escape closes. Arrows and Enter in a list. Tab stays in a question. `role`, `aria-modal`, and a label for each.
- An error stays until it is closed. Another message goes after 10 s, unless it has buttons or the mouse is on it. At most five are shown, the newest at the bottom.

**The menu**
- The bridge collects `data-vscode-context` from the element up, the nearest wins for each key. Without `preventDefaultContextMenuItems` the browser's own menu comes, so that text in a doc can be copied. An HTML doc's own frame is not touched.
- `webviewId` is VS Code's: `vnoc.structure`, `vnoc.canvas`, `vnoc.docs`.
- Groups have a line between them. The menu stays inside the window. The menu key and Shift+F10 open it at the element that has the keyboard.
- A chosen entry sends its name and what the page said. The server looks the name up as an own property of the table, and only if it is not in `notYet.ts`.
- The second argument of a table's function (`How`) is what the side alone knows. Nothing that came over the socket goes into it, a row of Needs Attention neither: the table looks a problem up by itself.
- `withNotYet` in `notYet.ts` refuses twelve requests of the pages. After this step it refuses only what waits for a later one: `pickCallSite` (S6), `tourImportFile` (S10), and of `tourFiles` what reads
  or writes JSON or shows the source control view (S10).
- Search is `⌘⌥N` on a Mac and `Ctrl+Alt+N` elsewhere, in the shell and in every frame. Ask for the key by `code`: with Alt a Mac makes another letter. Not with `AltGraph`, which types a letter on some keyboards.
- **What is not there yet says so.** A button of a page that needs the code editor (Go to Code on a card) says "The code editor is not in the browser yet." in a message. No click does nothing.

**The foot and the rest**
- *Not trusted* is there from the start, not only after something was refused; `trustFolder` must allow that. A click asks with the sentence of 03 §4, and *Trust This Folder*. The box after a refusal stays as it is.
- Help is S10, the theme is S6: no empty buttons for them.
- Needs Attention is there only while it has rows, folds, and takes no more than half of the sidebar.
- While a divider is dragged no frame may take the mouse. A double click puts it back. Arrow keys move it. The widths are kept for each project in `localStorage`, and a window that became small still shows all three.
- Icons are the codicons that the pages have already: no second copy of the font.
- The colours are the ones of `webview/src/tokens.css`. The light theme is S6.

**The tests**
- The list of entries that are left out, by name, is the table of S5 in `06-steps.md`, exactly.
- In the browser, with a picture of each: the four menus; each entry clicked once, and what it did; the two-button question of the first *Add Doc* with Cancel, then *Add Doc* as a note and as a page, and the ID line is in the file on disk, with `\r\n` kept; a function renamed on disk without its ID, then *Relink*, *Remove* and *Restore*; *Write ID*; *Ask for a
  Tour*; *Commit and Pin…* in a trusted folder; *Not trusted*, and after it the tour's offers; the dividers, and a reload that is where it was, with the canvas's pan and zoom.
- There is no watcher before S6. So a test that changes a file by hand uses *Refresh Structure*, and after *Write IDs for Its Stops* the tree may be behind until then. Say what else you find that waits for S6.

**Do not** build S6 or later: no watcher, no code editor, no light theme, no log viewer. Do not touch `webview/`; `host/` and `extension/` only for commit 2, and to put right what S5a got wrong, each in a commit of its own. No new package.

**Tests, once, after the last commit:** `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test -p vnoc` in the main workspace; `cargo build -p vnoc`, then `node ide/scripts/programs.mjs`
(again after each build of the core: a browser test with the old core proves nothing); `pnpm typecheck`; the unit tests of `shared`, `webview`, `extension`, `host`, `ide`; `pnpm -r build`; the browser
test, twice, one after the other; the window suite once, because the core changed (`env -u ELECTRON_RUN_AS_NODE pnpm --filter vnoc test`). Tell me before one of them opens windows. The disk has about 2.5 GB left: no release build, and no second `cargo` at the same
time. **Do not build a driver:** the four are in `drivers/*/target/debug` already (links to the 0.7.0 builds; only the version number differs), and every test finds them there. Say so if a build fails for room, and delete nothing of mine. Never look for processes by the name `vnoc`: my
editor runs some.

**Do not push.** Leave no server, core or browser running.

**Report:** the commits with `git show --stat`; the test numbers; the pictures, by path, after you looked at each one yourself; each entry with what its test checks; the entries left out; what only Windows or Linux can show; anything the plan has wrong or does not say.
