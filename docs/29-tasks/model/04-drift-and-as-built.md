# 29 · model 04. Drift, and planned against as built

```
drift and as built
├── 1. two ways the code and the plan part
├── 2. what is kept to notice it        seen · base
├── 3. drift: seven situations          how each is noticed · what answers it
├── 4. planned and as built             later: 10 §8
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

Not in the first build: the code cannot say whose change a change was, so what a task did is what its `finish` says. The design, with
its measures, is in [`10`](10-later.md) §8. The situations of §3 that are *noticed by as built* come with it.

## 5. When it is checked

Drift is true of one working tree at one moment, so it is computed, never stored as a fact. But it must be cheap.

| Checked | When | Cost |
|---|---|---|
| a leaf's touches against the code | when the leaf is **taken** (`next`, `take`): always, for that leaf | a few nodes |
| every open leaf's touches | lazily: when the tree is drawn or `vnoc task list` runs, and **recorded** in the store beside each task with the size and changed-time of the files it read. A record is used as long as those have not changed | one `stat` per file when nothing changed (tours D8, the same code path) |
| `doing` leaves against main | when main's commit is not the one in the record | one `git diff --name-only` per claim |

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
| **the agent commits; V-NOC tells it when and with what message**, in the answer of `finish`: *commit now, with this whole message:*, and the message on lines of its own. At any other `finish` the answer says: *"do not commit yet: the next commit point is 2 (after 2.3)"* | the agent is in its own worktree, and it is its work. And an agent that is not told will commit after everything |
| **a commit point may be under another one**, at any depth. Each commit takes what is not committed yet: a step's commit takes its leaves, and the unit's commit after it takes only what came since. With nothing left, `finish` says *nothing to commit* and no commit is made | marks do not depend on each other ([`00`](00-one-rule.md) §4). A commit inside a commit is two commits in a row, never one inside the other |
| **a commit names its task**: V-NOC ends the message with a blank line and `Task: <id>`, the id of the task whose `commit` it is, whole, and once (a message that has the line already is not given a second). The id, never the number: a number changes when a task moves. Two commits due at one `finish`: each has its own. The agent's program may add its own lines after it | git keeps the history of the code, V-NOC the messages: from a commit to its task by the line, and from a task to its commits by `git log --grep '^Task: <id>$'`, which `vnoc task show <id>` prints ([`../agents/02`](../agents/02-commands.md) §3). With the start and the end of the line, a longer id that begins the same is not found. V-NOC runs no git command for it |
| `commit = true`: the message is made from `[tasks] commit-message` (default `"{unit}: {title}"`, with `{key}` when the task has one) | |
| **a plan with no mark: the agent never commits**, and the plan's answer says so once | it may be what you want |
| who places the marks is whoever writes the plan. The skill: *put one where the branch should be green and the work is worth a look by itself*; `plan`'s answer names the steps that have none, and the leaves another unit waits for that have none of their own ([`03`](03-needs-flags-experiments.md) §1) | a planner that forgets is told, not corrected |
| nothing checks afterwards that the commit was made. A mark *not committed*, read from git, is later ([`10`](10-later.md) §8) | the answer of `finish` says it once, at the right moment |
| an agent that commits more often anyway breaks nothing | it is your history that gets longer, not the plan that gets wrong. `guard` does not police commits |

**Nothing in tasks depends on a commit.** A feature can be one commit, or none until you make it. The one thing that needs a commit is
giving code to another branch before the feature lands ([`03`](03-needs-flags-experiments.md) §1).

**What is left uncommitted is said, twice:**

| When | What is said |
|---|---|
| the plan is written | `plan`'s answer and the proposal: *"3 leaves are under no commit point: 3.1, 3.2, 3.3 will be left uncommitted"*. With no mark at all: one line, *nothing will be committed by the agent* |
| a leaf is finished | *do not commit yet: the next commit point is 2 (after 2.3)*, as above; and nothing at all in a plan with no mark |

It is the situation `uncommitted`: shown by default.

**What a commit gives, when there is one:** the line-by-line difference of one leaf or one round. That is the whole price of fewer
commits, and for a review at the end it is none.

Next: [`05-situations-and-settings.md`](05-situations-and-settings.md)
