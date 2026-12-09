# 29 · model 04. Drift, and planned against as built

```
drift and as built
├── 1. two ways the code and the plan part
├── 2. what is kept to notice it        seen · base
├── 3. drift: seven situations          how each is noticed · what answers it
├── 4. planned and as built             how it is computed · found touches · review
├── 5. when it is checked               lazily, and recorded
└── 6. commits                          at commit points, not at every task · what is left uncommitted
```

## 1. Two ways the code and the plan part

| | Who changed the code |
|---|---|
| **as built** | the task's own agent, on the task's own branch: it wrote a node the plan did not name, or did not write one it named |
| **drift** | **something else**: you by hand, a `git pull`, another unit that landed, a rebase, a formatter |

Drift matters most for a leaf that **waits**. It was planned against Monday's `checkout_order`. On Thursday an agent takes it, and
the function has a new argument and half the body moved out. The plan's words may be wrong, and nobody said so.

## 2. What is kept to notice it

Two small things, both written by the core, never by an agent.

| Kept | Where | Is |
|---|---|---|
| **`seen`** | on every touch whose node exists | a hash of the node's lines when the touch was written (`tours/hash.rs`: the lines of the def, ID lines left out, so writing an ID is not a change). For a file: of its whole text. For a folder: none |
| **`base`** | on a claim | the commit the worktree was at when the leaf was taken, and the main branch's commit at that moment |

A hash and not a commit, for a tour's reasons (tours D7): it works with edits that are not committed, on any branch, with no git, and
it says **which** node changed.

`seen` is taken again, and the old one kept in the log, whenever the drift on that touch is answered (§3).

## 3. Drift: seven situations

A drift is a meeting that has **happened**: the other column of the table a flag is in ([`00`](00-one-rule.md) §5). The names
below are kept; each follows its family in the settings.

Each has a name: that name is its row in the settings table ([`05`](05-situations-and-settings.md)), where you say who is told and
whether the leaf waits.

| Situation | Means | Noticed by |
|---|---|---|
| **`changed-under`** | a node a leaf **will write** is no longer what the plan saw | a `todo` leaf: the node's hash, where you are, is not `seen`. A `doing` leaf: the node differs on main between the claim's `base` and now (a pull, another unit landed) |
| **`read-changed`** | the same, for a node a leaf **reads** | the same |
| **`gone`** | a touch's node cannot be found: not by its ID, not at its address | the index. With an ID in the touch a rename is followed and is not *gone* |
| **`already-there`** | an address a leaf **creates** has code, and this unit's branch did not write it | the index, and the branch's as built |
| **`not-in-plan`** | the branch changed a node no touch names | as built (§4). The touch is added, marked `found` |
| **`not-touched`** | a leaf finished, and a node it planned to write is unchanged | as built |
| **`changed-after-pass`** | a leaf was passed, and its node changed again on its branch before landing | the node's hash at the pass, kept in the log, against now |

