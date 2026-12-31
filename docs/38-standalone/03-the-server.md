# 38.03 The server

```
vnoc ui ──► server.json says where ──► the server, 127.0.0.1:4870
                                          ├── guard        who may connect
                                          ├── /            the list of projects
                                          ├── /p/a1b2…/    minicart          core · watcher · window
                                          └── /p/9f3c…/    static-analysers  (not open: nothing runs)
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
| `server.log` | the last run, cut at 5 MB | |

- **Only the server writes them**, except `server.json`'s first write (§2). Each write goes to a temporary file beside it, then a rename.
- A file that cannot be read is moved to `<name>.broken`, a line goes in the log, and the server goes on with an empty one. It is never written over.
- **`id`** is the first 12 hex digits of the SHA-256 of the folder's real path. Two git worktrees are two projects. A moved folder gets a new id,
  its docs move with it, and the old row says *not found*.

## 2. Starting

`vnoc ui`:

1. asks the Rust program for the project's folder: **`vnoc root`**, a new command that prints it and starts no driver (S4);
2. reads `server.json` and calls `GET /api/health` with the token. The right answer with **its own version** → step 4;
3. no answer: starts the server as a background process, and waits up to 10 s for a `server.json` that answers. An answer with **another version**:
   asks that server to stop, then starts its own;
4. `POST /api/open { folder }` with the token. The server adds the project, or sets `lastOpened`, and answers a one-time address (§3);
5. opens the browser at it, and prints it too.

**Two terminals at the same moment.** The port decides: the server binds it before it writes `server.json`. The one that fails to bind asks again
whether a V-NOC server is there, for 5 s, and uses it.

**The port is taken by something else.** The server takes a free one and writes it in `settings.json`, so the address stays the same the next time.

**Stopping.** `vnoc ui stop`, or after 30 minutes with no tab and no core. It stops every core, waits for their ends, and removes `server.json`. A
`server.json` left by a crash does no harm: step 2 gets no answer.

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

**The pages can reach nothing.** Their policy is VS Code's own today (`surfaces.ts`): `default-src 'none'`, scripts by nonce, styles, fonts and
images from us. With no `connect-src`, a page cannot open a connection. Only the shell holds the WebSocket. An HTML doc runs in its sandboxed
frame, as now, and has no origin at all. The shell takes a message only from the windows of its own frames (`event.source`), and never from a
frame inside them.

**A file a page asks for** goes through the checks that exist: `Docs.check` for a doc, `documentIn` for code. They move into `host/` in S2 and
S5, so both sides have them. The server adds one: it follows links (`realpath`) before it compares.

## 4. One open project (`project.ts`)

A project starts when its page connects, and holds three things:

- **a core**: `vnoc --stdio`, with the package's drivers, the folder, and `trusted` from `projects.json`. If it dies it is started again, at most 4
  times in 3 minutes, the rule of VS Code's client. After that the person is told;
- **a watcher** (§5);
- **a window**: `createWindow(editor, link)` of `host/`.

**The tab goes away:** the window stays, so a reload is where it was. After 10 minutes with no tab, the core and the watcher stop.

**A second tab:** the server tells the first one and closes its line. The first tab shows *Use Here*.

**Trust.** A person who typed `vnoc ui` in a folder has not said yet that its programs may run (docs/43 §4.2). So `trusted` starts as `false`, and only
Rust call trees ask for it. *Trust This Folder* sets it and starts the core again.

## 5. Watching

VS Code tells the core which files changed (`vnoc/filesChanged`). Here the server does, with **`@parcel/watcher`**, the watcher VS Code itself uses. It is
the only package that must be installed beside ours, because it has a native part, built for every system we have.

`watch.ts` does what `watchFiles` in `extension/src/core.ts` does. The rules in it (which files count, the 200 ms it collects, the folders that
drivers skip, a folder that appears) go to `host/` in S2, so that there is one list of rules and two watchers.

- `.git/` and the skipped folders are given to the watcher as `ignore`, so that `node_modules` costs nothing.
- `.vnoc/` above the opened folder cannot happen here: the project is the folder that `find_root` found.
- **When the system has no watches left** (Linux, large projects): say so once, with the command that raises the limit. *Refresh Structure* still works.

## 6. The messages

`ide/wire.ts` has all of them, as `shared/messages.ts` has the pages'. One JSON object for each WebSocket message:

| Way | Shape | What |
|---|---|---|
| shell → server | `{ key, frames }` | the first message (§3), with the pages the shell has open, so that a docs page that comes back is told what to show |
| server → shell | `{ project }` | the key was right: the project's name. The shell makes its frames now |
| shell → server | `{ page, message }` | what a page posted, as it was |
| shell → server | `{ front }` `{ closed }` | whether the browser's tab is in front; a page's frame is gone |
| server → shell | `{ to, message }` | an answer to one page, or an event to all |
| server → shell | `{ ask, kind, … }` | say, confirm, pick, input |
| shell → server | `{ answer, value }` | what the person did. The tab closed: `undefined`, as a dialog that was dismissed |
| server → shell | `{ show, … }` | open a page, its place, an address, a text to copy |
| server → shell | `{ state, … }` | the menus' keys, Needs Attention, the tour's item, the core's state |
| shell → server | `{ command, argument }` | a menu entry was chosen |

**Nothing is lost before a page listens.** The server keeps the events for a page until the first message from it, then sends them in order. (In VS
Code an early event is lost: docs/28, `04-design.md` §2.)

**The line breaks** (the computer slept): the shell connects again, then loads the frames again. A page's own state is in `sessionStorage`, and the
drafts are in the server's copy too.
