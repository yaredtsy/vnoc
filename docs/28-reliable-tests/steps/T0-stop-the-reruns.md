# T0 — Stop the reruns, and find out what Windows is saying

Status: T0a `dcef5d3`, T0b `2aec1ca` (2026-11-28, local). Review found four fixes: T0a2 below. T0c waits for `probe.yml` on `main`.

## Goal
A release is no longer blocked by a flake, and no flake is hidden. The one failure that repeats (Windows, "a core that starts again") is understood.

## Why first
Today one flaky test fails the 45-minute job, and the whole workflow is run again by hand, two or three times. T1–T6 take weeks. This takes a day.

## What changes

**T0a — a failed window test is tried once more, and named (CI only).**
- `extension/src/test/suite/index.ts`: `retries: 1` when `CI` is set, 0 locally.
- The runner's `retry` event gives the test and its first error. Collect them. At the end print `FLAKY (passed on a later try):` with each title and its first error, and write the same to `$GITHUB_STEP_SUMMARY`.
- On a first failure, before the retry: print the core's log tail (`api.logTail()`), the page's errors, and the last reports of each page.
- Check that `guardTheCore` still works with a retry: a core that stopped answering must still be one failure, not a retry of every test.

**T0b — a probe job.**
- `.github/workflows/probe.yml`, started by hand (`workflow_dispatch`): inputs `os`, `suite`, `grep`, `times`.
- It builds as the `test` job does, then runs `VNOC_SUITE=<suite> VNOC_GREP=<grep> pnpm --filter vnoc test` `times` times with retries off. It does not stop at the first failure. It prints a count, and uploads each run's output.

**T0c — the Windows restart test** (after T0b is on a pushed branch).
- Run the probe: `os=windows-latest`, `suite=tour`, `grep="a core that starts again"`, `times=5`.
- Read the timeline around `Pending response rejected since connection got disposed` and the `ENOENT` on `crlf.md`.
- Decide, in this file: **product** (a request made during a restart is lost: the host must wait for the new core, or ask again) or **test** (it asks before `restartCore()` has a core that answers). A product fix goes into a 0.4.x patch.

## Done when
- A CI run where one test failed once is green, and its summary names that test.
- The probe has run 5 times on Windows, and this file says which of the two it is, with the lines that show it.

## Not in this step
No test is rewritten. The retry is a bridge: T6 takes it out.

## The honest cost
A retry can hide a real race in the product. That is why each retried test is printed, and why the ledger (T6) counts them. A test on the list twice in a week is a bug to fix, not noise.

---

## Prompt for the Sonnet session (T0a + T0b, one commit each)

```
You are working in /Users/yared/Documents/Programing/rust/vnoc on branch `reliable-tests`.
Read first: docs/28-reliable-tests/README.md, docs/28-reliable-tests/steps/T0-stop-the-reruns.md,
extension/src/test/suite/index.ts, extension/src/test/suite/util.ts, extension/src/test/runTest.ts,
.github/workflows/ci.yml (the `test` job), .github/actions/setup/action.yml.

Do T0a and T0b of the step file. Do not rewrite or move any test.

Commit 1 (T0a), files: extension/src/test/suite/index.ts (and util.ts only if needed).
- Mocha `retries`: 1 when process.env.CI is set and VNOC_RETRIES is unset; VNOC_RETRIES=<n> sets it anywhere (0 turns it off).
- `mocha.run()` returns the runner. On its "retry" event (test, err) remember the full title and err.message,
  and print at once, for that test: the first error, the core's log tail (the extension's test api has `logTail()`),
  `webviewErrors()`, and the last 5 entries of `stageDrawn()`, `toursDrawn()` and `sidebarPosts()` where the api has them.
- At the end of the run print a block `FLAKY (passed on a later try): <n>` with one line per test and its first error.
  When GITHUB_STEP_SUMMARY is set, append the same block to that file as Markdown.
- A test that fails every try is a failure as today.
- guardTheCore: a test failed at once because the core stopped answering must not be retried into a 3 s ping each time
  in a way that changes today's behaviour: one line per test, fast. Read the code, decide, and say in the commit body what you did.
- Check: `VNOC_SUITE=skeleton pnpm --filter vnoc test` is green. Then prove the retry: temporarily make one skeleton test
  fail on its first run only (a counter in the file), run with VNOC_RETRIES=1, see the FLAKY block, and remove the change.
Message: `tests T0a: on CI a failed window test is tried once more, and every such test is named`

Commit 2 (T0b), file: .github/workflows/probe.yml (new).
- `workflow_dispatch` with inputs: os (choice: windows-latest, macos-latest, ubuntu-22.04), suite (string), grep (string, may be empty),
  times (number, default 5).
- Same setup and build steps as ci.yml's `test` job up to the build (reuse ./.github/actions/setup; pin actions by the same SHAs;
  on ubuntu use `xvfb-run -a`). It does not need the Rust test steps, only what the window suite needs built
  (the core binary, the drivers, `pnpm -r build`). Read ci.yml to see what those are.
- Then a bash loop: `times` runs of `VNOC_RETRIES=0 VNOC_SUITE=… VNOC_GREP=… pnpm --filter vnoc test`, each run's output
  to `probe-<i>.log` (and to the console), never stopping at a failure. At the end print `passed X of N` and exit 1 if X < N.
- Upload the logs with actions/upload-artifact (pin by SHA, as the repo's other actions are), `if: always()`.
Message: `tests T0b: a probe job runs one window suite or test several times on a chosen runner`

Rules: stage explicit paths only (never `git add .`, never `git add docs`). No big test run between the commits.
After commit 2, once: `pnpm --filter vnoc typecheck` and `VNOC_SUITE=skeleton,bar pnpm --filter vnoc test`.
Do not push. Report: the two commit hashes, the FLAKY block you saw in the proof, and anything in the step file that did not match the code.
```

---

## Review of T0a and T0b (2026-11-28)

Good: retries only on CI or by `VNOC_RETRIES`; a stopped core is never retried (`retries(0)` in the guard); the FLAKY block goes to the console and the step summary; the probe never stops at a failure and uploads every log.

To fix (T0a2):
1. **The probe cannot run from a branch.** GitHub starts a `workflow_dispatch` workflow only when the file is on the default branch. `probe.yml` must reach `main` (with T0a, which helps releases at once). Then `gh workflow run probe.yml --ref reliable-tests -f os=windows-latest -f suite=tour -f grep="a core that starts again" -f times=5` runs the branch's copy.
2. **The diagnosis can describe the retry.** `diagnose` is not awaited and calls `activate()` first, so the retry can draw before the last 5 reports are read. Fix: get the api once in `run()` before `mocha.run`, and read synchronously in the `retry` handler.
3. **No cap.** A real break that fails 30 tests doubles to 60 timeouts and can pass the job's 45 min, losing the report. Fix: after 5 retried tests in one run, the guard gives every later test `retries(0)`, and the summary says `retries stopped after 5: this is a break, not a flake`.
4. **`ELECTRON_RUN_AS_NODE`** (set when the suite is started from a terminal inside an Electron app) makes VS Code run the workspace as a script. `runTest.ts` deletes it, as `tools/media` does.

## Prompt for the Sonnet session (T0a2, one commit)

