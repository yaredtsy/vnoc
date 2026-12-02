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
| 1 | be seen by **every worktree** of the clone the moment it is written | agent B must see agent A's plan before it starts (K10's whole point) |
| 2 | be in **no branch** | a plan that travels in a branch is not seen by the others until a merge |
| 3 | let **one write win** | two agents must not take one leaf (K21) |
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
1. walk up from the opened folder to the first folder with a .git entry          (Project::git_root)
2. .git is a folder                         → the common folder is that folder
3. .git is a file "gitdir: <path>"          → read <path>/commondir when it exists (a linked worktree): the common folder is <path>/<its text>
                                              no commondir (a submodule)          : the common folder is <path>
4. no .git anywhere                         → no common folder: the store is <opened folder>/.vnoc/local/tasks/
```

| Case | The store | |
|---|---|---|
| the main checkout | `.git/vnoc/tasks/` | |
| a linked worktree | the main repository's `.git/vnoc/tasks/` | the same folder as above |
| a submodule | the submodule's own git folder (under the parent's `.git/modules/…`) | a submodule is its own project |
| a bare repository with worktrees | the bare folder's `vnoc/tasks/` | there is no main checkout; the store still has one home |
| no git | `.vnoc/local/tasks/` | one checkout, so one folder is enough. `.vnoc/local/` is ignored already. This is the one case where tasks create `.vnoc/` (as `tour start` does, tours D16) |

**[check]** TK0 check 1 proves each row, and that `git gc`, `git worktree prune`, `git worktree remove` and `git clone` leave the
folder alone (a clone does not copy it: expected, §6).

Two more small places, beside the store:

| Place | Is | Why not in the store |
|---|---|---|
| `<this worktree's own git folder>/vnoc/here.toml` | who works in this worktree, and on what ([`02`](02-the-files.md) §6). For the main checkout: `.git/vnoc/here.toml`. For a linked one: `.git/worktrees/<name>/vnoc/here.toml` | it is about one worktree. Git removes that folder with the worktree, and the file with it |
| `.vnoc/vnoc.toml`, `[tasks]` | the team's settings ([`../model/05`](../model/05-situations-and-settings.md) §3) | committed, on purpose |

## 3. The three places compared

Your idea was: a task lives in `.vnoc/`, then moves to the ref when something is run. It is right about the order (files first, the
ref later) and it has one hole.

| | `.vnoc/tasks/` (committed) or `.vnoc/local/` | `refs/vnoc/tasks` (K10) | **the shared folder** (D3) |
|---|---|---|---|
| every worktree sees it at once (1) | **no.** `.vnoc/` is part of the working tree: each worktree has its own copy. Committed, it reaches the others at a merge; in `local/`, never | yes | **yes** |
| in no branch (2) | no / yes | yes | **yes** |
| one write wins (3) | a lock file | git moves a ref only from the value you read | **a lock file**, as tours have |
| a write costs (4) | a file | about five git processes: blobs, trees, a commit, the ref. More on Windows **[measure]** if ever needed | **a file** |
| a person can open it (5) | yes | no: `git cat-file`, or a screen made for it | **yes** |
| the extension can watch it | yes | a ref is a file, or a line in `packed-refs`, or a reftable | **yes** (TK0 check 2: outside the opened folder) |
| a history for free | git, if committed | yes | no: the log gives it (D6) |
| another machine (6) | by commit, if committed | by push and fetch of the ref (a refspec to set up) | no. §5 |
| dirties the working tree | yes | no | **no** |
| the core has the code | yes | no: a new module of git plumbing | **yes**: `atomic.rs`, `lock.rs`, the tours' log |

So: **the "move" you imagined is real, but it is from the shared folder to the ref, and it is not "when something is run": it is
"when you send the plan to another machine"** (§5). There is no private stage before that. A proposed plan must be seen at once by
you and by the other worktrees, flags and ghosts and all (K11), so it starts in the shared folder like everything else.

Others keep things in the git folder too: git-bug keeps its index in `.git/git-bug`, git-lfs its objects in `.git/lfs`
([`../research/01`](../research/01-other-tools.md) §A).

## 4. SQLite

Your question: SQLite in the ref with the folder structure, or is the folder enough?

**The folder is enough** (D5).

| | |
|---|---|
| **SQLite inside a ref, or committed** | no. A database is one binary file: git cannot merge it, cannot show what changed, and stores it whole again on every commit |
| **SQLite beside the files, as an index** | not now. Two stores must be kept equal, and that is where the trouble is. Beads did exactly this (JSONL in git, SQLite beside it) and left it; its author called the sync between the two the weak part ([`../research/01`](../research/01-other-tools.md) §A) |
| **the files, read into memory** | yes. A plan is small: 300 tasks are 300 small TOML files and their logs. `docs/README` F3 decided the same for the index: memory first, SQLite behind the same interface if a measure asks |

What is read when: the tree, the states, the flags need every `task.toml` (small). A log is read only for the task that is shown.
The timeline (phase 5) needs every log: that is the first thing that might want a cache. **[measure]** TK2: reading a store of 300
tasks. If a one-shot command passes 100 ms because of it, the answer is the tours' one first (a record per file with its size and
time), and SQLite after.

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
| a claim names its machine | a claim from another machine is shown, not trusted as alive |
| `format = 1` in the store | a newer store is opened read-only (the rule of `vnoc.toml`) |

Not designed further here. It is written when two people ask for it.

## 6. What is given up

| Given up | How much it matters |
|---|---|
| **a clone does not carry the plan** | none for one machine. It is the push and pull of §5 |
| **deleting the repository's folder deletes the plan** | the same is true of an unpushed ref, a stash, a local branch. `vnoc task export` (phase 1, TK5) writes the whole plan as one file for a backup |
| **git's history as the timeline** (K20) | the log does it (D6), and says more: git would say "a file changed", the log says "agent B handed back, out of context" |
| **the plan is not reviewed in a pull request** | it never was with the ref either. A plan worth keeping in the repository is a tour or a doc; `vnoc task export --md` (later) could make one |

Next: [`02-the-files.md`](02-the-files.md)
