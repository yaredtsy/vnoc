# 29 · build 02. Phase 0: the checks

```
phase 0
├── TK0   eight checks, no product change
│   ├── 1  the common folder
│   ├── 2  watching the store
│   ├── 3  two writers
│   ├── 4  as built, measured
│   ├── 5  the agents' own flags and hooks
│   ├── 6  the plan file's form
│   ├── 7  the fixture
│   └── 8  a big store
└── where the answers go
```

## TK0 Eight checks (no product change)

One example program, `crates/vnoc/examples/tasks_checks.rs`, with a subcommand per check that a program can make (as
`tours_checks.rs`: it can use the library, the driver and the sample, and it is kept for measuring again), and three checks made by
hand. Nothing under `crates/vnoc/src/`, `extension/`, `webview/` or `shared/` changes.

| # | Check | How | Decides |
|---|---|---|---|
| **1** | **the common folder** | `tasks_checks place`: makes its own repositories in a temp folder. For each of: a main checkout · a linked worktree (`git worktree add`) · a submodule · a bare repository with one worktree · a folder with no git · a repository with no commit yet: find the common folder **by reading files only** ([`../storage/01`](../storage/01-where-it-lives.md) §2) and compare with `git rev-parse --git-common-dir`; find the worktree's own git folder and compare with `git rev-parse --git-dir`; find the main checkout from a linked worktree. Then: write `vnoc/tasks/x` in the common folder and `vnoc/here.toml` in a linked worktree's git folder, and run `git gc --prune=now`, `git worktree prune`, `git fsck`, `git status`; then `git worktree remove`. **Expected:** the six agree; the store survives all; `git status` and `fsck` say nothing; `here.toml` is gone after `worktree remove` and only then | D3. If a folder of ours in `.git/` is touched by any of these: the store moves to the main checkout's `.vnoc/local/tasks/` and D3 is decided again |
| **2** | **watching the store** | **by hand**, in an Extension Development Host: a `FileSystemWatcher` on one file, `<common folder>/vnoc/tasks/rev`, (a) with the main checkout opened (the file is under the opened folder, inside `.git/`), (b) with a linked worktree opened (the file is outside the opened folder). Write the file from a terminal; count the events. And read `extension/src/core.ts`: how `.vnoc/**` is watched today and what would be added | whether the extension watches `rev`, or the core polls it (one `stat`, every second, only while a window has the tree open) |
| **3** | **two writers** | `tasks_checks race <dir>`: two copies of itself; each, 200 times: take the lock (`userdata/lock.rs`'s loop), rewrite one `task.toml` atomically, add one line to one `log.jsonl`, add one to `rev`. A third reads all three in a loop. **Expected:** 400 whole lines, `rev` = 400, no read ever failed or saw half a file. macOS here. **Windows:** TK2's race test runs in CI there and is the answer | the lock's wait time; whether `rev` is inside the lock |
| **4** | **as built** | `tasks_checks built <repo> <base> <head>`: `git diff --name-only`; for each file `git show <base>:<file>` → `outline_text(file, text)` → a hash per def (`tours/hash.rs`); the same for the file on disk; match by ID then by address. **[measure]** on httpx (the project the other measures use): a range of commits that changes about 5 files, and one that changes about 20; median of 5. **And on TypeScript**, V-NOC's own `extension/` and `webview/`: the same two ranges; that no program is opened for it (the driver's `vnoc/test/stats` counts opens: it must stay 0); a `.tsx` file at the base; and that a def's hash is the same before and after an ID is written into the JSDoc block above it. Then by hand what it gives for: a file added · deleted · renamed (`git mv`) · a function moved between files · a change only in the imports · a file with no driver · a file that does not parse at the base. And **landed**: for 50 nodes, each one's hash on the main branch against a kept hash | D25: computed on every look (under a second for 20 files) or only at `finish` and kept. What the *rest of file* row needs from the outline. How landed is done ([`../model/03`](../model/03-needs-flags-experiments.md) §1) |
| **5** | **the agents' own flags and hooks** | **by hand**, with the programs installed here, in a scratch repository. Fill the table of [`../agents/03`](../agents/03-agent-and-model.md) §3 with what is true, and for each program **the variables its commands see, and whether their standard input is a terminal** (who a command is by rests on it: [`../storage/02`](../storage/02-the-files.md) §6). Measured already: Claude Code started through its SDK sets `CLAUDECODE=1` and `AI_AGENT`, and its commands have no terminal on standard input; the `claude` command in a terminal is not measured. **Claude Code:** a run with a prompt and no window; `--model`; the session's id in the output; continuing by that id; then four hooks, each printing its standard input to a file: session start (is the model there?), after a tool, before an edit (is the file's path there? can the hook put a line in front of the model? can it refuse?), stop (can it make the agent go on, and what does a second stop do?). What a hook's failure does to the session. Which environment variable tells a command that it runs inside the agent. The time limit of one command (for `wait`). **Codex:** the same questions; whether it has hooks at all. **One more** (Gemini CLI or opencode): the first three questions | [`../agents/01`](../agents/01-reaching-the-agent.md) §3 and §4 as written, or changed. 27's TI0 asks the same of `wait` and of a run with no window: one answer serves both, written in both |
| **6** | **the plan file's form** | two small parsers in `tasks_checks planfile` (not the product's): flat TOML with keys ([`../agents/02`](../agents/02-commands.md) §4) and nested JSON, tried on the plan's example. The form is flat TOML; what agents write the first time is measured at TK11 ([`03`](03-phase-1-files-and-commands.md)), with real agents | the form of the plan file, and the number for `why-min-words` |
| **7** | **the fixture** | copy the playground's Minicart into a temp folder: the Python driver outlines every file (`vnoc tree`); `pytest` passes; the addresses the plan of the playground's `03-phases.md` §3 names are found by `vnoc show` (but the ones the plan creates). `OrderRequest.total`: is a method or a property a node of its own in the outline? | [`01-order.md`](01-order.md) §4. If `total` is a field and not a method, the fixture's plan says `OrderRequest` and the playground's F2 is rewritten |
| **8** | **a big store** | `tasks_checks store <n>`: write `n` task folders (a `task.toml` of 8 touches, a `log.jsonl` of 50 lines), then read every `task.toml`, parse, fold. **[measure]** `n` = 300 and 2,000, median of 9, cold and warm. Then the same, reading every log | D5: whether a one-shot command stays near the 30 ms of 21.05 §3. If 300 tasks cost more than about 20 ms: `list` and `next` read `task.toml` files only (they need no log), and that is written into TK2 |