```
You are working in /Users/yared/Documents/Programing/rust/vnoc on branch `reliable-tests`.
Read first: docs/28-reliable-tests/steps/T0-stop-the-reruns.md (the review at its end),
extension/src/test/suite/index.ts, extension/src/test/runTest.ts.

One commit, files: extension/src/test/suite/index.ts, extension/src/test/runTest.ts.
1. index.ts: in run(), before mocha.run, `const api = await vscode.extensions.getExtension("vnoc.vnoc")!.activate()`
   (run() becomes async; keep its returned promise the same). `diagnose(api, title, message)` is synchronous:
   it reads logTail, webviewErrors and the last 5 of stageDrawn/toursDrawn/sidebarPosts at the moment of the
   retry event, and prints them. No await anywhere in it.
2. index.ts: a cap. Count the tests retried in this run (a test counted once). When the count reaches 5,
   the beforeEach in guardTheCore gives every later test `test.retries(0)`. Print once, at that moment:
   `RETRIES STOPPED after 5 tests: this run is broken, not flaky`, and add the same line to the FLAKY block
   (console and GITHUB_STEP_SUMMARY). VNOC_RETRY_CAP=<n> changes the 5.
3. runTest.ts: `delete process.env.ELECTRON_RUN_AS_NODE` at the start of main(), with a one-line comment why
   (a terminal inside an Electron app sets it; VS Code then runs the workspace folder as a script).
Check: `pnpm --filter vnoc typecheck`; then prove the cap: temporarily make the 6 skeleton tests fail on their
first try (a counter), run `VNOC_RETRIES=1 VNOC_RETRY_CAP=2 VNOC_SUITE=skeleton pnpm --filter vnoc test`
from a terminal that has ELECTRON_RUN_AS_NODE=1 set (proves 3): 2 tests pass on the retry, 4 fail, and the line
is printed. Remove the temporary change. Then `VNOC_SUITE=skeleton,bar pnpm --filter vnoc test` once, green.
Message: `tests T0a2: the diagnosis is read at the failure, retries stop after 5 tests, the suite runs from an Electron terminal`
Stage explicit paths only (never `git add .`, never `git add docs`). Do not push.
Report: the hash, the output of the cap proof, anything that did not match.
```

## T0c, after T0a2

Push `reliable-tests`, open a PR with T0a, T0b, T0a2 and the docs, merge it (the retry bridge then helps every release). Run the probe on Windows from the branch (command in item 1 above). Read the five logs; write the verdict (product or test) here.

## Review of T0a2 (`e790a5c`, 2026-11-28)

Good: the diagnosis is read at the failure; the cap works (proof: 2 retried, 4 failed at once, the line printed once); `ELECTRON_RUN_AS_NODE` is deleted.

To fix (T0a3, small):
1. **A silent run.** `run()` now awaits `activate()` before mocha starts. If that throws, the whole run exits 1 with no test output (one proof attempt did exactly that, cause unknown). Catch it, print `the extension did not activate: <error and stack>`, and go on with an empty api, so every test fails with its own message.
2. **The header.** `FLAKY (passed on a later try): 0` above a `RETRIES STOPPED` line reads wrong. Make it `RETRIED: <n> tests, <m> passed on a later try`, the passed ones listed, then the cap line if it tripped. (The Markdown escaping is fine: GitHub shows `\|` as `|`.)

## Prompt for the Sonnet session (T0a3, one commit)

```
You are working in /Users/yared/Documents/Programing/rust/vnoc on branch `reliable-tests`.
Read first: the "Review of T0a2" section at the end of docs/28-reliable-tests/steps/T0-stop-the-reruns.md,
and extension/src/test/suite/index.ts.

One commit, file: extension/src/test/suite/index.ts.
1. In run(): wrap the activate() call. On an error print, before mocha starts,
   `the extension did not activate: ` + the error's message and stack, then use `{}` as the api
   (diagnose already copes with a missing function). Mocha then runs, and each test fails with its own error.
2. reportFlaky: the header is `RETRIED: <n> tests, <m> passed on a later try` (n = tests retried, m = those that
   then passed). Then one line per test that passed on a later try, with its first error, as now; then the
   RETRIES STOPPED line if the cap tripped. Printed (console and GITHUB_STEP_SUMMARY) when n > 0.
Check: `pnpm --filter vnoc typecheck`. Prove 1: temporarily make activate() fail (e.g. throw at the top of
`activate` in extension/src/extension.ts when VNOC_FAIL_ACTIVATE is set), run
`VNOC_FAIL_ACTIVATE=1 VNOC_SUITE=skeleton pnpm --filter vnoc test`: the line is printed and the tests run and fail.
Remove the temporary change (git diff must show only index.ts). Then `VNOC_SUITE=skeleton,bar pnpm --filter vnoc test` once, green.
Message: `tests T0a3: a run whose extension does not activate says so; the retry block counts retried and passed`
Stage explicit paths only (never `git add .`, never `git add docs`). Do not push.
Report: the hash, the output of the proof.
```

After T0a3: push, PR to `main` (T0a, T0b, T0a2, T0a3, the docs), merge, then T0c.

## Review of T0a3 (`2c364f4`, 2026-11-28)

Accepted as it is.
- When activation fails, the run fails once, in the root `before all` hook, after printing why. That is better than the step asked for: one failure with the cause, not one per test.
- The `RETRIED` header was not printed in a proof run. By reading: it counts the same set as the cap, which was proven in T0a2. The first CI run with a retry will show it.
- **A trap found:** `pnpm --filter vnoc test` loads the extension from `dist/` and does not rebuild it. A change to `extension/src/` (outside `test/`) is not tested until `pnpm --filter vnoc build`. T1a's prompt makes the test script build first (esbuild, about a second).

T0a, T0b, T0a2, T0a3 done. Next: push, PR to `main`, merge, then T0c.

## T0c, first probes (2026-11-28, after PR #33 merged)

- **cli "a name the binary does not know …"**, alone on Windows: **5 of 5 passed** (run 46161278807). It fails only after the cli tests before it, so it is order: an earlier test leaves `.claude` half-removed (Windows "delete pending" while another process holds it), and this test's `files()` walk meets it. A test fix, in T2 (wait until a removed folder is gone; the walk does not read what it did not make).
- **"a core that starts again"**, alone on Windows: **0 of 5**, but the probe never reached it (run 46161274922). Each run failed in the suite's `suiteSetup`: `ENOENT … ws-main\tourdemo\util.py`. `tourdemo/` is made by `makeTours()` in earlier suites of tour.test.ts, so a grep that runs this suite alone has no folder. This proves rule "every suite stands alone" (04-design §5.5, T2's `vnoc.test.reset`) and says nothing yet about Windows and the restart.
- **Next probe:** the whole tour suite, no grep, 3 runs: `gh workflow run probe.yml --ref reliable-tests -f os=windows-latest -f suite=tour -f grep="" -f times=3`. The restart test's result in each of the 3 logs is the verdict input.

## T0c verdict (run 46163456424: the whole tour suite on Windows, 3 runs, 2026-11-28)

