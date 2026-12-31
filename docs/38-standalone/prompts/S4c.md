# The prompt for S4c

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`. Do step **S4c** of `docs/38-standalone/`: close what the security review of S4 found. The work has two parts on two branches: **A** in the core, on a branch from `main`, because released versions have it too; **B** in `ide/`.

**Read first:** `docs/38-standalone/03-the-server.md` §2 to §4 (they changed), `SECURITY.md`, `crates/vnoc/src/tours/pin.rs`, `tours/{serve,act}.rs` and `cli/check.rs` where they call git, `crates/vnoc/src/project.rs`, `set_trusted` in `driver_host.rs`, `initialize` in `server/mod.rs`, `open` in `cli/project.rs`; then `ide/launcher/*.ts`,
`ide/server/{client,api,guard,main,socket,http}.ts`.

**Before you start:** on branch `ide`, `git status --short` shows only files of `docs/38-standalone/`. If it shows more, stop and say so. Commit them there first: `docs: what the review of the server found, and the prompt of S4c (38)`.

**Rules for both parts:** each commit builds and passes the tests of what it touches. Write the failing test first, and see it fail for the right reason. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line. A commit message says what the code does now; it does not describe how to attack a released
version. **Do not push anything.**

## A. No git in a folder that is not trusted

`git switch -c git-needs-trust main`. (`ide/` then shows as untracked leftovers: `node_modules`, `dist`, `.programs`. Leave them.)

**What is wrong.** The sidebar asks for the tours by itself, and a finished tour without a pin makes the core run `git status`. Git reads the folder's own `config`, which can name programs (`core.fsmonitor`, `filter.*.clean`), and runs them. The folder needs no `.git` for it: files named `HEAD`, `config`, `index`, `objects/`, `refs/` at its
top are a bare repository to git, and a downloaded zip can hold them. The core knows that the folder is not trusted, and runs git all the same.

**What it must be**
1. **Not trusted: git is never started.** `Project` carries whether the folder may choose programs. `initialize` sets it from `trusted`, the command line sets it, and the default is no. `pin.rs`'s one function that runs git takes the `Project`, not a path, and refuses there, so that no caller can forget. The refusal is a reason of its own, `untrusted`:
   "this folder is not trusted, and git can run programs the folder chooses". One source for this and `DriverHost`'s `trusted`, not two that can differ.
2. **Trusted, and the command line:** no `.git` at the git root is `NotARepository` with no git started, and every call has `-c safe.bareRepository=explicit`. `cli/check.rs` uses the same function.
3. **What a tour then says.** `pin_in_repository` is left out, as it means "not known": never `false`, which the page words as "a commit this repository does not have". No offers. A pinned tour is not said to be stale because git was not asked. Pin and commit by a person give the reason. If a type of `shared/` or a sentence of `webview/` needs the
   new reason, add it there.
4. Look for every other program that the core or a driver starts from what a folder says, and list what you find. Change nothing there without asking.

**Tests.** A folder with git's files at its top and a `.git` that is real, each with a `config` that names a script which writes one line to a file; an unpinned and a pinned finished tour. Not trusted: over `--stdio`, all requests about tours, and the file is not there. Trusted, without `.git`: not there either. The tests that count git calls still
pass. Keep the script harmless, and in the test's own temporary folder.

**Documents:** `SECURITY.md` (what Restricted Mode now also leaves out; the command line counts the folder as trusted, for git too), the `untrustedWorkspaces` description in `extension/package.json`, one sentence in `docs/26-tours/01-on-disk.md` §8 and in `docs/43-rust-driver.md` §4.2.

One or two commits. Then `git switch ide && git merge git-needs-trust`.

## B. The server of `ide/`

1. `ide: a server proves itself before it gets the token`: `GET /api/hello`, 03 §2, with no token needed: the number is in a header, 32 bytes base64url, and any other form is a 400. The answer has `name`, `version`, `stopping` and the proof, which is compared with `timingSafeEqual`. The port in the HMAC is the one of `server.json`, so an answer cannot be
   fetched from a server on another port. Everything that asks first (`findServer`) uses it. The open folders are said only with the token (`/api/health` or a better name). Test: a program on the port of a crashed server gets neither the token nor the folder's path.
2. `ide: only an exact address is opened, and it is in no list of processes`: the whole address must match `^http://127\.0\.0\.1:<port>/enter/[A-Za-z0-9_-]{43}$`, in `attach.ts` and again in `browser.ts`, which refuses anything else. macOS: `/usr/bin/osascript` with `open location "…"` on its standard input. Windows: `cmd.exe` by its full path in
   `%SystemRoot%\System32`, never a bare name, because Windows looks in the current folder first; its working folder is the home folder. Linux: `xdg-open`, as now. No test opens a real browser: test the program, the arguments and the input. Look for other programs that `ide/` starts by a bare name.
3. `ide: whose connection it is, on Linux`: `server/peer.ts`, 03 §3. The row of the client's socket: its local address is our remote port, its remote address is our port, in **both** `tcp` and `tcp6` (a client can use `::ffff:127.0.0.1`). The uid is this process's or 0. Another uid is refused like a wrong `Host`. The function takes the text of the two files, so
   that its tests run everywhere; one test with a real connection runs on Linux only.
4. `ide: the shell's own words for trust`: the sentence of 03 §4 in place of the core's, and the page of a used ticket shows `vnoc ui` as code: it is a small HTML page now, with a policy that allows nothing.

**Do not** build S5 or later, a key per project, or a new key when a ticket is used twice. No new package.

## At the end

**Tests, once, after the last commit of B**, on `ide` with A merged: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test -p vnoc` in the main workspace; `cargo build`, `node ide/scripts/programs.mjs`; `pnpm typecheck`; the unit tests of `shared`, `webview`, `extension`, `host` and `ide` (439, 981, 203, 188, 78); `pnpm -r build`; the browser
test, once, with one more case: a folder of part A, opened with nothing clicked, and its script did not run; then *Trust This Folder*, and the tour's page works. The window suite once: `env -u ELECTRON_RUN_AS_NODE pnpm --filter vnoc test`.

**The disk has about 2 GB.** Run no second `cargo` at the same time, build no release, and say so if a build fails for room. Do not delete anything of mine. Leave no server, core or browser running, and nothing under `/tmp`. Never look for processes by the name `vnoc`: my editor runs some.

**Report:** the commits of both branches with `git show --stat`; for each finding, the test that failed before and passes now, with its output from before; the test numbers; the list of A.4; what a person sees in a tour when the folder is not trusted, with a picture; what only Windows or Linux can show; anything the plan has wrong or does not say.