**Beside the checks: stories on paper.** Stories 1 to 3 of [`../stories/02`](../stories/02-the-project.md) §3 are walked through
against the model files, each in a file of its own in `stories/`, with its findings. A finding you say yes to is written into the
model file it belongs to before TK1, because the first three touch the shape of a task and of a need. Story 1 is written
([`../stories/03`](../stories/03-story-1-post-and-comment.md)).

**And the guide-word sweep** ([`../stories/01`](../stories/01-stories.md) §8): for the events *take*, *finish*, *split*, *land* and
*answer*, each of the eight guide words. Every answer is a case that exists, a new case for [`../model/06`](../model/06-edge-cases.md),
or *cannot happen*, with the rule of [`../model/00`](../model/00-one-rule.md) §8 that says so.

Commits: `tasks TK0: eight checks (crates/vnoc/examples/tasks_checks.rs)`, then `docs: 29: TK0's answers`.

## Where the answers go

| Check | Its answer is written into |
|---|---|
| 1 | [`../storage/01`](../storage/01-where-it-lives.md) §2, each row of the table; README §5 |
| 2 | [`../storage/02`](../storage/02-the-files.md) §5 (`rev`); TK21 in [`05`](05-phases-3-to-5.md) |
| 3 | [`../storage/02`](../storage/02-the-files.md) §5 (`lock`) |
| 4 | [`../model/04`](../model/04-drift-and-as-built.md) §4, §5 with the numbers; [`../model/03`](../model/03-needs-flags-experiments.md) §1 (landed) |
| 5 | [`../agents/03`](../agents/03-agent-and-model.md) §3 (the table); [`../agents/01`](../agents/01-reaching-the-agent.md) §3, §4; `../../27-tours-interactive.md` §9 checks 1 – 3 |
| 6 | [`../agents/02`](../agents/02-commands.md) §4 |
| 7 | [`01-order.md`](01-order.md) §4 |
| 8 | [`../storage/01`](../storage/01-where-it-lives.md) §4 |

A check whose answer changes a decision changes the README's table (§2) in the same `docs:` commit: the row is rewritten to say
what is true now.

## What TK0 ran, and what is left

Run 2026-12-09, macOS arm64, git 2.41.0, `crates/vnoc/examples/tasks_checks.rs` (commit `tasks TK0: eight checks`), release build for the
measures. Re-run with `cargo run --release -p vnoc --example tasks_checks -- <subcommand>`; `built` and `landed` want a driver (`--driver
<path>`, the built `vnoc-driver-python` or `-typescript`).

| Check | State | Command |
|---|---|---|
| 1 the common folder | **run**; D3 holds | `tasks_checks place` |
| 2 watching the store | **by hand, not done** | |
| 3 two writers | **run**; macOS only (Windows: TK2's CI test) | `tasks_checks race /tmp/x` |
| 4 as built | **run**: Python on httpx, TypeScript on V-NOC; the seven cases; IDs in JSDoc; landed | `built <repo> <base> <head> --driver … --disk`, `built cases`, `built ids <file>…`, `built landed <repo> <kept> <main>` |
| 5 the agents' flags and hooks | **by hand, not done** | |
| 6 the plan file's form | parsers **built and tried on the plan's example**; the form is flat TOML; the agent runs are TK11's | `tasks_checks planfile [file…]` |
| 7 the fixture | **run** with `vnoc status`, `tree`, `show` and `pytest`; two findings (the `vn_logger` dependency; none for `total`) | by hand, [`01-order.md`](01-order.md) §4 |
| 8 a big store | **run**; *cold* not measured (`purge` needs root) | `tasks_checks store both` |

The httpx used is a full clone of `encode/httpx` made for this (the repository has no checkout of it: `tools/media` clones it into a temp
folder, and 21.05's was shallow, so it has no commit ranges). Nothing was changed under `crates/vnoc/src/`, `extension/`, `webview/` or `shared/`.
The stories on paper and the guide-word sweep above were not part of this run.

Next: [`03-phase-1-files-and-commands.md`](03-phase-1-files-and-commands.md)
