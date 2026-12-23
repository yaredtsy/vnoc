# 29 · build 01. The order of work

```
order of work
├── 1. the increments, and what you do by hand after each
├── 2. rules for every step
├── 3. the module                    where each thing goes in crates/vnoc/src/tasks/
├── 4. the fixture
├── 5. what each step leaves working
└── 6. what must be decided before which step
```

On the branch `tasks-plan`, the one this folder is written on, with `main` merged into it. Each step is one commit and leaves the branch green.
The order is D26: **a thing is built with its screen, and you use it by hand before the next thing is started.** The screens draw
what the core gives them (P1), so a file's format may still change under them until TK11.

## 1. The increments

An **increment** is one thing you can do that you could not do before, built through every layer it needs: the core, the command,
the screen. It ends with **you, by hand**: you use it, and what was slow, unclear or missing is written as rows of §6. Those rows
are read before the next increment starts, and may change which one it is.

| # | You can | Steps | File | By hand, you |
|---|---|---|---|---|
| done | write a plan as one file, read it, approve it, send it back, drop it, from a terminal | TK0 – TK6 | [`02`](02-phase-0-checks.md), [`03`](03-phase-1-files-and-commands.md) | |
| **1 see** | open the TASKS tree in the sidebar, and one task's panel. Nothing can be changed there yet | TK21 (the requests of the tree and the panel only), TK22, TK23 | [`05`](05-phases-3-to-5.md) | load a plan of a hundred tasks or more, of a project of yours. Find one task. Read its brief. Say what you looked for and did not find |
| **2 decide** | approve, send back and drop on screen; the list *Your turn* | TK24 | [`05`](05-phases-3-to-5.md) | approve one plan on screen and one in a terminal; send one back with a line |
| **3 edit** | on screen: add a task, edit its title, why and plan, move it, restore a deleted one | TK24a | [`05`](05-phases-3-to-5.md) | reshape a plan on screen: add a leaf, edit a why, move a task under another parent |
| **4 the look** | read a task's panel drawn from its parts, not from the lines a terminal prints; one look for a task on every surface (marks, chips, rows), and a legend | TK38 (piece A), TK38a | [`05`](05-phases-3-to-5.md) | open three tasks. Can you read a brief without reading every word? |
| **5 the page** | open **V-NOC Tasks**: the focus, the List, search; the panel on its right | TK33a, TK33b, TK33 (piece B1) | [`05`](05-phases-3-to-5.md) | open `pnpm tasks:try --big` (about 200 tasks). Find three tasks: by focus, by search, by group |
| **6 overview** | the Overview: where the project, or one part of it, stands, on one screen | TK38b (the panel as blocks, and what increment 5 owed), then TK33c, TK33d (piece B2), TK33e | [`05`](05-phases-3-to-5.md) | say where the project stands from the Overview alone, and what you looked for that is not there |
| **7 planned code** | see the code a plan will make: ghosts in the structure and on the canvas, `▣ n` on real nodes, the selected task lighting its nodes; from a node, its tasks | TK9, TK25a, TK25, TK25b (piece C) | [`03`](03-phase-1-files-and-commands.md), [`05`](05-phases-3-to-5.md) | open a plan of new code and find where each piece will be. Pick a file and say what is planned in it |
| **8 order, backlog** | see what comes after what, and the longest chain; write ideas and rank them | TK34a, TK34b, TK34 (piece D) | [`05`](05-phases-3-to-5.md) | write five ideas, rank them, have one planned. From the Order, say which leaf to start first and why |
| **the one rule, again** | work with the same plans and fewer things to learn: no units, steps, ripples or types; a description at every level; then kinds with their icons (in the configuration, the default ones too), documents with any names, the child limit; `main` merged in; HTML documents for people | FR1 – FR8, M1, FR9 | [`06`](06-the-one-rule-again.md) | after FR9: the tree, the Overview, the Board and the Order on Miniblog and on `--big`; give tasks kinds, add one of your own, open an HTML document |
| **9 work** | watch an agent take leaves and finish them on the Board; take one yourself by a drag | TK7, the first page of the skill (of TK10), piece E | [`03`](03-phase-1-files-and-commands.md), [`05`](05-phases-3-to-5.md) | give a small approved plan to a real agent and watch the cards move. Note each time you had to open a terminal |
| **10 answer, review** | answer a question and review a leaf, on the page | TK8, TK26, piece F | [`03`](03-phase-1-files-and-commands.md), [`05`](05-phases-3-to-5.md) | answer one question; pass one leaf; send one back, without leaving the page |
| **■ stop 1** | **a feature of a real project of yours: planned by an agent, worked leaf by leaf, reviewed on screen, in one checkout** | the rest of TK10, TK6a, TK10a, TK11 with TK28, then TK11a | [`03`](03-phase-1-files-and-commands.md), [`05`](05-phases-3-to-5.md) | a day of real work is the test. It says whether to go on, and with what |
| **11 and on** | the Timeline, the Insights and the Agents view (piece G), once a day of real work gives them something to draw; then one piece of two worktrees at a time, each with its screen: the settings (TK12, and their page of TK27) · branches and flags (TK13, TK14, and the flag of TK27) · drift (TK16, and its strip of TK27) · as built (TK17, and the Insights' *planned and as built*) · experiments, the merge, work with no task, beats (and the Agents' *quiet*), hooks (the rest of [`04`](04-phase-2-two-worktrees.md)) | piece G, TK12 – TK19a | [`04`](04-phase-2-two-worktrees.md), [`05`](05-phases-3-to-5.md) | after a day of real work: read back what happened from the Timeline alone. The rest chosen and ordered from what stop 1 showed. A piece nobody missed is not built |
| **■ stop 2** | **two agents in two worktrees; you are told where they meet, what drifted, and what each built against its plan** | TK20 | [`04`](04-phase-2-two-worktrees.md) | story 3, with two real agents |
| **starting agents** | `▶` makes the worktree and starts the agent and model you picked | TK29 – TK32 | [`05`](05-phases-3-to-5.md) | |
| **beyond** | the answers that were cut; another machine; generated boards and saved views | TK36, TK37 | [`05`](05-phases-3-to-5.md) | |

```
 done           1 see          2 decide   3 edit    4 the look   5 the page   6 overview
 TK0 … TK6  ─▶  TK21 TK22  ─▶  TK24   ─▶  TK24a  ─▶  TK38      ─▶  piece B1  ─▶  piece B2  ─┐
                TK23                                                                       │
                you look       you look   you look   you look     you look     you look    │
  ┌────────────────────────────────────────────────────────────────────────────────────────┘
  └─▶  7 planned code   8 order, backlog   9 work             10 answer, review   ■ stop 1
       TK9 TK25      ─▶ piece D         ─▶ TK7, skill p.1  ─▶ TK8 TK26        ─▶  TK10 TK6a TK10a
       piece C                             piece E            piece F             TK11 + TK28
       you look         you look           you look           you look            a day of real work
```

**Between increment 8 and increment 9 comes [`06`](06-the-one-rule-again.md)**: FR1 to FR9 (with M1, `main` merged in) bring the built code to the model as it
is since 2026-12-19, so that TK7 is built on a claim on any task and not on a unit.

The pieces A to G and their order are [`../screens/02`](../screens/02-the-screens-plan.md) §10.

A step keeps its number and its text; only its place in the order is here. A step of the screens is written out, in the form of
[`03`](03-phase-1-files-and-commands.md), when its increment is next.

**Stories** ([`../stories/01`](../stories/01-stories.md)), written and generated, are how the design is tested, and three small steps are theirs:
**TK6a** the model's runner (no disk), **TK10a** the commands' runner, both before stop 1, and **TK19a** the same with branches
(before stop 2). The events of a story are added to the runner by the step that builds their verb, or by TK6a for the verbs built before it.

## 2. Rules for every step

- **The rule is [`../model/00`](../model/00-one-rule.md).** A step that finds itself writing the same thing once for a leaf, once for a
  step and once for a unit has missed it: closing is one function (`tasks::act::close`), what holds for a task is one walk
  (`tasks/told.rs`), an answer is one verb and one record.
