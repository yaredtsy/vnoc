# 38.06 The steps

```
S1   move what has no VS Code in it              ─┐ the extension works as before
S2   a window that does not know where it runs   ─┘
S3   the first page in a browser                 ─┐ you can see it
S4   many projects, one port, safe               ─┘
S5   menus and dialogs (S5a, S5b)                ─┐
S6   it follows the files; colours; code (S6a, S6b) │ you can use it
S7   edit and save (S7a, S7b)                    ─┘
S8   packages, tested on five systems            ─┐ anyone can install it: the first release
S9   published                                   ─┘
S10  the rest                                    ── all that the extension does
```

One prompt at a time, the next after the review. A pull request after S2, S4, S6, S7, S8 and S10: each leaves `main` in a state that can be released.
The prompts are in [`prompts/`](prompts/), written when the step before has been reviewed.

**Tests, in every step:** between commits, only what the commit touches. Once, at the end: the unit tests of every package, the typecheck, and the window suite
when `extension/` or `host/` changed. Windows and Linux run in CI before a review, not after a merge.

## S1. Move what has no VS Code in it

`host/` exists, with the eight files of 02's table, moved by `git mv` with their tests. `boundary.test.ts` holds rules 1 and 2.

**Done when** the extension's bundle does the same (window suite), and `git log --follow` finds the history of each file.

## S2. A window that does not know where it runs

`host/editor.ts`, `host/core.ts`, `host/window.ts`. `session`, `callTree`, `draftCopy` and `docs` move. The rules of the watcher become a function in `host/`. In this
step `commands.ts` stays in the extension, and the window gets its functions as `Deps`, as `createHandlers` does today.

**Done when** the window suite passes, unchanged. And a new test in `host/` makes a window with a pretend editor and a pretend core, sends it a click, and reads the
events it sent. That test is the proof that the cut is right.

## S3. The first page in a browser

**S3a, still in the extension.** What a page asks for and a command answers today moves to `host/commands/`: a click on a row, the code of a card, Go to Code, a doc, a tour. The browser needs these
before it needs a menu, and it must not get a second copy of them. **Done when** the window suite passes, unchanged, and `host/window.test.ts` does each with the pretend editor.

**S3b, the browser.** `ide/`: the launcher with `ui`, a server for one project, the bridge, the shell with its frames (sidebar, canvas, and docs when it is first opened), the files, the WebSocket.
It listens on 127.0.0.1 and checks `Host` and `Origin` from its first commit; the rest of the guard is S4. It runs until Ctrl+C and remembers nothing: the background and the home folder are S4. The
programs come from `VNOC_PROGRAMS`. What a page can ask for and the browser cannot do yet is one list, `server/notYet.ts`, which S5 to S7 empty.

**Done when** `node ide/dist/vnoc.js ui` in a copy of a real project shows the tree and the canvas, a search shows its node, a call tree opens, a card shows its code, a
note and an HTML doc are read, and a tour plays from its cover to its end. Playwright does the same on Ubuntu, with a picture of each.

## S4. Many projects, one port, safe

03 §1 to §4 whole, in two parts.

**S4a, one server for many projects, and who may connect.** The home folder, the projects, a core and a window for each, tickets, the key, the token, the
log in its file. The first `vnoc ui` is the server and runs until Ctrl+C. The next one, in another folder, asks it to open that folder, and ends.

**S4b, in the background.** Starting and stopping by itself, another version, the list at `/`, *Use Here*, trust, what is not used stops. In Rust:
`vnoc root`, and the sentence for `vnoc ui`.

**Done when** a test does each row: two projects at once; two `vnoc ui` at the same moment, one server; a port that is taken; a `server.json` left by a crash; a
server of an older version; a wrong `Host`, a wrong `Origin`, no key, a ticket used twice; a folder that is gone; a core that was killed; `stop` leaves no
process. And the guard has been read by a second session that did not write it.

**S4c, what that review found.** In the core, on `main` too: no git in a folder that is not trusted. In `ide/`: the proof before the token, the exact form of an address, how the browser
is started, and whose connection it is.

## S5. Menus and dialogs

**S5a, still in the extension.** What a menu entry does moves to `host/`: one table, name → function (04 §3). With it the docs' actions (*Add Doc*, *Relink*, *Write ID*, *Remove*, *Restore*), the
pickers, the tour actions, `host/attention.ts` and `shared/when.ts`. The canvas keeps its pan and zoom when its page is loaded again, in VS Code too. **Done when** the window suite passes, unchanged, and a
test in `host/` runs every entry of the table with the pretend editor.

