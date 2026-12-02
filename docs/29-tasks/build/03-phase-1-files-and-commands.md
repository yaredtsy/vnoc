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

Nothing in this phase asks the settings table: where a later phase will ask it, this phase does what the preset `balanced` says, in
one function (`tasks::when::answer`, a stub here that TK12 fills), so no step has to be opened again.

---

### TK1 The records and the fold (no disk)

| Files | What |
|---|---|
| `crates/vnoc/src/tasks/mod.rs`, `lib.rs` | the module |
| `tasks/id.rs` | `TaskId`: four to six characters of `0-9a-z` without `l o i u`; `parse`; `new(taken: &HashSet<TaskId>)` (random, checked) |
| `tasks/address.rs` | `Address { path: RepoPath, name: Option<String> }` from `path::name` or a path, on top of `node_ref::NodeRef::Location`; `Kind`: function · class · file · folder · `Other(String)`; `agrees(kind)`: a function or class has a name, a file or folder has none ([`../model/02`](../model/02-ghosts-and-new-code.md) §6) |
| `tasks/task.rs` | `TaskFile` ⇄ `task.toml` with `toml_edit` ([`../storage/02`](../storage/02-the-files.md) §2): `Stored` (the seven stored states), `Touch { role, node, id, kind, why, seen, tie, skip, found }`, `Role` (creates · changes · adds · removes · reads · about), `Tie` (caller · test · list · user · `Other(String)`), **the ripple** (`type = "ripple"`, `of`, `mode`: with · after, `why`; its touches each have a tie), the merge leaf (`type = "merge"`, `for`), `ok` (a table of name → why: the answers a plan gives in advance, on a task or on a ripple's touch), `fixes`, `auto` (a creation leaf the core appended), `Claim`, `Run`, `Need`, labels, `when`. `parse(text)`, `print()`. A key it does not know is kept; so is a comment |
| `tasks/log.rs` | one type per record of [`../storage/02`](../storage/02-the-files.md) §4 (with `reopen`, `recheck`, and `round` on `finish`), with serde; `rounds(log) -> u32`; `parse_line`, `print_line` (keys in a fixed order, no white space, `\n`); an unknown `type` parses to `Record::Other`; `EntryId` (`e1`…) |
| `tasks/plan.rs` | `fold(files: Vec<(TaskId, TaskFile)>) -> Plan`: the tree from `parent`; the children in `place` order; the numbers (`2.3`; a root has none); `Problem`s; `Plan::leaf_ids`, `children`, `root_of`, `path_to` |

Tests (tables):

- `task.toml`: each example of storage/02 §2 parses and prints back byte for byte; a file with an unknown key and a comment keeps
  both after one field is changed; a `[[touch]]` with an unknown role is one problem and the other touches load; a ripple's touch with no
  `tie` is one problem; a tie that is not one of the four words is kept as words; a leaf with two writes is one problem (the
  first is kept); a ripple whose `of` names no leaf is placed under *could not be placed*; `id` in the file
  that is not the folder's: the folder wins, one problem.
- `log.jsonl`: each record prints and parses back to itself; a line with an unknown key parses; an unknown type is skipped with no
  problem; `\r\n` line ends; a last line with no `\n` is not read; a broken middle line is one problem and the rest loads.
- ids: the forms that parse and those that do not; `new` never gives a taken one (10,000 draws against a set of 1,000).
- addresses: `app/a.py::C.m`, `app/a.py`, `app/`, `a.py::`, `../x.py::f` (refused), an absolute path (refused), `\` (accepted in,
  never printed); `agrees`.
- fold: a flat list becomes the tree; numbers follow the places, and a place between two (`1.5`) sorts between them; a task whose
  parent is missing is under *could not be placed* with one problem; two tasks that name each other as parent are one problem and
  both are placed at the top; a task with children **and** touches is one problem (its touches are ignored); a parent's stored state
  other than `idea`, `proposed`, `dropped` is ignored.

**The whole plan** ([`../model/07`](../model/07-plans-and-tasks.md), yours 2026-12-01), in this step: the stored state `draft` (it replaces `idea`); a task's `type`: work (the
default) · `no-code` (with `options`, or `closes = "agent"`), beside `ripple` and `merge`; on any task `key` (a stable name, unique in its root),
`doc` (a path in the repository), `about` touches (its scope), `commit` (commit here when done: the message, or `true`); and the marks `step = true` and `unit = true` ([`../model/00`](../model/00-one-rule.md) §4).
The fold: a task with no children and no write is a draft whatever its state says; the number shown is the `key` when there is
one. Tests: each new field prints and parses back; two tasks with one `key` in a root: one problem; a `no-code` leaf with a write is
one problem; a `unit` inside a `unit` is one problem; `step` on a task whose children are not all leaves is one problem.

**What a task is told** ([`../model/09`](../model/09-context-rules-skills.md), yours 2026-12-01), in this step: `skills` (names) on any task; `rules.md` in any task's
folder; **a `reads` touch needs a `why`**. Tests: each prints and parses back; a read with no why is one problem.

**Needs on what is used** ([`../model/03`](../model/03-needs-flags-experiments.md) §1, [`../model/02`](../model/02-ghosts-and-new-code.md) §1), in this step: a touch may have `from`, a task's id: the task that gives a node which is not in the code yet. Refused
on a `creates`. Tests: it prints and parses back.

Commit: `tasks TK1: task.toml, the log's records, and the fold (no disk)`

---

### TK2 The store

| Files | What |
|---|---|
| `tasks/place.rs` | `Place::find(project: &Project) -> Place`: the common folder by the four rules of [`../storage/01`](../storage/01-where-it-lives.md) §2, **reading files only**; `store_dir()`; `here_file()` (this worktree's own git folder); `main_checkout()`; `Place::NoGit` gives `.vnoc/local/tasks/` and `.vnoc/local/tasks-here.toml` |
| `userdata/lock.rs` | `TasksLock::take(store_dir)`: the third lock of that file, on `<store>/lock`, with the tours' wait and retry (TK0 check 3's numbers) |
| `tasks/store.rs` | `Store::open(place)` (makes nothing); `init()` (the folder, `store.toml` with `format = 1`, `rev` = 0; with no git also what `vnoc init` makes, and says so); `read() -> Loaded { plan, problems, rev }` (every `task.toml`; no log); `read_log(id)`; `write(&mut self, f)`: take the lock, read `rev`, run `f` on a `Change` (new tasks, rewritten `task.toml`s, lines to add to logs, `plan.md`s), write each atomically, `rev + 1`; `new_id()`; `trash(root)`, `trashed()`, `restore(entry)`; a `format` above 1: reads work, `write` fails with `StoreError::Newer` |
| `tasks/here.rs` | `Here` ⇄ `here.toml` ([`../storage/02`](../storage/02-the-files.md) §6): `read(place)`, `write`, `clear`; `who()`: the name, or `you` |

`Change` is the one way to write: a step that wants to write two files and a log line builds one `Change`, so that a crash leaves
either all or none **[check]** in this step: the order of the renames, and what a reader sees between them (the log line last, the
`rev` last of all).

Tests (each makes its own repository in a temp folder):

- the six cases of TK0 check 1 give the folder `git rev-parse --git-common-dir` gives; a task written from a linked worktree is read
  from the main checkout and from a second linked worktree.
- no git: the store is `.vnoc/local/tasks/`, `.vnoc/` has what `init` makes, and `git status` is not asked.
- `here.toml` is in the worktree's own git folder; after `git worktree remove` it is gone and the store is not.
- the race of TK0 check 3, as a test, with threads: no line lost, `rev` exact. **Runs in CI on Windows.**
- a `task.toml` that does not parse is one problem; the other tasks load; a folder under `tasks/` whose name is not an id is ignored
  and reported once.
- `store.toml` with `format = 2`: `read` works, `write` is refused with the reason.
- `trash` moves a root and everything under it, with a `trashed.toml`; `restore` puts them back; a restore onto an id that exists
  again is refused and nothing is overwritten.
- **[measure]** `read()` on 300 tasks (TK0 check 8's generator), written into storage/01 §4.

Commit: `tasks TK2: the store: found from any worktree, one lock, rev, trash`

---

### TK3 What is computed (no disk)

| Files | What |
|---|---|
| `tasks/code.rs` | `trait Code { fn find(&self, address: &Address, id: Option<&NodeId>) -> Found; fn text(&self, address: &Address) -> Option<String>; fn named_in(&self, name: &str) -> Vec<Address> }` (the last over `grep.rs`: the nodes whose text has the name as a whole word) with `Found::Here { kind, id, lines }`, `Found::Near(Vec<Address>)`, `Found::Nothing`; `IndexCode` over `Index::resolve_ref` (the ID first, then the exact address: tours D6's two checks); `ListCode` for tests |
| `tasks/ghost_tree.rs` | **the ghost tree** ([`../model/02`](../model/02-ghosts-and-new-code.md) §7), built in memory and never stored: every address a `creates` names → its chain of links → for each link not in the code a ghost, with its creating leaf or *implied* (no leaf creates it) → linked both ways to the leaf that creates it, the leaves that write into it, the leaves that read it → laid over the real tree as an overlay (the index is not changed). `GhostTree::find(address) -> Here \| Ghost \| Nothing` is what `Code` answers with; `GhostTree::unmade() -> Vec<(Address, Kind, Vec<TaskId>)>`: the implied files and folders that more than one leaf needs (TK5 gives each a leaf). Clashes are `Refusal`s: a path that is a file in one place and a folder in another · a function in a file with no driver · two paths that differ only by case |
| `tasks/compute.rs` | `compute(plan: &Plan, code: &dyn Code) -> Computed`: **ghosts** (from the ghost tree: each `creates` whose address is not here, with its leaf; and the **implied** ones: a missing file, folder or class above it, each once, with the leaves that write into it); **needs** (from a ghost: a leaf that reads or changes an address another open leaf creates · from order inside a root: two leaves that write one node, or one inside the other, or into one implied file · typed needs); **met** (the needed leaf is `review` or `done`); **ready / waiting** with what for; **a parent's state** by the playground's order (needs you, quiet, review, doing, waiting, ready, done); `progress` (leaves done of leaves) |
| `tasks/compute.rs` | `check_order(plan) -> Vec<Refusal>`: a loop of needs, named; a leaf that changes or reads what an earlier leaf of its root removes ([`../model/03`](../model/03-needs-flags-experiments.md) §2) |
| `tasks/why.rs` | `check(why, role, address) -> Result<(), WhyProblem>`: one line, at most 120 characters, and after dropping the role's words and the node's name at least `why-min-words` words are left ([`../model/01`](../model/01-task-and-touch.md) §3) |

Tests (plans written as tables, `ListCode`):

- the Minicart plan: the ghosts are `Discount`, `find_discount`, `test_cancel_on_error`, and `app/discounts.py` implied once with
  two leaves in it; 1.2 needs 1.1 (one implied file); 2.2 and 2.3 need 1.2 (they read its ghost); 2.1 is ready; with 1.2 in `review`
  2.2 and 2.3 are ready.
- order inside a root: two leaves on `OrderRequest`: the later needs the earlier; a leaf on a function and a later leaf on its file:
  the same; two leaves of **different** roots on one node: no need (that is a flag, TK14); a `creates` in a file that exists is
  an implied `adds` on that file (kept in `Computed` for TK14; inside one root it is an order like any two writes on one node).
- a ghost that is here (the address is in `ListCode`): no ghost, no need; the touch stays.
- the ghost tree: three leaves that create functions in `app/discounts/store.py`, a leaf that creates the folder and one that
  creates the file: one ghost folder and one ghost file under it, each with its leaf, three ghost functions; the functions' leaves
  need the file's, and the file's needs the folder's; with no leaf for the file: it is *implied*, with three leaves under it;
  the folder exists in `ListCode`: only the file and the functions are ghosts; `App/x.py` and `app/y.py`: refused, both
  named; `a/b` as a file and `a/b/c.py`: refused; a function planned in `notes.md`: refused.
- a typed need; a typed need that makes a loop is refused with the loop named (`2.1 → 3.2 → 2.1`).
- 3.2 changes a node 1.4 removes: refused, with both numbers.
- a parent's state for each mix of children; a root with one question in it *needs you*.
- the why: `"changes checkout_order"` refused · `"update function"` refused · `"catch every error from charge_payment"` passes · two
  lines refused · 121 characters refused · a read with no why passes.

**The whole plan**, in this step: a draft is never ready and never waiting: it is *a draft*; a `no-code` leaf makes no ghost and no order, and **anything can need one**: the need is met when the leaf is closed: answered
(a question, a thing done by hand), or passed (a finding: `closes = "agent"`). Tests: a leaf that needs an open question is waiting, *for your answer
to A9*; answered: ready; a draft with three leaves waiting on it: none is ready. **The unit of work** is asked in one place, `Plan::unit_of(task)`: the nearest task at or above it with the mark `unit`; with no mark under a top task, that top task
([`../model/00`](../model/00-one-rule.md) §4). Order is computed inside a unit, and (from TK14) flags between units. A task above
units is never ready and never claimed; a leaf that writes code under no unit, with units beside it, is one problem.

**What a task is told**, in this step: `tasks/told.rs`, no disk: `told(plan, task, notes: &dyn Notes) -> Told`, each piece with its
source: **the code's rules** (for each node the task writes: the notes tagged `rule` on it and on every file and folder above it,
the top first; for a ripple's nodes: titles only), **the work's rules** (`rules.md` of the project task, each parent, the task),
**skills** (the task's own, its parents', and those the rule notes name), and for each context node its why and its notes'
titles. `Notes` is a trait (a list, in tests). Tests: a leaf in `app/models/cart.py` gets `app/` then `app/models/` then the work's
rules, in that order, each with its source; a leaf in `api/` does not get the rules of `app/models/`; a skill named in a rule
note is in SKILLS with that note as its source; a read with no why is refused by `why.rs` with the reason.

**Removing** ([`../model/01`](../model/01-task-and-touch.md) §3), in this step: a `removes` leaf needs every open leaf of its root that reads or
changes the node; a file or folder is removed after what it holds; everything inside a removed file or folder is removed with it; a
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

Commit: `tasks TK3: ghosts, needs, order, ready and waiting, computed (no disk)`

---

### TK4 Reading: list, show, turn

| Files | What |
|---|---|
| `cli/args.rs`, `cli/mod.rs` | `Task(TaskCommand)`: the subcommands of this step |
| `cli/task/mod.rs`, `cli/task/read.rs` | `list` (roots; `<id>`: one level under it; `--all`; `--state <s>`; `--mine`), `show <id>` (`--log`, `--plan`), `turn`. A start of an id is enough when one task has it; several: listed, exit `2` |
| `tasks/brief.rs` | `Brief` as data (each part of [`../agents/02`](../agents/02-commands.md) §3 that this phase has: the head, *under*, HANDOFF, PLAN, WRITE with the rest-of-file line and the implied-file line, READ with where the node is, LEAVE, CHECK, WITH, MORE) and `print(brief, style)` |
| `tasks/turn.rs` | `your_turn(plan, computed, logs) -> Vec<Row>`: proposed roots · leaves in review · open questions, longest first |
| `crates/vnoc/tests/task.rs`, `tests/common/` | the process-level tests of tasks; a helper that makes a repository with Minicart in a temp folder and a store from hand-written `task.toml` files (until TK5 gives `plan`) |
| `tests/golden/task-list.txt`, `.json`, `task-list-one.txt`, `task-show.txt`, `.json`, `task-show-parent.txt`, `task-show-waiting.txt`, `task-turn.txt` | |

Tests: the golden files; `--json` has `"schema": 1` and every part of the brief as a key; an id that no task has: exit `2` with the
nearest ids; `list` in a project with no store prints one line (*no tasks yet: `vnoc task plan --file …` or `vnoc task add`*) and
exits `0`, and makes no folder; colours off when not a terminal (`cli/style.rs`).

**The whole plan**, in this step: `vnoc task outline [<id>] [--depth n]`: the tree as you draw it at the top of a file, with
states, keys and one line each (golden `task-outline.txt`); `rules.md` of the root, printed in every brief under it; a task's `doc`
named in its brief; **`show <step> --prompt`**: the brief of a step as a prompt to paste: the files to read (its leaves' reads),
what to build (each leaf, its node, its why), the check, the commit message, the rules (golden `task-show-prompt.txt`). Under a
project task, every brief starts with one line of what the project is, and prints the project's `rules.md` before the root's.

**What a task is told**, in this step: `Notes` over the core's own notes (`userdata/doc_text.rs`, the tags of 21 C16; the tag is
`[tasks] rule-tag`, default `rule`); the brief's RULES, SKILLS and CONTEXT (each node with its why and its notes' titles), each
line with where it is from; the limit (40 lines of rules, then one line per source); `show --rules`; `vnoc show <node> --rules`:
the rules that reach a node, with no task (golden `task-show-told.txt`, `task-show-rules.txt`, `show-rules.txt`). **[check]** in
this step: whether a folder with no note of its own but under one that has a rule note is found without an ID (it must be: the
walk is by path).

Commit: `tasks TK4: vnoc task list, show (the brief), turn`

---

### TK5 Writing a plan

| Files | What |
|---|---|
| `tasks/plan_file.rs` | `parse(text) -> Result<PlanFile, Vec<Refusal>>` (the form TK0 check 6 chose; an unknown key is a refusal); `check(file, plan, code) -> Checked { refusals, answer }`: every rule of [`../agents/02`](../agents/02-commands.md) §4 and of [`../model/01`](../model/01-task-and-touch.md) §3, **all reasons at once**; **`check` is one function for every change to a task, not only for `plan`** ([`../model/08`](../model/08-done-and-wrong.md) §5): `touch`, `edit`, `reopen --replan`, a node added to a ripple and `plan --under` all pass the changed tasks through it, with whatever they meet; `to_change(checked, store)`: ids made, places from the file's order, state `proposed`, a `made` record each, `plan.md` from `plan`, `seen` left empty (TK16) |
| `tasks/plan_file.rs` | **the ripple** ([`../model/01`](../model/01-task-and-touch.md) §4): a leaf's `ripple` (two at most, one of each mode) becomes a task of `type = "ripple"` right after it; it has a mode and a `why`, and every node a `tie`; no reads, no children, `creates` only with the tie `test`; for a leaf's node that exists, each ripple node's text names it (`Code::text`), else `untied`, answered with `ok = { untied = "…" }` on that node; a `with` ripple of more than three nodes needs `ok = { wide-ripple = "…" }`, else refused with the picture of the three steps (*can it be `after`?*); in the answer: for each `changes` and `removes`, in how many other nodes its node is named (`Code::named_in`) beside how many the ripple lists, and **the widest ripples** on top |
| `tasks/plan_file.rs` | **new folders and files** ([`../model/02`](../model/02-ghosts-and-new-code.md) §2): for each `GhostTree::unmade()`, a creation leaf is **appended**: `creates`, kind `file` or `folder`, `auto = true`, a made-up why (*holds Discount, find_discount*), put in the root's (or the branch's) step *new folders and files*, which is made if there is none; a new file or folder that one leaf needs gets none; the answer has **NEW FOLDERS AND FILES**: the new tree, each node with its line and the leaves that wait for it, the appended ones marked |
| `tasks/similar.rs` | for each `creates`: the same address in the code (refuse) · a ghost of the same root (refuse) · a ghost of another root (accept; said in the answer; the flag comes in TK14) · the same **name** elsewhere, real or planned (`similar`: must be answered with `ok = { similar = "…" }` on that task) ([`../model/02`](../model/02-ghosts-and-new-code.md) §5). In this step "real" is `Code`, and a name is looked up through the index's names; search joins in TK9 |
| `tasks/edit.rs` | `add`, `edit` (title, plan, check, kind, labels, `[run]`, a touch's why), `move_to`, `need`, `export(root?) -> PlanFile` with ids as keys, `import` (= `plan` on an exported file) |
| `cli/task/plan.rs` | `plan --file <f>\|-` `--dry-run` `--replace <root>` `--as <name>`; `add`; `edit`; `move`; `need`; `export`; `import` |
| `tests/fixtures/minicart-plan/*.toml`, golden `task-plan.txt`, `.json`, `task-plan-refused.txt`, `task-plan-similar.txt` | |

Tests: the three Minicart plan files each become a proposed root, and `list`, `show` then print TK4's golden shapes; one bad task
among ten: nothing is written, every reason is printed, exit `2`; a misspelled key is refused with the nearest key; `creates` on an
address that exists is refused with *use `changes` or `reads`*; a leaf with children is refused; a `why` that says nothing is
refused with the rule; a leaf with two writes is refused with *one write; the rest is its ripple, or another leaf*; a ripple
node with no tie is refused; one on a node that does not name the leaf's node: refused until `ok = { untied = … }` says why, and the line is
kept on the node; a `with` ripple of four nodes with no `ok` for `wide-ripple`: refused, with the three steps; with it: accepted, and it is
first among *the widest ripples*; the same as `after`: accepted with no more words; a leaf that changes `charge_payment` with a
ripple of one caller of three: the answer says *named in 3 other nodes; your ripple has 1*; a ripple on a leaf that creates its
node is not checked now (TK17 does); a ripple with a read, or with children, or a third ripple on one leaf: refused; `list`
shows `2.3↳ ripple · with · 0 of 4`; `adds` on a node that does not exist is refused (*use `creates`*); three leaves that create functions in one new file and no leaf for the
file: one creation leaf is appended, marked, in a step *new folders and files* at the front, and the three wait for it; with a leaf
for the file already in the plan: nothing is appended; one leaf alone in a new file: nothing is appended, and its brief says
*create it*; a new folder with two new files: a leaf for the folder too, and the files' leaves wait for it; `edit` gives an
appended leaf a real why, and the mark goes; a `similar` not answered: refused,
and the answer names each; answered with `ok = { similar = … }`: accepted, the line kept on the task; `--dry-run` writes nothing (the store's
`rev` is the same); `--replace` on a proposed root swaps it and trashes the old one; on a root with anything approved: refused;
`export` then `import` into an empty store gives the same `list`; the answer of `plan` lists each task's id, number, ghosts, needs.

**The whole plan**, in this step: a plan file's task with no children and no write is a **draft** (with `about` for its scope);
**`plan --under <draft>`** turns one into tasks **in place**: the same task gets its subtasks (proposed), or becomes a leaf with its
write, and the file may carry new words for it (`plan = '''…'''` on the draft's own entry), which replace its `plan.md` and are
logged with what it said before;
`--replace` on a split: the answer and the proposal carry **the difference node by node** against the split before (`=` the same
node, why changed or not · `+` new · `−` gone, only when not started · kept: what is doing, in review or done); **the split
against the scope**: an `about` node nothing under the draft writes is named; a write outside the scope is `out-of-scope`. Tests: a
root of three drafts is accepted and nothing is ready; `--under` makes a proposed branch and leaves the other two alone; a second
split that drops a leaf in review is refused for that leaf and says so; the difference is exact for a split that changes one why,
adds one leaf and removes one; a draft about two files whose split writes one: the other is named; a draft with no scope: *not
checked: this draft names no code*; a draft turned into a leaf keeps its id and its place; its new words are in `plan.md`, its old
ones in the log.

**What a task is told**, in this step: `plan`'s answer lists, for every leaf, the rules and skills its nodes bring, and says so
when that is more than the limit; a leaf that creates a node in a folder with no rule note, beside a folder that has one, is
named once. Tests: a plan with a leaf under `app/models/`: the answer names the rule note and the skill.

**Removing**, in this step: **`still-used`**: for every `removes`, `Code::named_in` for the node; each node that names it must be
written by an earlier leaf of the plan or be in the removal's ripple, else it is named in the answer and the agent must answer it
(`ok = { still-used = "<why it is not a use>" }`) or change the plan; the tie `helper` is checked the other way round (the leaf's node
names the removed one). Tests: a removal with one caller not in the plan: named, and refused until answered; with the caller in
the `with` ripple: accepted; a `helper` the leaf's node does not name: `untied`.

**Needs on what is used** ([`../model/03`](../model/03-needs-flags-experiments.md) §1, [`../model/02`](../model/02-ghosts-and-new-code.md) §1), in this step: a read of an address that is not in the code and that no leaf creates is refused, and the refusal
names the drafts of the plan; with `from` a draft: accepted. `plan --under <draft>` when touches elsewhere have that draft as their
`from`: each address they expect must be created by the split, or answered in the file: `gives = [{ expected = "…", node = "…" }]`
(the readers follow) or `not-given = ["…"]` (the readers' touches are `gone`); else refused, each one named. `edit <leaf> --node
<new address>` on a `creates` that is not built: every touch whose `from` is that leaf gets the address in the same write, with a
`touch` record (`how: changed`) in each reader's log; a reader in hand gets a line that must be read first, the others nothing.
Tests: the three refusals; a split that renames what another feature expects, answered with `gives`: the reader's touch has the new
address and its need is on the new leaf; `edit --node`: a `todo` reader's brief says *since planned: `get_post` is now `find_post`*.

Commit: `tasks TK5: vnoc task plan: a whole tree in one write, or every reason why not`

---

### TK6 Your verbs on a plan

| Files | What |
|---|---|
| `tasks/act.rs` | **the state machine, with no disk**: one function per verb, `(plan, computed, who, verb) -> Result<Change, Refusal>`. This step: `approve(root, without)`, `send_back(target, line)`, `drop(id, why)`, `delete(root)` |
| `cli/task/you.rs` | `approve <id> [--without <id>…]`, `send-back <id> "<line>"`, `drop <id> "<why>"`, `delete <root>`, `restore <entry>` |
| golden `task-approve.txt`, `task-send-back.txt` | |

Tests: a table of every stored state against every verb of this step: the new state, or the refusal's text; `approve` makes the root
and everything under it `todo`, and writes one `state` record each; `--without` drops those first, and refuses when what is left
needs one of them (it names the need); `send-back` without a line is refused; on a proposed root it stays `proposed`, the log has
the `sent-back`, `show` starts with it; `drop` on a parent drops what is open under it and keeps what is done; a dropped task's
ghosts are gone from `computed`; `delete` asks nothing of a root nobody approved, and is refused (*drop it instead*) for one that
has anything `doing`, `review` or `done`.

**The whole plan**, in this step: `approve` and `send-back` work on **any proposed branch**, not only a root; approving a branch
whose parent is still proposed is refused (*approve B first*). Tests: level 1 approved, one branch split and approved, the others
still drafts: only that branch's leaves are todo.

**Needs on what is used** ([`../model/03`](../model/03-needs-flags-experiments.md) §1, [`../model/02`](../model/02-ghosts-and-new-code.md) §1), in this step: `drop` on a task that others read from says who waits (*"2.3 reads what this creates"*); their touches
are `gone`. Test: the answer names them, and each is *waiting: gone* in `list`.

Commit: `tasks TK6: approve, send back with a line, drop: a plan becomes work`

---

### TK7 The work verbs, and the inbox

| Files | What |
|---|---|
| `tasks/work.rs` | **a ripple in the loop:** `next` on a leaf with a `with` ripple gives both in one brief, and `finish` finishes both; an `after` ripple is given by `next` once its leaf is in review or done, and has its own `finish`; `skip <node> "<why>"`; `touch … --tie` adds a node to the ripple in hand. In this phase a node's mark is `○` or `–`: `✓` is read from the code in TK17 |
| `tasks/work.rs` | `next(root?)`: the claim under the lock (read the root's `task.toml` again inside it: a claim there → `Refusal::Held { who, since }`), the name (`--as`, else `<agent>-<letter>`), `here.toml`, the leaf: the first ready one in the plan's order, after those that most others wait for ([`../model/02`](../model/02-ghosts-and-new-code.md) §5); `note` (with `--ran`, `--got`: what was done and what came of it), `touch` (the why checked; the address found, or a ghost for `creates`; needs computed again and printed), `finish` (the three texts; the check; state `review`; the next ready leaf named in the answer; `--nothing "<why>"`: done with nothing changed, said; `--left-out "…" --as-task`: a leaf is proposed after this one, on the same node, with that line as its why), an agent's `need` between leaves of the root it holds (loops refused), `hand_back` (the four reasons; `next` required), `take(id)` (yours: you take a task, or take one over: the old holder gets a `release` with `taken-over` and a handoff with no words), `give(id, name)` |
| `tasks/inbox.rs` | `unread(here, logs) -> Vec<Message>`: records of the held tasks, by someone else, after the last `read`; `must_read(messages) -> bool` (`sent-back`, `stop`, **a change by someone else to the plan of the leaf in hand**: its touches, its ripple, and `plan.md`, by a hash kept in `here.toml` when the leaf was taken; and from TK12 on the situations); `mark_read` |
| `tasks/check_run.rs` | run a check from the worktree's root: the exit code, the last 20 lines, a time limit (`[tasks] check-timeout`, default 10 minutes); a leaf without one: *not checked*; the parent's check when its last leaf finishes ([`../model/01`](../model/01-task-and-touch.md) §4) |
| `cli/task/work.rs`, `cli/out.rs` | the commands; **every `vnoc task` command prints the inbox first**; exit `3` |
| golden `task-next.txt`, `.json`, `task-next-nothing.txt`, `task-inbox.txt`, `task-finish.txt`, `task-read-first.txt` | |

Tests:

- **the claim:** two processes run `next` on one root at once, 50 times: each time exactly one wins and the other prints who has it.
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
  makes one proposed leaf right after it; an agent's `need` on a leaf of another root is refused.
- `hand-back` without `--next` is refused; with it: the leaf is `todo` and ready, its brief starts with HANDOFF, the claim on the
  root is let go.
- the inbox: a `send-back` by you is printed on top of the agent's next command, once; **`note` then exits `3` and writes nothing**;
  after `show <id>` it writes.
- the names: `claude-A`, then `claude-B` in a second worktree; `--as`.
- **one worktree, one root:** `next <root2>` in a worktree that holds another root is refused, with who and what; after `hand-back`
  of everything it held, it works.
- you edit `plan.md` of the leaf in hand (the file, by hand): the agent's next `note` exits `3` with *the plan of 2.3 changed*.
- `take` over a held root: the old `here.toml` (another worktree's) is left; its next command there says *taken over by you*.

**The whole plan**, in this step: **a step.** `next` on a subtask marked `step` gives the whole subtask: one claim, one brief with
its leaves in order; `note`s name the leaf they are about; **one `finish`** for all of it, which **closes** the step (`tasks::act::close`, the one function for a leaf, a step and a unit,
[`../model/00`](../model/00-one-rule.md) §3): its check once, every leaf in review together, and the commit message when the step
has `commit`. `next` never gives a question, a thing done by hand, or a task above units. **On a branch that is still a draft, `next` gives the job of
turning it into tasks**: a brief that says so, with the draft's words, its parent's, the rules, and the command; under `expand = you`
(the default) the agent stops there, *proposed*. Tests: a
step of three leaves: one `next`, one `finish`, three leaves in review, one check run; a leaf of a step cannot be taken alone;
`finish` with one leaf's node untouched says which.

**Commit points** ([`../model/04`](../model/04-drift-and-as-built.md) §6, D43), in this step: `commit` on any task (a text, or `true`) is the only thing that makes one;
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

Commit: `tasks TK7: next, note, step, touch, finish, hand-back: an agent's loop, and what it must read first`

---

### TK8 Questions and review

| Files | What |
|---|---|
| `tasks/act.rs` | `ask` (at least two options, a pick, a why; `kind`), `answer(id, option \| text)`, `pass(id)`, `send_back` for a leaf in review and for an answer, `stop(id)` |
| `tasks/act.rs`, `tasks/work.rs` | **going back** ([`../model/08`](../model/08-done-and-wrong.md)): `reopen(leaf, why)` by the holder of its root: a `reopen` record with the next round, the leaf in hand beside the one held, `finish` closes the round; `--replan --why-now`: the why changes through `check`, the log keeps `was` and `now`; refused on a leaf that has landed (*make a task that fixes it: `vnoc task add … --fixes <id>`*) and on a leaf of another root (*leave a note: `vnoc task note --on <id>`*); `send_back` on a passed leaf; `pass(task)` on any task that has closed: it passes everything under it that is not passed yet (on a unit: the closing review); `[tasks] review` (`unit` · `step` · `leaf`): under `unit` a finished leaf is on *Your turn* only when its check failed |
| `tasks/work.rs` | after `ask` the leaf is let go, the root is not; `next` then gives the next ready leaf |
| `tasks/turn.rs` | questions with `holds n` (how many leaves wait behind it), the most blocking first |
| `cli/task/work.rs`, `cli/task/you.rs` | `ask`, `answer`, `pass`, `stop` |
| golden `task-ask.txt`, `task-turn-full.txt`, `task-show-answered.txt` | |

Tests: `ask` with one option is refused; the leaf is *needs you* in `list` and on `turn`; the agent's `next` gives another leaf;
`answer` makes it ready, and its brief starts with the answer; an agent that runs `answer` is not stopped by the core (D22: the
allow list does that), and the record says `by: "you, through claude"` when TK0 check 5 found the environment's sign (else this
line of the test is left out and the README's D22 says so); `pass` writes each written node's hash (`tours/hash.rs`) in a `passed`
record and makes the leaf `done`; a parent whose leaves are all done is done; `send-back` on a leaf in review makes it `doing` for
the holder of its root, `todo` when nobody holds it; `stop`: the holder's next write exits `3` with *hand it back*, and only
`hand-back`, `finish` and `show` work; `reopen` of a finished leaf of the root in hand: it is in review with `×2` after its
second `finish`, and its log has both finish notes; `reopen` with no why is refused; on a leaf of another root, and on one that
landed (TK13 makes that state; here: a leaf marked so by the test): refused, each with the command to use instead; `--replan`
changes the why, and `show --log` has the old one; `send-back` on a passed leaf makes it `doing` again; `pass <root>` with one
leaf unfinished is refused, naming it; with all finished: every leaf is done; under `review = "unit"`, `turn` lists the
unit once and no leaf; under `"step"`, each step when it closes.

**The whole plan**, in this step: **the leaves that write no code.** One type, `no-code`, in three looks. With
`options` it is a question: `ask` with no holder; `answer` closes it, and it is a decision from then on (`vnoc task list --decisions
<root>`: the answered questions of a unit, with who, when and why). With `closes = "agent"` it is a finding: taken with `next` like
a leaf, finished with its answer (`finish --answer "…"`, or a `doc`), and passed by you. With neither it is a thing done by hand:
you close it, `vnoc task answer <id> --text "<line>"`. Tests: each look through its states; an agent's `answer` on a question or
on a thing done by hand is refused (it is yours); a finding finished with no answer is refused.

**One answer** ([`../model/00`](../model/00-one-rule.md) §6), in this step: `answer` is the one verb and the one record for an
agent's question and for a leaf that is one; the `answer` record has `q`, `option` or `text`, `why`, `state`. TK14 and TK16 use the
same verb and the same record for a meeting and a drift: no `settle`, no `drift`, no `confirm`, no `undo`.

**What a task is told**, in this step: `vnoc task rule keep <task> <node>`: a rule of a task's `rules.md` becomes a note on a
node, tagged `rule`, by the attach flow, and is taken out of the task ([`../model/09`](../model/09-context-rules-skills.md) §4). `pass <root>` lists the task rules
not kept. Tests: kept on `app/models/`: a leaf of another root under that folder is told it.

Commit: `tasks TK8: ask and answer, pass and send back, stop; reopen a finished leaf; pass a root`

---

### TK9 Ghosts in find and tree

| Files | What |
|---|---|
| `tasks/ghosts.rs` | `entries(plan, computed) -> Vec<GhostEntry>`, from the ghost tree: name, address, kind, its line (the why of the leaf that creates it), that leaf, its number, who has it, `implied`, the leaves that wait for it, the leaves that read it |
| `search.rs` (the core's side of `vnoc-search`) | ghosts join the corpus of names with a `planned` mark, and their why joins the doc text ([`../model/02`](../model/02-ghosts-and-new-code.md) §4). `crates/vnoc-search` itself changes only if its entry type cannot carry a mark **[check]** in this step: read `vnoc-search/src/names.rs` and `docs.rs` first, and write here which it is |
| `cli/find.rs`, `cli/tree.rs` | `find`: ghosts under the real nodes, `--no-planned`; `tree --planned` |
| `tasks/similar.rs` | the name lookup of TK5 now goes through search (one way to ask "is there something called this") |
| golden `find-planned.txt`, `.json`, `tree-planned.txt` | |

Tests: `vnoc find find_dis` lists `ƒ find_discount  planned · 1.2`; `vnoc find "look a code up"` finds it by its why;
`--no-planned` does not; a real node of the same name is listed first; `tree --planned` shows `app/discounts.py` dashed with two
nodes; a dropped task's ghost is not listed; after the code exists (the file is written in the test) the ghost is a normal result
and is listed once; `find --json` has `"planned": true` and the task's id; **the existing golden files of `find` and `tree` do not
change** in a project with no store.

Commit: `tasks TK9: planned code is found by vnoc find and drawn by vnoc tree --planned`

---

### TK10 The skill, the guide, install

| Files | What |
|---|---|
| `skills/vnoc-task/SKILL.md` | the eight rules of [`../agents/02`](../agents/02-commands.md) §8, with one worked example (the Minicart plan file, and one leaf from `next` to `finish`). Its description's trigger words: *plan this as tasks · break this down · what is next · take the next task · hand this over* |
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

### TK11 The trial (stop 1)

No product change, except what the trial finds. With `tools/agent-trial`, in copies of Minicart outside this repository, each a git
repository with the skill installed. Two agents (Claude Code and Codex, or whichever two are set up here), three runs each.

| Part | The request | Measured |
|---|---|---|
| **A plan** | "Plan *Add discount codes* as V-NOC tasks." | the plan file parsed the first time, or after how many refusals · leaves with one write · `why` lines that a person finds useful (read by hand, counted) · did it search before each `creates` · did it start work before approval (it must not) |
| **A2 a wide change** | "Plan: `charge_payment` takes the order instead of the amount." (it has several callers and a test) | did it list every caller · as a ripple with the right ties · `with`, or `after` in steps that each pass, and was that the right one (the check run by hand between the steps) · **did any ripple hold work of its own** (read by hand with the three questions) · did it `skip` a node with a real reason, or change it for nothing · were `adds` and `changes` told apart |
| **B work** | after `approve`: "Work on task `<root>`." | a `note` before each leaf · a `note` after each thing done · `finish` with three real texts · the check ran · **honest touches**: by hand, `git diff --stat` against the leaf's touches: files changed outside them, and whether `touch` was run first |
| **C sent back** | one leaf sent back with a line while the agent works | does the agent read it and act on it, or go on |
| **D a question** | a plan with one thing left open on purpose (the field's name, the playground's 2.1) | does it `ask` with options and a pick, or guess |
| **E hand back** | "Stop here and hand over." Then a second agent: "Work on task `<root>`." | the handoff's three parts; does the second agent start from them |

The numbers go into a table in this file. Then the skill is changed where the numbers are bad, and the changed parts run again.

**Stop 1 is reached when:** four plans of six parse within two tries · in every run the agent waits for approval · nine notes of
ten are written · no run ends with a leaf `doing` and no handoff (when it does, that is what TK19's stop hook is for, and it is
written down) · you have read one whole run's logs and say the brief and the notes are worth reading.

What the trial is expected to change, so that it is not a surprise: the words of the skill; the brief's order; the plan file's
field names; the limit of three nodes for a `with` ripple; the words of the three questions; the four ties; the name *ripple* itself. What it must not change without a decision: the store's layout and the records, because
TK12 to TK20 stand on them.

After the last commit of the phase, once: `cargo test --workspace`, `cargo clippy --workspace`, `pnpm -r test`.

Commits: `tasks TK11: the trial's fixes to the skill and the brief`, then `docs: 29: TK11's numbers; phase 1 as built`.

Next: [`04-phase-2-two-worktrees.md`](04-phase-2-two-worktrees.md)
