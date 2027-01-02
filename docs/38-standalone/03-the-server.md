# 38.03 The server

```
vnoc ui ──► server.json says where ──► the server, 127.0.0.1:4870
                                          ├── guard        who may connect
                                          ├── /            the list of projects
                                          ├── /p/a1b2…/    minicart          core · watcher · window
                                          └── /p/9f3c…/    chess-notes       (not open: nothing runs)
```

## 1. The home folder

`$XDG_CONFIG_HOME/vnoc/`, else `~/.config/vnoc/`, on macOS and Linux. `%APPDATA%\vnoc\` on Windows. The folder is made with mode `0700`.
`VNOC_HOME` names another folder: the tests use it, always.

| File | What | Lives |
|---|---|---|
| `projects.json` | `{ "version": 1, "projects": [{ "id", "path", "lastOpened", "trusted" }] }` | always |
| `settings.json` | `{ "port": 4870, "theme": "system", "openIn": "cursor" }` | always |
| `server.json` | `{ "port", "pid", "token", "version" }`, mode `0600` | while the server runs |
| `windows/<id>.json` | what VS Code calls the workspace state: the session, the drafts | until the project is removed |
| `server.log` | the last run. At 5 MB it becomes `server.log.old`, and a new one starts | |
| `start.log` | what a server said that ended before it had a log | until the next start |

- **Only the server writes them**, except `start.log`, which `vnoc ui` makes, with the folder, before it starts one. Each write goes to a temporary file beside it, then a rename.
- A file that cannot be read is moved to `<name>.broken`, a line goes in the log, and the server goes on with an empty one. The last broken one is kept.
- **`id`** is the first 12 hex digits of the SHA-256 of the folder's real path. Two git worktrees are two projects. A moved folder gets a new id,
  its docs move with it, and the old row says *not found*.

## 2. Starting

`vnoc ui`:

1. asks the Rust program for the project's folder: **`vnoc root`**, a new command that prints it and starts no driver (S4);
2. reads `server.json` and asks that port to prove that it is our server: `GET /api/hello` with a random number of 32 bytes. Only the server that wrote the
   file can answer with the HMAC-SHA-256 of that number and its port, made with the token. **The token is sent to nobody before that:** after a crash the
   file is still there, and the port may be another person's program. The right answer with **its own version** → step 4;
3. no answer: starts the server as a background process, and waits up to 10 s for a `server.json` that answers. None comes: it says so, with what is
   in `start.log` and the path of `server.log`. An answer with **another version**: asks that server to stop (`POST /api/stop`), waits until it has
   ended, then starts its own;
4. `POST /api/open { folder }` with the token. The server adds the project, or sets `lastOpened`, and answers a one-time address (§3);
5. opens the browser at it, prints it, and ends.

The server knows no folder when it starts: step 4 is the only way in, for the first project too. Its working folder is the home folder, so it holds no
project's folder. Its cores have the environment of the terminal that started it.

**Two terminals at the same moment.** The port decides. The server binds it before it touches the home folder, so the one that fails has changed
nothing: no log, no `server.json`. It asks for 5 s whether a V-NOC server is there by now, and ends if so.

**The port is taken by something else.** Nothing answered in those 5 s: the server takes a free one, asks once more, and writes it in `settings.json`,
so the address stays the same the next time. Two that start within the same few milliseconds while the port is something else's can both become servers.
The one that `server.json` does not name stops after 30 minutes.

**Stopping.** `vnoc ui stop`, or after 30 minutes with no tab and no open project. It is asked over `/api/stop`, because Windows has no signal for it. `vnoc ui stop` with nothing running says so and ends with 0. While it ends it opens nothing more (503, and `stopping` in `/api/health`). It writes what the
windows remember, stops every core, waits for their ends, and removes `server.json`. A
`server.json` left by a crash is no server: nobody can give the proof of step 2.

## 3. Who may connect

The server can write a person's code. Any website they visit can send requests to `127.0.0.1`. So `guard.ts` sees every request and every
WebSocket before anything else does:

| Check | Stops |
|---|---|
| it listens on `127.0.0.1` only | other computers |
| `Host` is `127.0.0.1:<port>`. A page asked for as `localhost:<port>` is sent on to it | a site whose name was pointed at 127.0.0.1 (DNS rebinding) |
| `Origin`, on a WebSocket and on each `POST`, is our own address. Absent is right only with the token | another site, or another local server on another port |
| the key, or the token, on everything that answers with data or does something | everything else on this computer that has no right |

**What needs the key.** Data goes over two ways only: the WebSocket, and `/api/`. The HTML of the shell and of a frame, the scripts, the styles and
the fonts are the same for every project and name none: they need no key. The project's name comes over the WebSocket.

**The key is not a cookie.** A browser sends a cookie of `127.0.0.1` to every port of it, so any other local server that a person opens would be given
ours. The key is in `localStorage`, which belongs to one port.

**How the browser gets it.** `/api/open` answers `http://127.0.0.1:4870/enter/<ticket>`. The ticket works once, for 60 seconds. That page puts the key
in `localStorage` and goes to `/p/<id>/`, in place of itself, so the ticket is not in the history. The key is random, made when the server starts, and
is not the token. Neither is ever in an address, on a screen or in the log.