As built also raises four that are about the plan's honesty, not about drift: `add-changed` (a touch said `adds` and took something away), `ripple-outgrew` and `untied` (a side effect that is bigger than the work, or that never names the leaf's node: [`01`](01-task-and-touch.md) §4), and `merge-lost` (a merge dropped the other side's lines: [`03`](03-needs-flags-experiments.md) §4).

Three more situations sit in the same table and are not drift: `quiet` (a claim with no beat), `no-check` (a leaf finished *not
checked*), `behind-main` (a need is on main and the branch is older, [`03`](03-needs-flags-experiments.md) §1).

**What answers a drift.** Whoever the table names (the agent, or you) gives one of three answers. All three are one command, and
each leaves a line in the log.

| Answer | Command | Effect |
|---|---|---|
| **still right** | `vnoc task answer <q> still-right --why "<why>"` | `seen` is taken again. The situation is closed |
| **the plan changed** | edit the touch, its `why` or the plan (`vnoc task touch`, `vnoc task edit`), then `vnoc task answer <q> replanned` | the same, and flags on that node wake up (a changed touch is a new question) |
| **ask** | `vnoc task ask …` | the leaf *needs you* |

For `gone` and `already-there` there is no "still right": the touch must change (a new address; `creates` becomes `changes` or
`reads`), or the leaf is dropped.

**What the agent sees.** The brief of a drifted leaf has one more part, above the plan, because it changes how the plan is read:

```
 CHANGED SINCE PLANNED   (planned 2026-11-28, taken 2026-12-01)
   ✎ app/checkout.py::checkout_order      changed on main by 3fa9c1e "checkout: split reserve from charge"
                                          +14 −9 lines · vnoc code app/checkout.py::checkout_order
   · app/payments.py::charge_payment      gone · near: app/payments.py::charge
 Answer each before your first write:  vnoc task answer <q> still-right --why "<why>" | replanned
```

With the row set to `agent`, the leaf's first `note` or `touch` is refused until each is answered. That is the same mechanism as a
`sent-back` ([`05`](05-situations-and-settings.md) §5), and a tour's Stop.

## 4. Planned and as built

The three results: *as planned* · *not in the plan* · *planned, not touched*. The core has no diff of two versions by node, so this is how it is made:

```
 the branch of a doing, review or done leaf
   1. files     git diff --name-only <base>..<the worktree's HEAD>    + what is not committed in that worktree (status)
   2. before    for each file: git show <base>:<file>  → outline_text(file, text) → for each def: its address, its ID, its hash
   3. after     the file in the worktree              → outline      → the same
   4. match     by ID, then by address
   5. result    per node: created · changed · removed · the same        per file: rest of file changed, or not
   6. beside the leaf's touches:  as planned · not in the plan (found) · planned, not touched
```

| Rule | Why |
|---|---|
| it is the first phase of `futureplan/01-graph-diff` and no more: no moved or renamed without an ID, no changed calls | a node renamed without an ID shows as one removed and one created. True, if not clever |
| only changed files are outlined | a branch changes 5 files of 500 |
| the text is outlined **as its file**: `outline_text(file, text)` | a `.tsx` text read as `.ts` has syntax errors. The core's function takes the file since the TypeScript driver (30 §4.8), which is what this step needed anyway |
| a unit's leaves share one branch, so a changed node is given to **the leaf whose `finish` first saw it changed**: at every `finish` the core keeps the hash of every node the branch has changed, and a node that is new in that list, or has a new hash, is that leaf's. No commit is needed for it (§6) | a leaf's as built must not show the leaf before it, and must not depend on how often anyone commits |
| **but a node that an earlier leaf of the same unit wrote goes back to that leaf**, as a new round of it, and not to the leaf in hand. Said first (`reopen`) or noticed here | going back to fix what was finished is the commonest thing an agent does; it is not unplanned work, and it is not the later leaf's ([`08`](08-done-and-wrong.md) §4) |
| **the net of a unit**: each node once, as it is now against where the branch began | the closing review ([`08`](08-done-and-wrong.md) §6): five rounds are one difference |
| **a test that changed and that no touch or ripple names** is its own situation, `test-changed` | an agent that makes a check pass by changing the test ([`08`](08-done-and-wrong.md) §7) |
| a **found** touch is written into `task.toml` with `found = true` and no `why`; review asks for one | it flags like any other: everyone else's flags stay true |
| the honest path stays: `vnoc task touch` **before** leaving the plan | found is the net under it |
| rest of file: [`02`](02-ghosts-and-new-code.md) §3 | |
| **an `adds` is checked**: the node's text at the base must still be in the node now, in order, nothing missing (white space aside). If not: the touch is rewritten as `changes`, marked *said adds, changed*, and the flags are computed again | [`01`](01-task-and-touch.md) §3. One pass over two texts |
| **a `removes` is checked**: the address is gone and no node with its ID is anywhere. The ID found at another address: it was *moved*, said in review. Everything inside a removed file or folder is counted as removed with it | [`01`](01-task-and-touch.md) §3 |
| **changed lines are counted per node**, so that a ripple node bigger than its leaf's write is seen (`ripple-outgrew`) | the net under the ripple |
| **a ripple's check marks are this table**: a node of a ripple is `✓` when it changed on the branch since the ripple was taken | [`01`](01-task-and-touch.md) §4: nobody ticks a box |
| **the tie of a ripple node, when the leaf creates its node,** is checked now: the lines added to the ripple's node name the new one | it could not be checked before the node existed |

**Measured** (TK0 check 4: `tasks_checks built <repo> <base> <head> --disk`, release build, macOS arm64, 2026-12-09; the after side read
from disk as the product does, the base side by `git show`, the driver already running; median of 5). httpx is a full clone of
`encode/httpx` at `e347fb5`; the TypeScript is V-NOC's own `extension/` and `webview/`.

| Range | Files changed · with a driver | Nodes: created / removed / changed / the same | Total | Of which `git show` · outline (base + now) |
|---|---|---|---|---|
| httpx `15e9759..ae1b9f6` (Python) | 15 · 5 | 0 / 0 / 8 / 86 | **31 ms** | 20 · 6 ms |
| httpx `6212e8f..15e9759` (Python) | 36 · 20 | 19 / 21 / 60 / 494 | **117 ms** | 73 · 40 ms |
| V-NOC `698e62b..14a4a29` (TypeScript, one `.tsx`) | 8 · 6 | 7 / 0 / 5 / 43 | **35 ms** | 22 · 8 ms |
| V-NOC `85ffedb..0ad74dc` (TypeScript, one `.tsx`) | 26 · 21 | 60 / 1 / 39 / 348 | **178 ms** | 104 · 67 ms |

- **D25 holds: it is computed on every look, not kept.** 20 changed files cost 117 ms in Python and 178 ms in TypeScript, against the
  second of the plan. The diff is 4 – 6 ms. **Most of the time is the `git show`, one process per file (4 – 5 ms each)**, not the
  outline (about 1 ms a file). The first start of a freshly built driver took 0.7 – 2.2 s (the system's first launch of a new
  binary); later starts, 2 – 3 ms. The drivers are 0.5.0, built here, except the third row (and the ID test, run with both): the prebuilt 0.4.0 in `extension/bin`. The fourth row with that one: the same counts, 179 ms.
- **No TypeScript program is opened.** `vnoc/test/stats` of the TypeScript driver after each range: `opens: 0`, `solves: 0`, `sessions: 0`.
  The outline of a text never starts one.
- **A `.tsx` text must be outlined by its own name.** `webview/src/canvas/Canvas.tsx` at the base: as `.tsx` 8 defs, 0 syntax errors; the
  same text named `.ts` 8 defs, **41 syntax errors**; `webview/src/tour/Stage.tsx`: 7 defs and 0 errors against 9 defs and **265 errors**.
- **Writing an ID does not change a def's own hash; it can change the hash of a def that contains others.** The driver's `planIds` was
  asked for every def of a sample and of two real files, the edits applied, and every def outlined and hashed again (ID lines left out as in
  `tours/hash.rs`): **16 of 18 defs have the same hash**, including every one with a JSDoc above it, because a def's range starts at its own
  line and the block above is outside it. The two that changed are a class (`Box`) and a function (`CenterOn`) that *contain* defs: the
  driver turns a nested def's one-line `/** the value */` into a block (`/**`, ` * the value`, ` * ID: …`, ` */`), and those lines are
  inside the outer def's range. So **`seen` of an outer def moves when an ID is written in a nested def's one-line comment**: D16's "writing
  an ID is not a change" is not true for it. *Open*, three ways, none chosen: the hash also leaves out comment-only lines inside a def ·
  the driver writes the ID into a one-line comment without reshaping it · it is accepted, and a def with nested defs is asked *the same?*
  once. Python was not measured for this.
- **The seven cases** (`tasks_checks built cases`, a scratch repository, Python driver):

| Case | What it gives |
|---|---|
| a file added | every node *created*; no base text is read (`A`) |
| a file deleted | every node *removed* (`D`) |
| a file renamed (`git mv`, same content) | with `git diff -M` one entry `R` with the old path: every node *the same*, none created or removed. Without `-M` it would be one file deleted and one added |
| a function moved between files | *removed* in the first file, *created* in the second, **also when it carries an ID**: the match is per file. Joining them needs one more pass over the two lists, by ID (not in the step as written) |
| a change only in the imports | the file is listed and **every node is the same**: invisible to node hashes. *Rest of file* needs the lines outside the defs' ranges, which `outline_text` gives (a range for each def) |
| a file with no driver | listed, not outlined, with the note *no driver* |
| a file that does not parse at the base | the driver still answers: its defs, and 2 syntax errors at the base; the node whose text changed is *changed*. Nothing fails |

**Review** is this table with three buttons: **Pass**, **Send back** with a line, **Show the
changes**. Passing records each node's hash, which is what `changed-after-pass` and *landed* compare against.

## 5. When it is checked

Drift is true of one working tree at one moment, so it is computed, never stored as a fact. But it must be cheap.

| Checked | When | Cost |
|---|---|---|
| a leaf's touches against the code | when the leaf is **taken** (`next`, `take`): always, for that leaf | a few nodes |
| every open leaf's touches | lazily: when the tree is drawn or `vnoc task list` runs, and **recorded** in the store beside each task with the size and changed-time of the files it read. A record is used as long as those have not changed | one `stat` per file when nothing changed (tours D8, the same code path) |
| `doing` leaves against main | when main's commit is not the one in the record | one `git diff --name-only` per claim |
| as built | on `finish`, kept in the log; and when the panel's Review tab is opened | **measured**: 31 ms for 5 files, 117 ms for 20 (Python), 178 ms for 21 (TypeScript): [§4](#4-planned-and-as-built) |

`vnoc task check` computes all of it now and prints every situation that is open: the command for a terminal, a hook, or CI.

## 6. Commits

A commit for every task makes far too many commits. A commit is a check mark on a task: *commit here*. A message set on the
task decides the commit, when the task and everything under it is done. And work that would be left uncommitted is said.

One rule, and no setting for where ([`00`](00-one-rule.md) §4):

```toml
commit = "discounts: store and look up codes"     # on any task: a leaf, a step, a subtask, a unit.  true = make the message from the title
```

| Rule | Why |
|---|---|
| **a commit point is a task with `commit`. Nothing else makes one** | one way to say it |
| the commit is made **when that task closes**: for a leaf at its `finish`; for a task with children when its last leaf is finished | "commit here when done" |
| **the agent commits; V-NOC tells it when and with what message**, in the answer of `finish`: *"commit now: `discounts: store and look up codes`"*. At any other `finish` the answer says: *"do not commit yet: the next commit point is 2 (after 2.3)"* | the agent is in its own worktree, and it is its work. And an agent that is not told will commit after everything |
| **a commit point may be under another one**, at any depth. Each commit takes what is not committed yet: a step's commit takes its leaves, and the unit's commit after it takes only what came since. With nothing left, `finish` says *nothing to commit* and no commit is made | marks do not depend on each other ([`00`](00-one-rule.md) §4). A commit inside a commit is two commits in a row, never one inside the other |
| `commit = true`: the message is made from `[tasks] commit-message` (default `"{unit}: {title}"`, with `{key}` when the task has one) | |
| **a plan with no mark: the agent never commits**, and the plan's answer says so once | it may be what you want |
| who places the marks is whoever writes the plan. The skill: *put one where the branch should be green and the work is worth a look by itself*; `plan`'s answer names the steps that have none, and the leaves another unit waits for that have none of their own ([`03`](03-needs-flags-experiments.md) §1) | a planner that forgets is told, not corrected |
| V-NOC checks it afterwards: at a commit point's `finish`, are the files of the tasks it covers committed? If not: *not committed*, on the task | told, never trusted ([`../agents/05`](../agents/05-going-around.md) §3) |
| an agent that commits more often anyway breaks nothing | it is your history that gets longer, not the plan that gets wrong. `guard` does not police commits |

**Nothing in tasks depends on a commit.** A leaf's as built is told by the hashes taken at every `finish` (§4), so a unit can be
one commit, or none until you make it, and every leaf still has its own as built. The one thing that needs a commit is giving code
to another branch before the unit lands ([`03`](03-needs-flags-experiments.md) §1).

**What is left uncommitted is said, three times:**

| When | What is said |
|---|---|
| the plan is written | `plan`'s answer and the proposal: *"3 leaves are under no commit point: 3.1, 3.2, 3.3 will be left uncommitted"*. With no mark at all: one line, *nothing will be committed by the agent* |
| a unit closes | its closing review ([`08`](08-done-and-wrong.md) §6) lists the files that are changed and not committed, and which leaves they belong to |
| you pass the unit | the same line once more, as a warning. It does not stop the pass: it may be what you want |

It is the situation `uncommitted`: shown by default.

**What a commit still gives, when there is one:** the line-by-line difference of one leaf or one round. Without a commit between
two finishes, V-NOC knows *which nodes* a leaf or a round changed (by hash), and shows their lines against the last commit point
before it, or against where the branch began. That is the whole price of fewer commits, and for a review at the end it is none.

Next: [`05-situations-and-settings.md`](05-situations-and-settings.md)