- **Stage files by path.** Never `git add .` or `git add docs`. Do not touch `docs/futureplan/`.
- **One coding session in this checkout at a time.** A step that should run beside another gets its own worktree.
- **No logic in TypeScript** (P1, [`../screens/01`](../screens/01-first-screens.md) §6).
- **Nothing outside `crates/vnoc/src/tasks/` and `cli/task/` learns the files' formats** ([`../storage/02`](../storage/02-the-files.md)
  §7 rule 6). `tasks/place.rs` is the only file that knows where the store is.
- **Every call of git is in `tasks/git.rs`** (from TK13), with its arguments built there and nowhere else, as `tours/pin.rs` does.
  Before TK13 nothing in `tasks/` starts a process, except the check of a leaf (`tasks/check_run.rs`, TK7).
- **Tasks ask a driver for outlines and text, never for a call tree** ([`../model/01`](../model/01-task-and-touch.md) §3). In a TypeScript
  project a call tree loads a whole program; nothing in phases 1 to 3 may start one.
- **Whether a node exists is asked through `tasks::code::Code`** and nowhere else. No other file of the module touches the index.
- **Computed things are never written** ([`../storage/02`](../storage/02-the-files.md) §2). A step that wants to store a number, a
  flag or a *waiting* writes the thing it is computed from instead.
- **A refusal has every reason at once, and names the command that would work** ([`../agents/02`](../agents/02-commands.md) §2).
- **A task never moves the index's revision.** A write to the store sends `vnoc/tasksChanged` (TK21) and starts no index update
  (tours D12, the same rule).