**The first message on the WebSocket is the key.** Until it was right, nothing is read, no core starts, and the tab that has the project keeps it. A
wrong one, or none within 5 s, closes the line with a code, and the shell says "Run `vnoc ui` in your project to open this page." It connects again by
itself when the key in `localStorage` changes, so a tab that was left open comes back.

**What it does not stop, and does not try to:**
- a program of the same person on this computer. It can read the code itself.
- the administrator of the computer.

**Another user of the same computer** gets no page, also with a `/enter/` address or a key that they saw:
- **The address of a page is in no list of processes** where others can read one. macOS: `osascript` gets it on its input. Windows shows other people's
  command lines to nobody but the administrator. `vnoc ui` opens only an address of the exact form `http://127.0.0.1:<port>/enter/<43 characters>`.
- **On Linux the browser is started with it as an argument, so the server asks who is there** (`peer.ts`): `/enter/` and every WebSocket are for a
  connection whose socket is this person's, or root's (the way from Windows into WSL). `/proc/net/tcp` and `/proc/net/tcp6` say whose it is. A socket that is in
  neither is from outside this system, as a browser on Windows is for WSL, and passes.

**Another window cannot hold ours.** The shell and `/enter/` have `Cross-Origin-Opener-Policy: same-origin`, so a site that opened them has no way to
post to them or to their frames.

**Through SSH** the tunnel needs the same port on both ends (`ssh -L 4870:127.0.0.1:4870`), because of `Host`.

**The pages can reach nothing.** Their policy is VS Code's own today (`surfaces.ts`): `default-src 'none'`, scripts by nonce, styles, fonts and
images from us. With no `connect-src`, a page cannot open a connection. Only the shell holds the WebSocket. An HTML doc runs in its sandboxed
frame, as now, and has no origin at all. The shell takes a message only from the windows of its own frames (`event.source`), and never from a
frame inside them.

**A file a page asks for** goes through the checks that exist: `Docs.check` for a doc, `documentIn` for code. They move into `host/` in S2 and
S5, so both sides have them. The server adds one: it follows links (`realpath`) before it compares.

## 4. One open project (`project.ts`)

A project starts when its page connects, and holds three things:

- **a core**: `vnoc --stdio`, with the package's drivers, the folder, and `trusted` from `projects.json`. If it dies it is started again, at most 4
  times in 3 minutes, the rule of VS Code's client. After that the person is told, with *Try Again*, which makes a new window over a new core;
- **a watcher** (§5);
- **a window**: `createWindow(editor, link)` of `host/`.

**The tab goes away:** the window stays, so a reload is where it was. After 10 minutes with no tab, the project closes: what the window remembers is
written, and the core, the watcher and the window go. The next tab opens it from `windows/<id>.json`, as after a start of the server.

**A second tab:** the server tells the first one and closes its line. The first tab shows *Use Here*, which takes it back.

**Trust.** A person who typed `vnoc ui` in a folder has not said yet that its programs may run (docs/43 §4.2). So `trusted` starts as `false`, and until
it is set V-NOC starts no program that the folder can choose. That is `cargo` and `rustc`, for Rust call trees, and git: a folder's git settings can name
programs, and `git status` runs them. So a tour in such a folder has no offer to commit or pin, and does not show the code as it was at its commit.

The shell says it in its own words, because the core's sentence names VS Code's setting: "This needs programs that the folder can choose, such as Rust
build scripts. Trust it only if you trust its code." *Trust This Folder* sets it and starts the core again. The button is the shell's: no page, and no
doc in one, has a message that trusts.

