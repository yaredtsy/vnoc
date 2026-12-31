# The prompt for S3a

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S3a** of `docs/38-standalone/`: what a page asks for, and `commands.ts` answers today, moves into `host/commands/`.
The extension must do exactly what it does now.

**Read first:** `docs/38-standalone/02-the-parts.md` whole, S3 in `06-steps.md`. Then `host/{window,editor,relay,docs}.ts`, `host/window.test.ts`, `extension/src/{commands,extension,surfaces,files}.ts` whole.

**Before you start:** `git status --short` shows only files of `docs/38-standalone/`. If it shows more, stop and say so.

**What moves, and what does not.** Of `WindowActions` in `host/window.ts`:

| Moves to | Functions of `commands.ts` |
|---|---|
| `host/commands/nodes.ts` | `rowClick`, `goToCodeOf` (and `goToCode`), `openAt` |
| `host/commands/code.ts` | `codeOf`, with `documentIn` |
| `host/commands/docs.ts` | `showDoc`, `showDocLink` |
| `host/commands/tours.ts` | `openTourById`, `showToursOf`, `revealTourRoot` |

All others stay in `actions`: Save, Edit, Show Diff, Add Doc, the pickers (`pickCallSite`, `openTour`), the tour actions and VS Code's own. The rest of the menu's commands stay in `commands.ts` and call the moved functions through the window.

**The commits**, in this order. Each one typechecks and passes the unit tests of `host` and `extension`. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line.

0. `docs: S3 in two parts, and its first prompt (38)`: the changed files of `docs/38-standalone/`, as they are.
1. `host: an ended window says nothing`: after `dispose()`, a window sends no event, asks no question and asks the core for nothing, also when a timer or an answer arrives later. In VS Code the process ends then; a server goes on, with
   other projects open. With a test: a call tree on its way, and a doc change that waits, when the window ends.
2. `host: what S3a needs from outside`: the members marked S3a in 02, in `host/editor.ts` and in the extension's side of it. `Doc` without `replace`.
3. `host: a click on a row, and Go to Code`.
4. `host: the code of a card`.
5. `host: a doc shown, and a tour opened`.

**Where to be careful**
- `rowClick` asks today whether the canvas *panel* exists, not whether a tab of it waits: that is `isRunning`, not `isOpen`.
- `follow` is the rule "a code editor already visible in another column follows the click, and none is opened in the canvas's column". Which column that is stays the extension's.
- Go to Code selects the first character of a definition, and a call site its whole range. The caller passes the range.
- A path from a page stays inside the opened folder (`openAt`, `documentIn`) or inside `.vnoc/nodes/` (`Docs.resolve`). Those checks move with their functions, and each gets a test with `../`, with a folder whose name only starts like the
  opened one, and with an absolute path. Paths are made with `path`, and the tests pass on Windows too.
- The words of every error stay the same.

**`host/window.test.ts`** grows by: a click on a row with the canvas running and not running, for each value of `treeClick`; a pick from the search; the code of a card with its version, prefix and line ends, and a dirty file saved first;
a doc of a node, of a Missing node and of neither; a doc link whose file is gone; a tour opened before the first structure; *Show Tours* from a tour's own context goes to MAIN. If the file passes 500 lines, put the pretend editor in `host/pretend.ts`.

**Do not** change behaviour, words on the screen, or a test of the window suite (an import may change; anything else: stop and say why). If an interface in 02 turns out wrong, change it in 02 in the same commit and say so.

**Tests.** Between commits: the typecheck, and the unit tests of `host` and `extension`. `host`'s test pattern must find files in `host/commands/` too, and none in `node_modules`. Once, after the last commit:
- `pnpm typecheck`, `pnpm --filter @vnoc/shared test`, `pnpm --filter @vnoc/host test`, `pnpm --filter vnoc-webview test`, `pnpm --filter vnoc unit`, with the numbers;
- the window suite: `env -u ELECTRON_RUN_AS_NODE pnpm --filter vnoc test`. It was 216 + 2. The core and the drivers are built and no Rust changed: do not run cargo. If the suite fails, run the failed suite alone once more, and say what it says.

**Do not push.**

**Report:** the commits with `git show --stat`; what is left in `WindowActions`; the lines of `commands.ts` before and after; the test numbers; each thing that behaves a little differently, if any; each change to 02; anything the plan has wrong or does not say.
