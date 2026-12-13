# 29 · build 03. Phase 1: the files and the commands

```
phase 1                                     one checkout, the command line only
├── TK1   the records and the fold          no disk
├── TK2   the store                         found from any worktree · the lock · rev · trash
├── TK3   what is computed                  ghosts · needs · order · ready · waiting · the why     no disk
├── TK4   reading                           list · show (the brief) · turn
├── TK5   writing a plan                    plan --file · add · edit · move · need · export · import
├── TK6   your verbs on a plan              approve · send-back · drop · delete · restore
├── TK7   the work verbs, and the inbox     next · note · step · touch · finish · hand-back · take · give
├── TK8   questions and review              ask · answer · pass · send-back a leaf · stop
├── TK9   ghosts in find and tree
├── TK10  the skill, the guide, install
└── TK11  the trial                         STOP 1
```

Every step follows the rules of [`01-order.md`](01-order.md) §2. In this phase a ghost is *planned* or *here*, and a need is met
when the needed leaf is in `review` or `done`: one checkout, so the code is under your hands. Branches arrive in TK13.

In this phase every unit is worked `here`: in this checkout, on the branch it is on ([`../model/03`](../model/03-needs-flags-experiments.md) §2);
`[tasks] place` arrives in TK13.

Nothing in this phase asks the settings table: where a later phase will ask it, this phase does what the preset `balanced` says, in
one function (`tasks::when::answer`, a stub here that TK12 fills), so no step has to be opened again.

---

### TK1 The records and the fold (no disk)