**Who writes an ID line.** The core asks its client to edit the file (`workspace/applyEdit`), because in VS Code the file can have unsaved changes. The server has no editor and says so in `initialize`
(`capabilities.workspace.applyEdit` is missing). Then the core writes the file itself, as the command line does: it reads the file again, refuses if the text is not the one it planned for, and writes it in one move. So there is
one careful writer of ID lines, in Rust, and the index follows by itself.

## 5. Watching

VS Code tells the core which files changed (`vnoc/filesChanged`). Here the server does, with **`@parcel/watcher`**, the watcher VS Code itself uses. It is
the only package that must be installed beside ours, because it has a native part, built for every system we have.

`ide/server/watch.ts` does what `extension/src/watch.ts` does. The rules (which files count, the 200 ms they are collected, the folders that drivers skip, a folder that appears) are `host/watchRules.ts`'s, so there
is one list of rules and two watchers.

- `.git/`, the skipped folders, and a folder that is tagged as a cache (`CACHEDIR.TAG`, as Cargo's `target/`) are given to the watcher as `ignore`, so that `node_modules` costs nothing.
- The skipped folders are known once the core has said its languages. The watcher starts then, and the core is told once, so that what changed before is not missed.
- **When the system lost events** (it says so after a very large burst), the structure is read again, and so are the tours and the docs that are shown. The same at the first start. Linux never says that it
  lost events: there *Refresh Structure* reads the tree again, and loading the page again reads the rest.
- **On Linux, a folder that appears with something in it is looked through.** The package listens in a new folder from the moment it hears of it, and does not look at what is there by then: those files are not
  said, and the folders among them are never followed. So we read it: its files count as made, and when it holds folders the watcher is ended and started, in that order, and what was missed between is read as
  after lost events. The order matters: for the same folder and list the package hands back the watcher it has, with the folders that one knows. What it knows
  of the folders it keeps by the folder alone, so a changed list of skipped folders ends the old one first too.
- `.vnoc/` above the opened folder cannot happen here: the project is the folder that `find_root` found.
- **When the system has no watches left** (Linux, large projects): say so once, with the command that raises the limit. *Refresh Structure* still works.

## 6. The messages

`ide/wire.ts` has all of them, as `shared/messages.ts` has the pages'. One JSON object for each WebSocket message:

| Way | Shape | What |
|---|---|---|
| shell → server | `{ key, frames }` | the first message (§3), with the pages the shell has open, so that a docs page that comes back is told what to show |
| server → shell | `{ project }` | the key was right: the project's name. The shell makes its frames now |
| server → shell | `{ gone }` | the project's folder is not there: its path |
| server → shell | `{ notice, text }` | `untrusted` or `coreStopped`, with the core's sentence |
| shell → server | `{ trust }` `{ tryAgain }` | the button of that notice |
| `/`: server → shell | `{ projects }` | the rows of the list, again after each change |
| `/`: shell → server | `{ remove }` | the id of a row that is *not found* |
| shell → server | `{ page, message }` | what a page posted, as it was |
| shell → server | `{ front }` `{ closed }` | whether the browser's tab is in front; a page's frame is gone |
| server → shell | `{ to, message }` | an answer to one page, or an event to all |
| server → shell | `{ ask, kind, … }` | say, confirm, pick, input; `ask` is a number. The same number again: what is open has other words |
| shell → server | `{ typing, value, choice }` `{ active, value }` | the text of the box while it is typed, with the number of its `ask`; the row the person is on |
| shell → server | `{ answer, value }` | what the person did. The tab closed: `undefined`, as a dialog that was dismissed |
| server → shell | `{ show, … }` | open a page, its place, an address, a text to copy, Needs Attention, the log |
| server → shell | `{ state }` | what changed of: the menus' keys, the names of the table, Needs Attention, the tour's item, whether the folder is trusted, whether something is read, the theme. All of it to a tab that connects |
| shell → server | `{ command, argument }` | a menu entry was chosen |
| shell → server | `{ tourStatus }` `{ theme }` `{ showLog }` | the tour's item or the colours at the foot was clicked; *Show Log* of a notice |

**The line of a project** is `/p/<id>/socket`, that of the list is `/socket`. Both begin with the key. **The codes of a close:** 4000 another tab has the project, 4001 no key,
4002 the folder is gone, 4003 no such project.

**Nothing is lost before a page listens.** The server keeps the events for a page until the first message from it, then sends them in order. (In VS
Code an early event is lost: docs/28, `04-design.md` §2.)

**The line breaks** (the computer slept): the shell connects again, then loads the frames again. A page's own state is in `sessionStorage`, and the
drafts are in the server's copy too.