- **Checks per commit, light:** `cargo test -p vnoc --lib tasks` (the module's unit tests, and only them) and `cargo test -p vnoc --test task` when
  `crates/` changed, with the Python driver built first or `VNOC_DRIVER` set; `cargo clippy -p vnoc` on the step's commit.
  **The full suites, once:** `cargo test --workspace`, `cargo clippy --workspace` and `pnpm -r test` after the **last** commit of a
  phase, never per commit.
- **A test that needs git** makes its own repository in a temp folder, as `tests/cli.rs` does for `check --changed`. The sample is
  run as a copy outside this repository (its git root would be this one).
- **Golden files** (`crates/vnoc/tests/golden/task-*.txt`, `.json`) are regenerated with `VNOC_BLESS=1 cargo test -p vnoc --test task`
  and read before they are committed.
- A step that settles a `[check]` or a `[measure]` writes the answer into the file that asked, in the same commit or a `docs:` commit
  after.
- **A step of a screen names the section of `design/` or of [`../screens/02`](../screens/02-the-screens-plan.md) it must look like**,
  its report has a screenshot of what was built, and the review puts the two side by side ([`../screens/02`](../screens/02-the-screens-plan.md) §4).
- **A step that changes a screen ends by running `tools/tasks-try`** (from TK24): a copy of Miniblog with its plans, left ready in
  `../vnoc-tasks-try/miniblog`, and the one line that opens it in the dev build. The report gives that line, so the screen can be
  tried by hand on the data the tests used.
- **Spec gaps go into these docs, not into silent choices.** A step that finds this folder wrong or silent stops and says so.
- **A finding needs evidence:** a log line or a reproduction. "It is probably the watcher" is not a finding.
- No version bump. The feature is not tied to a release.

## 3. The module

```
crates/vnoc/src/tasks/
├── mod.rs
├── id.rs           TaskId · making one                                   TK1
├── task.rs         task.toml ⇄ TaskFile (toml_edit) · Touch · Role       TK1
├── address.rs      a touch's address · kinds · what a ghost may be named TK1
├── log.rs          the records of log.jsonl · parse_line · print_line    TK1
├── plan.rs         files → Plan: the tree, the numbers, the problems     TK1
├── place.rs        where the store is                                    TK2
├── store.rs        read · write under the lock · rev · trash · journal   TK2, TK2a
├── who.rs          who a command is by · the names                       TK2, TK7
├── code.rs         trait Code: is this address in the code · over Index  TK3
├── ghost_tree.rs   the ghost tree: built in memory, laid over the index   TK3
├── compute.rs      ghosts · needs · order · ready · waiting · roll-up    TK3
├── why.rs          the check of a why                                    TK3
├── told.rs         the one walk: rules, skills, run, when, context       TK3
├── brief.rs        the brief, as data and as text                        TK4
├── rules.rs        the rules that always hold, one function each         TK6a
├── turn.rs         Your turn                                             TK4
├── plan_file.rs    the plan file → tasks, all or nothing · the answer    TK5
├── similar.rs      the same address, the same name                       TK5
├── edit.rs         add · edit · move · need · export · import            TK5
├── act.rs          the state machine, no disk · close · answer           TK6
├── work.rs         next · note · step · touch · finish · hand-back       TK7
├── inbox.rs        what the holder has not read · read first             TK19
├── check_run.rs    running a check                                       TK7
├── commits.rs      commit points: the tasks with commit · the message    TK7
├── ghosts.rs       ghosts as entries · what stands on the code · the lens  TK9, TK25a
├── when.rs         families · names · presets · the floors               TK5 (a stub: what `balanced` says), TK12
├── git.rs          every call of git                                     TK13
├── flags.rs        the five planned meetings · their answers             TK14
├── drift.rs        seen · base · the seven situations · checked/         TK16
├── built.rs        planned and as built · adds checked                   TK17
├── merge.rs        parked flags · main moved · the merge leaf            TK17a
├── untasked.rs     work with no task · adopt                             TK17b
├── beat.rs         beats · quiet                                         TK18
├── hook.rs         vnoc task hook <event>                                TK19
└── serve.rs        the views the extension asks for                      TK21

crates/vnoc/src/cli/task/
├── mod.rs          the subcommands' table                                TK4
├── read.rs         list · show · turn · outline · check · config · built  TK4, TK12, TK17, TK18
├── notes.rs        the project's notes, given to tasks/told.rs            TK4
├── plan.rs         plan · add · edit · move · need · export · import     TK5
├── you.rs          approve · send-back · pass · answer · give · take · stop · drop · keep · delete · restore   TK6, TK8, TK14, TK15
└── work.rs         next · note · touch · ask · answer · finish · hand-back · wait · hook   TK7, TK8, TK14, TK16, TK19
```

Each file's top comment names the section of this folder it implements, as the tours' files do.

## 4. The fixture

**Miniblog, built**: the project of [`../stories/02`](../stories/02-the-project.md) §2, with its code. The stories grow Miniblog from an
empty repository; the tests of phases 1 and 2 need code that exists, so that a `changes` or a `reads` has a real node. It has every trap
of `stories/02` §2: `create_app` that every part adds to, `Post` read by every part, `Post.body` used in about twelve places, numbered
migrations, a TypeScript client.

| | |
|---|---|
| **the code** | `crates/vnoc/tests/fixtures/miniblog/`, written in TK3a: `blog/models/` (`base.py::Model` · `user.py::User` · `post.py::Post`, with `body` · `comment.py::Comment` · `tag.py::Tag`) · `blog/store/` (`base.py::Store` · `memory.py` · `posts.py::save_post`, `get_post` · `comments.py` · `users.py`) · `blog/api/` (`app.py::create_app`, which registers every router · `posts.py` · `comments.py`) · `blog/feed.py` (`build_feed` · `rank_posts`) · `blog/text.py` (`clean_text`) · `migrations/` (`0001_users.py` · `0002_posts.py` · `0003_comments.py`) · `web/` (`types.ts`: `interface Post` · `api.ts`: `PostQuery`, a class with a getter and a setter `word`, and `fetchPosts`, which keeps the search word in it · `PostList.tsx` · `index.ts`) · `tests/`, one file per part · `requirements.lock`. `pytest` passes with nothing else installed |
| **the plan** | `crates/vnoc/tests/fixtures/miniblog-plan/`: three units as three plan files, each description written by hand |
| | **likes** (`likes.toml`, new code): 1 *Store likes*: 1.1 `+ blog/models/like.py::Like` · 1.2 `+ blog/store/likes.py::save_like` (reads `Like`) · 1.3 `+ blog/store/likes.py::count_likes` (reads `Like`) · 2 *Show them*: 2.1 `+ blog/api/likes.py::like_post` (reads `save_like`), its ripple `⊕ blog/api/app.py::create_app` (tie `list`) · 2.2 `✎ blog/feed.py::rank_posts` (reads `count_likes`) |
| | **follows** (`follows.toml`): B.1 `⊕ blog/models/user.py::User` (a field `follows`) · B.2 `✎ blog/feed.py::build_feed`: only the posts of users one follows (reads `User`, `Post`) · B.3 `+ tests/test_feed.py::test_feed_follows` |
| | **rename** (`rename.toml`): C.1 `✎ blog/models/post.py::Post`: `body` becomes `text`, **the field only**: `Post.to_dict` keeps the key `body`, so the API and the TypeScript client do not change; its ripple `with`, `names = "body"`: every node that reads or writes the field (`update_post`, `show_post`, `search_posts`, `rank_posts`), with `ok = { wide-ripple = "…" }`. The nodes that only name the word (`create_post`'s request field, `build_feed`'s response key, a column, the tests' keys) are not in it |
| | where they meet (TK14): **F1** *both change* `rank_posts` (likes 2.2, and a node of the rename's ripple) · **F2** *read while changed*: follows B.2 reads `Post`, which C.1 changes |
| **a store, made** | tests make their store by running `plan` on those files. No store is committed: the format is free to change until TK11 |
| **for unit tests** | `tasks/compute.rs` and `tasks/flags.rs` are tested on plans written as Rust tables in the test, with a `Code` that is a list of addresses: no disk, no driver |

**Checked** (TK3a, 2026-12-12, macOS arm64; the fixture of commits `tasks TK3a: the Miniblog fixture` and `tasks TK3a: a getter and a setter in web/api.ts, the fixture's #2`: the counts below are of the second). Everything was run in a copy
outside this repository (`/tmp/tk3a-work2/miniblog`, its own `git init`: the repository's git root would otherwise be this one), with
`vnoc 0.5.0` (a debug build of this branch, at `tasks TK3c`), and the two drivers built at this version, `cargo build --release --offline` in
`drivers/python` (9 min 28 s) and `drivers/typescript` (3 min 46 s). Below, `$PY` and `$TS` are those two `vnoc-driver-*` files.

| Check | Command | Answer |
|---|---|---|
| **pytest, only pytest installed** | `python3 -m venv /tmp/tk3a-venv && /tmp/tk3a-venv/bin/pip install pytest`, then `/tmp/tk3a-venv/bin/pytest -q` in the copy | **13 passed**, with `pip list`: `iniconfig 2.3.1`, `packaging 26.4`, `pluggy 1.7.0`, `Pygments 2.21.0`, `pytest 9.2.0` (and nothing else: `requirements.lock` is that list). `pytest.ini` has `pythonpath = .` and `testpaths = tests`: the one file beyond the layout above, so that `pytest` finds `blog/` with no package install and no `__init__.py` (the folders are namespace packages) |
| **the whole project** | `VNOC_DRIVERS="$PY:$TS" vnoc status`, then `vnoc tree --depth 1` | `7 folders · 30 files · 10 classes · 66 functions`; drivers: python 0.5.0 read 26 files, typescript 0.5.0 read 4 files |
| **`vnoc tree`, Python** | `VNOC_DRIVER=$PY vnoc tree <folder> --depth 0`, for each folder | `blog/` 3 folders · 15 files · **7 classes · 39 functions** · `blog/api/` 3 files · 11 functions · `blog/models/` 5 files · 5 classes · 8 functions · `blog/store/` 5 files · 2 classes · 17 functions · `migrations/` 3 files · 6 functions · `tests/` 8 files · 14 functions. With the Python driver alone, `status` says `6 folders · 26 files · 7 classes · 59 functions` (it does not read `web/`) |
| **`vnoc tree`, TypeScript** | `VNOC_DRIVER=$TS vnoc tree web --depth 0` and `vnoc tree web --depth all --flat` | `web/` 4 files · **3 classes · 7 functions**: `api.ts` 1 class (`PostQuery`) and 6 functions (`routes."/posts"`, `routes."/comments"`, `PostQuery.word`, `PostQuery.word#2`, `fetchPosts`, `fetchComments`) · `types.ts` 2 classes (`Post`, `Comment`: the interfaces are of the kind `class`) · `PostList.tsx` 1 function (`PostList`) · `index.ts` no node (the re-exports are not outlined) |
| **a name defined twice: `#2`** | `vnoc show 'web/api.ts::PostQuery.word'`, `vnoc show 'web/api.ts::PostQuery.word#2'` (both drivers) | both found, exit 0: `web/api.ts::PostQuery.word` **lines 11-13** (`get word(): string {…}`, the getter) and `web/api.ts::PostQuery.word#2` **lines 15-17** (`set word(value: string) {…}`, the setter); `web/api.ts::PostQuery` is the class, lines 8-18. The field `text` and `const query = new PostQuery()` are no nodes |
| **the addresses the plans name that exist** | `vnoc show <address> --no-code`, each | all found, exit 0: `blog/api/app.py::create_app` (lines 10-14) · `blog/feed.py::rank_posts` (4-6) · `blog/feed.py::build_feed` (9-11) · `blog/models/user.py::User` (class, 4-7) · `blog/models/post.py::Post` (class, 4-13) · `blog/api/posts.py::create_post` (6-13) · `blog/text.py::clean_text` (1-3) · `tests/test_posts.py::test_create_post` (9-13); and `tests/test_feed.py`, the file the follows plan adds a test to, and the folders `blog/models`, `blog/store`, `blog/api` |
| **the ones the plans create** | the same | none is there, exit 2: `blog/models/like.py::Like`, `blog/store/likes.py::save_like`, `blog/store/likes.py::count_likes`, `blog/api/likes.py::like_post` → `error: no file blog/…`; the files `blog/models/like.py`, `blog/store/likes.py`, `blog/api/likes.py` → `error: no file …`; `tests/test_feed.py::test_feed_follows` → `error: no node at tests/test_feed.py::test_feed_follows` (its file is there, it is not) |
| **`Post.body`, named in how many nodes** | `vnoc grep 'body' --names` | **15 nodes · 18 hits** with both drivers; **13 nodes** in Python: `create_post`, `update_post`, `show_post`, `Post.__init__` (2 hits), `Post.excerpt`, `search_posts`, `rank_posts`, `build_feed`, `migrations/0002_posts.py::upgrade`, and in the tests `new_post` (2 hits), `test_create_post`, `test_update_post` (2 hits), `test_show_post`; and 2 in TypeScript: `web/PostList.tsx::PostList` and `web/types.ts::Post`. `tests/snapshots/feed.json` is not found (a file with no driver is not searched) though it has `"body"` in it |
| **the callers of `clean_text`** | `vnoc grep 'clean_text' --names` | `create_post`, `update_post`, `create_comment`, and `test_clean_text`; the three files that import it are listed as *outside any def* (their `import` line) |

What the stories say of `web/api.ts` ([`../stories/02`](../stories/02-the-project.md) §2), as `vnoc` reads it:

- **`web/api.ts::PostQuery.word#2` is the fixture's name defined twice**: `PostQuery.word` (lines 11-13) is the getter and `PostQuery.word#2` (lines
  15-17) the setter, and `vnoc show` finds both. `fetchPosts` has `fetchPosts(): …` and `fetchPosts(word: string): …` as overload signatures and a
  body, and **is one node, `web/api.ts::fetchPosts`, lines 22-29: there is no `fetchPosts#2`** (`vnoc show 'web/api.ts::fetchPosts#2'` → `no node`,
  with *did you mean* the first). The TypeScript driver makes `#2` for a second declaration that has a body, and does not count an overload
  signature (in a probe outside the repository: two `function twice() {}` give `twice` and `twice#2`).
- **`routes."/posts"` is a node only when the member is a function** (`"/posts": () => "/posts"`): with string values, `routes` has no
  nodes at all. The fixture has it as a function, and `vnoc show 'web/api.ts::routes."/posts"'` finds it.

What the fixture adds to the layout above: `pytest.ini`, `tests/snapshots/feed.json` and `web/package.json`, `web/package-lock.json` (from
the traps of `stories/02` §2: the lock file is a lock for no dependencies, written by hand, because nothing is installed), and a helper
`tests/test_posts.py::new_post`.

## 5. What each step leaves working

| After | Works |
|---|---|
| TK1 | a `task.toml` and a `log.jsonl` are read and written back the same; a list of them folds into a tree |
| TK2 | the store is found from any worktree; two writers do not lose a line |
| TK2a | a crash in the middle of a write leaves all of it or none |
| TK3 | ghosts, needs, order, ready and waiting are right for the Miniblog plans |
| TK3b | the step at place 0 is `0`; a removal waits for the leaves that change its callers |
| TK3a | the Miniblog fixture: `pytest` passes; `vnoc tree` outlines every file |
| TK3c | a file or folder that is removed waits for the callers of what is in it |
| TK3d | a removal is searched by its top-level names; a method's callers are left to the check |
| TK4 | `vnoc task list`, `show`, `turn` on a store made by hand |
| TK4b | the project root's rules first in every brief (whenever A17 is merged; no step waits for it) |
| TK5 | `vnoc task plan --file` makes a proposed unit, or refuses with every reason; a leaf's side effects are its ripple; `add`, `edit`, `move` |
| TK5a | a ripple says the word its nodes name (`names`); the rename plan lists every real user of `Post.body` |
| TK6 | `approve`, `send-back`, `drop`: a plan becomes work |
| TK6a | `cargo test -p vnoc --test stories`: stories 1 to 3, run by the model, print the texts that were read and kept; generated stories hold every rule of `model/00` §8 |
| TK7 | an agent's whole loop but questions: `next`, `note`, `touch`, `finish`, `hand-back` |
| TK8 | `ask` and `answer`; `pass` and `send-back` on a leaf |
| TK9 | `vnoc find` and `vnoc tree --planned` show ghosts |
| TK10 | `vnoc agent install` writes the third skill; `vnoc guide task` |
| TK10a | the same stories, run through the commands in a temp repository, print the same texts |
| **TK11** | **stop 1.** Measured with real agents, on Miniblog built and from empty; the talk is counted |
| TK12 | `vnoc task config`; every later step asks the table |
| TK13 | a ghost is *on a branch*; a need is met by where the code is; landed |
| TK14 | flags between two units; answered with `answer`, as everything is |
| TK15 | `plan --experiment`, `keep` |
| TK16 | drift on `next` and in `list`; `answer <q> still-right` |
| TK17 | `vnoc task built <id>`; *found* touches; `finish` keeps as built; a false `adds` is caught |
| TK17a | two units that add to one node both run to the end; the second to land gets a merge leaf, before or after its own work |
| TK17b | a branch nobody planned is in the tree, with what it meets |
| TK18 | quiet; `vnoc task check` |
| TK19 | hooks for Claude Code, and the inbox they deliver; `stop`; the guard, and git's own hook for every agent |
| TK19a | stories with two branches, through the commands |
| **TK20** | **stop 2.** Two agents, measured: story 3 |

## 6. What must be decided before which step

A step does not start while a row of its own is open. Each row is yours to call; the pick is a suggestion. The findings are in
the stories ([`../stories/04`](../stories/04-story-2-the-names-move.md) §4: F, [`../stories/05`](../stories/05-story-3-three-features-land.md)
§4: G), the questions in the README §3 (Q).

| Before | Open | What it changes in the step | The pick |
|---|---|---|---|
| **TK0** | nothing | | |
| **TK1** | nothing | | |
| **TK2** | nothing | | |
| **TK3** | nothing | | |
| **TK4** | nothing | | |
| **TK5** | a crash before the journal's rename leaves `.journal.json.tmp-…` in the store, and nothing deletes it (TK2a) | `store.rs`: the next writer, under the lock | **decided**: deleted by the next writer ([`../storage/02`](../storage/02-the-files.md) §5) |
| **TK6** | nothing | | |
| **FR1** | the top task has nothing above it to give a description, and `add "<title>"` has no way to give one | `plan_file/rules.rs`, `cli/args.rs`, `act.rs`; the fixture's `miniblog.toml` | **decided** (the user, 2026-12-19): `plan` and `add` refuse a top task with no description; `add` takes `--description "…"`; Miniblog's top is *a small blog: posts, comments and a feed* |
| | `edit --why` edits a leaf's first write; `add --changes <node> --why` gives a write its why | `edit.rs`, `act.rs`, `cli/args.rs`, `cli/task/plan.rs` (its hint) | **decided**: `edit --description` on any task; `edit --why --touch <n>` for a read only; `add` takes `--description` in place of `--why` |
| | the ripple's one `why` and its touches' own whys (`rename.toml`) | `task.rs`, `plan_file/*` | **decided**: FR1 leaves the ripple as it is, and does not flag its whys; FR2 makes it a parent with leaves, and its whys their descriptions |
| | where a description shown from above comes from | `told.rs`, `brief.rs`, `ghosts.rs`, `serve.rs`, `shared/tasks.ts` | **decided**: the core says it (P1): the wire carries `description` and `description_from: { id, title } \| null`; the brief prints *(from 1.2 Store likes)*; a ghost's card and search use the same line |
| | a `why` on a write in a stored `task.toml` | `task.rs` | **decided** (the user, 2026-12-19): no check. A write has no `why`, and nothing writes one: no code looks for a removed key ([`06`](06-the-one-rule-again.md) §1) |
| **FR2** | *named in N other nodes* searched the ripple's `names` (`body`); with no ripple there is no word | `plan_file/rules.rs` (`named`) | **decided** (the user, 2026-12-19): `names` is gone. The line searches the node's own name and says how many of those nodes a leaf of the plan writes: *`charge_payment` is named in 5 other nodes; 3 of them are changed by this plan*. A line, never a refusal. A field has no node: the users of `Post.body` are not found by the name `Post`, and the planner finds them with `vnoc grep body` when the plan is written |
| | `with` and `after`: an `after` ripple waits for its leaf (a computed need); a removal's ripple must be `with` | `compute.rs` (`NeedKind::After`, `RemovalRipple`) | **decided**: both go and nothing replaces them. Leaves are done in their order under the parent; the check on the parent says when the code must pass. A real wait is a typed `[[need]]` |
| | `skip`: on a ripple's node (not needed after all) and on a read when a draft answers `not-given` | `plan_file/build.rs` (`not-given`), `told.rs`, `ghosts.rs`, `ghost_tree.rs`, `edit.rs`, `serve.rs`, `sections.rs`, `brief.rs` | **decided**: `skip` is gone. `not-given` deletes the reader's read; the log's `touch removed` record keeps the why |
| | a `with` ripple's brief listed its nodes (RIPPLE) under the leaf | `brief.rs` | **decided**: the leaf's brief is its own node only. A parent taken whole gets one brief of every leaf under it in TK7 (`show <id> --prompt`) |
| **FR3** | with no `type`, a plan file cannot tell an idea from a thing done by hand: both are a leaf with no write | `plan_file.rs`, `plan.rs`, `compute.rs`, `turn.rs`, `brief.rs`, `edit.rs` | **decided** (the user, 2026-12-19; D42, D21): `no-code = true` says a task writes no code, and it is done when whoever it is assigned to says so, with a line; `options` makes it a question; a leaf with no write and no `no-code` is a draft. `closes` is gone. `assigned = "you" \| "<agent>"` on any task says who does it; *Your turn* lists a ready task assigned to you; `next`'s filter is TK7's. Both walk, the nearest wins; a write under a `no-code` task is refused by `plan`. `[run]` (agent and model) is not read: it comes with the agent hooks ([`../model/10`](../model/10-later.md) §7), and `▶` copies the line with no program |
| **FR4** | two removals whose nodes name each other wait for each other: a loop, refused, though under one parent with the check they are the plan the model asks for | `compute.rs` (the removal's needs) | **decided** (the user, 2026-12-19): a removal does not wait for a task that removes a node naming it ([`../model/01`](../model/01-task-and-touch.md) §3); the refusal's special text goes. FR4's first commit |
| | a plan file refuses `reads` on a leaf with no write, so research cannot say what it reads ([`../model/07`](../model/07-plans-and-tasks.md) §4.2) | `plan_file/rules.rs` | **decided**: `reads` are allowed on a `no-code` task; a draft still has none (its scope is `about`). FR4's first commit |
| **FR5** | what a parent shows of meetings | `compute.rs`, `serve.rs`, `brief.rs` | **decided** (the user, 2026-12-20): the meetings of the tasks under it **with tasks outside it**, added up; two tasks under one parent that meet show it on themselves only ([`../model/00`](../model/00-one-rule.md) §5) |
| | `approve`, *Your turn*'s proposed row and `plan --replace` took a unit | `act.rs`, `turn.rs`, `plan_file/build.rs`, `cli/args.rs` | **decided**: any task. `approve <id>` approves what is proposed under it; *Your turn* lists each topmost proposed task; `plan --replace <id>` replaces any task's subtree |
| | two `creates` of one address: refused inside a unit, a meeting between units | `plan_file/rules.rs`, `similar.rs` | **decided**: refused when one plan file names it twice; between two plans, the meeting *both create it* |
| | where a meeting is shown | `brief.rs`, `sections.rs`, `serve.rs`, `shared/tasks.ts`, the panel, rows and cards | **decided**: a MEETS block in the brief and the panel (the other task, the node, the meeting's name); *meets N* on a row and a card. The Order draws needs only |
| | the FR5 row refused `unit` and `step` with a fix | `plan_file.rs` | **decided**: plain unknown keys ([`06`](06-the-one-rule-again.md) §1) |
| **FR6** | the removal waits for its callers (a computed need), `still-used` asks about callers the plan does not change, a position in the plan's order is refused or warned about, and a write into a file another leaf removes is refused | `compute.rs` (the removal needs, the position refusal), `plan_file/rules.rs` (`still-used`, the folder rule), `when.rs`, `plan_file.rs` (`OK_NAMES`) | **decided** (the user, 2026-12-20): **all gone**. A removal is a write like any other: nothing waits for it and it waits for nothing, and no check looks for what still uses the node ([`../model/01`](../model/01-task-and-touch.md) §3). The meeting *used while removed* stays, as information. FR6's first commit |
| | the seven kinds' contents: the model spells only `spike` and `bug` | `cli/` (`init`, `task kinds`), the fixture, `tools/tasks-try` | **decided** (the user, 2026-12-20): as written out in [`06`](06-the-one-rule-again.md) *FR6, written out* |
| | the settings page the model names for kinds does not exist | the screens | **decided**: FR6 is the file and the CLI; the page is a row under *later* in [`05`](05-phases-3-to-5.md) |
| | `review = true` has no effect before `finish` and `pass` (TK7) | `told.rs`, `brief.rs`, `plan_file/answer.rs` | **decided**: FR6 reads it, shows it in the brief and the panel, and `plan`'s answer says once when nothing is reviewed; TK7 uses it |
| **FR7** | FR6 as built: the List's names shrink to a letter when the panel is open (the kind's icon, the bar and *meets N* take the room) | `webview/src/taskspage/ListRowView.tsx`, the row views | **decided** (the user, 2026-12-20): the name keeps 12 characters ([`../screens/02`](../screens/02-the-screens-plan.md) §4); the bar and *meets N* give way first, to the row's hover. FR7's first commit |
| | a kind's `check`, `commit` and `[when]` are kept and not read | `told.rs`, `kinds.rs` | **decided**: every line of a kind is read as if written on the task ([`../model/00`](../model/00-one-rule.md) §7). FR7's first commit |
| | `review` and `branch` have no `edit` | `edit.rs`, `cli/args.rs` | **decided**: `edit --review <true\|false\|none>` and `edit --branch <name\|none>`. FR7's first commit |
| | `plan`'s answer lost *nothing here commits* in FR4, though [`../model/00`](../model/00-one-rule.md) §4 says it is said once, as *nothing is reviewed* is | `plan_file/rules.rs`, `cli/task/plan.rs` | **decided**: said once again. And `feature` brings `review = true` (§4: a feature and a bug are reviewed when they close). FR7's first commit, with `kinds.rs`'s text and `--defaults` |
| | the panel and the brief have fixed PLAN and RULES blocks (`plan.md`, `rules.md`) | `brief.rs`, `sections.rs`, `serve.rs`, `shared/tasks.ts`, the panel (`BriefTab.tsx`), `extension/src/draftDocs.ts` | **decided** (the user, 2026-12-20): one DOCUMENTS block: the task's own files (each by name, its text, a ✎; `plan.md` first when there is one), the files marked `always` from above (each with its source), then `path` and `url` named with their why, not printed; **+ document** asks a name. ✎ and + use the flow of *Edit plan*. The brief the same, 40 lines in all, then by name. A rule **note** on a folder keeps its own RULES ([`../model/09`](../model/09-context-rules-skills.md) §3) |
| | a plan file's `plan` and `rules` keys | `plan_file.rs`, `plan_file/build.rs`, the fixture | **decided**: `plan` stays, the text of `plan.md`; `rules` is an unknown key: a `[[task.doc]]` with `name`, `text` (or `path`, `url`) and `always` |
| | the commands for documents | `edit.rs`, `cli/args.rs` | **decided**: `edit <id> --doc <name> --file <from> [--always]`, `--doc <name> --remove`, `--always false`; `--rules-file` is gone |
| **FR8** | FR7 as built: two lines of a document read as one paragraph on screen | the panel's markdown | **decided** (the user, 2026-12-21): a document's line breaks are kept. FR8's first commit |
| | `edit`'s answer prints the once-only notices (*nothing here commits*) every time | `edit.rs`, `plan_file/rules.rs` | **decided**: the notices are `plan`'s only. FR8's first commit |
| | FR7 made a document marked `always` yours alone: a rule against the agent | `edit.rs`, `plan_file/build.rs` | **decided**: an agent may write any document ([`05`](05-phases-3-to-5.md): *later, with hooks*). FR8's first commit |
| | what counts as a child for the limit | `plan_file/rules.rs`, `list.rs` | **decided** (the user, 2026-12-21): a draft (an idea) counts; a dropped task does not |
| | the quiet mark of a row outside its limit | the row views, `serve.rs` | **decided**: a dim count after the row's name (`7`), its tooltip *7 children: the limit is 2–5*; no colour, no sign |
| | what `ok` answers | `plan_file/rules.rs` | **decided**: `ok = { wide = "<why>" }` and `ok = { single = "<why>" }`, as every check of a plan |
| **M1** | `main` has moved on by 49 commits (0.5.1, 0.5.2: HTML documents on nodes, their viewer `HtmlDoc.tsx`, `vnoc doc read` of an HTML page) | the whole tree | **decided** (the user, 2026-12-21): merged into `tasks-plan` before FR9, its conflicts resolved by the coder, every suite run once |
| **FR9** | HTML documents for people | `docs.rs`, `brief.rs`, the panel, the viewer of `main` | **decided** (the user, 2026-12-21): any `.html` file in a task's folder (no line needed), a `path`, or a `[[task.doc]]` is a document; the brief names it and never prints it (*a page for people: open it on screen*), outside the 40 lines; the panel's **Open** shows it live in an editor tab in `main`'s sandboxed viewer, ✎ opens its source; anyone writes one, an agent too; `always` as any document ([`../model/07`](../model/07-plans-and-tasks.md) §4.4) |
| | FR8 as built: `children = { max = 9 }` with no `min` takes the nearest line whole, so it has no minimum | `told.rs` (`children`) | **decided** (the user, 2026-12-21): each side falls back on its own: a missing `min` or `max` is the next line's (at last the settings). FR9's first commit |
| | FR8 as built: with `min = 3`, a parent with two children is named by neither `wide` nor `single` | `told.rs` (`fit`), `plan_file/rules.rs` | **decided**: anything under the minimum is `single`, with its count: *2 children under X: the limit is 3–5*. FR9's first commit |
| **DOC1** | the user's look at FR9 (2026-12-21): every document printed in full in the panel pushes the rest away; no way to set `always` or remove from the screen; a page is not previewed; no order; the panel cannot be widened | the panel (`Documents.tsx`, `BriefTab.tsx`), `TasksPage.tsx`, `sections.rs`, `serve.rs`, `edit.rs`, `cli/args.rs`, `docs.rs` | **decided** (the user, 2026-12-21): one viewer with a dropdown; the task's own documents first, in their order (drag in the dropdown, or `edit <id> --doc <name> --at <n>`, agents too), saved as the order of the `[[doc]]` lines; until an order is set, pages first, then the rest by name; those from above after, each with its source, not dragged or removed here; on the chosen one: Always, ✎, ⤢ (a page in its tab, Markdown in an editor), 🗑 (asks first); a page previews live in its sandbox, Markdown with its line breaks; the viewer at most the panel's visible height, scrolling inside; the panel's left edge drags to resize, remembered per window, with a minimum and a maximum that leaves the List its 12 characters |
| | FR9 as built: the Overview's Documents box opens an `.html` `path` as text | `overview.rs`, the Overview's box | **decided**: it opens as a page. DOC1 |
| **TF1** | the user's look at DOC1 (2026-12-22): `⌖` in the TASKS tree opens the page, and the tree stays whole; on a big plan it cannot narrow | `webview/src/sidebar/tasks/*`, `serve.rs` (`tree`), the page's focus, `extension/src` (the window's state) | **decided** (the user, 2026-12-22): **one focus** for the TASKS tree and the Tasks page, as the Structure tree and the canvas share one. `⌖` (and `Enter` on a parent) focuses both: the tree shows only the focus's children as its top level, under a focus bar like the Structure tree's (`⌖`, the crumbs of the path, `←` up one level, `✕` clear); the page, when it is open, follows; a focus set on the page moves the tree. Opening the page is `⊞` and a double-click. The tabs (All · On node · Your turn) apply inside the focus. The core gives the rows of a focus (P1). The focus is kept per window, as the panel's width |
| **LOOK1** | the user's look after TF1 (2026-12-22): the panel's TOUCHES puts a leaf's one write and its reads in one list (`+ like_post`, `· save_like`), so a leaf seems to touch two things | the panel (`Touches.tsx`, `BriefTab.tsx`), `sections.rs` | **decided** (the user, 2026-12-22): as the brief does, two blocks: **WRITE** (the one node, its role in words: *creates*) and **READS** (each node with its why, and *planned 1.1.2 · waits for it* where it applies). A parent keeps its rolled-up line. |
| | the user's look: planned nodes (ghosts, *+N planned*) are always on the code; the switch is in a menu | `extension/src/extension.ts`, `tasks.ts`, the Structure panel, the canvas's top bar | **decided** (the user, 2026-12-22): **Show Planned Nodes** is off by default; a button in the Structure panel's title bar and on the canvas's top bar switches it and shows its state (a check or a pressed look); while off, a task's touch on a ghost says *planned: not shown* |
| | the user's look: a task selected from the code (a ghost clicked) shows in the panel, but the TASKS tree does not move to it | `webview/src/sidebar/tasks/*`, `extension/src` (the selection) | **decided** (the user, 2026-12-22): **one selection**: whatever selects a task (a ghost, a row of the page, *Tasks on This Node*, a link) selects it in the TASKS tree too: its parents unfolded, the row selected and scrolled into view. A task outside the tree's focus clears the focus to the top; inside it, the focus stays |
| **TK7** | its text in [`03`](03-phase-1-files-and-commands.md) is in the words of before: a unit is taken, a step is given whole, a unit inside a unit is refused | [`03`](03-phase-1-files-and-commands.md) TK7, [`../model/00`](../model/00-one-rule.md) §4 | **decided** (the user, 2026-12-19): written again as [`06`](06-the-one-rule-again.md) §5 has it, after FR8: a claim on any task; S5 is the one refusal |
| | a node found while working: what `touch` adds to the leaf in hand | `tasks/work.rs` (`touch`), [`../agents/02`](../agents/02-commands.md) §1 | **decided** (the user, 2026-12-19): `touch reads <node> --why "…"` adds a read. A write found while working is a new leaf beside the one in hand (`add --changes <node>`), never a second write on the leaf (S2; D7: each write is one small leaf) |
| **L1, 1** | what is left in a claim when no place is in it | [`../loop/5-build/2-l1.md`](../loop/5-build/2-l1.md) commit 1: `task.rs`, `log.rs`, `storage/02` | **decided** (the user, 2026-12-22): the name, the person (`via`) and the time (`since`). `worktree`, `branch` and `machine` go. **`base` and `main` go too**: they are commits of a worktree, and nothing writes or reads them. If L8 or L9 needs them, it adds them with the code that reads them |
| **L1, 4** | what a claim on a parent does to its leaves | [`../loop/5-build/2-l1.md`](../loop/5-build/2-l1.md) commits 4, 5, 7, 8; [`../model/00`](../model/00-one-rule.md) §4, §8 | **decided** (the user, 2026-12-22): it reserves them, and they stay `todo`. `take` and `next` start one leaf. No id means the started leaf. `finish` finishes one, `finish <parent>` everything left. A session's start gives the started leaf's brief; after `--over`, it is named |
| | `take` on a task another session holds: [`../loop/3-agent/3-hooks.md`](../loop/3-agent/3-hooks.md) §4 goes on with it, [`../model/00`](../model/00-one-rule.md) S5 refuses it | `act.rs`, the first line of a new session | **decided** (the user, 2026-12-22): refused, with who has it and when it last moved, and the line that takes it over: `vnoc task take 2 --over`. The id is the one the claim is on |
| | taking a leaf that waits, by name | `work.rs` | allowed, and the answer says for what; `next` never gives one |
| | `delete` and `drop` do not look at a claim (found in commit 1): a dropped task would stay held, and `restore` would bring a claim back | `act.rs`, `store.rs` | **decided** (the user, 2026-12-22): both let go of any claim on the task or under it, with a `release` record, and the answer says who held it. `restore` brings the task back with no claim. A claim on a task above stays as it is |
| | `move` does not look at a claim either: it could put two claims on one path (S5), or take a started leaf out from under its claim (S13) | `edit.rs` | **decided** (the user, 2026-12-22): both are refused, with the fix; every other move is made. In L3 the two become a *request* ([`../loop/2-change/1-messages.md`](../loop/2-change/1-messages.md) §9) |
| **L1, 5** | `finish` where `review = true` (`feature` and `bug` bring it), before any command can pass or send back | `act.rs` | done all the same, and the answer says that the task asks for your look. L3 builds the state with its verbs |
| | `hand-back` with no id, while a parent is held | `act.rs` | **decided** (the user, 2026-12-22): the started leaf only; its own claim goes with it, a parent stays held, and the answer gives `hand-back <parent>`, which lets go of all of it. `next` gives a leaf that was handed back **as `waiting`** after the other ready ones |
| | `finish` on a leaf whose need is not met: it was refused in [`../model/03`](../model/03-needs-flags-experiments.md) §1, and `take` may start a leaf that waits | `act.rs` | said, not refused, as a failing check is; `model/03` has it so |
| | `finish` on a no-code leaf assigned to someone else, that this name started (found in the review of commit 5: `take` allows it, `finish` refuses it) | `work.rs` (`not_theirs`) | whoever started a leaf can finish it, and you always can: said, not refused. `finish <parent>` leaves the ones nobody started, and names them |
| | **a check that came by `git pull` runs with nobody asked** ([`../model/01`](../model/01-task-and-touch.md) §5 compares it to Workspace Trust). An agent that runs `pytest` runs pulled code too, but its program may ask you first; `vnoc task finish` will be on the allow list (commit 9) | `check_run.rs`, `cli/task/work.rs` | **for the user, before a release has tasks.** One yes for each clone and each command that was not written in it: until then the leaf is finished, and the answer says *check not run: it came with the repository*, with the line that allows it. A small commit of its own, after commit 9 |
| **L1, 5b** | an agent's `edit --title` and `--description` are made at once, on any task (tried on a copy of Miniblog: an agent that holds nothing changed 1.1.1) | `edit.rs`, `when.rs` | **decided** (the user, 2026-12-22): it may propose them for a task under what it holds, as `edit --node` does; the setting is `plan-change` |
| | nothing accepts a proposal today, also not `renamed`: its row in *Your turn* has only *Look* | `act.rs`, `turn.rs`, `serve.rs` | `vnoc task answer <id> yes` or `no --why`, and two buttons, in the same commit |
| | two ways to say no to a proposal: `send-back`, as [`../agents/02`](../agents/02-commands.md) §6 had it, and `answer <id> no` | `act.rs` | one: `answer <id> no --why`. It writes the same `sent-back` record; `send-back` is for a plan and a finished leaf |
| | you drop or delete the last open leaf under a held parent: its claim stays as it is, and no `finish` comes to close it | `act.rs` | **decided** (the user, 2026-12-22): its holder's `next` says that nothing is left, with the line `vnoc task finish <parent>`: that runs the parent's check and lets the claim go |
| | you delete the only leaf under a held parent, or every leaf under it is dropped and none was done: there is nothing to finish | `work.rs` | `next` says that nothing is under it, with `vnoc task hand-back <parent>` |
| | a leaf assigned to you, taken by an agent **by name**: commit 4 refuses it; [`../model/00`](../model/00-one-rule.md) §2 says of `assigned` that *nothing is refused* | `work.rs` (`can_be_taken`) | **decided** (the user, 2026-12-23), built at the start of commit 8d: said, not refused: you may have asked the agent to do it. A question with options stays refused: it is answered, never started. `next` gives an agent neither |
| **L1, 7** | a task's number typed where an id is asked (found in the review of commit 6: `drop 1` dropped a task whose id starts with 1) | `cli/task/mod.rs` (`pick`) | refused, with the id: a number moves when the plan does, and a wrong `drop` or `delete` is worse than one more line. Never taken for the start of an id |
| | a parent's size, added up for what is under it; the size in `plan`'s answer ([`../loop/4-measure/1-the-ledger.md`](../loop/4-measure/1-the-ledger.md) §1) | `brief.rs` | L4, with the ledger. L1 has the size of one brief |
| **L1, 8** | a new session is told whether the last one *ended*: only the `SessionEnd` hook knows, and it is L4's | `hook.rs` | say when the task last moved, and no more |
| **L1, 8** | a deleted task in another's `needs`, or as its giver (found by the coder of commit 8): the first is silently not waited for, the second waits with no line | `act.rs`, `compute.rs`, `brief.rs`, `plan.rs` | as a dropped one: still waited for, and said. `restore` can bring it back, and `need --remove` ends the wait |
| **L1, 8b** | where a task was moved from, and who deleted one, are in no entry of a log | `edit.rs`, `trash/` | not said, and *the user*: `delete` is the user's verb. No new key for it |
| **L1, 8c** | a task that waits for one that was deleted or dropped: the wait can be ended, and its plan is still wrong. Tried after 8b: a session that held `rank_posts` was told nothing when `count_likes`, outside its part, was dropped | [`../loop/5-build/2-l1.md`](../loop/5-build/2-l1.md), *After the watch* | **decided** (the user, 2026-12-23): marked, told, and a new plan in its place that you approve. Built after the first watch of a real agent. The same for a dropped one is my pick |
| **L1, 8d, 11** | what git keeps and what V-NOC keeps | [`../loop/5-build/2-l1.md`](../loop/5-build/2-l1.md) commits 8d and 11 · [`../storage/01`](../storage/01-where-it-lives.md) §3, §6 | **decided** (the user, 2026-12-23): git keeps the history of the code, V-NOC keeps the messages. A commit message ends with `Task: <id>`. A document's old text is kept in its task's folder, under its log entry, with no git: what git would add is a store taken back to a day, and the store is never taken back |
| **L1, 8d** | what `show` prints: `Task: k7f3` also finds a longer id, and a task with no `commit` of its own is in no message | `cli/task/read.rs` | **decided** (the user, 2026-12-23): `git log --grep '^Task: <id>$'`, on the current branch; and the line of the task above whose commit holds it |
| | how a session that was cleared is known again: Claude Code gives it a new id | `who.rs`, `sessions.rs` | by `CLAUDE_PID`, the program's process, seen in every hook and command (tried by hand, 2026-12-23). It is not in the hooks reference: with none, a new name, and what the old one holds is said |
| | a printed time is the UTC clock, and the core knows no time zone (found in the review of commit 7) | `brief.rs`, `work.rs`, `list.rs`, `turn.rs` | how long ago, as the tours say it. `--json` keeps UTC |
| | what a session is told of what others change | `news.rs`, `hook.rs` | **decided** (the user, 2026-12-22): every change someone else makes inside the part it holds: one line for each kind, once, no answer. `next` and `finish` print the same lines first. A started leaf that was dropped has its own line, *stop work on it*. Its own changes are not told to it |
| **L1, 9** | a request with no task: a plan of an agent comes out *proposed*, and cannot be taken | the skill `work` | the agent sends it, then runs `approve`: its program asks you, one click. No new command |
| **L1, 9** | where the installed plugin lives, and who installs it | `agents.rs` | one folder for the machine, in Claude Code's own configuration folder; `vnoc agent install` runs Claude Code's two commands for the project, on this machine alone. Tried by hand: [`../loop/5-build/2-l1.md`](../loop/5-build/2-l1.md), commit 9 |
| | the skill's `allowed-tools: Bash(vnoc task *)` lets it approve and drop with nobody asked (against D22) | `SKILL.md`, `agents.rs` | the agent's verbs, by name |
| **TK8** | **F7** an option of a question that carries an act (`drop`) | the `ask` record's options | an option may name `drop` |
| | `sent-back`'s `instead` has no type in [`../storage/02`](../storage/02-the-files.md) §4 (TK1 keeps it as the JSON that was written) | `log.rs` `SentBack`; its row and example line in storage/02 §4 | **decided**: `{"option":"…"}` or `{"pick":n}`, the choice an answer holds. The row and its example line are written in TK8's commit, with the code: TK1's tests read the examples |
| **TK10** | **F6** a wrong order: a read, or `need` | one line of the skill, and [`../model/08`](../model/08-done-and-wrong.md) §7 #6 | a read when the node is used; `need` for what the code cannot say |
| **TK12** | **Q3** building on a leaf you have not reviewed · **Q5**, its row **B6** (**G3**): files that never flag | a row of the table; `[tasks] ignore` | allowed, shown · in, before TK14 |
| **TK13** | the branch work lands on, when a big task has a branch of its own (`search`) and its parts land on it | [`../model/00`](../model/00-one-rule.md) §4, [`../model/10`](../model/10-later.md) §6 | **decided** (the user, 2026-12-19): `branch` is a line on any task, like `commit`; it is shown in the brief and nothing reads it (FR6). Landing on it is a design for later. *Landed* stays read against `[tasks] main` |
| **TK13** | *landed*, when the node on main is not what the leaf left: landed and then changed, or never landed (TK0 check 4: the hash alone cannot tell) | `landed` in `compute.rs`; one record | computed, and **recorded the first time it is seen**: a `landed` record in the log. A later change on main does not take it back (S8) |
| **TK14** | **G2** (**B5**) numbered files · **G4** a meeting of two found touches: planned or happened | `[tasks] sequence`; which column of the table a found touch reads | B5 after the first build, and one line in [`../model/01`](../model/01-task-and-touch.md) §3 that a new file is no `adds` on its folder · planned |
| **TK16** | **Q5**, its row **C4**: a mass change | one situation for one commit that drifts many touches | in |
| **TK16** | writing an ID into a nested def's one-line comment moves the hash of the def around it (TK0 check 4: 2 of 18, TypeScript; Python not measured) | `seen`, the hash at a pass, the check of an `adds` | measure Python first. Then: accepted in the first build (it is a `changed-under` answered *still right*), and the driver is asked to write the ID without reshaping the comment |
| **TK16** | a read that a split answered `not-given` is stored as the touch's `skip` (TK5): it waits for nothing, and nothing asks the reader | whether `drift.rs` raises it as `gone` on the reader ([`../model/03`](../model/03-needs-flags-experiments.md) §1, [`../model/04`](../model/04-drift-and-as-built.md) §3) | raised as `gone`: the reader's touch must change |
| **TK17** | **F2** a finished leaf that did not create its node · **G5** a file renamed by the leaf that created it, before it lands | what the reader's row says; whether a round asks *the same?* | a line on the reader, family `stuck` · yes |
| | a function moved between two files shows as removed and created, also with an ID (TK0 check 4: the match is made file by file) | `built.rs` | one more pass over the two lists, by ID: *moved*, as [`../model/01`](../model/01-task-and-touch.md) §3 already says of a removal |
| **TK17a** | **G6** a file that cannot be merged by keeping both | a line of the merge leaf's brief | with B6: *make it again* |
| **TK19** | **F8** what the holder of a dropped task is told | one more must-read in `inbox.rs` | a must-read, as `stop` is (written into TK19) |
| **TK20** | **Q8** trial merges | measured by hand at the trial | measure first |
| **TK21** | which screens first | the order of the screens | **decided**: the tree and the panel (increment 1), then the order of §1: the pieces of [`../screens/02`](../screens/02-the-screens-plan.md) §10, each with its increment |
| | how the screens follow the store | `vnoc/tasksChanged` | **decided**: the core reads the store's `rev` (one `stat`) once a second while a task screen is open, and sends `vnoc/tasksChanged` when it moved. A watcher may replace it after TK0 check 2; the screens hear `tasksChanged` either way |
| **TK22** | the filter of the tree (*All · Mine · On the selected node · Your turn*) | the section's head | **decided**: *All* only in increment 1; *Your turn* comes with increment 2, *On the selected node* with 7 (planned code), *Mine* with 9 (work) |
| | drafts and dropped tasks in the tree (the playground puts both in the backlog, which is piece D) | the rows | **decided**: a draft is a row, `◌ draft`, because the rough layer of a plan must be seen; a dropped task is no row: its parent's row says `2 dropped`, and the parent's panel lists them |
| **TK23** | where the panel is | `App.tsx` | **decided**: the dock under the canvas, in the MAIN context, while a task is selected; ✕ closes it. A task is not a context of its own until the blueprint (after) |
| | `✎ Edit plan` (the playground opens `plan.md` in an editor tab) | the panel's head | **decided**: not in increment 1: a `plan.md` saved by hand is a store change with no log record (S6). It comes with a command that writes it (`vnoc task edit --plan`) |
| **TK24** | TK6's two fixes (a `done` leaf may be dropped; `approve` takes the top of what is proposed): owed as TK7's first commit, and **Approve** on screen needs the second | where the fixes are built | **decided**: the first commit of TK24's prompt, moved from TK7 |
| | where *Your turn* is (the playground: the page's bar, the tree's filter, the status bar) | the TASKS section | **decided**: the tree's filter *All · Your turn*, the count on the TASKS title and in the status bar; a click in the status bar shows the section on *Your turn* |
| | where you type the line of a send-back and the why of a drop | the host | **decided**: VS Code's input box at the top of the window: one line, Enter sends, Escape cancels |
| | Delete in this increment (the playground's proposed plan has it) | the panel of a proposed unit | **decided**: in, with one confirm (*Delete Add likes and its 11 tasks? It goes to the trash: `vnoc task restore` brings it back*); restore stays a command |
| **TK24a** | how you edit a task's plan (`plan.md`, a few lines to a page of markdown) | the host | **decided**: an editor tab of the plan (`vnoc-task:` document, markdown): saving it sends the text to `edit --body-file`; the core writes it and its log record |
| | how you add a task (a leaf needs a role, a node and a why; a part a title) | the host | **decided**: VS Code's quick pick, one question at a time: a part or a leaf · for a leaf, the role (`creates`, `changes`, `adds`, `removes`) · the node (for `changes`, `adds`, `removes`: picked from the code's nodes, searched by name; for `creates`: typed) · the why or the title. Escape cancels at any step; nothing is written before the last answer |
| | how you move a task | the tree | **decided**: drag a row onto another row (under it) or between two rows (beside them); a *Move to…* in the row's menu does the same from the keyboard |
| | where a deleted plan is restored | the TASKS `⋯` menu | **decided**: *Restore a deleted plan…*: a quick pick of the trash's entries, newest first, each with its title, its count of tasks and when it was deleted |
| | the big plan the by-hand passes load | the by-hand tests | `pnpm tasks:try --big` (from TK33): Miniblog with a made-up plan of about 200 tasks beside its three plans. A project of yours, planned by an agent, is stop 1's |
| **TK38** | nothing | | |
| **TK33** | nothing | | |
| **TK33c** | nothing | | |
| **TK25a** | nothing | | |
| **TK25** | nothing | | |
| **TK25b** | nothing | | |
| **TK34b** | nothing | | |
| **TK34c** | the user's by-hand note on the Order (2026-12-16): the arrows are drawn over the cards (`OrderView.tsx`: one layer after the lanes), so a plan with many arrows hides its cards | the Order on the page | **decided**: the cards are always above the arrows |
| | a selected leaf's chain | the Order: the core and the page | **decided**: a click on a leaf brings its chain to the front, both ways (everything it waits for, and what those wait for; everything that waits for it, and so on): those cards and the arrows between them strong and on top, the rest dim. A click on an arrow does the same for the chain it is part of. A click on empty space, or on the selected leaf again, puts all back. **The chain is computed by the core** (P1), as the longest chain is |
| **TK38c** | the user's by-hand note (2026-12-16): a hovered TASKS row's buttons `⌖ + ⋯` are drawn over its right side (`TaskRow.tsx`, `row-actions`: absolute, opaque, 66 px), so the bar, the count and the word of the row under the pointer cannot be read | the row: `webview/src/task/look/TaskRow.tsx` | **decided**: a row that can have buttons keeps a column for them at its end, empty until hover; nothing is covered and nothing moves. Under 240 px, where a row has no right side, they float as before |
| **TK33f** | the user's by-hand note (2026-12-16): the Overview's boxes do not say what they show; three have a hint typed in `OverviewView.tsx` (a word of the page, not the core's), five have none | the Overview: the core and the page | **decided**: a `?` in each box's head opens a card with the box's `about`, words written by the core (`build/05` TK33f has them); the three typed hints go |
| **TK38d** | the user's by-hand note (2026-12-16): the panel's WAITED FOR BY of `4.0.1 + gen` (`tools/tasks-try --big`) is 70 rows, every one drawn | the panel: the core (`sections.rs`) and the page (`task/panel/Relations.tsx`) | **decided**: both blocks grouped by where the tasks are (`screens/02` §6, *waits for · waited for by*): siblings as rows, the rest folded under their ancestor one level below where the paths meet, a group opening one level at a time; a group of one is its task; *tree · flat* in the block's head, kept for the workspace, grouped first. The groups are the core's |
| **TK38e** | Cursor (3.34.14; its `product.json` says `vscodeVersion` 1.147.0) puts its webview defaults, `body { padding: 0 20px }` among them, outside any CSS layer; VS Code 1.146 puts them in `@layer vscode-default`. The pages' padding reset is Tailwind's, inside a layer, so it loses in Cursor: every page is inset 20 px on both sides (the user's inspector, 2026-12-16; `out/vs/workbench/contrib/webview/browser/pre/index.html` of each editor) | `webview/src/style.css` | **decided**: the pages reset the body's padding themselves, outside any layer and more specific than the editor's `body`; anything else of the editor's defaults that differs between the two editors is reset in the same rule |
| **TK34d** | the user's by-hand note (2026-12-16): the Order draws everything at once; at the top of `tools/tasks-try --big` that is 231 cards and about 11 000 arrows, slow and unreadable | the Order: the core (`order.rs`) and the page | **decided** (the user, from [`../screens/mockups/order-folding.html`](../screens/mockups/order-folding.html)): lanes fold, a folded lane is a band with its counts and is not sent; one arrow for each pair of lanes where one is folded, with its count; an arrow is drawn only when no other way gives the same order (`screens/02` §5.4). All computed by the core |
| **TK25c** | the user's look (2026-12-16): a hovered Structure row's buttons `⌖ ↗ +` are drawn over its end (`sidebar/Row.tsx`: absolute, opaque), so a ghost's `planned · 1.1.3` or a node's `▣ 2` under the pointer cannot be read | the structure's row | **decided**: TK38c's rule: the row keeps a column for the buttons it can show, empty until hover; below 240 px they float |
| **TK35a**, **TK35** | the Board before the work verbs (the user, 2026-12-16: *the UI while the logic is decided*) | the Board | **decided**: built **read only** now, as `screens/02` §5.3 draws it (columns, cards, roll-up, waiting dim, the proposed line, a node's cards lit together, `show: leaves`); no drag. What a drag does is decided apart (below) and built with the verbs |
| **the Board's drags** | the user (2026-12-16): any card may be moved to any column by you; restricting the agent or you is an option for later, with hooks or a plugin, and nothing restricts now. `screens/02` §5.3 says a drag is one of three verbs (*pass*, *send back*, *take*), and a state changes only through a verb (`model/08`) | `screens/02` §5.3, `model/08`, `tasks/act.rs` | **Fable's answer** (2026-12-19), for the user's yes when the drags are built: the pick. A move by you is the verb of that column where there is one (*take*, *pass*, *send back*), and *you set the state by hand* (a `state` record, `why: by hand`) where there is none: one more arrow of [`../model/01`](../model/01-task-and-touch.md) §2, *any state to any state, by you*. The core records, it does not restrict |
| after stop 2 | the hold's trigger (a typo holds every agent) · [`../agents/06`](../agents/06-context-and-seams.md) §9 | the step of pass-down; `path`; the seams | a story first |

Not blocking any step: **G1** (story 3's start), and the first-build floor of `path` ([`../agents/06`](../agents/06-context-and-seams.md) §9, 1).

Next: [`02-phase-0-checks.md`](02-phase-0-checks.md)
