# The prompt for S5a

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S5a** of `docs/38-standalone/`: what a menu entry does moves from the extension into `host/`, so that the browser can have the same menus in S5b. The extension must do exactly what it does now.

**Read first:** `docs/38-standalone/02-the-parts.md` whole (its interfaces changed), `04-the-shell.md` §2 and §3, S5 in `06-steps.md`. Then `host/{window,editor,relay,tourActions,addDocBox}.ts`, `host/commands/`, `host/pretend.ts`, `extension/src/{commands,extension,addDoc,relink,trash,writeId,attentionView}.ts`, `extension/src/menus.test.ts`
whole.

**Before you start:** `git status --short` shows only files of `docs/38-standalone/`. If it shows more, stop and say so. The branch is rebased onto 0.7.1 after this step, by me: do not touch `extension/src/cliSetup.ts`, `cliInstall.ts`, a version number or a lock file, and do not fetch, merge or rebase.

**The table.** `host/menu.ts` has every command that a menu of a page, the sidebar's `⋯` or Needs Attention names and that needs no VS Code: name → function. It takes what the page said of the thing that was clicked (`nodeContext`, `paneContext`, `panelContext`, `tourStopContext`, `tourRowContext` in `webview/src`), or a row of `host/attention.ts`. That comes from a
page, so each function checks the fields it uses, as `callFor` and `contextOf` do today. An error is said with `V-NOC: …`, in one place. VS Code registers the table in a loop. `extension/src/arguments.ts` turns a `Uri`, the Explorer's list or the cursor into the same argument first.

**The commits**, in this order. Each one typechecks and passes the unit tests of `shared`, `host`, `extension` and `ide`. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line.

0. `docs: S5 in two parts, and its prompts (38)`: the changed files of `docs/38-standalone/`, as they are.
1. `shared: what a when clause says`: `evalWhen` and the order of a menu's entries go from `menus.test.ts` to `shared/when.ts`, with no `node:assert` in it: a clause it cannot read throws. Tests for each operator.
2. `host: what S5a needs from outside`: the members marked S5a in 02, in `host/editor.ts` and in the extension's side of it. `ide/`'s side compiles and says what it cannot do yet, as `notYet.ts` does.
3. `host: the rows of Needs Attention`: groups, labels, icons' names, tooltips, and what a click does, in `host/attention.ts`. The window holds them and sets `vnoc.hasMissing` and `vnoc.hasAttention`. It also sets `vnoc.extensions` and `vnoc.callTreeExtensions`. The tree view only draws.
4. `host: a doc added, moved, removed and brought back`: `addDoc`, `relink`, `writeId`, and `trash` but *Empty Trash*.
5. `host: the lists`: *Open Tour…*, *Go to Call Site…* with its preview, *Attach a Missing Doc Here…*.
6. `host: the tour actions are the window's`: `TourActions` is made in the window. What is about JSON files and the source control view stays with the side.
7. `host: one table for the menus`: the rest, and the loop.
8. `webview: the canvas keeps its pan and zoom over a reload of its page`.

**Where to be careful**
- **The suite's hooks.** Its test API keeps its names. It answers the tour actions' questions from a queue and records them, and *Open Tour…* has a queue of its own. Give `createWindow` one option for this, used by the suite alone: other dialogs for the tour actions and for that list. Messages of anything else must not land in its records.
- **`showInformationMessage` with `modal: true` is `confirm`.** The question at the first *Add Doc* has two buttons and Cancel.
- **The title box** of *Add Doc* changes its words while a person types and has a button: `InputOptions.words`. `host/addDocBox.ts` has the rules already.
- **`Doc.uri`** in VS Code is `document.uri.toString()`, as now.
- **After the core answered**, `save()` only when the document had no unsaved changes before. That rule is in three files today; make it one function.
- **Two VS Code commands that bring the sidebar up** are not the same today: `vnoc.structure.focus` and `workbench.view.extension.vnoc`. Keep which entry uses which.
- **`beside`:** *Open in Canvas* and *Show Calls* open the canvas beside the editor only when they come from the editor's or a tab's menu.
- **`pickCallSite` resolves a path by hand.** Use `fileIn`.
- **The pan and zoom** go into the one object that `state/view.ts` saves, and no second `setState` is made. A reload counts the loads of the structure from the start, so a saved one is compared by the drawn root alone. A context that is closed is forgotten in what is saved too.
- `tasks-plan` edits `extension.ts` and `commands.ts` as well: move, do not rewrite, and one commit for each thing.

**Tests.** With the pretend editor: every name of the table is run once and does one thing that the test names; an argument with a wrong or missing field is refused with a sentence. Every command of `webview/context`, and of `view/title` and `view/item/context`, is in the table or in a short list in the test that says why not. Move `menus.test.ts`'s cases, do not
copy them.

**Do not** build S5b: nothing new on the page of `ide/`. Do not move Save, Edit and Show Diff (S7). No new package. Do not change a window test, other than an import; if you must, stop and say why.

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `shared`, `webview`, `extension`, `host`, `ide`; `pnpm -r build`; the window suite (`env -u ELECTRON_RUN_AS_NODE pnpm --filter vnoc test`); the browser test of `ide`, once. It opens VS Code and Chrome windows: tell me before it starts. Never look for processes by the name `vnoc`: my editor runs some.

**Do not push.**

**Report:** the commits with `git show --stat`; how many lines `commands.ts` and `extension.ts` have before and after; the names in the table and those left out, with why; the test numbers; what a person could see that is different in VS Code, however small; anything the plan has wrong or does not say.
