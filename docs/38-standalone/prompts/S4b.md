# The prompt for S4b

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S4b** of `docs/38-standalone/`: the server runs in the background, with the list of projects, *Use Here*, trust, and stopping. S4a is accepted.

**Read first:** `docs/38-standalone/03-the-server.md` whole (it changed since S4a), `01-for-the-user.md`, S4 in `06-steps.md`, then all of `ide/` but `dist/`, `crates/vnoc/src/cli/{mod,args,project}.rs`, and `trustGranted` in `extension/src/coreLink.ts`. `03` is the design. This prompt says what is easy to get
wrong.

**Before you start:** `git status --short` shows only files of `docs/38-standalone/`. If it shows more, stop and say so.

**The commits**, in this order. Each one typechecks and passes the unit tests of what it touches. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line.

0. `docs: the server in the background, and the prompt of S4b (38)`: the changed files of `docs/38-standalone/`, as they are.
1. `cli: vnoc root, and a sentence for vnoc ui`: in Rust. `vnoc root` prints the folder of `find_root` and a newline, and starts no driver; `--root` works as for every command. `vnoc ui …`, with any arguments, says the sentence of `01` ("This copy of vnoc has no UI…") and exits 2. Both are hidden from
   the help: agents read it, and neither is for them.
2. `ide: a project that nobody looks at closes`: 10 minutes with no tab, 03 §4: `project.stop()`, and out of the open ones. A tab that comes while it stops waits for that end, then opens it new, so that no core of the old one is left and no old `flush` writes over the new window's file. The log's second file
   `server.log.old`.
3. `ide: the server in the background`: 03 §2 whole. `serve()` takes no folder any more. The order is: bind, then the log, then `server.json`. `POST /api/stop` answers first and stops then. The 30 minutes. `vnoc ui` uses `vnoc root`, starts the server, opens, prints, ends. `vnoc ui status` and `vnoc ui stop`.
4. `ide: the list of projects`: `/`, its line `/socket`, and a link to it from the project's name, in a row above the sidebar. The same bundle as the shell, and the same HTML for everybody.
5. `ide: use here, trust, and a core that stays down`: the shell's notices with one button each: *Use Here*, *Trust This Folder*, *Try Again*. Below.
6. `ide: the background in a real browser`: `test/e2e/`, below.

**The background**
- `spawn(process.execPath, …, { detached: true, windowsHide: true, stdio: ["ignore", "ignore", <start.log>] })` and `unref`. Its working folder is the home folder. Closing the terminal, and Ctrl+C in it, end nothing. There is no mode in the foreground.
- `vnoc ui stop` waits until the process has ended, at most 10 s, and says what happened: "V-NOC stopped.", "V-NOC is not running.", or that it did not end, with its pid. It never kills by the pid in `server.json`: that number may be another program's by now.
- `status` prints `http://127.0.0.1:<port>/`, never a ticket.
- An old version is asked to stop only when `/api/health` says `name: "vnoc"` with another version. The tabs of the old server come back by themselves with the new key.
- The two times (10 and 30 minutes) are options, so that a test does not wait. No environment variable for them.

**The shell**
- *Use Here* connects again. The tab that had the project then shows it.
- `editor.untrusted` and `editor.coreStopped` become `{ notice, text }`. A tab that connects later is told what still holds. *Trust This Folder* writes `trusted` in `projects.json` and starts the core again, and `initialize` reads it each time. The call tree that was refused is then drawn with no other click.
- `{ trust }` and `{ tryAgain }` come from the shell's own buttons only. A message of a page is always `{ page, message }`, and nothing a page posts may become one of these. With a test.
- `Cross-Origin-Opener-Policy: same-origin` on every HTML answer that is not a frame.
- A command in a sentence (`vnoc ui`) is shown as code, not with its backticks.
- A server that stopped: "V-NOC stopped. Run `vnoc ui` to start it again.", and it tries on.

**The tests**
- Every row of S4's "Done when" in `06-steps.md` that S4a did not do: two `vnoc ui` at the same moment, one server, and the log of the first is whole; a port that is taken by something else; a `server.json` left by a crash; a server of another version (a pretend one); `stop` leaves no process; a core that was
  killed. Also: the two times; a `vnoc ui` in a folder inside a project opens the project; `vnoc ui stop` when nothing runs; a home folder that cannot be written gives a sentence, not a stack.
- In the browser, with a picture of each: the list with a project that is *not found*, and *Remove*; from the list to a project and back; *Use Here* in both directions; a Rust call tree that is refused, *Trust This Folder*, and the tree; a core that stays down, and *Try Again*. The thirteen of S4a still pass.
- **A server in the background outlives a test that fails.** So each test has its own `VNOC_HOME`, stops its server in `after`, and the run fails if a process of ours is left. Never look for processes by the name `vnoc` alone: the person's own editor has some. `~/.config/vnoc` must not exist because of you.

**Do not** build S5 or later: no menu, no messages in general, no log viewer. Do not touch `host/`, `extension/`, `webview/` or `shared/`; if you must, stop and say why. No new package. In `crates/`, only the two commands and their tests.

**Tests, once, after the last commit:** `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test -p vnoc` in the main workspace, once; `pnpm typecheck`; the unit tests of `ide` and `host` (they were 59 and 188); `cargo build`, `node ide/scripts/programs.mjs`, `pnpm -r build`, then the browser test, twice,
one after the other.

**Do not push.** Leave no server, core or browser running.

**Report:** the commits with `git show --stat`; the test numbers; the pictures, by path, after you looked at each one yourself; for each row of "Done when", the name of its test; how long `vnoc ui` takes with no server and with one that runs; what is different on Windows and only CI can show; anything the plan has
wrong or does not say.