**S5b, the browser.** The shell gets the menu, the messages, the questions, the pick, the input, Needs Attention, the `⋯` of the sidebar, the foot, and dividers that move. The foot says *Not trusted* while the
folder is not, and a click on it asks with the sentence of 03 §4. In Rust: the core writes an ID line into the file itself when its client cannot edit (03 §4).

**Done when**, in the browser, every entry of the node, call, tour and empty-space menus that is shown does what its name says, and a test lists by name the entries that are left out, each with its step:

| Left out | Until |
|---|---|
| *Go to Code* (a node, a call, a stop), *Go to Call Site…* | S6b, the code editor |
| *Edit in Card* | S7a |
| *Export as JSON…*, *Open as JSON*, *Help and Feedback…* | S10 |
| *Reveal in Explorer*, *Open Canvas* | never: the browser has no Explorer, and its canvas is always there |

## S6. It follows the files; code, colours

**S6a, it follows the files, and the colours.** The watcher (03 §5), both themes (04 §4), Show Log. **Done when**, with the page open: a function renamed in another editor moves in the tree within a second; a
doc changed by an agent changes on the page; a tour that `vnoc tour start` makes is in TOURS at once and grows while it is written; `git checkout` of another branch ends in the right tree. In both themes a
picture of each page has no colour of the other.

**S6b, code to read.** The code editor (04 §5), *Go to Code*, *Go to Call Site…*, a link of a doc to a file, *Open in …*. **Done when**, with the editor open, a click on a function shows its code and no other
line, with the file's line numbers; a click on the file's name shows the file; a function changed on disk changes in the editor and its reader stays where they were; `⌘F` finds, and *Go to Line* takes the file's
number; the VSIX is no larger than before.

## S7. Edit and save

**S7a, a file is written.** Save moves to `host/commands/edit.ts` (02), and `files.ts` writes. With that the cards of the canvas and the docs take typing in the browser as they do in VS Code: drafts, conflict, *gone*,
the question about a lost ID, Show Diff. The browser cannot ask to save when a tab closes, so the drafts are kept, and the next visit has them again, where they were.

**Done when:**

- the table of docs/17 §6 passes against real files on disk, on the three systems, with `\r\n` too, and the window suite passes, unchanged;
- a function edited in a card changes only its own lines in the file, byte for byte;
- a file that another program changes between the read and the write is never written over;
- a browser tab closed with a draft has it at the next visit, and a second tab never brings an old one back.

**S7b, typing in the code editor.** 04 §5: typing and saving, tabs, the rest of the keys, one draft for the same lines across the cards and the editor, comments at the end of a function. And a card makes room for the
line above its code, which covers the code today.

**Done when:**

- a function, a class and a whole file edited in the editor are saved as a card saves them, byte for byte, and keys pressed while a save runs are all there;
- a card says it is being edited in the editor, and the other way round, for a node inside or around it too;
- undo works after a visit to another node, and after a save;
- each key of the table in 04 §5 has a test that presses it, as a Mac and in a browser that says it is on Linux. The real Linux and Windows are in S8.

**S7c, the look.** 07: the list of projects, the mark above the sidebar, the sidebar's rows. **Done when** the pictures of the built pages and the drawing agree in both themes, and the window suite is green.

*Here the user tries it on a project of their own, with its work committed, before it is packed.*

## S8. Packages, tested on five systems

05 §1 to §3. **Done when** the test of 05 §3 is green on the five, and the user has installed the file from CI on their Mac.

## S9. Published

05 §4 and §5; the README, the site, the changelog. Everything that leaves the computer waits for the user's yes. **Done when** `npx @v-noc/ide` works on a
computer that has never seen V-NOC.

## S10. The rest

A tour as JSON, out and in. *Commit and Pin…* with a file against the last commit. *Set Up Coding Agents*, *Report Issue* and *Empty Trash* in the browser (in VS Code they are in the command palette,
which the browser does not have). The Tasks page, when it is on `main`.

**Done when** 04 §2 has no row without an answer.

## Not in this plan

Reaching V-NOC from another computer (a phone, a server, a container with a published port): it needs real sign-in and https. An SSH tunnel works. A desktop app. A Docker
image. Alpine (musl) and Windows on ARM: no builds of the drivers yet.
