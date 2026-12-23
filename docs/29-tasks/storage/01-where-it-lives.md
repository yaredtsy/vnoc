# 29 · storage 01. Where tasks live

```
where it lives
├── 1. what the place must do
├── 2. the place                 git's common folder · how it is found · with no git
├── 3. the three places compared .vnoc/ · the ref · the shared folder
├── 4. SQLite                    why not, and what would bring it
├── 5. the ref, later            a way to another machine
└── 6. what is given up
```

## 1. What the place must do

| # | It must | Because |
|---|---|---|
| 1 | be seen by **every worktree** of the clone the moment it is written | agent B must see agent A's plan before it starts |
| 2 | be in **no branch** | a plan that travels in a branch is not seen by the others until a merge |
| 3 | let **one write win** | two agents must not take one leaf |
| 4 | be cheap to write, many times a minute | an agent writes a note after each step |
| 5 | be readable and fixable by a person | when something is wrong, you open a file |
| 6 | be able to reach another machine one day | not in the first build |

## 2. The place

**A plain folder inside git's common folder** (D3):

```
<repository>/.git/vnoc/tasks/            the store: one for the clone, whatever worktree you are in
```

A linked worktree's `.git` is a small file that points into the main repository's `.git/worktrees/<name>/`, and that folder has a file
`commondir` that points at the main `.git`. Every worktree reaches the same folder. Git does not look inside `vnoc/`; nothing in it is
ever committed, pushed, or in `git status`.

**Tasks write nothing into your working tree.** No `.vnoc/` is created for them, an agent's branch gets no stray file, and a project
that only uses tasks has a clean `git status`.

**How it is found**, with no git process (the same care as `Project::open`, which already knows that `.git` may be a file):

```
0. the opened folder itself holds HEAD, objects/ and refs/ (a bare repository) → the common folder is the opened folder
1. walk up from the opened folder to the first folder with a .git entry          (Project::git_root)
2. .git is a folder                         → the common folder is that folder
3. .git is a file "gitdir: <path>"          → read <path>/commondir when it exists (a linked worktree): the common folder is <path>/<its text>
                                              no commondir (a submodule)          : the common folder is <path>
                                              <path> is not there                 : refused with the reason; nothing is made
                                              so is a commondir that points at nothing, a .git file with no gitdir: line,
                                              and a .git that cannot be read: git says this is a repository, and its
                                              pointers cannot be followed; "no git" would make a second store
4. no .git anywhere                         → no common folder: the store is <opened folder>/.vnoc/local/tasks/
```

| Case | The store | |
|---|---|---|
| the main checkout | `.git/vnoc/tasks/` | **checked**: the common folder read from files is `git rev-parse --git-common-dir`, the own git folder is `--git-dir`, the main checkout is `git worktree list`'s first entry |
| a linked worktree | the main repository's `.git/vnoc/tasks/` | the same folder as above. **Checked**: the three agree. `here.toml` in `.git/worktrees/<name>/vnoc/` is there until `git worktree remove` (or `git worktree prune` after the folder was deleted by hand) and gone after it; the store is untouched by both |
| a submodule | the submodule's own git folder (under the parent's `.git/modules/…`) | a submodule is its own project. **Checked**: no `commondir`, so common = own = `<parent>/.git/modules/<name>`, equal to what git says. *Its main checkout, by reading, is `worktree = …` in that folder's `config`* (git's own `worktree list` names the git folder there, a quirk) |
| a bare repository with worktrees | the bare folder's `vnoc/tasks/` | there is no main checkout; the store still has one home. **Checked**, opened *in a worktree of it*. Opened *on the bare folder itself*: rule 0, the same store (below) |
| no git | `.vnoc/local/tasks/` | one checkout, so one folder is enough. `.vnoc/local/` is ignored already. This is the one case where tasks create `.vnoc/` (as `tour start` does, tours D16). **Checked**: `git rev-parse` fails there, and the walk finds no `.git` |
| a repository with no commit yet | `.git/vnoc/tasks/` | **Checked**: the same as a main checkout. `git fsck` says two notices on stderr about the unborn branch, nothing about `vnoc/` |

