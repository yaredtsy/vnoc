# 38. V-NOC without VS Code

Status: S1 to S7c are built, on the branch `ide`. Next: a scroll that is lost on a slow computer (prompts/S7-scroll.md), then S8.

## The promise

```
npm i -g @v-noc/ide
cd my-project
vnoc ui
```

The browser opens with the V-NOC you know from VS Code: the tree, the canvas, calls, search, docs and tours. A second project opens at the
same address, with its own URL. **A feature written once works in both.**

## The tree

```
the promise
├── what a person does and sees ············ 01-for-the-user.md
├── how the code is cut ···················· 02-the-parts.md      the file to read first when coding
│   ├── webview/    the pages               exists, does not change
│   ├── host/       one V-NOC window        new: taken out of extension/
│   ├── extension/  VS Code around host/    exists, gets smaller
│   └── ide/        a browser around host/  new
├── the server ····························· 03-the-server.md     one port, many projects, who may connect
├── the shell ······························ 04-the-shell.md      what VS Code drew for us: menus, dialogs, tabs, colours
├── the look ······························· 07-the-look.md      the list of projects and the sidebar, drawn in mockup/
├── npm ···································· 05-npm.md            packages, and how a release gets there
└── in what order ·························· 06-steps.md          S1 to S10, each with its "done when"
    └── the prompts for the coding session ·· prompts/
```

A change is made in the highest file it belongs to, then pushed down.

## What was tried first

The plan rests on one claim: **our pages run in a plain browser with no change.** I tested it with a throwaway server on 2026-12-31 (outside
the repository, not kept). It bundled the real `relay.ts`, `session.ts`, `callTree.ts` and `tours.ts` with a 5-line stand-in for `vscode`, ran
the installed 0.6.0 core on a copy of this repository, and showed the pages, built from `main`, in two frames.

| Tried in Chrome on this Mac | Result |
|---|---|
| the tree and the canvas, one session for both | works |
| search, and Enter showing the node on the canvas | works |
| a call tree (`restoreSession`, 3 calls) | works |
| code in a card, with Monaco and its colours | works |
| an HTML doc in its sandboxed frame, its script running | works |
| the right-click menu, read from `extension/package.json` | right entries for a folder row |
| the keys of VS Code's editor in Monaco: undo, find, comment, several cursors … | works, with parts we do not ship today (04 §5) |
| the light theme | works, but the colours that VS Code adds in its own code are missing (the dark row in the picture) |

Pictures: [dark](pictures/spike-dark.png), [light](pictures/spike-light.png).

**Not tried:** Windows, Linux, Safari, Firefox, playing a tour, saving an edit, two tabs, a very large project.

## Decisions

| # | Decision | Why |
|---|---|---|
| 1 | One npm package: **`@v-noc/ide`**. The command it installs is **`vnoc`** | It has the whole command line and `vnoc ui`. Two packages would be two things to keep in step |
| 2 | The code stays in this repository | It shares the pages, the host and the core. In a repository of its own, each change would be two releases |
| 3 | The logic of a window goes into **`host/`**; the extension and the server are two thin sides of it | Otherwise the server becomes a second copy of `extension.ts` and `commands.ts`, and each feature is written twice |
| 4 | The pages do not change. A small script gives them `acquireVsCodeApi()` | Tried; see above |
| 5 | The server is Node | It runs `host/`, which is TypeScript. Who installs from npm has Node |
| 6 | One server, one port, a URL for each project | `127.0.0.1:4870/p/<id>/` |
| 7 | One core for each open project | The core takes one folder for each process |
| 8 | **One tab for each project.** A second tab takes over, and the first says so, with *Use Here* | A V-NOC window has one session and one copy of the drafts. VS Code does the same: a folder opened twice shows the window it has |
| 9 | The home folder is `~/.config/vnoc/` (`%APPDATA%\vnoc\` on Windows), never `~/.vnoc` | `find_root` would take the whole home folder for a project |
| 10 | The state of a window (what is open, unsaved drafts) is in the home folder too, not in the project's `.vnoc/` | Looking at a project must not make a folder in it, and each click would wake the watcher. VS Code also keeps it outside |
| 11 | The menus have one source: `extension/package.json` | A new entry shows up in both |
| 12 | **People can type in the editor from the first release to npm**, with VS Code's keys | A package named *ide* must edit. Editing can lose a person's work, so saving is tested on the three systems before anything is packed (S7) |
| 13 | **Our own code editor, made of Monaco. It shows only the selected node's code**, not the file | It is what V-NOC is about: one node at a time. The file is a node too, so nothing is out of reach (04 §5) |

## Open questions

None stops S1 or S2.

| Question | My pick | Needed before |
|---|---|---|
| The placeholder `@v-noc/cli` 0.0.1 | Deprecate it with a line that points to `@v-noc/ide` | S9 |
| Which release has it | The next free number. The npm package, the extension and the core always have the same one | S9 |

## Beside the tasks branch

`tasks-plan` has 440 commits that `main` does not, and it edits `relay.ts`, `extension.ts`, `surfaces.ts`, `core.ts` and `commands.ts`. It
must be rebased anyway (its `HANDOFF.md` §1). So:

- S1 only **moves** files, with `git mv`, and changes nothing in them but imports. Git follows a move in a rebase.
- A new import of a moved file on that branch has its path changed by hand. The typecheck names each one.
- S2 and S5 change `extension.ts` and `commands.ts`. Each is one commit for each thing moved, so that a conflict is small and easy to read.
- `tasks.ts` and `taskActions.ts` have no VS Code in their design. They move into `host/` when that branch is on `main`, and the Tasks page then
  works in the browser as one more page.