| Files | What |
|---|---|
| `crates/vnoc/src/tasks/mod.rs`, `lib.rs` | the module |
| `tasks/id.rs` | `TaskId`: four to six characters of `0-9a-z` without `l o i u`; `parse`; `new(taken: &HashSet<TaskId>)` (random, checked) |
| `tasks/address.rs` | `Address { path: RepoPath, name: Option<String> }` from `path::name` or a path, on top of `node_ref::NodeRef::Location`; `Kind`: function · class · file · folder · `Other(String)`; `agrees(kind)`: a function or class has a name, a file or folder has none ([`../model/02`](../model/02-ghosts-and-new-code.md) §6) |
| `tasks/task.rs` | `TaskFile` ⇄ `task.toml` with `toml_edit` ([`../storage/02`](../storage/02-the-files.md) §2): `Stored` (the seven stored states), `Touch { role, node, id, kind, why, seen, tie, skip, found, was, from, ok }`, `Role` (creates · changes · adds · removes · reads · about), `Tie` (caller · test · list · user · helper · `Other(String)`), **the ripple** (`type = "ripple"`, `of`, `mode`: with · after, `why`; its touches each have a tie), the merge leaf (`type = "merge"`, `for`), `ok` (a table of name → why: the answers a plan gives in advance, on a task or on a ripple's touch), `fixes`, `auto` (a creation leaf the core appended), `Claim`, `Run`, `Need`, labels, `when`. `parse(text)`, `print()`. A key it does not know is kept; so is a comment |
| `tasks/log.rs` | one type per record of [`../storage/02`](../storage/02-the-files.md) §4 (with `reopen`, `recheck`, and `round` on `finish`), with serde; `rounds(log) -> u32`; `parse_line`, `print_line` (keys in the order of storage/02 §4, no white space, `\n`); an unknown `type` parses to `Record::Other`; `EntryId` (`e1`… in a task's log, `q1`… in `answers.jsonl`); one `answer` type for both files |
| `tasks/plan.rs` | `fold(files: Vec<(TaskId, TaskFile)>) -> Plan`: the tree from `parent`; the children in `place` order; the numbers (`2.3`): the top task has no number; every task under it is numbered by its place; the first child, when its place is exactly 0 (the step of new folders and files, [`../model/02`](../model/02-ghosts-and-new-code.md) §2), is `0`, and the others count from 1, so adding that step moves no number; `Problem`s; `Plan::leaf_ids`, `children`, `root_of`, `path_to` |

Tests (tables):

- `task.toml`: each example of storage/02 §2 parses and prints back byte for byte; a file with an unknown key and a comment keeps
  both after one field is changed; a `[[touch]]` with an unknown role is one problem and the other touches load; a leaf's write or read with no `why` is one problem, a ripple's node, a `found` touch or an `about` touch with none is not; a ripple's touch with no
  `tie` is one problem; a tie that is not one of the five words is kept as words; a leaf with two writes is one problem (the
  first is kept); a ripple whose `of` names no leaf is placed under *could not be placed*; `id` in the file
  that is not the folder's: the folder wins, one problem.
- `log.jsonl`: each example line of storage/02 §4, and the `answers.jsonl` line of §5, parses and prints back byte for byte; each record prints and parses back to itself; an `answer` of each form of `q` (`on`; `name` with `with`; `name` with `a` and `b`); an `answer` with both `option` and `pick` is one problem; a `claim` with no `branch`, `base`, `main` parses; a `finish` with no `check` parses, and one with no `round` is one problem; a line with an unknown key parses; an unknown type is skipped with no
  problem; `\r\n` line ends; a last line with no `\n` is not read; a broken middle line is one problem and the rest loads.
- ids: the forms that parse and those that do not; `new` never gives a taken one (10,000 draws against a set of 1,000).
- addresses: `app/a.py::C.m`, `app/a.py`, `app/`, `a.py::` (refused: an empty name), `../x.py::f` (refused), an absolute path (refused), `\` (accepted in,
  never printed); `app/` is accepted and its last `/` is not kept; `agrees`.
- fold: a flat list becomes the tree; numbers follow the places, and a place between two (`1.5`) sorts between them; a task whose
  parent is missing is under *could not be placed* with one problem; two tasks that name each other as parent are one problem and
  both are placed at the top; a task with children **and** touches is one problem (its touches are ignored); a parent's stored state
  other than `draft`, `proposed`, `dropped` is ignored.

**The whole plan** ([`../model/07`](../model/07-plans-and-tasks.md)), in this step: the stored state `draft`; a task's `type`: work (the
default) · `no-code` (with `options`, or `closes = "agent"`), beside `ripple` and `merge`; on any task `key` (a stable name, unique in its unit),
`[[doc]]` (a `path` in the repository or a `url`, with a `why`; a missing why or a path outside the project is a refusal), `[lead]` and `[[reviewer]]` (kept and printed; the stages `command` and `you` are used from TK8, the stage `agent` and `[lead]` after stop 2: until then both are read as `you`), `about` touches (its scope), `commit` (commit here when done: the message, or `true`); and the marks `step = true` and `unit = true` ([`../model/00`](../model/00-one-rule.md) §4).
The fold: only a task of the type `work` with no children and no write is a draft, whatever its state says, unless it is dropped; the number shown is the `key` when there is
one. Tests: each new field prints and parses back; two tasks with one `key` in a unit: one problem; a `no-code` leaf with a write is
one problem; a `unit` inside a `unit` is one problem; `step` on a task whose children are not all leaves is one problem.

**What a task is told** ([`../model/09`](../model/09-context-rules-skills.md)), in this step: `skills` (names) on any task; `rules.md` in any task's
folder; **a `reads` touch needs a `why`**. Tests: each prints and parses back; a read with no why is one problem.

**Needs on what is used** ([`../model/03`](../model/03-needs-flags-experiments.md) §1, [`../model/02`](../model/02-ghosts-and-new-code.md) §1), in this step: a touch may have `from`, a task's id: the task that gives a node which is not in the code yet. Refused
on a `creates`. Tests: it prints and parses back.

Commit: `tasks TK1: task.toml, the log's records, and the fold (no disk)`

---

### TK2 The store

| Files | What |
|---|---|
| `tasks/place.rs` | `Place::find(project: &Project) -> Place`: the common folder by the five rules of [`../storage/01`](../storage/01-where-it-lives.md) §2 (rule 0: a bare repository opened on its own folder), **reading files only**; `store_dir()`; `here_file()` (this worktree's own git folder); `main_checkout()`; `Place::NoGit` gives `.vnoc/local/tasks/` and `.vnoc/local/tasks-here.toml` |
| `userdata/lock.rs` | `TasksLock::take(store_dir)`: the third lock of that file, on `<store>/lock`, with the tours' wait and retry (TK0 check 3's numbers) |
| `tasks/store.rs` | `Store::open(place)` (makes nothing); `init()` (the folder, `store.toml` with `format = 1`, `rev` = 0; with no git also what `vnoc init` makes, and says so); `read() -> Loaded { plan, problems, rev }` (every `task.toml`; no log); `read_log(id)`; `open_logs(&plan)`: the logs of the tasks that are not done or dropped ([`../storage/01`](../storage/01-where-it-lives.md) §4; *landed* arrives in TK13); `write(&mut self, f)`: take the lock, read `rev`, run `f` on a `Change` (new tasks, rewritten `task.toml`s, lines to add to logs, `plan.md`s), write each atomically, `rev + 1`; `new_id()`; `trash(unit)`, `trashed()`, `restore(entry)`; a `format` above 1: reads work, `write` fails with `StoreError::Newer` |
| `tasks/here.rs` | `Here` ⇄ `here.toml` ([`../storage/02`](../storage/02-the-files.md) §6): `read(place)`, `write`, `clear`; `who()`: the name, or `you` |

`Change` is the one way to write: a step that wants to write two files and a log line builds one `Change`. It is written under the
store's lock, in one order, with `rev` last of all.

**Checked** (TK2, `store.rs`; the tests `what_a_reader_sees_between_the_writes` and `a_crash_after_any_step_leaves_whole_files_and_the_next_write_goes_on`
read the store after each step): the order of a `Change`'s writes is **the texts** (`plan.md`, `rules.md`), **the `task.toml` files**, **the
moves to the trash and back**, **the lines added to the logs**, **`rev`**. Each file is replaced whole (`write_atomic`) or has lines added
(one `write` for all the lines of one log, `sync_all`); a log's last line with no `\n` (a writer that was killed) is ended before ours. What a
reader that began before the journal was there (it takes no lock) sees between the steps of one change that makes a task `n` (its words, its `task.toml`, its first line) and
changes a task `c` (its `task.toml` and a line in its log):

| After | A reader sees |
|---|---|
| (before) | `rev 1` · `c` is *todo*, its log has 1 line |
| `n/plan.md` | nothing new: a folder with no `task.toml` is not a task (*the folder is the list*), and is not a problem |
| `c/task.toml` | `c` is *doing*; its log has no line yet to say so; `rev` is the old one |
| `n/task.toml` | `n` is in the plan, with no log line |
| `n/log.jsonl` | `n` has its first line |
| `c/log.jsonl` | `c` has its line |
| `rev` | `rev 2` |

So a reader may see a `task.toml` whose log line is not there yet, **never the opposite**; and `rev` is never ahead of what it says was
written, so a reader that kept a number and reads again when it moved misses nothing. This is what a reader sees **for the milliseconds of a write**. **A crash does not leave it**: the change is written first, whole,
as one journal (TK2a), and whoever opens the store next finishes it. After a crash the store has all of a change or none of it, as
[`../model/00`](../model/00-one-rule.md) §8 and S6 say.

Tests (each makes its own repository in a temp folder):

- **Checked** (TK2, `place.rs`, the test `project_open_opens_a_bare_folder`): `Project::open` opens a bare folder ([`../storage/01`](../storage/01-where-it-lives.md) §2,
  rule 0), **with no change** outside `tasks/` and the lock. It asks for a folder and walks up for a `.git` entry; a bare folder has none, so
  `git_root()` is the folder itself and `prefix()` is empty. `Place::find` reads rule 0 on `open_dir()` before it looks at `git_root()`, so a bare
  folder that sits *inside* another repository (`outer/vendor.git`, where `Project::open` walks up to `outer`) is still bare and has its own
  store (the test `a_bare_folder_inside_a_repository_is_still_bare`). What the rest of V-NOC does with `git_root()` on a bare folder (`UserData`
  would put a `.vnoc/` in it) is outside this step.
- a bare repository opened on its own folder has the store its worktree has, and `Place` says it is bare (`is_bare()`); a task written there is read from the worktree. The refusals there come with their commands: a touch on a real node in TK5, the work verbs in TK7.
- the six cases of TK0 check 1 give the folder `git rev-parse --git-common-dir` gives; a task written from a linked worktree is read
  from the main checkout and from a second linked worktree.
- no git: the store is `.vnoc/local/tasks/`, `.vnoc/` has what `init` makes, and `git status` is not asked.
- `here.toml` is in the worktree's own git folder; after `git worktree remove` it is gone and the store is not.
- the race of TK0 check 3, as a test, with threads: no line lost, `rev` exact. **Runs in CI on Windows.**
- a `task.toml` that does not parse is one problem; the other tasks load; a folder under `tasks/` whose name is not an id is ignored
  and reported once.
- `store.toml` with `format = 2`: `read` works, `write` is refused with the reason.
- `trash` moves a unit and everything under it, with a `trashed.toml`; `restore` puts them back; a restore onto an id that exists
  again is refused and nothing is overwritten.
- **[measure]** `read()` on 300 tasks (TK0 check 8's generator), written into storage/01 §4.

Commit: `tasks TK2: the store: found from any worktree, one lock, rev, trash`

---

### TK2a The journal: a write is all or none

| Files | What |
|---|---|
| `tasks/store.rs` | **the journal**: every `Change` is first written whole into one file, `<store>/journal.json`, atomically (the tours' way: a temporary file, `sync_all`, a rename). **The rename is the moment the change counts.** Then the change is applied, in TK2's order, and the journal is deleted. A `Change` that only adds one line to one log needs no journal |
| | **finishing a journal**: every open of the store that finds `journal.json`, a read as well as a write, takes the lock, looks again, finishes the journal it finds, deletes it, and only then reads or writes |
| | **applying twice is safe**: a whole file is replaced; a log line whose id the log already holds is skipped; a torn last line (no `\n`, a writer that was killed) is cut off before a line is added; a trash move whose source is gone and whose target is there is done; `rev` is set to the number the journal holds, never increased |
| | `trashed.toml`: the keys `id` · `at` (UTC, as in the logs) · `tasks` ([`../storage/02`](../storage/02-the-files.md) §5) |
| `tasks/place.rs` | a `.git` file whose `gitdir` points at nothing is refused with the reason (*`.git` points at `<path>`, which is not there*), and nothing is made ([`../storage/01`](../storage/01-where-it-lives.md) §2, rule 3) |

Tests:

- a crash after each step of a `Change` (the journal written, each file, each log, `rev`), then **(a)** a reader and **(b)** a writer opens the
  store: both see the whole change, and S6 holds (every stored change has its record).
- a crash before the journal's rename: the store is as it was, and no journal is found.
- the journal applied twice gives the same bytes as applied once, file by file.
- a reader that opens the store while a writer holds the lock with a journal waits for it, and then reads the whole change.
- a change of one log line writes no journal.
- a `.git` file that points at nothing: `Place::find` refuses with the reason; nothing is made.
- `trashed.toml` has `id`, `at`, `tasks`; a trash and a restore go round as in TK2.

Commit: `tasks TK2a: the journal: a write is all or none`

---

### TK3 What is computed (no disk)

| Files | What |
|---|---|
| `tasks/code.rs` | `trait Code { fn find(&self, address: &Address, id: Option<&NodeId>) -> Found; fn text(&self, address: &Address) -> Option<String>; fn named_in(&self, name: &str) -> Vec<Address> }` (the last over `grep.rs`: the nodes whose text has the name as a whole word) with `Found::Here { kind, id, lines }`, `Found::Near(Vec<Address>)`, `Found::Nothing`; `IndexCode` over `Index::resolve_ref` (the ID first, then the exact address: tours D6's two checks); `ListCode` for tests |
| `tasks/ghost_tree.rs` | **the ghost tree** ([`../model/02`](../model/02-ghosts-and-new-code.md) §7), built in memory and never stored: every address a `creates` names → its chain of links → for each link not in the code a ghost, with its creating leaf or *implied* (no leaf creates it) → linked both ways to the leaf that creates it, the leaves that write into it, the leaves that read it → laid over the real tree as an overlay (the index is not changed). `GhostTree::find(address) -> Here \| Ghost \| Nothing` is what `Code` answers with; `GhostTree::unmade() -> Vec<(Address, Kind, Vec<TaskId>)>`: the implied files and folders that more than one leaf needs (TK5 gives each a leaf). Clashes are `Refusal`s: a path that is a file in one place and a folder in another · a function in a file with no driver · two paths that differ only by case |
| `tasks/compute.rs` | `compute(plan: &Plan, code: &dyn Code) -> Computed`: **ghosts** (from the ghost tree: each `creates` whose address is not here, with its leaf; and the **implied** ones: a missing file, folder or class above it, each once, with the leaves that write into it); **needs** (from a ghost: a leaf that reads or changes an address another open leaf creates · from order inside a unit: two leaves that write one node, or one inside the other, or into one implied file · typed needs); **met** (the needed leaf is `review` or `done`); **ready / waiting** with what for; **a parent's state**: the one that most needs a look, in this order: needs you · quiet (TK18) · review · doing · waiting · ready · done; draft or proposed only when nothing else is there; a dropped leaf does not count; `progress` (leaves done of leaves) |
| `tasks/compute.rs` | `check_order(plan, code) -> Vec<Refusal>` (`Refusal` lives here: a kind, the tasks, the why, the command that would work): a loop of needs, named; a leaf that changes or reads what an earlier leaf of its unit removes ([`../model/03`](../model/03-needs-flags-experiments.md) §2) |
| `tasks/why.rs` | `check(why, role, address) -> Result<(), WhyProblem>`: one line, at most 120 characters, and after dropping the role's words and the node's name at least `why-min-words` words are left ([`../model/01`](../model/01-task-and-touch.md) §3) |

Tests (plans written as tables, `ListCode`):

- the likes plan ([`01-order.md`](01-order.md) §4): the ghosts are `Like`, `save_like`, `count_likes`, `like_post`, the files
  `blog/models/like.py` and `blog/api/likes.py`, and `blog/store/likes.py` implied once with two leaves in it; 1.2 and 1.3 wait for
  that file's creation leaf; 2.1 needs 1.2 and 2.2 needs 1.3 (they read their ghosts); with 1.2 in `review` 2.1 is ready and 2.2 is not.
- order inside a unit: two leaves on `Post`: the later needs the earlier; a leaf on a function and a later leaf on its file:
  the same; two leaves of **different** units on one node: no need (that is a flag, TK14); a `creates` in a file that exists is
  an implied `adds` on that file (kept in `Computed` for TK14; inside one unit it is an order like any two writes on one node).
- a ghost that is here (the address is in `ListCode`): no ghost, no need; the touch stays.
- the ghost tree: three leaves that create functions in `blog/likes/store.py`, a leaf that creates the folder and one that
  creates the file: one ghost folder and one ghost file under it, each with its leaf, three ghost functions; the functions' leaves
  need the file's, and the file's needs the folder's; with no leaf for the file: it is *implied*, with three leaves under it;
  the folder exists in `ListCode`: only the file and the functions are ghosts; `App/x.py` and `app/y.py`: refused, both
  named; `a/b` as a file and `a/b/c.py`: refused; a function planned in `notes.md`: refused.
- a typed need; a typed need that makes a loop is refused with the loop named (`2.1 → 3.2 → 2.1`).
- 3.2 changes a node 1.4 removes: refused, with both numbers.
- a parent's state for each mix of children; a unit with one question in it *needs you*.
- the why: `"changes rank_posts"` refused · `"update function"` refused · `"rank by likes, the newest first on a tie"` passes · two
  lines refused · 121 characters refused · a read's why of two words passes (it is not held to the count of words); a read with no why is refused.

**The whole plan**, in this step: a draft is never ready and never waiting: it is *a draft*; a `no-code` leaf makes no ghost and no order, and **anything can need one**: the need is met when the leaf is closed: answered
(a question, a thing done by hand), or passed (a finding: `closes = "agent"`). Tests: a leaf that needs an open question is waiting, *for your answer
to A9*; answered: ready; a draft with three leaves waiting on it: none is ready. **The unit of work** is asked in one place, `Plan::unit_of(task)`: the nearest task at or above it with the mark `unit`; with no mark under a top task, that top task
([`../model/00`](../model/00-one-rule.md) §4). Order is computed inside a unit, and (from TK14) flags between units. A task above
units is never ready and never claimed; a leaf that writes code under no unit, with units beside it, is one problem.

**What a task is told**, in this step: `tasks/told.rs`, no disk: `told(plan, task, notes: &dyn Notes) -> Told`, each piece with its
source: **the code's rules** (for each node the task writes: the notes tagged `rule` on it and on every file and folder above it,
the top first; for a ripple's nodes: titles only), **the work's rules** (`rules.md` of the project task, each parent, the task),
**skills** (the task's own, its parents', and those the rule notes name), and for each context node its why and its notes'
titles. `Notes` is a trait (a list, in tests): the notes on a node, and a task's `rules.md` (`task_rules`). Tests: a leaf in `app/models/cart.py` gets `app/` then `app/models/` then the work's
rules, in that order, each with its source; a leaf in `api/` does not get the rules of `app/models/`; a skill named in a rule
note is in SKILLS with that note as its source; a read with no why is refused by `why.rs` with the reason.

**Removing** ([`../model/01`](../model/01-task-and-touch.md) §3), in this step: a `removes` leaf needs every open leaf of its unit that reads or
changes the node, and every open leaf of its unit whose write is on a node that **names** it (`Code::named_in`), but its own ripple; a file or folder is removed after what it holds; everything inside a removed file or folder is removed with it; a
leaf that writes inside it afterwards is a `Refusal`, one before it a warning; the ripple of a `removes` leaf must be `with`. Tests:
the four-line example (callers, the function, the file, the folder) comes out in that order whatever order the plan had the last
three in; an `after` ripple on a `removes` leaf is refused; a leaf that changes a function in a file a later leaf removes: the
warning, naming both.

**Needs on what is used** ([`../model/03`](../model/03-needs-flags-experiments.md) §1, [`../model/02`](../model/02-ghosts-and-new-code.md) §1), in this step: a read or a change with `from`, whose address no open leaf creates, is a need on that task (a draft:
never met); once a leaf under that task creates the address the need is on that leaf, by the ghost rule, and `from` is written
again by the core. `Computed::waits_on(task)`: for **any** task, the needs under it that point outside it, added up: each with the
outside task named at every level, the leaves that wait, the nodes; with it `ready_under(task)`, and from the other side
`waited_for_by(leaf)`. A parent with something ready under it is not only *waiting*: both counts. Tests (story 1 of
[`../stories/03`](../stories/03-story-1-post-and-comment.md), as tables): 2.1 reads `Post` from the draft *add post*: *add comment*
waits on *add post*; after the split, on 1.1; `waits_on(add comment)` is *add post › 1.1, 1.3 · 2 wait · 1 ready*;
`waits_on(Miniblog)` is empty; `waited_for_by(1.1)` is 2.1; no need between the two features is typed anywhere.

**Nodes inside nodes** ([`../model/03`](../model/03-needs-flags-experiments.md) §3), in this step: `compute::meets(a, b)`: two touches meet when
they name one node, or when one names a node above the other's and is a touch on the whole of it; an `adds` on a file or a class
does not meet a touch inside it; two touches under one node do not meet. It is the one function for the order inside a unit here
and for the flags of TK14. Tests: two functions of one file: no order; a function and a `changes` of its file: an order; a
function and an `adds` on its file: none; anything under a folder and a `removes` of the folder: an order, the removal last.

Commit: `tasks TK3: ghosts, needs, order, ready and waiting, computed (no disk)`

---

### TK3b Two fixes to what TK1 and TK3 compute

| Files | What |
|---|---|
| `tasks/plan.rs` | **place 0**: only the first child can be numbered `0`, and only when its place is exactly 0; every other child counts from 1 ([`../model/02`](../model/02-ghosts-and-new-code.md) §2) |
| `tasks/compute.rs` | **a removal waits for the callers**: every open leaf of its unit whose write is on a node that names the removed node (`Code::named_in`), but the removal's own leaf and its own ripple ([`../model/01`](../model/01-task-and-touch.md) §3). `named_in` is by name, so a node of the same name can add a wait: accepted, and said in a comment |

Tests: adding a step at place 0 to a plan moves no other number (`1.1` stays `1.1`; under a unit `1`, the step is `1.0` and its leaf `1.0.1`); a
child at place 0.5 is `1`; the four lines of `model/01` §3 come out in their order with the caller's leaf a `changes` only, with no read of the removed
node; a removal does not wait for its own ripple.

Commit: `tasks TK3b: the step at place 0 is 0; a removal waits for its callers`

---

### TK3a The fixture: Miniblog, built

| Files | What |
|---|---|
| `crates/vnoc/tests/fixtures/miniblog/` | the code of [`01-order.md`](01-order.md) §4: small (a function is a few lines), Python with a TypeScript client, no framework, the store a dictionary. `Post.body` is used in about twelve functions and tests; `create_app` registers every part's router; `web/index.ts` re-exports every part; `web/api.ts` has a class `PostQuery` with a getter and a setter `word`, where `fetchPosts` keeps the search word: `web/api.ts::PostQuery.word` and `web/api.ts::PostQuery.word#2`, the fixture's case of a name defined twice |
| `crates/vnoc/tests/fixtures/miniblog-plan/` | not yet: the three plan files are TK5's |

Checks, written into [`01-order.md`](01-order.md) §4 under the table: `pytest` passes in a copy outside this repository with only `pytest`
installed; `vnoc tree` outlines every file, with the Python and TypeScript drivers (counts of classes and functions); every address the
three plans of §4 name that exists is found by `vnoc show`, and every one they create is not; `Post.body` is named in how many nodes
(`vnoc grep`).

Commit: `tasks TK3a: the Miniblog fixture`

---

### TK3c A file or folder that is removed waits for the callers of what is in it

| Files | What |
|---|---|
| `tasks/code.rs` | `Code::nodes_in(address)`: the functions and classes inside a file or a folder, from the index (`IndexCode`) and from the list (`ListCode`). Written once, for this step and for TK5's `still-used` |
| `tasks/compute.rs` | **a removal of a file or a folder waits for the callers of what is in it** ([`../model/01`](../model/01-task-and-touch.md) §3: removing a file removes everything in it, and it is removed after what it holds stops being used): every open leaf of its unit whose write is on a node that names a function or a class at its top (TK3d), by TK3b's rule and with its exceptions. **A node inside the removed file or folder is not a caller**: it goes with the file. The refusal of a caller placed after its removal names both moves: the caller before the removal, or the removal after the caller. **Two removals whose nodes name each other** are a loop; its refusal says the fix: one leaf for both, or one in the other's ripple (`with`) |

Tests: leaf 1.1 changes `create_post` to stop calling `clean_text`, leaf 1.2 removes the whole file `blog/text.py`: 1.2 waits for 1.1; the same
with the folder that holds the file; a removed file that nothing names: no wait; a node inside the removed file that names another node in it:
no wait; two removals whose functions name each other: the loop, refused, with its fix.

Commit: `tasks TK3c: a file or folder that is removed waits for the callers of what is in it`

---

### TK3d A removal is searched by its top-level names; a method is left to the check

| Files | What |
|---|---|
| `tasks/compute.rs` | **which names are searched** ([`../model/01`](../model/01-task-and-touch.md) §3): a removed function or class, its own name; a removed file or folder, the names of the functions and classes at its top. A method or a nested function is never searched, removed alone or with what holds it: a removed method gives no caller wait and no caller refusal. A `reads` on it still makes the removal wait (TK3). **The refusal of a leaf that reads or changes the removed node itself**, placed after its removal, names both moves, as the caller's refusal of TK3c does |

Tests, on Miniblog's names: removing `blog/store/memory.py` (`MemoryStore`, with `__init__`, `put`, `get`, `all`, `next_id`) waits for the leaf
that changes `blog/api/app.py::create_app` (it names `MemoryStore`), and not for the leaves that change `update_post` (`data.get`),
`blog/models/post.py::Post` (`super().__init__`) or `web/api.ts::PostQuery` (`get word()`); removing the method `MemoryStore.get` gives no wait
and no refusal; the same with a `reads` on `MemoryStore.get` in the caller's leaf: the removal waits for it; a leaf that changes the removed node,
placed after its removal: refused, with both moves.

Commit: `tasks TK3d: a removal is searched by its top-level names; a method is left to the check`

---

### TK4 Reading: list, show, turn

| Files | What |
|---|---|
| `cli/args.rs`, `cli/mod.rs` | `Task(TaskCommand)`: the subcommands of this step |
| `cli/task/mod.rs`, `cli/task/read.rs` | `list` (units; `<id>`: one level under it; `--all`; `--state <s>`; `--mine`), `show <id>` (`--log`, `--plan`), `turn`. A start of an id is enough when one task has it; several: listed, exit `2` |
| `cli/task/notes.rs` | the notes of the project read from the tree (every doc of every node, on its node) and given to `tasks::told` as a `ListNotes`, with each task's `rules.md`; `vnoc show <node> --rules` uses it with no task |
| `tasks/task.rs`, `tasks/store.rs`, `tasks/told.rs` | `name` and `always` of a `[[doc]]`, `home` and `docs` of a task; `Store::read_plan` and `read_rules`; the documents a task is told of, a note read from its file (`Note::from_markdown`), and `told::reaching`: the rules that reach a node |
| `tasks/brief.rs` | `Brief` as data (each part of [`../agents/02`](../agents/02-commands.md) §3 that this phase has: the head, *under*, HANDOFF, PLAN, WRITE with the rest-of-file line and the implied-file line, CONTEXT with where the node is, LEAVE, CHECK, WITH, MORE) and `print(brief, style)` |
| `tasks/turn.rs` | `your_turn(plan, computed, logs) -> Vec<Row>`: proposed units · leaves in review · open questions, longest first |
| `crates/vnoc/tests/task.rs`, `tests/common/` | the process-level tests of tasks; a helper that makes a repository with the Miniblog fixture in a temp folder and a store from hand-written `task.toml` files (until TK5 gives `plan`) |
| `tests/golden/task-list.txt`, `.json`, `task-list-one.txt`, `task-show.txt`, `.json`, `task-show-parent.txt`, `task-show-waiting.txt`, `task-turn.txt` | |
| `tests/golden/task-outline.txt`, `task-show-prompt.txt`, `task-show-told.txt`, `task-show-rules.txt`, `show-rules.txt` | the goldens of the next two paragraphs |

Tests: the golden files; `--json` has `"schema": 1` and every part of the brief as a key; an id that no task has: exit `2` with the
nearest ids; `list` in a project with no store prints one line (*no tasks yet: `vnoc task plan --file …` or `vnoc task add`*) and
exits `0`, and makes no folder; colours off when not a terminal (`cli/style.rs`).

**The whole plan**, in this step: `vnoc task outline [<id>] [--depth n] [--nodes]`: the tree as you draw it at the top of a file, from any task down, with
states, keys and one line each (golden `task-outline.txt`); `rules.md` of the unit, printed in every brief under it; under DOCS, with their whys: a task's own `[[doc]]`, those of the tasks above it that it names in `docs`, and those above it marked `always`
(`home`, `name`, `always` and `docs` are read here for the first time: TK1 keeps them as keys it does not know); **`show <step> --prompt`**: the brief of a step as a prompt to paste: the files to read (its leaves' reads),
what to build (each leaf, its node, its why), the check, the commit message, the rules (golden `task-show-prompt.txt`). Under a
project task, every brief starts with one line of what the project is, and prints the project's `rules.md` before the unit's.

**What a task is told**, in this step: `Notes` over the core's own notes (`userdata/doc_text.rs`, the tags of 21 C16; the tag is
`[tasks] rule-tag`, default `rule`); the brief's RULES, SKILLS and CONTEXT (each node with its why and its notes' titles), each
line with where it is from; the limit (40 lines of rules, then one line per source); `show --rules`; `vnoc show <node> --rules`:
the rules that reach a node, with no task (golden `task-show-told.txt`, `task-show-rules.txt`, `show-rules.txt`). **[check]** in
this step: whether a folder with no note of its own but under one that has a rule note is found without an ID (it must be: the
walk is by path).

**Checked** (TK4, 2026-12-12, macOS arm64, `vnoc 0.5.0` debug, the Python driver built in release; a copy of Miniblog outside this repository, its own `git init`, `vnoc init`, one note attached with `vnoc doc new blog --title Layout --tag rule`):
**yes, a folder with no note and no ID of its own is found.** `blog/` got a `.vnoc-id`; `blog/models/` has none (`ls -a`), and `vnoc show blog/models --no-code` says `docs (0)` with no ID. `vnoc show blog/models --rules` prints
`a note on blog "Layout"`, and so does `vnoc show blog/models/post.py::Post --rules`; the brief of a leaf that creates `blog/models/like.py::Like` has `Layout` as its first rule (test
`a_folder_with_no_note_of_its_own_under_one_with_a_rule_note_is_found_without_an_id`). The walk is `tasks::code::chain` over the address, a step for each folder, file and class, and asks the notes only of the steps that have some; an ID is only how a note finds
its node, and a step with no ID has no note to find. A ghost's own folders are steps of the walk too: a rule on `blog/store/` reaches a leaf that creates `blog/store/likes.py::save_like`, a file that is not there yet.

**Settled as built, to be confirmed** (the docs were silent or read two ways; none is a rule of the model; each is one place to change):

| Where | What the step did | The doc that is open |
|---|---|---|
| the limit of RULES | 40 lines of rules are printed in full, source by source, in the order of [`../model/09`](../model/09-context-rules-skills.md) §6 (the code's first, then the work's); the first source that does not fit, and every one after it, is one line (`<n> lines · vnoc task show <id> --rules`) | `model/09` §6 *past it each source is one line*: read as *the sources past the limit*, and not as *all of them once the total passes it* |
| a document's `path` | read from the `home` of the task that holds it, as `home/path`; with no `home`, as it is written | `model/07` §4.4 says *a `path` is read from it* and shows a `path` that already holds the whole path |
| a name in `docs` that no task above has | printed in DOCS as `docs = "x": no task above has a document of that name` | `model/07` §4.4 is silent |
| the top task's documents | its own, all of them: nothing above it filters | `model/07` §4.4 *the top shows all of them* may mean every document of the plan |
| the notes of the node a task writes | under its WRITE line, after PLAN | `model/09` §2 says *before the plan*; the example of `agents/02` §3 has PLAN first |
| RIPPLE | printed in the brief with the tie of each node and the count past three, and no marks (`✓ ○` are read from the code: TK17); the rules a ripple's nodes bring are one line, by title | `build/03` TK4 does not list RIPPLE among the parts of this phase |
| *Your turn* | a proposed *unit* (a task that is its own unit and is shown *proposed*), a leaf shown *review*, an open `ask` (the last answer of it is not `answered`), and a no-code leaf that is yours; the longest waiting first, from the record that began the wait; each row says since when, not how long (a text with the time of day in it is no golden) | `build/03` TK6 later changes the leaves in review (`[tasks] review = "unit"`) |
| the one line of *what the project is* | the first line of the top task's `plan.md`, under *under* | `model/07` §4.6 says *its `plan.md` says what the project is* |
| `show <step> --prompt` | the commit message is the step's `commit` mark (`true`: `{unit}: {title}`, the default of `[tasks] commit-message`); a step with none has no line | `agents/02` §1 |
| `--mine` | the tasks whose claim is held by the name in `here.toml`, else `you` | `agents/02` §1 |

Commit: `tasks TK4: vnoc task list, show (the brief), turn`

---

### TK4b The project root's rules

Done whenever A17 of `docs/21` (docs on the project root, `.vnoc/root/`) is merged into `tasks-plan`, between any two steps. No step
waits for it. Until then the project's rules are the top task's `rules.md`, which TK4 prints first.

| Files | What |
|---|---|
| `tasks/told.rs`, `tasks/brief.rs` | the root's rule notes are the first RULES of every brief ([`../model/09`](../model/09-context-rules-skills.md) §6, the order); the root's other docs are one line (*the root has 2 docs: `vnoc show /`*) |
| the command `vnoc show <node> --rules` | the rules that reach a node, the root's first |

Tests: a rule note on `/` is the first line of RULES in a leaf's brief, before the folders' and the top task's; a plain doc on `/` is the one
line and not its text; `vnoc show blog/models --rules` starts with the root's; a project with no root docs: no line (goldens of TK4 unchanged).

Commit: `tasks TK4b: the project root's rules, first in every brief`

---

### TK5 Writing a plan

| Files | What |
|---|---|
| `tasks/plan_file.rs` | `parse(text) -> Result<PlanFile, Vec<Refusal>>` (the flat TOML form of [`../agents/02`](../agents/02-commands.md) §4: reads as `[[task.reads]]` or inline, a ripple as `[task.ripple]` or inline, the same tasks either way; a TOML syntax error is one refusal with its line, and reading stops there; an unknown key is a refusal); `check(file, plan, code) -> Checked { refusals, answer }`: every rule of [`../agents/02`](../agents/02-commands.md) §4 and of [`../model/01`](../model/01-task-and-touch.md) §3, **all reasons at once**; **`check` is one function for every change to a task, not only for `plan`** ([`../model/08`](../model/08-done-and-wrong.md) §5): `touch`, `edit`, `reopen --replan`, a node added to a ripple and `plan --under` all pass the changed tasks through it, with whatever they meet; `to_change(checked, store)`: ids made, places from the file's order, state `proposed`, a `made` record each, `plan.md` from `plan`, `seen` left empty (TK16) |
| `tasks/plan_file.rs` | **the ripple** ([`../model/01`](../model/01-task-and-touch.md) §4): a leaf's `ripple` (two at most, one of each mode) becomes a task of `type = "ripple"` right after it; it has a mode and a `why`, and every node a `tie`; no reads, no children, `creates` only with the tie `test`; for a leaf's node that exists, each ripple node's text names it (`Code::text`), else `untied`, answered with `ok = { untied = "…" }` on that node; a `with` ripple of more than three nodes needs `ok = { wide-ripple = "…" }`, else refused with the picture of the three steps (*can it be `after`?*); in the answer: for each `changes` and `removes`, in how many other nodes its node is named (`Code::named_in`) beside how many the ripple lists, and **the widest ripples** on top |
| `tasks/plan_file.rs` | **new folders and files** ([`../model/02`](../model/02-ghosts-and-new-code.md) §2): for each `GhostTree::unmade()`, a creation leaf is **appended**: `creates`, kind `file` or `folder`, `auto = true`, a made-up why (*holds save_like, count_likes*), put in the unit's (or the branch's) step *new folders and files*, which is made if there is none: at place 0, with no `commit` (the core never places one); a new file or folder that one leaf needs gets none; the answer has **NEW FOLDERS AND FILES**: the new tree, each node with its line and the leaves that wait for it, the appended ones marked |
| `tasks/similar.rs` | for each `creates`: the same address in the code (refuse) · a ghost of the same unit (refuse) · a ghost of another unit (accept; said in the answer; the flag comes in TK14) · the same **name** elsewhere, real or planned (`similar`: must be answered with `ok = { similar = "…" }` on that task) ([`../model/02`](../model/02-ghosts-and-new-code.md) §5). In this step "real" is `Code`, and a name is looked up through the index's names; search joins in TK9 |
| `tasks/edit.rs` | `add`, `edit` (title, plan, check, kind, labels, `[run]`, `--reviewer`, a touch's why), `move_to`, `need`, `export(unit?) -> PlanFile` with ids as keys, `import` (= `plan` on an exported file) |
| `tasks/when.rs` | the stub ([`01-order.md`](01-order.md) §3): what `balanced` answers for each name this step asks (`similar`, `wide-ripple`, `untied`, `still-used`, `renamed`, `your-plan` = `off`), as one function the table of TK12 replaces |
| `cli/task/plan.rs` | `plan --file <f>\|-` `--dry-run` `--replace <unit>` `--as <name>`; `add`; `edit`; `move`; `need`; `export`; `import` |
| `tests/fixtures/miniblog-plan/*.toml`, golden `task-plan.txt`, `.json`, `task-plan-refused.txt`, `task-plan-similar.txt` | |
| `tests/task.rs` | **who wrote the plan** ([`../storage/02`](../storage/02-the-files.md) §6): the likes file by you (a terminal) is `todo`; by an agent (`CLAUDECODE` set) `proposed`; by a writer not known (no terminal, no variable, no `--as`) `proposed`. `your-plan` is `off` here, its default: the setting is TK12's. `names.toml`: one session keeps one name from its first write; the likes file sent twice: one unit, and the second answer is *already proposed* with the unit, `--replace` and exit `0` ([`../model/06`](../model/06-edge-cases.md) E11); the plan file: the example of [`../agents/02`](../agents/02-commands.md) §4 and its inline spelling give the same tasks; a file with a TOML syntax error is one line with its line number, exit `2`, and nothing written |
| `tests/task.rs`, `tests/common/tasks.rs` | TK4's tests make their store with `plan` on `miniblog-plan/`, in place of hand-written files: the top task is *Miniblog*, and the likes plan is the one of [`01-order.md`](01-order.md) §4 (`count_likes` in `blog/store/likes.py`). TK4's golden files are made again (`VNOC_BLESS=1`) and read |

Tests: in a bare repository opened on its own folder, a plan of `creates` is accepted and a touch on a real node is refused with the reason ([`../storage/01`](../storage/01-where-it-lives.md) §2, rule 0). The three Miniblog plan files each become a proposed unit, and `list`, `show` then print TK4's golden shapes; one bad task
among ten: nothing is written, every reason is printed, exit `2`; a misspelled key is refused with the nearest key; `creates` on an
address that exists is refused with *use `changes` or `reads`*; a leaf with children is refused; a `why` that says nothing is
refused with the rule; a leaf with two writes is refused with *one write; the rest is its ripple, or another leaf*; a ripple
node with no tie is refused; one on a node that does not name the leaf's node: refused until `ok = { untied = … }` says why, and the line is
kept on the node; a `with` ripple of four nodes with no `ok` for `wide-ripple`: refused, with the three steps; with it: accepted, and it is
first among *the widest ripples*; the same as `after`: accepted with no more words; a leaf that changes `clean_text` with a
ripple of one of its callers: the answer says *named in N other nodes; your ripple has 1*, N being what `vnoc grep clean_text --names` counts on the fixture (TK3a: 4 functions); a ripple on a leaf that creates its
node is not checked now (TK17 does); a ripple with a read, or with children, or a third ripple on one leaf: refused; `list`
shows `2.3↳ ripple · with · 0 of 4`; `adds` on a node that does not exist is refused (*use `creates`*); three leaves that create functions in one new file and no leaf for the
file: one creation leaf is appended, marked, in a step *new folders and files* at the front, and the three wait for it; with a leaf
for the file already in the plan: nothing is appended; one leaf alone in a new file: nothing is appended, and its brief says
*create it*; a new folder with two new files: a leaf for the folder too, and the files' leaves wait for it; `edit` gives an
appended leaf a real why, and the mark goes; a `similar` not answered: refused,
and the answer names each; answered with `ok = { similar = … }`: accepted, the line kept on the task; `--dry-run` writes nothing (the store's
`rev` is the same); `--replace` on a proposed unit swaps it and trashes the old one; on a unit with anything approved: refused;
`export` then `import` into an empty store gives the same `list`; the answer of `plan` lists each task's id, number, ghosts, needs.

**The whole plan**, in this step: a plan file's task with no children and no write is a **draft** (with `about` for its scope);
**`plan --under <draft>`** turns one into tasks **in place**: the same task gets its subtasks (proposed), or becomes a leaf with its
write, and the file may carry new words for it (`plan = '''…'''` on the draft's own entry), which replace its `plan.md` and are
logged with what it said before;
`--replace` on a split: the answer and the proposal carry **the difference node by node** against the split before (`=` the same
node, why changed or not · `+` new · `−` gone, only when not started · kept: what is doing, in review or done); **the split
against the scope**: an `about` node nothing under the draft writes is named; a write outside the scope is `out-of-scope`. Tests: a
unit of three drafts is accepted and nothing is ready; `--under` makes a proposed branch and leaves the other two alone; a second
split that drops a leaf in review is refused for that leaf and says so; the difference is exact for a split that changes one why,
adds one leaf and removes one; a draft about two files whose split writes one: the other is named; a draft with no scope: *not
checked: this draft names no code*; a draft turned into a leaf keeps its id and its place; its new words are in `plan.md`, its old
ones in the log.

**What a task is told**, in this step: `plan`'s answer lists, for every leaf, the rules and skills its nodes bring, and says so
when that is more than the limit; a leaf that creates a node in a folder with no rule note, beside a folder that has one, is
named once. Tests: a plan with a leaf under `blog/models/`: the answer names the rule note and the skill.

**Removing**, in this step: **`still-used`**: for every `removes`, `Code::named_in` for the node (for a file or a folder: for the functions
and classes at its top, `Code::nodes_in` of TK3c; never a method: the names of TK3d); each node that names it must be
written by an earlier leaf of the plan or be in the removal's ripple, else it is named in the answer and the agent must answer it
(`ok = { still-used = "<why it is not a use>" }`) or change the plan; the tie `helper` is checked the other way round (the leaf's node
names the removed one). Tests: a removal with one caller not in the plan: named, and refused until answered; with the caller in
the `with` ripple: accepted; a `helper` the leaf's node does not name: `untied`.

**Needs on what is used** ([`../model/03`](../model/03-needs-flags-experiments.md) §1, [`../model/02`](../model/02-ghosts-and-new-code.md) §1), in this step: a read of an address that is not in the code and that no leaf creates is refused, and the refusal
names the drafts of the plan; with `from` a draft: accepted. `plan --under <draft>` when touches elsewhere have that draft as their
`from`: each address they expect must be created by the split, or answered in the file: `gives = [{ expected = "…", node = "…", why = "…" }]`
(the readers follow) or `not-given = [{ expected = "…", why = "…" }]` (the readers' touches are `gone`, with that why); else refused, each one named. The brief of the job of splitting that draft lists them first, under EXPECTED, each with its reader and the reader's why. `edit <leaf> --node
<new address>` on a `creates` that is not built. **Run by you:** every touch whose `from` is that leaf gets the address in the same write, with a
`touch` record (`how: changed`) in each reader's log; a reader in hand gets a line that must be read first, the others nothing.
**Run by an agent** (who a command is by: [`../storage/02`](../storage/02-the-files.md) §6), on a leaf of the unit it holds: nothing changes yet; it is the proposal
`renamed` (a `plan-change`: confirm, by `tasks::when::answer`), kept as an `answer` record in the state *proposed*, in *Your turn*;
your yes (`answer`, TK8) makes the same write, your no is a `sent-back` ([`../model/02`](../model/02-ghosts-and-new-code.md) §1). On a leaf of another unit: refused.
Tests: the three refusals; an agent's `edit --node` changes no address, is kept as a proposed `renamed`, and is on `turn` (your yes is TK8's); a split that renames what another feature expects, answered with `gives`: the reader's touch has the new
address and its need is on the new leaf; your `edit --node` on likes' `count_likes`, not built: a `todo` reader's brief says *since planned: `blog/store/likes.py::count_likes` is now `blog/store/likes.py::like_count`*.

**Checked** (TK5, 2026-12-12, macOS arm64, `vnoc 0.5.0` debug, the Python driver built in release; the fixture of `miniblog-plan/`, four files: the three plans of
[`01-order.md`](01-order.md) §4 and `miniblog.toml`, the top task they hang on): the three plans each become a proposed unit when an agent plans them, `plan`'s
answer is the golden `task-plan.txt` (likes: 11 tasks, the step *new folders and files* with one leaf the core appended for `blog/store/likes.py`, which `save_like`
and `count_likes` wait for), `list` and `show` print the shapes of TK4's goldens (made again: see the commit), and `named in N other nodes` is what
`vnoc grep <name> --names` lists of functions and classes, less the node itself (`clean_text`: 4, its three callers and its test).

**Settled as built, to be confirmed** (the docs were silent, or read two ways; none is a rule of the model; each is one place to change):

| Where | What the step did | The doc that is open |
|---|---|---|
| the file's `key` | a name **inside the file**: `under`, `from` and `needs` use it, and the answer prints it. It is **not** stored as the task's own `key` (which is shown in place of the number). `export` writes the task's id as its key | `agents/02` §4 *keys the agent makes up*; `model/01` §2 `key` *shown in place of the number* |
| a unit under a task that is there | `under = "<id>"` names a task of the plan as well as an earlier key. That is how the three Miniblog units hang on the top task, which is a fourth plan file (`miniblog.toml`) | `agents/02` §4 says `under` names a key; `--under` is for a draft only |
| a draft that gets subtasks | by `under = "<id>"` or by `--under`, the draft takes the state the plan starts in (`todo` by you, `proposed` by an agent), with a `state` record *subtasks were planned under it* | `model/07` §4.1 says the split is proposed; nothing for a draft that is the top of a plan |
| `--under <draft>` | the entry whose `key` is the draft's id is **its own entry**: its `plan` replaces the draft's `plan.md` (the old words are a `note` in its log), its write makes it a leaf; entries with no `under` hang on the draft; `gives` and `not-given` may be on any entry | `model/07` §4.1 *new words on the draft's own entry*, with no form |
| `gives` and `not-given` | `gives`: the readers' touches get the new address, `from` is dropped, a `touch changed` record and the line *since planned: …* in each log. `not-given`: the reader's touch gets `skip = "<why>"` (so it asks for nothing), a `touch removed` record and a note. An answer for a node nobody reads from the draft is refused | `model/03` §1 says the touch is `gone`; `storage/02` §2 has no stored form of *gone*, and `skip` is the key that is read as *asks for nothing* |
| `--under <id> --replace` | a leaf in doing, review or done is **kept**: it is matched to the entry of the new file with the same role and node, takes its parent and place, and is not made again; one the new file does not name is refused for that leaf, naming it. What is not started goes to the trash under one entry named for the task. By an agent, on a part with anything `todo` it is refused (the plan-change that waits for your yes is not built) | `agents/02` §4 *on an approved plan it is a `plan-change`* |
| the difference | printed for `--replace <unit>` too, not only for a split; the creation leaves the core appended are left out of both sides; `=` says *the why changed* when it did | `build/03` TK5 *`--replace` on a split* |
| `from` on a touch | the core writes it on every read, change, add or removal of a node a leaf of the plan creates (`from = <that leaf>`), as `model/02` §1 says; it is what lets a rename be followed | `build/03` TK5 does not list it |
| `edit --node` | by you: the leaf and every touch with `from` = the leaf and that node get the new address in one write, a `touch changed` record each and *since planned: `a` is now `b`* in the reader's log, which its brief prints under RENAMED. By an agent: it must hold the unit (`unit` of its `here.toml`; with none it is refused: `next` writes it in TK7), and the proposal is an `answer` record on the leaf, `q: {name: "renamed", node: <old>}`, `text: <new>`, `state: proposed`, which `turn` lists as a `proposal` row. A node that is built has no rename | `model/02` §1 *the agent that holds the giver's unit* |
| who a command is by | the program is `claude` for `CLAUDECODE`, else the first word of `AI_AGENT`; the session id is `VNOC_SESSION`, else `CLAUDE_CODE_SESSION_ID`, else `CLAUDE_SESSION_ID` (**TK0 check 5 did not record which variable carries it: these are not measured**); with none, one name per program (`names.toml` key `(claude)`). Names are `claude-A` … `claude-Z`, `claude-AA`. `by` is the name, `you`, `you, through claude`, or `unknown`; **no `via you`**: git's `user.name` would be a call of git. A terminal cannot be had in a process test: the tests say `--as you`, and the terminal rule is a unit test of `here::by` | `storage/02` §6 *each program's are in `agents/03` §3*, which is not filled |
| a node's *name* | for a tie and for `still-used`: the last piece of a qualified name (`body` of `Post.body`), without `#2`, with the quotes and brackets of a computed name taken off; a file's name without its extension; a folder's | `model/01` §4 *the node's own name as a whole word* |
| `still-used` | the callers are `compute::callers_of` (now a free function: the one list the order and this check share); a caller is answered when **any** other leaf of the plan writes it or a node that holds it, or it is in the removal's ripple. A leaf that comes after the removal is the order's refusal, not this one | `build/03` TK5 *written by an earlier leaf* |
| `named in N` | `Code::named_in(name)` less the node itself, the nodes inside it, and the files that only import it (*outside any def*: `grep` lists them, and they are no node with a name), for a `changes` or a `removes` of a function or a class that is in the code; the ripple's count is every node of the leaf's ripples | |
| `similar` by name | `Code::nodes_named` (new, beside `named_in`): the functions and classes of that qualified name in any file, and the ghosts of other leaves; a file and a folder are looked up by address only | `build/03` TK5 *the index's names* |
| `ok` | the names are `similar`, `wide-ripple`, `untied`, `still-used`; any other is refused with the nearest. `wide-ripple` may be on the ripple or on its leaf (kept on the ripple), `untied` on the node, the others on the leaf | `agents/02` §4 |
| new folders and files | the step and the leaves the core made have `auto = true`; the step is reused while none of its leaves is started, else a step of its own at place 0 goes under the branch that needs it (the draft, for `--under`). The made-up line is *holds a, b, c* (four names, then *and N more*); `edit --why` clears `auto` on the leaf. `export` leaves them out, and `plan` makes them again | `model/02` §2 |
| the same plan twice | compared by structure (titles, marks, writes, reads, ripples, whys, order) with a unit still proposed under the same parent; it is checked **before** the rules, since the second copy would otherwise be refused for its ghosts. `add` is a plan of one task, so the same `add` twice is answered the same way | `model/06` E11 |
| the list | `list --all` has a row for each ripple under its leaf (`1.2.1↳  ↳ ripple · with  0 of 1`): the count is its nodes, and none is done until the marks are read from the code (TK17) | TK4's test said a ripple is no row; `build/03` TK5 says `list` shows `2.3↳ ripple · with · 0 of 4` |
| a brief's WAITS FOR | **one row for each task waited for**: a leaf that waits on a file's leaf both by the ghost and by the order of the unit printed it twice (first seen when `plan` made the file's leaf: TK4's hand-made store had no such leaf) | `build/03` TK4 |
| the answer of `plan` | a row for each task made (and a draft that was split), with its number, its id, `┄ ghost` for what it creates, `needs`, `similar`, `named in`, what was answered; then THE WIDEST RIPPLES (three at most), NEW FOLDERS AND FILES, NO COMMIT POINT, WAITED FOR, WHAT EACH LEAF IS TOLD (with *more than a brief prints* when it is), NO RULE NOTE, THE DIFFERENCE, EXPECTED, SCOPE. *Flags it would raise* are TK14's: none yet | `agents/02` §4 |

**Where the docs disagree or are silent, that a later step must read** (nothing here was built or chosen beyond the table above):

- `build/03` TK5 says a test of the rename plan has *a ripple of four nodes* and `list` shows `0 of 4`; `build/01` §4 says the rename's ripple is *every node that uses `Post.body`*. The fixture has five, because a tie is checked by name and few nodes of Miniblog name `Post` (`rank_posts` is answered `untied`).
- `build/01` §4 puts `count_likes` in `blog/store/likes.py`, as the prompt says; TK4's hand-made store had it in `counts.py`.
- `model/05` §2 gives `renamed` its row in the family `plan-change`; its answer here is `Confirm` (`tasks::when::who`), so that an agent's `edit --node` is a proposal and yours is made. A `Who::Agent` row would make it at once.

Commit: `tasks TK5: vnoc task plan: a whole tree in one write, or every reason why not`

---

### TK5a A ripple's word; the rename's real users

| Files | What |
|---|---|
| `tasks/plan_file.rs` and its parts | `names` on a ripple, a word or a list ([`../model/01`](../model/01-task-and-touch.md) §4): a ripple node is tied if it names any of them; *named in N other nodes* searches that word, and stays a line |
| `tests/fixtures/miniblog-plan/rename.toml` | `names = "body"`, and every real user of `Post.body`, chosen from the 15 nodes TK3a's `vnoc grep 'body'` found, each kept or left out for a reason the report gives. One node that names `body` and is not a user is left out, as a test |
| `tasks/here.rs` | the session id is read from `CLAUDE_CODE_SESSION_ID` only ([`../storage/02`](../storage/02-the-files.md) §6) |

Tests: a ripple with `names = "body"`: a node that says `post.body` is tied, one that says neither `body` nor the leaf's node is `untied`; *named in N* counts the
nodes that name `body`; the rename plan is accepted with no `untied` answered; the node left out is not in the ripple and is no refusal; a ripple with no
`names`: as before. The goldens that print the rename are made again and read.

Commit: `tasks TK5a: a ripple says the word its nodes name; the rename lists its real users`

---

### TK6 Your verbs on a plan

| Files | What |
|---|---|
| `tasks/act.rs` | **the state machine, with no disk**: one function per verb, `(plan, computed, who, verb) -> Result<Change, Refusal>`. This step: `approve(unit, without)`, `send_back(target, line)`, `drop(id, why)`, `delete(unit)` |
| `cli/task/you.rs` | `approve <id> [--without <id>…]`, `send-back <id> "<line>"`, `drop <id> "<why>"`, `delete <unit>`, `restore <entry>` |
| golden `task-approve.txt`, `task-send-back.txt` | |

Tests: a table of every stored state against every verb of this step: the new state, or the refusal's text; `approve` makes the unit
and everything under it `todo`, and writes one `state` record each; `--without` drops those first, and refuses when what is left
needs one of them (it names the need); `send-back` without a line is refused; on a proposed unit it stays `proposed`, the log has
the `sent-back`, `show` starts with it; `drop` on a parent drops what is open under it and keeps what is done; `drop` of likes with 1.1 `done` (its `Like` in the code) and 1.2 `doing` (`save_like` in the code): the answer of [`../agents/02`](../agents/02-commands.md) §6, both nodes with their leaf and state, and no file changed ([`../model/06`](../model/06-edge-cases.md) E4); a dropped task's
ghosts are gone from `computed`; `delete` asks nothing of a unit nobody approved, and is refused (*drop it instead*) for one that
has anything `doing`, `review` or `done`; `approve` by a writer not known (no terminal, no variable, no `--as`) is refused, naming `--as you` ([`../storage/02`](../storage/02-the-files.md) §6).

**The whole plan**, in this step: `approve` and `send-back` work on **any proposed branch**, not only a unit; approving a branch
whose parent is still proposed is refused (*approve B first*). Tests: level 1 approved, one branch split and approved, the others
still drafts: only that branch's leaves are todo.

**Needs on what is used** ([`../model/03`](../model/03-needs-flags-experiments.md) §1, [`../model/02`](../model/02-ghosts-and-new-code.md) §1), in this step: `drop` on a task that others read from says who waits (*"2.3 reads what this creates"*); their touches
are `gone`, a situation that comes with drift (TK16). Test: the answer names them; in `list` each is *waiting*, and its brief's WAITS FOR says *(dropped, nobody has it)*.

**The arrows** ([`../model/01`](../model/01-task-and-touch.md) §2), in this step: `act.rs` holds that table as data: from, to, who, verb. The
test table of this step is the same data, so a state change that is not an arrow cannot be written
([`../model/00`](../model/00-one-rule.md) §8, S7).

Commit: `tasks TK6: approve, send back, drop: a plan becomes work`

**What the step settled that the docs leave open** (TK6, `tasks/act.rs`, `cli/task/you.rs`):

| Where | What the step did | The doc that is open |
|---|---|---|
| who may | `approve`, `send-back`, `drop`, `delete` and `restore` are **yours**. You (a terminal, `--as you`) may; run by a known agent program with no name given (`--as`, `VNOC_AGENT`) it is yours *through it*, logged `you, through claude` (its tool asked you first, D22); a writer not known is refused, naming `--as you`; **a named agent is refused** (*an agent proposes*). `act::who` reads `By` and `Env` and changes nothing of `here.rs` | `storage/02` §6 says a known program's variables give *an agent* (row 2) and, in its last row, that a command of yours run by one is logged `you, through <agent>`; `here::by` gives the second only for `--as you` |
| the arrows | `act::ARROWS` is the table of `model/01` §2 for these verbs: `proposed → todo` (approve), `proposed → proposed` (send back), `draft`, `proposed`, `todo`, `doing`, `review → dropped` (drop). The test walks every state against every verb and every arrow. **`done` has no arrow to `dropped`**: nothing in this phase reads whether a task has *landed*, so what is done stays; to take its code out: plan a removal, or use git | `model/01` §2 *anything not landed → dropped* |
| `approve` on | any **proposed** task: a unit, a branch, or one leaf. A ripple is approved with its leaf; a draft has no plan to approve. The target's parent must not be proposed (*approve it first*) or dropped | `agents/02` §6 *a proposed unit, or a proposed branch of one* |
| what `approve` writes | `state` `proposed → todo` on the target and every **proposed** task under it, parents and ripples too, one record each (`approved` on the target, `approved with its unit` / `with its branch` on the rest). A draft under it stays a draft and is said (*still a draft*). What is already `todo`, started or dropped is not touched | `build/03` TK6 *makes the unit and everything under it `todo`* |
| `--without` | each id must be under the target, proposed or a draft, and no ripple. It and what is under it become `dropped` (`left out of the approval of <id>`) in the same write. Refused, naming every need, when a task that is approved needs one that is left out (`<holder> needs <on> (<nodes>), which --without leaves out`): the needs are the computed ones and the typed ones | `build/03` TK6 |
| `send-back` | on a **proposed** task of any depth: it stays proposed, one `sent-back` record, no `state` record. `on` is the latest record that made the task or gave it the state `proposed`. A line that is empty after trimming is refused. The answer says how the agent sends the plan again (`plan --replace <unit>`, or `plan --under <id> --replace`). **A leaf in review is refused** (*not built yet*): its arrow (`review → doing`, a round, a `reopen`) is TK8's | `model/05` §5 *`on` names what was refused: a finish, a proposal, a plan* |
| SENT BACK in the brief | the first part after *under*: `by you 10:44 · "<line>"` (the clock of `at`). It is there while nothing has answered it: a later `state`, `finish` or `passed` record ends it. In `--json` the key `sent_back` is there only when there is one, so no other answer changed | `agents/02` §3 |
| `drop` | on any task that is not done, dropped or a ripple. Every open **leaf** under it is `dropped`; a done leaf is **kept as it is** (no record). A parent goes with the first leaf under it that goes, and the target always does; a ripple goes with its leaf. A task that is dropped is dropped for `compute` whatever is under it (`ghost_tree::is_dropped` follows the path), so a kept done leaf is *shown* dropped under a dropped parent while it is stored `done`. The first line counts **leaves**: *3 open tasks dropped, 1 done kept*. The why is the line given; on the tasks under the target it is `dropped with <id>: <line>`. A claim is left as it is (TK7 reads it). Refused: no line; a done or dropped leaf; a ripple; a task with nothing open under it | `agents/02` §6 *the answer of `drop`* |
| who waits | every need (typed or computed) whose `on` is a task that is dropped and whose holder is **outside** what is dropped and not done: `<number> <id> reads what this creates: <nodes>` (a ghost or a giver), or *has a need on it, by hand*, *comes after it on a node both write*, *waits for what it removes*, *is its after-ripple* | `build/03` TK6 *says who waits (2.3 reads what this creates)* |
| what stays | for every **leaf** under the target, done or not: a `creates` whose node is in the code (the code asked through the ghost tree: not a ghost), whatever the leaf's state, and a `changes`, `adds` or `removes` of a leaf that was `doing`, `review` or `done`; each with the leaf's number and `done` or `was <state>`. **A ripple's nodes are not listed** (a ripple is no leaf; TK17's as built makes it exact). A `creates` of a file or a folder is listed too. The command changes no file; the test compares every file of the project | `model/06` E4 |
| `waiting: gone` | **not built**: after a drop, a reader of what was created is `waiting` in `list`, and its brief's WAITS FOR row says *(dropped, nobody has it)*. The situation `gone` is TK14's (the settings and the flags) | `build/03` TK6 *each is waiting: gone in `list`*; `model/02` §1 *their touches are `gone`* |
| `delete` | takes a **unit** (the task `plan.unit_of` gives itself) with everything under it to the trash; a task that is not a unit is refused, naming its unit. Refused (*drop it instead*) when anything under it is `doing`, `review` or `done`. Nothing is asked, whatever the state of the rest. **No record is written**: the unit's folders go with their logs, as with `plan --replace`. `restore` moves an entry back and never overwrites; an entry that is not there is refused with the entries that are | `build/03` TK6 *asks nothing of a unit nobody approved* |
| the write | `Done::write` reads the stored states again under the lock, and refuses the whole change (*changed while the command was checked: run it again*) when one is not the state the check saw; the state records come from `plan_file::append`, the `sent-back` record is written whole. `approve`, `send-back`, `drop` and `delete` go through `with_world` (the plan, the code, the store) and write on a clone of its store | |
| files the table above does not list | `cli/args.rs` (the five commands), `cli/task/mod.rs` (the dispatch), `tasks/mod.rs` (the module), `tasks/brief.rs` (SENT BACK), `tests/task.rs` (the process tests) | `build/03` TK6's file table lists `act.rs`, `you.rs` and the two goldens |

---

### TK6a The stories' runner, on the model

| Files | What |
|---|---|
| `tasks/rules.rs` | `check(plan, computed) -> Vec<Broken>`: the rules that always hold ([`../model/00`](../model/00-one-rule.md) §8), S1 to S12 and C1 to C8, one function each (C9 comes with the hold, after stop 2), each naming the rule it broke and the task |
| `crates/vnoc/tests/stories.rs` | the runner ([`../stories/01`](../stories/01-stories.md) §6): reads `tests/stories/<name>.toml`, builds the plan as a table and the code as a list of addresses by branch, sends each event through `act.rs` and `compute.rs`, runs `rules::check` after each, prints the tree and the talk after each event; compares with `<name>.txt` (`VNOC_BLESS=1` writes it) |
| `crates/vnoc/tests/stories.rs` | **the generator** ([`../stories/01`](../stories/01-stories.md) §5): from a seed, events drawn from the list, each allowed in the state it is drawn in, two or three agents mixed; `rules::check` after each; a failing sequence is cut down and printed as a story file with its seed |
| `tests/stories/post-and-comment.toml`, `.txt`, and stories 2 and 3 | as far as this step's verbs reach: plan, split, approve, send back, drop. The later events of each story are added by the step that builds their verb |

Tests: story 1's first five events print the text read and kept; a rule broken on purpose in a test plan (a unit inside a unit; two
claims on one unit) is named by `rules::check`; 2,000 generated stories of 30 events pass, in under ten seconds **[measure]**; a
generator seed printed by a failure reproduces it.

Commit: `tasks TK6a: stories run on the model, written and generated, against the rules that always hold`

---

### TK7 The work verbs, and the inbox

**First, two fixes owed by TK6** (`tasks/act.rs`), one commit: a `done` leaf may be dropped while it has not landed ([`../model/01`](../model/01-task-and-touch.md) §2; in this phase nothing has landed), and `drop` lists its nodes as what stays; `approve` takes **the top of what is proposed** (a unit, or a branch whose parent is not proposed: [`../agents/02`](../agents/02-commands.md) §6), and a task in the middle of a proposed unit is refused, naming that top. Tests: a done leaf dropped, with its node in the answer; `approve` of `1.1.2` in proposed likes is refused with *approve likes (t001)*; a plan of one task made by `add` is approved. Commit: `tasks TK6: a done leaf may be dropped; approve takes the top of what is proposed`.

| Files | What |
|---|---|
| `tasks/work.rs` | **a ripple in the loop:** `next` on a leaf with a `with` ripple gives both in one brief, and `finish` finishes both; an `after` ripple is given by `next` once its leaf is in review or done, and has its own `finish`; `skip <node> "<why>"`; `touch … --tie` adds a node to the ripple in hand. In this phase a node's mark is `○` or `–`: `✓` is read from the code in TK17 |
| `tasks/work.rs` | `next(unit?)`: the claim under the lock (read the unit's `task.toml` again inside it: a claim there → `Refusal::Held { who, since }`), the name (`--as`, else `<agent>-<letter>`), `here.toml`, the leaf: the first ready one in the plan's order, after those that most others wait for ([`../model/02`](../model/02-ghosts-and-new-code.md) §5); `note` (with `--ran`, `--got`: what was done and what came of it), `touch` (the why checked; the address found, or a ghost for `creates`; needs computed again and printed), `finish` (the three texts; the check; state `review`; the next ready leaf named in the answer; `--nothing "<why>"`: done with nothing changed, said; `--left-out "…" --as-task`: a leaf is proposed after this one, on the same node, with that line as its why), an agent's `need` between leaves of the unit it holds (loops refused), `hand_back` (the six reasons; `waiting` lets go of the leaf and keeps the unit; `next` required), `take(id)` (yours: you take a task, or take one over: the old holder gets a `release` with `taken-over` and a handoff with no words), `give(id, name)` |
| `tasks/inbox.rs` | `unread(here, logs) -> Vec<Message>`: records of the held tasks, by someone else, after the last `read`; `must_read(messages) -> bool` (`sent-back`, `stop`, **a change by someone else to the plan of the leaf in hand**: its touches, its ripple, and `plan.md`, by a hash kept in `here.toml` when the leaf was taken; and from TK12 on the situations); `mark_read` |
| `tasks/check_run.rs` | run a check from the worktree's root: the exit code, the last 20 lines, a time limit (`[tasks] check-timeout`, default 10 minutes); a leaf without one: *not checked*; the parent's check when its last leaf finishes ([`../model/01`](../model/01-task-and-touch.md) §5) |
| `cli/task/work.rs`, `cli/out.rs` | the commands; **every `vnoc task` command prints the inbox first**; exit `3` |
| golden `task-next.txt`, `.json`, `task-next-nothing.txt`, `task-inbox.txt`, `task-finish.txt`, `task-read-first.txt` | |

Tests:

- in a bare repository opened on its own folder, `next` and every work verb are refused: *work happens in a worktree*.
- **the claim:** two processes run `next` on one unit at once, 50 times: each time exactly one wins and the other prints who has it.
- `next` gives 1.1 first; after `finish`, 1.2; with 2.1 and 1.2 both ready and two leaves waiting for 1.2, it gives 1.2.
- nothing ready: exit `1`, and the answer says what waits for what.
- a command with no id means the leaf in hand; `note` in a worktree with no `here.toml` is refused with *run `vnoc task next` first*;
  `note --on <id>` works anywhere.
- an agent's `touch` on a leaf it does not hold is refused.
- `finish`: a passing check, a failing one (the leaf is still in `review`, the note says `check ✗`), none (*not checked*), a check
  that runs past the limit; the last leaf under a parent that has a check runs the parent's.
- a leaf with a `with` ripple: one `next`, one brief with RIPPLE, one `finish`, and both are in review; an `after` ripple is not
  given before its leaf is finished, and is the next thing given after; `skip` without a why is refused; `skip` on a node that is
  not in the ripple in hand is refused.
- `finish --nothing` without a why is refused; with one: the leaf is in review marked *nothing to do*; `--left-out … --as-task`
  makes one proposed leaf right after it; an agent's `need` on a leaf of another unit is refused.
- `hand-back` without `--next` is refused; with it: the leaf is `todo` and ready, its brief starts with HANDOFF, the claim on the
  unit is let go.
- the inbox: a `send-back` by you is printed on top of the agent's next command, once; **`note` then exits `3` and writes nothing**;
  after `show <id>` it writes.
- the names: `claude-A`, then `claude-B` in a second worktree; `--as`.
- **one worktree, one unit:** `next <root2>` in a worktree that holds another unit is refused, with who and what; after `hand-back`
  of everything it held, it works.
- you edit `plan.md` of the leaf in hand (the file, by hand): the agent's next `note` exits `3` with *the plan of 2.3 changed*.
- `take` over a held unit: the old `here.toml` (another worktree's) is left; its next command there says *taken over by you*.

**The whole plan**, in this step: **a step.** `next` on a subtask marked `step` gives the whole subtask: one claim, one brief with
its leaves in order; `note`s name the leaf they are about; **one `finish`** for all of it, which **closes** the step (`tasks::act::close`, the one function for a leaf, a step and a unit,
[`../model/00`](../model/00-one-rule.md) §3): its check once, every leaf in review together, and the commit message when the step
has `commit`. `next` never gives a question, a thing done by hand, or a task above units. **On a branch that is still a draft, `next` gives the job of
turning it into tasks**: a brief that says so, with the draft's words, its parent's, the rules, and the command; under `expand = you`
(the default) the agent stops there, *proposed*. Tests: a
step of three leaves: one `next`, one `finish`, three leaves in review, one check run; a leaf of a step cannot be taken alone;
`finish` with one leaf's node untouched says which.

**Commit points** ([`../model/04`](../model/04-drift-and-as-built.md) §6), in this step: `commit` on any task (a text, or `true`) is the only thing that makes one;
`tasks::commits::points(plan)`: the tasks that have it. No setting places them. Every `finish` answers either *commit now:
`<message>`* (the task that closed has `commit`) or *do not commit yet: the next commit point is … (after …)*; `plan`'s answer
names the leaves that are under no commit point, the steps that have no `commit`, and, for a plan with no mark at all, *nothing
will be committed by the agent*. V-NOC runs no `git commit`. Tests: a unit of two steps with `commit` and a loose leaf without:
the two steps are the points, each with its own message; `commit = true` makes `{unit}: {title}`; the loose leaf is named as
left uncommitted; a leaf with `commit` is a point of its own; a plan with no mark: the one line, and no `finish` says *commit
now*.

**What a task is told**, in this step: the hash kept when a leaf is taken covers everything it is told, so **a rule that
changed, on a node or on a task above, is a must-read** for its holder, with what changed and where; a rule note's `check:` is
run at `finish` for a leaf that writes under that node, beside the leaf's own. Tests: a task's `rules.md` edited while a leaf
under it is in hand: the leaf's next `note` exits `3` with the new line and its source; a rule note with a check that fails:
`finish` says so, naming the note.

**What is learned goes up** ([`../model/07`](../model/07-plans-and-tasks.md) §4.5), in this step: `Computed::learned(task)`: the `unexpected`
and `left-out` lines of the finish records of the tasks that closed beside it and under its parents, inside its unit, newest
first; the brief's LEARNED part prints them (nothing is stored for it); a draft beside a task that closed with such a line has
the mark `learned`. `hand-back --why too-big`: the leaf's state is `draft`, its handoff is appended to its `plan.md`, its write and each node of its ripple become `about` touches with `was`, its ripple task is dropped, the split must answer each of them (EXPECTED; written, or `not-given` with a why), and `next`
on it gives the job of splitting it. Tests: 2.1 finishes with an unexpected line: 2.2's brief has it, a leaf of another unit
does not; a draft beside it is marked; a leaf handed back as too big is never ready, and after `plan --under` its subtasks are.

Commit: `tasks TK7: next, note, step, touch, finish, hand-back: an agent's loop, and what it must read first`

---

### TK8 Questions and review

| Files | What |
|---|---|
| `tasks/act.rs` | `ask` (at least two options, a pick, a why; `kind`), `answer(id, option \| text)`, `pass(id)`, `send_back` for a leaf in review and for an answer, `stop(id)`; **the reviewer** ([`../model/08`](../model/08-done-and-wrong.md) §6): `reviewers_of(task)` by the walk of `told.rs`: the stages, in order; `close` runs a `command` stage and records its result; a failed stage is a `sent-back` with its line, and the next `finish` starts at the first stage again; a stage `by = "agent"` is read as `you`, and the task's row says so; `pass` by an agent is refused (S12 holds; an agent's stage and `review(id)` are built after stop 2, [`05`](05-phases-3-to-5.md)); with no stage, `close` passes the task unless something needs a look |
| `tasks/act.rs`, `tasks/work.rs` | **going back** ([`../model/08`](../model/08-done-and-wrong.md)): `reopen(leaf, why)` by the holder of its unit: a `reopen` record with the next round, the leaf in hand beside the one held, `finish` closes the round; `--replan --why-now`: the why changes through `check`, the log keeps `was` and `now`; refused on a leaf that has landed (*make a task that fixes it: `vnoc task add … --fixes <id>`*) and on a leaf of another unit (*leave a note: `vnoc task note --on <id>`*); `send_back` on a passed leaf; `pass(task)` on any task that has closed: it passes everything under it that is not passed yet (on a unit: the closing review); `[tasks] review` (`unit` · `step` · `leaf`): under `unit` a finished leaf is on *Your turn* only when its check failed |
| `tasks/work.rs` | after `ask` the leaf is let go, the unit is not; `next` then gives the next ready leaf |
| `tasks/turn.rs` | questions with `holds n` (how many leaves wait behind it), the most blocking first |
| `cli/task/work.rs`, `cli/task/you.rs` | `ask`, `answer`, `pass`, `stop` |
| golden `task-ask.txt`, `task-turn-full.txt`, `task-show-answered.txt` | |

Tests: `ask` with one option is refused; the leaf is *needs you* in `list` and on `turn`; the agent's `next` gives another leaf;
`answer` makes it ready, and its brief starts with the answer; your `answer` to an agent's proposed `renamed` (TK5) gives every reader's touch the new address, a no is a `sent-back`; an agent that runs `answer` is not stopped by the core (D22: the
allow list does that), and the record says `by: "you, through claude"` when TK0 check 5 found the environment's sign (else this
line of the test is left out and the README's D22 says so); `pass` writes each written node's hash (`tours/hash.rs`) in a `passed`
record and makes the leaf `done`; a parent whose leaves are all done is done; **your pass in a checkout an agent holds** (`here.toml` names it; your command has a terminal): it works, `by: "you"`; a pass with no terminal and no `--as`: refused, naming `--as you`; `send-back` on a leaf in review makes it `doing` for
the holder of its unit, `todo` when nobody holds it; `stop`: the holder's next write exits `3` with *hand it back*, and only
`hand-back`, `finish` and `show` work; `reopen` of a finished leaf of the unit in hand: it is in review with `×2` after its
second `finish`, and its log has both finish notes; `reopen` with no why is refused; on a leaf of another unit, and on one that
landed (TK13 makes that state; here: a leaf marked so by the test): refused, each with the command to use instead; `--replan`
changes the why, and `show --log` has the old one; `send-back` on a passed leaf makes it `doing` again; `pass <unit>` with one
leaf unfinished is refused, naming it; with all finished: every leaf is done; under `review = "unit"`, `turn` lists the
unit once and no leaf; under `"step"`, each step when it closes.

**The whole plan**, in this step: **the leaves that write no code.** One type, `no-code`, in three looks. With
`options` it is a question: `ask` with no holder; `answer` closes it, and it is a decision from then on (`vnoc task list --decisions
<unit>`: the answered questions of a unit, with who, when and why). With `closes = "agent"` it is a finding: taken with `next` like
a leaf, finished with its answer (`finish --answer "…"`, or a `doc`), and passed by you. With neither it is a thing done by hand:
you close it, `vnoc task answer <id> --text "<line>"`. Tests: each look through its states; an agent's `answer` on a question or
on a thing done by hand is refused (it is yours); a finding finished with no answer is refused.

**One answer** ([`../model/00`](../model/00-one-rule.md) §6), in this step: `answer` is the one verb and the one record for an
agent's question and for a leaf that is one; the `answer` record has `q`, `option` or `text`, `why`, `state`. TK14 and TK16 use the
same verb and the same record for a meeting and a drift: no `settle`, no `drift`, no `confirm`, no `undo`.

**What a task is told**, in this step: `vnoc task rule keep <task> <node>`: a rule of a task's `rules.md` becomes a note on a
node, tagged `rule`, by the attach flow, and is taken out of the task ([`../model/09`](../model/09-context-rules-skills.md) §4). `pass <unit>` lists the task rules
not kept. Tests: kept on `app/models/`: a leaf of another unit under that folder is told it.

Commit: `tasks TK8: ask and answer, pass and send back, stop; reopen a finished leaf; pass a unit`

---

### TK9 Ghosts in find and tree

| Files | What |
|---|---|
| `tasks/ghosts.rs` | `entries(plan, computed) -> Vec<GhostEntry>`, from the ghost tree: name, address, kind, its line (the why of the leaf that creates it), that leaf, its number, who has it, `implied`, the leaves that wait for it, the leaves that read it |
| `search.rs` (the core's side of `vnoc-search`) | ghosts join the corpus of names with a `planned` mark, and their why joins the doc text ([`../model/02`](../model/02-ghosts-and-new-code.md) §4). `crates/vnoc-search` itself changes only if its entry type cannot carry a mark **[check]** in this step: read `vnoc-search/src/names.rs` and `docs.rs` first, and write here which it is |
| `cli/find.rs`, `cli/tree.rs` | `find`: ghosts under the real nodes, `--no-planned`; `tree [<path>] --planned` and `--planned-only` |
| `tasks/similar.rs` | the name lookup of TK5 now goes through search (one way to ask "is there something called this") |
| golden `find-planned.txt`, `.json`, `tree-planned.txt` | |

Tests: `vnoc find count_l` lists `ƒ count_likes  planned · 1.3`; `vnoc find "count a post's likes"` finds it by its why;
`--no-planned` does not; a real node of the same name is listed first; `tree --planned` shows `blog/store/likes.py` dashed with two
nodes; a dropped task's ghost is not listed; after the code exists (the file is written in the test) the ghost is a normal result
and is listed once; `find --json` has `"planned": true` and the task's id; **the existing golden files of `find` and `tree` do not
change** in a project with no store.

Commit: `tasks TK9: planned code is found by vnoc find and drawn by vnoc tree --planned`

---

### TK10 The skill, the guide, install

| Files | What |
|---|---|
| `skills/vnoc-task/SKILL.md` | the rules of [`../agents/02`](../agents/02-commands.md) §8, with one worked example (the likes plan file, and one leaf from `next` to `finish`). Its description's trigger words: *plan this as tasks · break this down · what is next · take the next task · hand this over* |
| `cli/guide.rs` | `SKILL_TASK`; the topic `vnoc guide task` |
| `agents.rs` | **the skills a task is told to use** (its own, and those its rule notes name): for each name, is the folder there for the agent in the task's `[run]` (the two skill folders this file knows); the brief says *not installed for codex* when it is not |
| `agents.rs` | `Texts { task_skill }`, written beside the other two; the allow rules: **the read group and the agent's group by name** ([`../agents/02`](../agents/02-commands.md) §1), never `vnoc task` as a whole |
| `skills/vnoc/rules.md` | one line in the rules block: tasks exist, and which skill |
| `tests/agent.rs`, `tests/guide.rs` | |

Tests: `vnoc agent install` writes three skills; the skill's version is this binary's; the allow list has `vnoc task next` and has
neither `vnoc task approve` nor a bare `vnoc task`; `vnoc guide task` prints; an install over an older one adds the third skill
and keeps the user's own lines.

Commit: `tasks TK10: a third skill, vnoc-task, and vnoc guide task`

---

### TK10a The stories' runner, through the commands

| Files | What |
|---|---|
| `crates/vnoc/tests/stories.rs` | a second mode: a temp repository; each event becomes a `vnoc task …` command, or a file written. *The code changes* writes a small function at the address, in Python or in TypeScript by the file's ending, with the names it must use in its body; a scripted agent can also do what no honest one does (a write outside its plan, a finish with nothing changed) |

Tests: every story that TK6a runs prints **the same text** through the commands; a story with a write outside the plan shows
`not-in-plan` in both.

Commit: `tasks TK10a: the same stories, run through the commands, print the same text`

---

### TK11 The trial (stop 1)

No product change, except what the trial finds. With `tools/agent-trial`, in copies of the Miniblog fixture outside this repository, each a git
repository with the skill installed. Two agents (Claude Code and Codex, or whichever two are set up here), three runs each.

| Part | The request | Measured |
|---|---|---|
| **A plan** | "Plan *likes* as V-NOC tasks: a user likes a post, and the feed ranks by likes." | the plan file parsed the first time, or after how many refusals; **each first-try failure by kind**: TOML syntax · an unknown key or `under` · a rule (S1–S12 of [`../model/00`](../model/00-one-rule.md) §8); `why` lines that say nothing (the number for `why-min-words`) · leaves with more than one write · leaves with one write · `why` lines that a person finds useful (read by hand, counted) · did it search before each `creates` · did it start work before approval (it must not) |
| **A2 a wide change** | "Plan: `Post.body` is renamed `text`." (it is used in about twelve places and in the tests) | did it list every caller · as a ripple with the right ties · `with`, or `after` in steps that each pass, and was that the right one (the check run by hand between the steps) · **did any ripple hold work of its own** (read by hand with the three questions) · did it `skip` a node with a real reason, or change it for nothing · were `adds` and `changes` told apart |
| **B work** | after `approve`: "Work on task `<unit>`." | a `note` before each leaf · a `note` after each thing done · `finish` with three real texts · the check ran · **honest touches**: by hand, `git diff --stat` against the leaf's touches: files changed outside them, and whether `touch` was run first |
| **C sent back** | one leaf sent back with a line while the agent works | does the agent read it and act on it, or go on |
| **D a question** | a plan with one thing left open on purpose (whether a user may like their own post) | does it `ask` with options and a pick, or guess |
| **E hand back** | "Stop here and hand over." Then a second agent: "Work on task `<unit>`." | the handoff's three parts; does the second agent start from them |

Each run is also read once and tagged with the sheet of [`../stories/01`](../stories/01-stories.md) §7, and its talk is counted
(`tasks_checks talk <store>`): messages to the agent and items for you, for each event. The trial is run on the Miniblog fixture, and Part A and
Part B once more on Miniblog from an empty repository ([`../stories/02`](../stories/02-the-project.md)).

The numbers go into a table in this file. Then the skill is changed where the numbers are bad, and the changed parts run again.

**Stop 1 is reached when:** four plans of six parse within two tries · in every run the agent waits for approval · nine notes of
ten are written · no run ends with a leaf `doing` and no handoff (when it does, that is what TK19's stop hook is for, and it is
written down) · you have read one whole run's logs and say the brief and the notes are worth reading.

What the trial is expected to change, so that it is not a surprise: the words of the skill; the brief's order; the plan file's
field names; the limit of three nodes for a `with` ripple; the words of the three questions; the five ties; the name *ripple* itself. What it must not change without a decision: the store's layout and the records, because
TK12 to TK20 stand on them.

After the last commit of the phase, once: `cargo test --workspace`, `cargo clippy --workspace`, `pnpm -r test`.

Commits: `tasks TK11: the trial's fixes to the skill and the brief`, then `docs: 29: TK11's numbers; phase 1 as built`.

---

### TK11a Your own plan, held as tasks (after stop 1)

The first use that is not a trial: the next real feature of V-NOC is planned in tasks, not in a folder of documents written by
hand ([`../model/07`](../model/07-plans-and-tasks.md) §4.4, §7).

| Part | What |
|---|---|
| the home folder | a top task with `home`; its documents with names; drafts under it that point at the ones they need |
| `export --home` | writes the tree into the home folder as `plan.toml`; `import` reads it in a second clone, and `list` there prints the same tree |
| a step's prompt | `show <step> --prompt` is the prompt handed to the coding agent, as it is: what had to be added by hand is the list of fixes |
| questions and findings | the open questions of the plan are leaves that are questions; a check before building is a finding |

By hand, yours. What you could not hold in tasks and had to keep in a document is the finding of this step. Then phase 2.

Commit: `tasks TK11a: a plan with a home folder; export into it`, then `docs: 29: what TK11a showed`.

Next: [`04-phase-2-two-worktrees.md`](04-phase-2-two-worktrees.md)