**Checked** (TK0 check 1, `tasks_checks place`, 2026-12-09, macOS arm64, git 2.41.0, 50 comparisons, 0 differ): for each kind that has a git
folder, a file `vnoc/tasks/x` in the common folder and `vnoc/here.toml` in the worktree's own git folder were there, byte for byte and
listing for listing, after `git gc --prune=now`, `git worktree prune`, `git fsck` and `git status --porcelain` (each exit 0, nothing on
stdout), and after `git worktree remove` the store was there and `here.toml` gone. `git clone` of the main repository has no `vnoc/` in its
`.git` (expected, §6). **D3 holds on macOS.** Not run: Windows (TK2's tests run there in CI), and a `git worktree move`.

**A bare repository, opened on its own folder, has the store its worktrees have** (rule 0). So a project can be planned before
any worktree exists, and each worktree made later sees that plan.

| In the bare folder | |
|---|---|
| write a plan, split a draft, approve, `list`, `show`, `turn` | works |
| a leaf that **creates** a node | works: it is planned code, as in a new, empty repository ([`../model/02`](../model/02-ghosts-and-new-code.md) §6) |
| a touch on code that exists (`changes`, `adds`, `removes`, `reads` of a real node) | refused, with the reason: *there are no files here to find the node in: plan this from a worktree* |
| `next`, `finish` and the other work verbs | refused: *work happens in a worktree* (or in a checkout, [`../model/03`](../model/03-needs-flags-experiments.md) §2) |
| the project's settings (`.vnoc/vnoc.toml`) | not read: the file lives in a checkout. The built-in settings and this clone's apply |

**Checked** (TK2, test `project_open_opens_a_bare_folder`): `Project::open` opens a bare folder, with no change outside `tasks/` and the lock: with no
`.git` entry above it, the folder is its own root, and rule 0 is read on the opened folder first (a bare folder inside another repository is
still bare). The answer is written in full in [`../build/03`](../build/03-phase-1-files-and-commands.md) TK2.

One more small place, beside the store:

| Place | Is | Why not in the store |
|---|---|---|
| `.vnoc/vnoc.toml`, `[tasks]` | the team's settings ([`../model/05`](../model/05-situations-and-settings.md) §3) | committed, on purpose |

## 3. The three places compared

A task could live in `.vnoc/`, and move to the ref when something is run. That is right about the order (files first, the
ref later) and it has one hole.

| | `.vnoc/tasks/` (committed) or `.vnoc/local/` | `refs/vnoc/tasks` | **the shared folder** (D3) |
|---|---|---|---|
| every worktree sees it at once (1) | **no.** `.vnoc/` is part of the working tree: each worktree has its own copy. Committed, it reaches the others at a merge; in `local/`, never | yes | **yes** |
| in no branch (2) | no / yes | yes | **yes** |
| one write wins (3) | a lock file | git moves a ref only from the value you read | **a lock file**, as tours have |
| a write costs (4) | a file | about five git processes: blobs, trees, a commit, the ref. More on Windows **[measure]** if ever needed | **a file** |
| a person can open it (5) | yes | no: `git cat-file`, or a screen made for it | **yes** |
| the extension can watch it | yes | a ref is a file, or a line in `packed-refs`, or a reftable | **yes** (TK0 check 2: outside the opened folder) |
| a history for free | git, if committed | yes | no. The log says who and why (D6); a private git history beside the store keeps the text (§6) |
| another machine (6) | by commit, if committed | by push and fetch of the ref (a refspec to set up) | no. §5 |
| dirties the working tree | yes | no | **no** |
| the core has the code | yes | no: a new module of git plumbing | **yes**: `atomic.rs`, `lock.rs`, the tours' log |

So: **the "move" you imagined is real, but it is from the shared folder to the ref, and it is not "when something is run": it is
"when you send the plan to another machine"** (§5). There is no private stage before that. A proposed plan must be seen at once by
you and by the other worktrees, flags and ghosts and all, so it starts in the shared folder like everything else.

Others keep things in the git folder too: git-bug keeps its index in `.git/git-bug`, git-lfs its objects in `.git/lfs`
([`../research/01`](../research/01-other-tools.md) §A).

## 4. SQLite

SQLite in the ref with the folder structure, or is the folder enough?

**The folder is enough** (D5).

| | |
|---|---|
| **SQLite inside a ref, or committed** | no. A database is one binary file: git cannot merge it, cannot show what changed, and stores it whole again on every commit |
| **SQLite beside the files, as an index** | not now. Two stores must be kept equal, and that is where the trouble is. Beads did exactly this (JSONL in git, SQLite beside it) and left it; its author called the sync between the two the weak part ([`../research/01`](../research/01-other-tools.md) §A) |
| **the files, read into memory** | yes. A plan is small: 300 tasks are 300 small TOML files and their logs. `docs/README` F3 decided the same for the index: memory first, SQLite behind the same interface if a measure asks |

What is read when: the tree, the states, the flags need every `task.toml` (small). `list`, `next` and `turn` also read the logs of the
tasks that are not done, dropped or landed: *needs you* is an open question in a log, and a closed task has none. *Your turn* reads
the finished tasks' logs too, and not the dropped ones': an agent's proposal may wait on a finished task. Any other log is read only
for the task that is shown.
The timeline ([`../screens/02`](../screens/02-the-screens-plan.md) §10, G) needs every log: that is the first thing that might want a cache.

**Measured** (TK0 check 8, `tasks_checks store`, release build, macOS arm64, 2026-12-09; a store of `n` folders, each a `task.toml` of 8
touches (about 1.3 KB) and a `log.jsonl` of 50 lines; read every file, parse with `toml_edit`, fold into a tree with a roll-up of the
states; median of 9 warm runs; `purge` needs root here, so *cold* was not measured: the first run in a new process, with the files
just written, is within 4 ms of the warm median, which is what a warm cache looks like):

| `n` | `task.toml` only (read + parse + fold) | of which read · parse · fold | `task.toml` + every `log.jsonl` (50 lines each) |
|---|---|---|---|
| **300** | **13.2 ms** (min 13.0, max 13.6; two runs while the machine was compiling gave 16.8 and 20.1 ms) | 3.8 · 7.5 · 0.1 ms | 27.6 ms |
| **2,000** | **97 ms** (min 94, max 103; 109 and 139 ms while compiling) | 30 · 53 · 1 ms | 191 ms |

So **D5 holds** (no SQLite; reading all of 300 tasks is 13 ms, 27 ms with every log), and **the 20 ms line of the plan is met on a
quiet machine and passed on a busy one**: 300 `task.toml` are 13 ms, 17 – 20 ms while the machine was compiling, and the logs double it. So the rule: **`list`, `next`, `turn`
and the tree read every `task.toml`, and the logs of the tasks that are not done, dropped or landed (*Your turn*: the finished ones too); any other `log.jsonl` is read for the
task shown.** A store's open tasks are a part of it, so this costs between the two columns above.
Parsing is half of the cost (`toml_edit` keeps the document's formatting). At 2,000 tasks a read is over 100 ms: the cache of the tours
(a record per file with its size and changed-time) is what comes first, then SQLite, as written above. Not measured: Windows.

**Measured again in the store itself** (TK2, `Store::read()`, the test `measure_read_of_300_tasks`, release build, macOS arm64, git not involved, 2026-12-10): the same 300
tasks (TK0 check 8's sizes: a `task.toml` of 8 touches, a `log.jsonl` of 50 lines; ten units, the rest leaves, so that nearly every task has its
touches; a fifth of them *done*), but through the real code: `fs::read`, `TaskFile::parse` (typed fields, every `[[touch]]` checked, the document
kept), `fold` (the tree, the numbers, the checks of the rules), `rev` read first. Median of 9 warm runs, three runs of the test:

| `n` = 300 | median (the three runs) | min – max of the nine |
|---|---|---|
| `read()`: every `task.toml`, no log | **16.5 · 17.8 · 16.6 ms** | 16.1 – 29.5 |
| `read()` + `open_logs()`: the logs of the tasks not done or dropped (about four fifths of the 300) | **27.2 · 29.7 · 27.5 ms** | 26.4 – 41.6 |
| `read()` + every log (300) | 31.0 · 34.5 · 30.4 ms | 30.1 – 48.3 |

So the real `read()` is about **3 ms over TK0's 13.2 ms**: the typed parse and the fold's checks cost what TK0's field-by-field reading did not. It is under the
20 ms line; `read()` with the open logs is over it (27 – 30 ms), as TK0's 27.6 ms with every log was. A `list` or a `turn` on 300 tasks is about 30 ms, which a
person does not feel. Not
measured: Windows, 2,000 tasks, a cold cache.

## 5. The ref, later

Phase 5. The ref is not where tasks live: it is **how the folder travels**.

```
 vnoc task push      the store, as it is → one commit on refs/vnoc/tasks → git push <remote> refs/vnoc/tasks
 vnoc task pull      git fetch → the fetched commit's files, merged into the store by V-NOC itself
```

The folder is laid out for that day, which costs nothing now:

| Laid out so | Because |
|---|---|
| one folder per task, the parent on the child | two machines that add two tasks never touch one file |
| `log.jsonl` and `answers.jsonl`: lines only added, each with an id | V-NOC merges two copies by taking every line once, in time order. Git's own line merge is not asked |
| `task.toml`: small, and what changes most (the state, the claim) is also in the log | when two machines changed one `task.toml`, the newer log decides |
| `format = 1` in the store | a newer store is opened read-only (the rule of `vnoc.toml`) |

Not designed further here. It is written when two people ask for it.

## 6. What is given up

| Given up | How much it matters |
|---|---|
| **a clone does not carry the plan** | none for one machine. It is the push and pull of §5 |
| **deleting the repository's folder deletes the plan** | the same is true of an unpushed ref, a stash, a local branch. `vnoc task export` (phase 1, TK5) writes the whole plan as one file for a backup |
| **git's history of the plan, in the project's own repository** | the two jobs are divided. **The log says who and why**: git would say "a file changed", the log says "agent B handed back, out of context". **Git keeps the text**, in a private history of the store: `.git/vnoc/history`, a second git directory whose work tree is the store. The project does not see it, the store's files stay the truth, and it is never used to turn the store back. Not built yet: a step of its own ([`../loop/5-build/1-slices.md`](../loop/5-build/1-slices.md) §2). Until then a document's old text is lost when it is edited |
| **the plan is not reviewed in a pull request** | it never was with the ref either. A plan worth keeping in the repository is a tour or a doc; `vnoc task export --md` (later) could make one |

Next: [`02-the-files.md`](02-the-files.md)