**"a core that starts again" failed 3 of 3. It is not a flake.** It fails every time on Windows. Around it, every run logs:
- `Client is not running`, then `Pending response rejected since connection got disposed`, at the restart (requests in flight when the core stops are dropped);
- in run 3: `could not write …\.vnoc\local\tour-state\written-as-it-goes-7g6s.json: Access is denied. (os error 5)`.

Also red in the same runs: "a pinned tour whose function was edited…" and "a function deleted…" (2 of 3: the core's place is s1.b2 / s2 while the stage still draws the cover), "Write IDs on a clean tour…" (2 of 3), Next walks (1 of 3), G9 (1 of 3).

**The likely root: `write_atomic` (`crates/vnoc/src/userdata/atomic.rs`) on Windows.** It writes a temp file, then `fs::rename`s it over the target. On Windows that rename fails with "Access is denied" whenever another process has the target open without `FILE_SHARE_DELETE`. Neither Node nor Rust opens files that way: libuv's `fs__open` (`src/win/fs.c`) passes `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE` unless `UV_FS_O_EXLOCK` is asked for, and Rust's `OpenOptions` has the same default. So the holder is not VS Code's or the core's ordinary reads. It is something else (Defender, the search indexer, another tool), or V-NOC colliding with itself (below). Two more weak points:
- the temp name is `.<name>.tmp-<pid>`: two writes of the same file from one process at once share one temp file. One write can then create the temp file while the other is renaming it, and Windows refuses one of them with "Access is denied". With Node and Rust ruled out as holders, **this is now the first suspect**;
- the restart test waits for `checkFrom: "record"`. If `vnoc tour check` could not write the record (the same rename) and said nothing, the new core has no record to answer from: exactly this failure. The test's message does not say what it got instead.

**The same failure elsewhere:** rclone's forum, "Windows VFS cache: failed rename over an open handle returns success, silently losing atomic temp-rename saves" (July 2026, thread 54004). Its repro holds the target open with `FileShare.ReadWrite` and no `FileShare.Delete`, then `MoveFileEx(MOVEFILE_REPLACE_EXISTING)` fails with "Access is denied". rclone's worse bug was logging the error and returning success. The maintainer's fix: first make the error visible, then rename with `FileRenameInfoEx` + `FILE_RENAME_FLAG_POSIX_SEMANTICS`. For us:
- the POSIX-semantics rename is already what Rust's `std::fs::rename` uses on Windows, and our toolchain is 1.94.1. (the PR merged 2024-12-22, milestone 1.85.0). It still failed, so whatever blocked it held the file without `FILE_SHARE_DELETE`, or the failing call was not the rename at all (the temp file's create, in the collision above). The retry stays, but the unique temp name may be the real fix;
- "make the error visible" is the part that matters most: a save that failed must never look like it worked. T0d's first commit does both.

**This is a product bug, not only a test bug.** A Windows user whose editor or antivirus has `.vnoc/` files open loses tour state writes. It goes in a 0.4.1.

## T0d — atomic writes that work on Windows (prompt for the Sonnet session, two commits)

```
You are working in /Users/yared/Documents/Programing/rust/vnoc on branch `reliable-tests`.
Commit locally; do NOT push. Stage explicit paths only (never `git add .`, never `git add docs`). Never edit docs/.
Cargo env for every cargo call: CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only.
Read first: docs/28-reliable-tests/steps/T0-stop-the-reruns.md from "T0c verdict" to the end;
crates/vnoc/src/userdata/atomic.rs; every caller of write_atomic under crates/vnoc/src/tours/ (the tour-state
file, the record of a check); the `vnoc tour check` command; extension/src/test/suite/tour.test.ts, the test
"a core that starts again: …".

Commit 1 — write_atomic on Windows.
- The temp name is unique per write: pid plus a process-wide counter (AtomicU64), so two writes of one file
  at once never share a temp file.
- The rename is retried when it fails with PermissionDenied (Windows: ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION),
  with a short backoff (e.g. 10, 20, 40 … ms, about 2 s in all). Other errors fail at once. On a final failure
  the temp file is removed, and the error names the target.
- Find where a failed write of a tour's state or of a check's record is swallowed (logged, ignored, or `let _ =`).
  A command (`vnoc tour check`, `go`, …) whose write failed exits non-zero with the error; the core's answer
  says the state could not be saved. List every place you changed.
- Tests in atomic.rs:
  - two threads write one target 200 times each: no error, the file is one of the two contents, no temp file left.
    This is the test of the first suspect; it runs everywhere, and Windows CI is where it counts.
  - #[cfg(windows)], a holder WITHOUT delete sharing (not Node: libuv and Rust both share delete; this stands for
    an unknown holder such as a scanner):
      OpenOptions::new().read(true).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE /* 0x1 | 0x2, no DELETE */).open(&target)
    via std::os::windows::fs::OpenOptionsExt. Two cases:
      short hold: the handle is dropped after 500 ms on another thread; write_atomic meanwhile succeeds through the retry;
      long hold: the handle is held past the retry budget; write_atomic RETURNS AN ERROR naming the target, the target
      keeps its old bytes, and no temp file is left. (A save that failed never looks like it worked.)
    (They run on CI's Windows job; on this Mac they compile out.)
- Each retry is logged once to stderr with the step that failed (temp create, write, or rename) and the error,
  so a CI log shows which call Windows refused.
Message: `vnoc: an atomic write on Windows waits for a reader that holds the file, and a failed state write is said`

Commit 2 — the restart test says what it saw.
- In "a core that starts again", the wait for "the record's answer" fails with the checkFrom of every drawing
  after the reopen, and the output of `vnoc tour where <id> --json` and of `tour check` (its exit code too).
- The restart: `api.restartCore()` resolves only when the new core has answered `vnoc/ping`. If it already does, say so.
- On Windows only, when that wait fails, the test runs Sysinternals `handle64.exe -accepteula -nobanner <path>` on the
  tour's state file and its record, and prints the output (every process that has them open). The binary is not on
  GitHub's runners: probe.yml downloads it (https://download.sysinternals.com/files/Handle.zip) into a tools folder and
  passes its path in VNOC_HANDLE_EXE; without that variable the test skips this part. It runs 20 s after the write
  failed, so an empty answer means "gone by then", not "nobody".
Message: `tests T0d: the restart test names what it got instead of the record`

After the last commit, ONCE: cargo test -p vnoc --lib --tests --no-fail-fast; clippy -D warnings; fmt --check;
extension tsc; VNOC_SUITE=tour once. No VSIX.

Report: the hashes and `git show --stat`; every place a write failure was swallowed and what it does now;
the test results; `git status --short`.
```

After T0d: push the branch, then the probe on Windows again (the whole tour suite, 3 runs). Green: open the PR and ship 0.4.1. Still red: the new message says what the record was instead, and that decides the next step.

## Review of T0d (`6acd04b`, `49e0586`, 2026-11-28)

Accepted.
- `write_atomic`: unique temp name (`.<name>.tmp-<pid>-<n>`); the whole attempt (create, write, permissions, rename) retried about 2 s, Windows only, on `PermissionDenied` or raw 5/32/33 (Rust leaves a sharing violation unnamed); each retry one stderr line with its step; a final failure removes the temp file and names target and step. Windows only is right: on Unix a refused write is final.
- No write error was swallowed in Rust. The real silent loss was elsewhere: `rewrite_state` read an unreadable state file as empty, so the next write erased the place or the check. It now fails, said (`the state of tour <id> could not be saved: …`). This is the "never looks like it worked" rule, found where we did not look.
- `api.restartCore()` did not wait for the new core; it now pings it. That alone could explain a Windows-only "the record's answer" timeout (a slower restart), so the probe has two candidate fixes to judge, not one.
- Known cost: a busy write sleeps on its thread up to 2 s, with the tour locks held. Only on Windows, only while something holds the file. Accepted.

Next: push `reliable-tests`, probe the whole tour suite on Windows ×3. Green: PR (T1a, T1a2, T0d, docs), merge, 0.4.1. Red: the new failure text says which call Windows refused, or what the core answered instead of the record.

## How other tools write state files on Windows (research, 2026-11-28)

Read from source with `gh` (Claude Code from its issue logs only: it is closed source).
- **Codex** (`codex-rs/utils/path-utils`, `write_atomically`): temp file, then `std::fs::rename`. It does not use `tempfile::persist`, because `persist`'s `MoveFileExW` refuses a target a reader holds; PR openai/codex#60872 (2026-11-11). No retry. Hot data is append-only JSONL (rollouts, history); `auth.json` is guarded by a lock file.
- **Claude Code**: temp file `.claude.json.tmp.<pid>.<hash>` + rename, under a `.claude.json.lock` directory. Windows users still log `EPERM … rename` (issue #103091: 56 in one afternoon, and 1,243 temp files left behind) and a lock that gives up and writes anyway.
- **pi**: sessions are append-only JSONL; `auth.json`/`settings.json` are rewritten in place under a `proper-lockfile` lock, with no rename at all. It retries `EPERM` on Windows only, 5 times, for a "delete pending" lock folder.
- **OpenClaw** (`@openclaw/fs-safe`): temp + rename, writers to one file serialized in the process; a rename retry exists but is off by default.
- **graceful-fs** (npm's fs layer): on win32 the async `rename` is retried on `EACCES`/`EPERM`/`EBUSY` for up to **60 s** ("some Windows Anti-Virus … may lock files for up to a minute").
- **Git for Windows** (`compat/mingw.c`): POSIX-semantics rename first, then a retry on sharing violation / access denied with delays 0, 1, 10, 20, 40 ms, then asks the user. Its comment: "we cannot assume that Git is the only one accessing files, and other applications may not set FILE_SHARE_DELETE. So we have to retry."
- **Rust**: `std::fs::rename` falls back to the POSIX-semantics rename on access denied (what we use); `tempfile::persist` and `atomicwrites` do not, and none of them retry.

What it says about V-NOC:
1. We already do what Codex switched to (`std::fs::rename`, not `persist`), plus what git and graceful-fs add (a Windows-only retry). 2 s sits between git (71 ms, then a prompt) and graceful-fs (60 s).
2. Removing the temp file on a final failure matters: Claude Code's users collect thousands of them.
3. The common way to keep a hot file out of this problem is to **not replace it at all**. Codex and pi append to JSONL for anything written often. A tour's `.jsonl` already appends. The one hot file that is replaced is `.vnoc/local/tour-state/<id>.json`, rewritten on every move of the reader (every Next). Making it append-only (one line per change, the last line wins, compacted now and then) would take the busiest write off the rename path. That changes a file of the on-disk format (01-on-disk), so it is the user's call, and it waits for the probe's verdict.

## The probe after T0d (run 46172447906, Windows, whole tour suite ×3, 2026-11-28)

**1 of 3 passed** (before T0d: 0 of 3). Run 2 was fully green (84 passing).
- **No write was refused.** Not one `vnoc: writing … retry` line, no "Access is denied" in any run. The atomic-write fix stays (it is right, and the silent state loss it found was real), but it is **not** what fails the restart test.
- **"a core that starts again" failed in runs 1 and 3, and now says why:** `checkFrom of every drawing of the tour after the reopen: ["memory"]` (run 3: `["memory","memory","memory"]`), and `restartCore returned after the new core answered vnoc/ping`.
- `handle64` exited 1 with no output, both times. Nothing usable from it.

**What "memory" means:** `Source::Memory` (`tours/check.rs`) is "the answer the running core gave last time". A new core has no memory until it has answered once. So the new core *did* answer this tour from the record (or a check) first, to someone else, and the page only ever saw the second answer. The test's own comment names the race: "the page and the host both ask for the tour … a second asked while it was being answered may be the core's memory". There is also the TOURS list: after a restart the host asks for the list again, and "a list that is asked for checks the rows it holds, and the core then remembers the answer". On Windows those asks reach the new core before the page's.

**Verdict: a test that asks for an order nobody promises.** What the product promises is "after a restart, the tour is answered without reading any source file". The test asks for "the page's drawing says `record`", which only holds when the page asks first. On Windows it usually does not.

**The fix (T0e):** assert the promise, not the order. After the reopen: no drawing says `check`, the route says changed, and the new core made **0 checks** (`TourServer::checks_made()`, today read only by Rust tests). The window test reads that count through the test API. Then "memory" is fine, because 0 checks means the first answer was the record.

Still open, for later steps: "a function deleted…" (run 1) and "most of a pinned tour is about older code…" (run 3) each failed once, both with `Client is not running` / `Pending response rejected since connection got disposed` logged just after. They go on the ledger for T3/T4.

## T0e, after a second review (2026-11-28)

Taken in:
1. **"0 checks" is only as strong as the counter.** Every source read for a tour's answer should go through `check::check` with its `Reader`. A valid record is `stat`s only, and a stale one goes to `need` and `check_needed`, which is what `answers` counts. T0e lists every path that reads a source file to answer a tour, and confirms each one is counted. A Rust test: a stale record (the file's size or mtime changed) moves `checks_made()` from 0 to 1.
2. **Accepting "memory" must not accept a wrong answer.** The reopened drawing's checked-at time equals the state file's `check.at`, and its stop states match the record (`s1` changed).
   - Can a fresh core's memory hold anything but a record or a check? No. `held.answers` is written in one place only (`serve.rs`, after `resolve` and `check_needed` in `answers`). The host never sends cached answers back. T0e confirms this with a comment at that line.
3. **The test-only surface is small and marked.** A request only the test API calls (`vnoc/debugCounts` or similar, documented as not part of the protocol) is preferred. A `debug` object on an existing answer is the fallback.
4. **Optional proof of the diagnosis:** after the restart, the core logs (stderr, once) which request got the first answer for the tour. One probe run then shows whether the list or the host asked first.
5. **`Client is not running` is a bug to find, not flakiness.** It goes in T3/T4: something still uses the old client after a restart, and it could affect users.

## Review of T0e (`a615284`, `87f98c8`, 2026-11-28)

Accepted.
- The audit found two uncounted source reads: `vnoc/tourPin` and the finish (through `pin_finish` → `check_placed`) are now counted as checks. `vnoc/tourCode` (drawing a stop's lines) is counted apart, as `codeReads`: it answers no freshness question, so it does not belong in "0 checks". The review's worry was right: the counter had gaps, in pin and finish rather than in the restart path.
- The Rust test covers no record (1 check), a valid record (0), memory (0), and a stale record (exactly 1, then valid again).
- `vnoc/debugCounts` `{ checks, codeReads }` is test-only, documented as not part of the protocol, and called only by `api.coreChecks()`.
- The restart test asserts 0 checks, no "check", `checkAt` equal to the state file's `check.at`, stop states matching the record, and the route says changed. `stageDrawn` carries `checkAt` and `stopChecks` for that.
- Sonnet added, then removed, an assertion that the list makes no check. Right to remove it: the suite's other tours have no record, so the list checks them (12). The asked rule, 0 checks before the list, stays.
- **A trap seen again:** run 1 failed on a stale webview bundle. `pnpm test` in `extension` builds the extension, not the webview. It goes in T2: the window suite's script builds every package it runs.
- "a pinned tour whose function was edited…" timed out once locally, as on Windows. It stays on the ledger (T3/T4) and was not looked into.

Next: push, Windows probe ×3. Its stderr has `vnoc: first answer of tour <id>: <method>`, which settles who asks first.

## The probe after T0e (run 46177551870, Windows, whole tour suite x3, 2026-11-28)

0 of 3 runs green, but **"a core that starts again" passed 3 of 3**. Each run failed on one other test: "a diagram that does not parse...", "the same edit in a tour that is not pinned...", "Write IDs on a clean tour...".

What the log shows:
- **Two of the three have no message.** Both died as `Timeout of 60000ms exceeded`. Waits are multiplied by 3 on CI (T1a), Mocha's limits are not: 20 s becomes 60 s and 30 s becomes 90 s, inside a 60 s test. This is a fault of T1a's design. The cause of these two is unknown.
- **Write IDs:** "2 stops are not found in the code now". The test writes the file and asks at once, with no wait for the core's index. Seen in 4 earlier Windows runs.
- **Error 2 (file not found) on `tour-state/written-as-it-goes-*.json`**, at the same place in the suite, for the same tour, as the error 5 of run 46163456424. The root `setup` of tour.test.ts runs before every test and removes every file in that folder, the core's temp files included. That is the likely cause of both errors (not yet proven).

Corrections to what this file says above:
1. **The "product bug" of T0c's verdict is not shown.** Both write errors sit where our own setup deletes the files. "A Windows user loses tour state" and "it goes in a 0.4.1" are withdrawn. T0d's unique temp name and retry stay as hardening.
2. **"No write was refused" (after T0d) is not shown either.** The core's stderr goes to the V-NOC output channel, not to the CI log: retry lines could not have appeared. Only "no write failed for good" is supported. For the same reason there is no `first answer` line here, so who asks first is still unproven.
3. **T0d's two Windows-only Rust tests have never run.** The probe runs no cargo test, and CI runs on a PR or on main only.
4. **"Client is not running" did not come before the two failures it was tied to.** In both probes it is logged at the restart test, after them, and when that test passes. The stacks are `Tours.list` and `restartCore`: requests dropped by the restart the test itself asks for. Unhandled rejections to tidy, not shown to fail anything.

Worth a real look: in runs 46163456424 and 46172447906, three failures have **the core at s1.b2 / s2 while the stage last drew the cover**, page errors empty. The click reached the core; the page reported no drawing of the step. `stageDrawn` is held back until the code has come, so either the code's answer was late or lost, or the page was stuck. If stuck, users can meet it. T0f's message decides.

## T0f and T0g, after a second review (2026-11-28; replaces the first T0f prompt)

Decided:
1. **A wait ends before Mocha's limit** (the smaller of its scaled deadline and 2 s before the limit); Mocha's limits are not scaled. Taken from the review. Each suite file is its own bundle and Mocha restarts its timer on `this.timeout(n)`, so the limit is shared through globalThis and read on every turn.
2. **Only the core removes its files:** `vnoc/debugResetTours`, under `ToursLock` (cross-process, taken by every state write), debug builds with VNOC_TEST_RESET=1 only. This closes the file race. It does not stop a request already in flight from writing a state after the reset: that is T2's `settled`.
3. **Write IDs: a product fix (T0g), and no wait in the test at all,** so there is none to remove later. The test stays able to fail until T0g is in. The index keeps no `[size, mtime]` (only a tour's check record does, and a new file has none): T0g re-reads the stops' files instead of comparing.
4. **The folder removed under a write** (T0g): `write_atomic` already makes a missing folder at the start of a write; the gap is one removed during it.
5. **`rust` input on probe.yml:** the Windows Rust tests run without a PR.
6. **A rule for these files:** a cause is written as a finding only with a log line or a reproduction; otherwise "unknown" or "suspected".

### T0f prompt

```
You are working in /Users/yared/Documents/Programing/rust/vnoc on branch `reliable-tests`.
Commit locally; do NOT push. Stage explicit paths only (never `git add .`, never `git add docs`). Never edit docs/.
Cargo env for every cargo call: CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only.
Every commit message ends with: Co-Authored-By: Claude <noreply@anthropic.com>
Build core, webview and extension before any window run. Nothing a user can see changes in this step.
Do not call anything a product bug, or name a cause, without a log line or a reproduction: write "unknown" instead.
Read first: docs/28-reliable-tests/steps/T0-stop-the-reruns.md, "The probe after T0e" to the end;
extension/src/test/suite/util.ts, index.ts; tour.test.ts (the root `setup`, stageShows); extension/src/report.ts (LogTee);
webview/src/tour/Stage.tsx (`codeDrawn`, the stageDrawn effect), webview/src/tour/stage/useWritten.ts;
crates/vnoc/src/tours/store.rs (rewrite_state, the state files), crates/vnoc/src/userdata/lock.rs (ToursLock),
crates/vnoc/src/server/mod.rs (`test_millis`, `debug_counts`), .github/workflows/probe.yml.

Commit 1 — a failure always says what it waited for.
- A wait ends at the smaller of its own scaled deadline and 2 s before the running test's (or hook's) Mocha limit, in
  `until`, `waitFor` and `shows`. Mocha's limits are not scaled. If the limit cut the wait short, the message says so:
  `… (cut to 41 s by the test's limit; the wait allows 90 s)`.
- How the wait knows: Mocha restarts its timer in `Runnable.prototype.resetTimeout` (on a promise test's return, and on
  each `this.timeout(n)`). In index.ts wrap it to record when the limit will strike, and give the running runnable
  through globalThis (each suite file is its own bundle, so a module variable in util.ts is not shared). Read it on
  every turn of the loop, not once at the start: the first wait of a test can begin before the timer does. Hooks count.
  A limit of 0 means none. A small test of its own: a never-true wait of 20 s in a test limited to 5 s fails with the
  wait's message.
- When a window test fails, print once the last 200 lines of the V-NOC log (LogTee, through the test API; the core's
  stderr is in it).
- stageShows' message also says what the page waits for: its step; whether the view, the code and the `tourCode` answer
  have come (asking / answered / error); `codeDrawn`; `ticketKnown`. A test-only note from the Stage, sent when these change.
- probe.yml: a boolean input `rust` (default false): first `cargo test -p vnoc --lib --no-fail-fast`; with `times: 0`,
  only that.
Message: `tests T0f: a failed wait speaks before Mocha's limit, and says what the page and the core were doing`

Commit 2 — only the core removes the core's files.
- A test-only request `vnoc/debugResetTours`, documented like `vnoc/debugCounts` as not part of the protocol. It removes
  the tour state files under `ToursLock` (the lock every state write takes) and forgets what the core remembers of them
  (places, answers), so the next answer is as if they had never been there. It refuses unless the build has
  debug_assertions AND VNOC_TEST_RESET=1 is set (runTest.ts sets it): no release build can delete state this way.
- Rust tests: it removes and forgets; it refuses without the variable; a thread writing one state 200 times while another
  resets 200 times gives no write error.
- The root `setup` in tour.test.ts calls it (through the test API) instead of removing files. Check every other place in
  the suites that deletes under `.vnoc/local` while the core runs; list them, change only those that hit tour-state.
- A request already in flight may write a state again after the reset. Not solved here (T2's `settled`); say if you see it.
- Do NOT add a wait to "Write IDs on a clean tour…": T0g fixes the product instead.
Message: `tests T0f: the core resets its own tour state for a test, under its lock`

After the last commit, ONCE: cargo test -p vnoc --lib --tests --no-fail-fast; clippy -D warnings; fmt --check; extension and
webview tsc and units; `CI=1 VNOC_RETRIES=0 VNOC_SUITE=tour`.

Report: hashes and `git show --stat`; one real example of the new failure message (plant a fault, then revert it); the
other deletions you found; the runs' results; `git status --short`.
```

(The T0g prompt is below, rewritten after T0f.)

After T0f: push; `rust` probe once on Windows, then the tour suite x3. After T0g: the same, then the PR.

## T0f reviewed; a wrong check that sticks (2026-11-28)

**T0f (`4bde905`, `eefcdf7`) accepted**, the reset's forgetting of answers included. It exposed a fault; it did not make one. Not read line by line: the claims were checked against the probe's log and the reproduction below.

**Probe (run 46183837338, Windows, tour suite x3): 0 of 3.** "a function deleted..." failed 3 of 3 with the same assertion as on the Mac (3 of 3). Run 2 also failed "called on line N..." and "a pinned tour whose function was edited...". The restart test, Write IDs, the diagram test and "the same edit..." passed 3 of 3. The `rust` probe was not run: T0d's Windows tests have still never run.

**Product bug, reproduced** on the Mac with the built core (HEAD `eefcdf7`) and a stand-in editor, no VS Code:
1. The core is ready; a tour has stops on `keep`, `gone`, `after` of one file.
2. `gone` is deleted from the file. Before the core is told, `vnoc/tour` is asked: s2 and s3 "changed".
3. `vnoc/filesChanged` is sent. 3 s later `vnoc/tour` still says s2, s3 "changed", **from the record**; `vnoc tour check` says the same; `vnoc tour check --again` says the truth: s2 gone, s3 fine.

4 of 4 that way, 3 of them with no test-only request. Control, told before the first ask: right (s2 gone).

Why: `check_placed` finds functions in the index (old) and compares them with the file on disk (new), then records the result under the **new** file's size and time, so the record counts as valid until the file changes again. `files_changed` names this hazard in a comment and guards only its own path. The same code is in the v0.4.0 tag (read, not run).

Not shown: how often a user meets it (a tour first opened between an edit and the core's reading of it), and whether pin can be affected.

**The stuck page:** the new message rules one idea out. In run 2 the page was not waiting for code (`view: answered, code: none, codeDrawn: true, step: null`): it was on the cover and had nothing to draw. In one test the core was at s1.b2, in the other the core was at the cover too. Cause unknown. T0h: the message lists the actions sent with their tickets and the places the page was told of.

### T0g prompt (two commits)

```
You are working in /Users/yared/Documents/Programing/rust/vnoc on branch `reliable-tests`.
Commit locally; do NOT push. Stage explicit paths only (never `git add .`, never `git add docs`). Never edit docs/.
Cargo env for every cargo call: CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only.
Every commit message ends with: Co-Authored-By: Claude <noreply@anthropic.com>
Name no cause without a log line or a reproduction: write "unknown" instead. A gap: take the smallest option and list it.
Read first: docs/28-reliable-tests/steps/T0-stop-the-reruns.md, "T0f reviewed; a wrong check that sticks" to the end;
crates/vnoc/src/index/build.rs (`refresh`), index/mod.rs (`files`); tours/check.rs (`check_placed`, `Files::look`, `valid`,
`fresh`); tours/serve.rs (`answers`, `check_needed`, `drop_answers_reading`); server/mod.rs (`files_changed`, its comment);
server/index.rs (`update`); server/tours.rs (the callers, `tour_ids`, askAgain); tours/act.rs (`placed_check`, `write_ids`).

Commit 1 — a check never mixes an old index with a new file.
- Red first (tests/lifecycle.rs): core ready; a finished tour on keep, gone, after (in one file, in that order); delete
  `gone` from the file and tell the core nothing; ask `vnoc/tour`; then send `vnoc/filesChanged`, wait for the index, ask
  again. Today: s2 and s3 "changed", both times, the second from the record. Wanted: s2 gone and s3 not stale in EVERY
  answer given (or "ask again"), and no state file ever holds "changed" for them.
- The index keeps, per file, the size and changed-time taken BEFORE the driver read it (as `Files::look` does).
- A check compares them, for every file it looked at, with what it saw on disk. Any difference (also: a file there the index
  does not know, or the reverse): the index is behind, and that result is not recorded, not remembered and not answered.
- The core then reads those files with the existing update (`Work::Files`) and checks again, once. Still behind: "ask again"
  (data.askAgain), as for a build not finished. Never hold a tours lock, the write lock or the index lock across the update;
  take `one_at_a_time` as `update` does. `vnoc/tours` must not update once per tour: collect the files, update once.
- The same rule for every caller of a check: pin and finish (`placed_check`) and the CLI (its index is fresh: a file edited
  between its build and its check is the same case). List each caller and what it does when behind.
- A file the driver cannot outline must not loop: its size and time are kept too.
- Do not change the window test "a function deleted…", nor what `debugResetTours` forgets.
Message: `vnoc: a tour's check waits for the index to have read the files it compares`

Commit 2 — Write IDs reads the tour's files first.
- `vnoc/tourIds`, before any lock: if a written stop's file differs from what the index read (commit 1's comparison), update
  those files; then go on as now. A failed update is that error or "ask again", never "not found". Check no path takes
  `one_at_a_time` after `attaching` or the write lock.
- Red first (lifecycle): a new file the core is told nothing of; a finished tour on its functions by the CLI;
  `vnoc/tourIds` writes both IDs. A second: an edit that moves a known function down; the ID line lands on the function.
Message: `vnoc: Write IDs reads the tour's files before it looks for their functions`

After the last commit, ONCE: cargo test -p vnoc --lib --tests --no-fail-fast; clippy -D warnings; fmt --check; build all, then
`CI=1 VNOC_RETRIES=0 VNOC_SUITE=tour`.

Report: hashes and `git show --stat`; both red outputs; the callers and what each does when behind; the lock order; the time
of `vnoc/tours` before and after on the sample with nothing changed; the runs' results; `git status --short`.
```

T0h, after it: the stuck page's message (above), and the folder removed during a write (`write_atomic`).

## T0g reviewed (`dadb8c5`, `eeb4cc2`, `07cdae1`, 2026-11-28)

The Rust diff was read. The fix is right: the index keeps what `stat` said before the driver read a file, and a check whose files differ from that is not recorded, remembered or answered; the files are read once (one update for all tours) and the check is made again. The red test is the reproduction, now green. The change to `tour_pin_on_uncommitted_work...` is right: the test edited files without telling the core and asserted that the index never moved.

No old record needs repair: v0.3.1, the last release, has no tours.

**Windows Rust tests: run for the first time, green** (run 46188401201 at `eefcdf7`, so before T0g): 590 passed, both held-file tests among them.

Found by reading, not reproduced; both go in T0h:
1. **A failed update passes as a done one.** `read_files` returns nothing, and the callers then pass `settled: true`. A known file is still found behind; a **new** file counts as out of scope, so a check could record "gone". The comment on `read_files` says otherwise.
2. **Import with ids = always:** `after_end` edits the source files, then pins under the same locks with `settled: false`: its own edit should leave the index behind and the pin refused. T0g made this one worse: before, the pin went on (with the old index).

Accepted: one "ask again" for a request with two behind tours; a second check on a `check_all` retry. The moved-functions test was green before the change: why is unknown.

### T0h prompt (two commits)

```
You are working in /Users/yared/Documents/Programing/rust/vnoc on branch `reliable-tests`.
Commit locally; do NOT push. Stage explicit paths only (never `git add .`, never `git add docs`). Never edit docs/.
Cargo env for every cargo call: CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only.
Every commit message ends with: Co-Authored-By: Claude <noreply@anthropic.com>
Name no cause without a log line or a reproduction: write "unknown" instead. A gap: take the smallest option and list it.
Read first: docs/28-reliable-tests/steps/T0-stop-the-reruns.md, "T0g reviewed" to the end; crates/vnoc/src/server/index.rs
(`update`, `read_files`), index/mod.rs (`behind`), server/tours.rs (`answers_with`, `tour_pin`, `pin_once`, `tour_ids`, the
import handler, `after_end`); webview/src/tour/Stage.tsx, extension/src/tours.ts (places), tour.test.ts (toCover, stageShows).

Commit 1 — two holes of T0g. Each has a red test first; if a test is green before the change, say so and keep it.
- `settled` means "the index has just read these files", but `read_files` returns nothing when its update failed or timed
  out, and the callers pass `settled: true` all the same. A NEW file then counts as out of scope, and a check can record
  "gone" for it. Make `update` / `read_files` say whether it worked; a failure is "ask again" (tours, tour, tourCalls, tourPin,
  tourIds) and records nothing. Fix `read_files`' comment. Test: an update that cannot finish (`update_limit` in a unit test,
  as server/index.rs already does), a new file, `vnoc/tour`: askAgain, no check in the state file.
- Import: `after_end` writes ID lines into source files (ids = always) and then pins under the same locks with
  `settled: false`, so its own edit should leave the index behind and the pin refused. Let the attach mutex and the write lock
  go before the pin; read the files; pin as `vnoc/tourPin` does (`pin_once`, one retry). Before the IDs, and before the locks,
  compare and read the stops' files as `tour_ids` does. Test: [tours] ids = always, commit = always, an import of a tour on
  functions with no ID: both IDs are written AND the tour is pinned.
- A CLI test of a check whose file is edited after the index is built, if there is a seam for it; if not, say so.
- files_changed's comment says which path guards what now.
Message: `vnoc: a failed read of the files is "ask again", and an import pins after it lets its locks go`

Commit 2 — the stuck page says how it got there (tests and test API only).
- In runs 46163456424, 46172447906 and 46183837338 the stage stays on the cover after a click; in some the core's place moved.
- Keep, per tour, in the test API: each stage action sent (name, ticket, when), when the page said `handled`, each `vnoc/tourGo`
  (what was asked, what the core answered, when), and each place the host told a page (tourPlaceChanged or an answer). In
  stageShows' failure message: the last 15 of these for that tour, in time order, in ms before the failure.
- The page's `stageWaits` note also carries the place the page holds.
- `toCover` and the `jump:` clicks of tour.test.ts await their ticket (stageClick's promise); change nothing else in the tests.
Message: `tests T0h: a stage that does not move says what was sent, handled, asked and told`

After the last commit, ONCE: cargo test -p vnoc --lib --tests --no-fail-fast; clippy -D warnings; fmt --check; extension and
webview tsc and units; build all; `CI=1 VNOC_RETRIES=0 VNOC_SUITE=tour`.

Report: hashes and `git show --stat`; each red output; one example of the new message (plant a fault, revert it); the runs'
results; `git status --short`.
```

Left for later: the folder removed during a write (`write_atomic`).

## T0h reviewed (`d39dcac`, `191749e`, `c1afaba`, `1869be6`, 2026-11-29)

Accepted; the Rust diff was read. Both holes had a red test: the failed read recorded "Gone", and the import was refused with "the index has not read orders/service.py".

**Product bug, reproduced in two halves** (not end to end in a window):
1. **The core** (`target/debug/vnoc`, stand-in editor): `vnoc/tour` sent together with `vnoc/tourGo s1` answers with the place before the move, after the move's answer: 200 of 200 in either order of sending; medians 17.5 ms for the read, 5 ms for the move. Control, the read sent after the move's answer: 0 of 200.
2. **The host and the page** (the real `Tours` class, a fake core): an answer like that is taken as it is. Re-read in flight during a move: the pages are told cover -> s1 -> **cover**. First read in flight: the move's answer is dropped, the pages end on **cover**. The page's own read (`get`, then `loadTour`): the host holds s1, the page ends on **cover**. Nothing corrects it until something else changes.

It fits the runs where the core was at s1.b2 / s2 and the stage on the cover. That it is their cause is not shown. A user meets it when a move overlaps a read of the tour: the tour has just been opened, or a file or the agent changed it. How often: unknown.

**The red test on the Mac** (`stageClick again` never handled): a different thing. The stage is mounted by the page after the context opens, and `on` keeps nothing for a listener that comes later. Suspected, not shown; T0i's trail shows it. The answer to Sonnet's options: neither a wait for the cover nor a sleep; the action waits until the stage says it listens.

### T0i prompt (two commits)

```
You are working in /Users/yared/Documents/Programing/rust/vnoc on branch `reliable-tests`.
Commit locally; do NOT push. Stage explicit paths only (never `git add .`, never `git add docs`). Never edit docs/.
Every commit message ends with: Co-Authored-By: Claude <noreply@anthropic.com>
Name no cause without a log line or a reproduction: write "unknown" instead. A gap: take the smallest option and list it.
Read first: docs/28-reliable-tests/steps/T0-stop-the-reruns.md, "T0h reviewed" to the end; extension/src/tours.ts (`sync`,
`get`, `go`, `refresh`, `placeChanged`, `setPlace`, `take`) and tours.test.ts; webview/src/tour/store.ts; webview/src/tour/
Stage.tsx (the viewCommand effect); extension/src/extension.ts (stageAction); tour.test.ts (openTour, toCover).

Commit 1 — an older place never replaces a newer one.
- Red first, in tours.test.ts with a fake core whose answers the test lets go one by one:
  A. a re-read is in flight, `go` is answered s1, then the re-read answers with the old place: the pages must end on s1
     (today: cover -> s1 -> cover), and must still get whatever else that answer brought (a new title).
  B. the first read is in flight, `go` is answered s1, then the read answers cover: the pages must end on s1 (today: cover).
  C. `get` while the first read is in flight, the read answers, `go` answers s1, then get's own answer is cover: the page
     must not end on cover (today the host holds s1 and the page shows cover).
  D. `vnoc/tourPlaceChanged` (the agent's `vnoc tour go`) in place of `go`, for A and B.
  E. a failed `go`, and a tour closed and opened again meanwhile: no place of the one is given to the other.
- The host: a read answered after a move was asked, answered or told since the read was sent does not decide the place. Its
  other content is taken with the place held, and the tour is read again once no move is in flight, so the host always ends on
  the core's word. A move answered before any view is held is not dropped. The reads must not loop: one more per burst of moves.
- The host's `get` for the open tour waits for the host's own read instead of sending a second one.
- The page: store.ts drops loadTour's answer when a `tour` event for that tour came after it asked (a unit test; make the
  decision a pure function if the store cannot be loaded by `node --test`).
- The core is not changed: a read that overlaps a move may answer either place.
Message: `tours: an answer that was on its way during a move does not take the reader back`

Commit 2 — a stage action waits for the stage to listen (tests and test API only).
- "a pinned tour whose function was edited…" fails each run: `stageClick again` was never handled. `on` is a plain window
  listener with no buffer, so an event sent before the Stage subscribes is lost; a person cannot click a stage that is not there.
- The Stage posts a test-only note when it subscribes to viewCommand (tour id) and when it stops. stageAction sends when the
  stage of the open tour listens; until then it waits, inside the ticket's limit. The trail has "stage listens / stopped", so
  the next run shows whether that was it. If the stage listened before the click was sent and it is still not handled, STOP and
  report the trail: the cause is something else.
- With no tour open it sends at once, as now. No other change to the tests, no sleep, no resend.
- List the product's own senders of `viewCommand` that may send before their page listens (vnoc.tourShowDocs sends after
  showCanvas with no wait; showToursOf waits for the side bar). Do not change them: say which a user could lose, and how.
Message: `tests T0i: a stage action is sent when the stage listens, and the trail says so`

After the last commit, ONCE: extension and webview tsc and units; build all; `CI=1 VNOC_RETRIES=0 VNOC_SUITE=tour`, 3 times.

Report: hashes and `git show --stat`; the red outputs of A–E; the trail of one `stageClick again` after openTour; the list of
senders; the 3 runs; `git status --short`.
```

## T0i reviewed (`a65f6e8`, `9e4db36`, `b444e28`, 2026-11-29)

**Accepted.** The T0i prompt above was replaced before it was run: it left the core alone, its case E dropped a move of the same tour opened again, and its waiting clicks could land in a later test. The one that ran added: the core reads the place last; moves and reads of a tour one at a time; a waiting stage action is cancelled with its tour.

Checked, beyond reading the diffs:
- **The core:** with `git` slowed to 1 s, a move sent 800 ms into a read was overwritten by it, 5 of 5, before `a65f6e8`. Its Rust test is green.
- **The host:** a random simulation (a core with delayed, refused and "ask again" answers; moves, agent moves, edits, close and reopen, core restarts; the page's own reads, with the page's rule written into it). Old `tours.ts` (`1869be6`): 181 of 2000 orders end wrong. New: 0 of 4000. The orders are invented, so 181 of 2000 is not how often a user meets it.
- **16 mutations of the new host:** 11 fail a unit test. Of the 5 that do not, 2 change nothing in 3000 random orders either (`reading.moving`, `moving.has` in `overlapped`: each is covered by the number). 3 are real and have no test: T0i2.

Three small things for T0i2:
1. **Guards with no test:** the read made once more when overlapped (38 of 3000 wrong without it), a late read told by the object (14), the read started when the last move ends (64). F does not pin the second.
2. **A read of the old core that is waiting to ask again asks the new core too** (reproduced: 2 reads sent for 1; its answer is dropped).
3. **`stageTicket` answers the last ticket given**, and since T0i a ticket can be given and still wait. A stage that mounts then labels its first drawing with an action it has not handled. From the code; no test is known to fail by it.

The red test on the Mac: the trail shows the click was asked 65 ms before the stage listened, and was handled once it waited. That the stage was late because the test before closes the canvas: not shown.

**T1a2 (`7c04405`, `3b4d367`) reviewed: accepted**, with 3 above. The classification of G9 and "Esc closes the tour's context…" is not in the repo.

Not shown: that the reproduced bug is the cause of the Windows runs. No probe has run since T0h's trail.

### T0i2 prompt (one commit)

```
You are working in /Users/yared/Documents/Programing/rust/vnoc on branch `reliable-tests`.
Commit locally; do NOT push. Stage explicit paths only (never `git add .`, never `git add docs`). Never edit docs/.
Every commit message ends with: Co-Authored-By: Claude <noreply@anthropic.com>
Read first: docs/28-reliable-tests/steps/T0-stop-the-reruns.md, "T0i reviewed" to the end; extension/src/tours.ts (`read`,
`startRead`, `go`, `restarted`), tours.test.ts (from "T0i:"); extension/src/extension.ts (stageAction, stageTicket).

- tours.test.ts, one test each; each must FAIL with its guard removed (do it, quote the failure, put it back):
  1. `open.again = true` in `overlapped`: a read is overlapped by a move and the core's place is another one by then: the pages
     end on the core's.
  2. `this.open !== open` in `read`: the first opening's read answers (and, second case, fails) after the second opening's read
     was taken: the pages are told nothing by it, and no read is sent for it.
  3. the startRead at the end of `go`: a read is overlapped, the move ends after it: one more read is sent and its content taken.
- A read that waits to ask again stops when it is not the one in flight: `stillWanted` is `open.reading === reading` too. Red
  first: the core starts again while the read waits; the new core is sent one read, not two, and the waiting words are cleared.
- `stageTicket` answers the last ticket SENT to a page, not the last given (a waiting or cancelled one was not sent). No test
  of it is needed if there is no seam; the test "a page that opens again keeps counting…" must stay green.
Message: `tours: the guards of T0i have tests; a read of the core that went does not ask the new one`

Then ONCE: extension tsc and units; build all; `CI=1 VNOC_RETRIES=0 VNOC_SUITE=tour`.
Report: hash and `git show --stat`; each failure with its guard removed; the run; `git status --short`.
```

## T0i2 reviewed (`35036bb`, 2026-11-29)

**Accepted.** The guards were removed again, one at a time: 1 and 3 fail a test, and so does the "ask again" fix. The prompt was wrong about 2: what had been removed in the review was the whole condition (both halves, replaced by the id); the object half alone changes nothing, as Sonnet reported, and the two new tests pin the pair.

One gap, not blocking: the other half, `open.reading !== reading`, is needed and has no test. A read of the old core that **fails** after the new core's read was taken leaves the pages on "unreadable" without it (reproduced; with it, they stay on the new core's place). Its test goes with the next commit that touches `tours.test.ts`.

Next: push; the Windows probe (tour x6, Rust); the PR.
