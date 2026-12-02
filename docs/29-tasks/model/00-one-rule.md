# 29 · model 00. One rule, repeated

```
one rule
├── 1. why this file
├── 2. the rule                        five lines
├── 3. the same rule, at every size    a leaf · a subtask · a unit · the top
├── 4. three marks                     step: taken together · unit: its own branch · commit: commit here
├── 5. two relations                   two tasks meet on a node · a task is based on what it saw
├── 6. one question, one answer        a situation is a question the core asks
├── 7. one walk                        what is set above a task holds for it
└── 8. what it replaced
```

## 1. Why this file

Yours, 2026-12-02: *check the plan for double work and complexity that is not needed. I want it like a fractal: when tasks
grow, it repeats the same simple rule.*

The base of this folder was a fractal already: a tree of tasks, a parent that is its children added up, a draft shaped in
place, one ghost rule. What was added in ten rounds was not: each new question got a new named thing where a rule that was there
would have answered it. This file is the rule, said once. The files after it are the rule used again; where one of them still
says more than this file, this file wins.

Decided by you on 2026-12-02: D43 to D50 ([`../README.md`](../README.md) §3).

## 2. The rule

> 1. **A task has a why, and the nodes it touches.**
> 2. **It is split into tasks of the same shape, or it is worked.**
> 3. **A parent is its children added up.**
> 4. **What is set on a task holds for everything under it.**
> 5. **When its last child is finished, a task closes: its check runs, it is reviewed, and it is committed if it says so.**

Two relations go across the tree (§5), and one way of asking (§6). Nothing else is a rule of its own.

| Line | What it gives, with nothing added |
|---|---|
| 2 | a draft is a task not yet split or given its write ([`07`](07-plans-and-tasks.md) §4.1). A plan is shaped in place, one layer at a time |
| 3 | a parent's state, its progress, its touches, and **what it waits for** ([`03`](03-needs-flags-experiments.md) §1). Nothing about a parent is stored |
| 4 | rules, skills, which agent and model, who decides what: one walk up the tree (§7) |
| 5 | the check of a parent, the review of a step, the closing review of a feature, a commit: one act, at every level (§3) |

## 3. The same rule, at every size

| | Is | Split or worked | Closes when |
|---|---|---|---|
| **a leaf** | the smallest thing that touches one node | worked | it is finished |
| **a subtask** | a task with children | split | its last child is finished |
| **a unit** | a task with the mark `unit` (§4): a feature, a fix | split | its last child is finished |
| **the top** | the task with no parent: a project, or the feature itself | split | its last child is finished |

**Closing** is one act, and it is the same for all four:

| When a task closes | |
|---|---|
| **its check runs**, if it has one | a check runs where it is written (D9). A parent's check is the check of everything under it, together |
| **what was built under it is added up**: each node once, as it is now | the net: three rounds on one leaf are one difference |
| **it is reviewed**, if you asked to be asked at this size (`[tasks] review`, below) | Pass on any task passes everything under it that is not passed yet |
| **it is committed**, if it has `commit` (§4) | |

A leaf with a `with` ripple closes once for both. A step closes once for its leaves. A unit closes once for the feature. That is
the same sentence three times, which is why it is one function in the code.

| `[tasks] review` | You are asked to pass |
|---|---|
| `"unit"` (the default) | each unit, once, when it closes. A leaf or a step shows up before that only when something about it needs you |
| `"step"` | each step when it closes, and the unit |
| `"leaf"` | each leaf when it is finished, and the unit |

**Done has three levels**, at every size: *finished* (the agent says so) · *passed* (you say so, on that task or on one above it)
· *landed* (read from the code; only this one is final).

## 4. Three marks

A mark is one line on a task. There are three, and they do not depend on each other.

| Mark | On | Means |
|---|---|---|
| **`step = true`** | a task whose children are all leaves | **taken together.** One agent takes all of it in one sitting: one brief (it is the prompt), one finish. Nothing else: the check, the review and the commit come from closing, like for any task |
| **`unit = true`** | any task | **worked on its own branch**, in its own worktree, by one agent at a time. Inside a unit, tasks that meet are put in an order. Between units they are a question (§5) |
| **`commit = "<message>"`** | any task | **commit here**: when this task closes, the agent commits, with this message |

### The unit

It replaces "the root is the top task, unless the top is a project task; then it is each of its subtasks".

| Rule | Why |
|---|---|
| **a unit is where the mark is, not how deep it is** | a rule that changes with the depth is not a rule that repeats |
| with no mark anywhere under a top task, **the top task is the unit** | a plan of one feature needs no mark |
| a task **above** units is never taken: there is nothing to take. It holds words and rules for what is under it | this is the project task ([`07`](07-plans-and-tasks.md) §4.6). It needs no type |
| **when a unit grows too big for one agent, the mark moves down to its parts.** The task that had it becomes a task above units | the same rule, one level down (the picture below) |
| no unit inside a unit; a leaf that writes code under no unit, when there are units beside it: both refused when the plan is written | one branch has one owner. A leaf with no branch has nowhere to be worked |

```
 ▣ Miniblog                    the top: words and rules              ▣ Miniblog
 ├ ▣ add post        unit                                            ├ ▣ add post             unit
 └ ▣ add comment     unit      ── it grew: two agents can ──▶        └ ▣ add comment          words and rules for its two parts
     ├ 2.1 + Comment               work on it at once                    ├ ▣ the model   unit
     └ 2.3 + add_comment                                                 └ ▣ the api     unit
```

Where older text in this folder says **root**, it means a unit.

### The commit

Yours, 2026-12-02: *a commit is like a check mark: commit here. A message set on the task; it decides the commit when its children
and the task are done.*

| Rule | Why |
|---|---|
| **a commit point is a task with `commit`. Nothing else makes one** | one way to say it. The setting `[tasks] commit` with its five values is gone |
| the commit is made **when that task closes**; `finish` tells the agent: *commit now, with this message* | |
| at any other finish the agent is told: *not yet: the next commit point is 2 (after 2.3)* | an agent that is not told commits after everything |
| `commit = true`: the message is made from the title (`[tasks] commit-message`) | |
| **no mark anywhere: the agent never commits.** The plan's answer says so once | it may be what you want |
| work that is under no commit point is said when the plan is written and when the unit closes (`uncommitted`) | told, never trusted |
| who places the marks: whoever writes the plan. The skill: *put one where the branch should be green and the work is worth a look by itself* | |
| nothing in tasks depends on a commit ([`04`](04-drift-and-as-built.md) §6) | as before |

## 5. Two relations

**Two tasks meet** when their touches name one node. **A task is based on** what it saw when it was written: the nodes it
touches, and the words above it.

They are one table, read at two times. The left column is a *flag*; the right one is a *drift*. Until today they had two sets of
names, rows, commands and records.

| What the other side does | It is **planned** (another unit's touch) | It **happened** (the code or the words moved) | The family |
|---|---|---|---|
| writes what I write | `both-change` | `changed-under` | **`both-write`** |
| adds where I add | `both-add` | — (git merges it, or the merge leaf does) | **`both-add`** |
| writes what I read | `read-while-changed` | `read-changed` · `parent-changed` · `rules-changed` | **`read-write`** |
| creates what I create | `both-create` | `already-there` | **`both-create`** |
| removes what I use | `used-while-removed` | `gone` | **`remove-use`** |

| Rule | Why |
|---|---|
| **one record for a meeting**: the task, the node, the other side, the name. The names are the ones this folder had | nothing is renamed; they are sorted |
| inside one unit a planned meeting is **an order**, computed, and nobody is asked | [`03`](03-needs-flags-experiments.md) §2 |
| the words above a task are something it reads: a changed plan or a changed rule is a `read-write` that happened | "drift, pointed the other way" was a second thing; it is the same thing |
| **one landing is one message** (A18): when a unit lands and an open unit must bring main in, that unit gets its **merge leaf** and nothing else. What it needs from main, where the two meet, and whether to merge now or at the end are lines in the merge leaf's brief | story 1: four messages asked for one `git merge` ([`03`](03-needs-flags-experiments.md) §4) |

## 6. One question, one answer

**A situation is a question the core asks.** It has the shape an agent's own question has: a few options, a pick, a why.

```
 ? q41  both-change · blog/api/app.py::create_app · add post (1.4) and add comment (2.3)
        1 add post first     2 add comment first     3 both, at the merge     4 no effect
 vnoc task answer q41 3 --why "two routes, two lines"
```

| Rule | Why |
|---|---|
| **one verb: `vnoc task answer <q> <option> --why "…"`**, for a flag, a drift, an agent's question, a leaf that is a question | `settle`, `drift`, `confirm`, `undo` and `done` are gone. The skill teaches one thing |
| who may answer is the settings table: `agent` (it counts) · `confirm` (it is a proposal; your `answer <q>` with no option takes the agent's pick) · `you` (it is a note under your choice) | [`05`](05-situations-and-settings.md) §1 |
| `answer <q> --reopen "<why>"` opens an answered one again | what `undo` did |
| **one record**: `answer`, with the question it answers. A question the core asks is computed and never stored; only its answer is | [`../storage/02`](../storage/02-the-files.md) §4 |
| a question that can be answered when the plan is written is answered **in the plan file**: `ok = { similar = "<why>" }` on the task, or on a ripple's node | one key for `similar`, `wide-ripple`, `untied`, `still-used`, and for any that come later |
| a new situation later is a name, a family and a list of options. Not a command | |

**The options.**

| The question is | Options |
|---|---|
| a meeting that is planned | *this one first* · *that one first* · *both, at the merge* (not for `remove-use`) · *no effect* |
| a meeting that happened | *still right* · *the plan changed* (after the touch or the words are edited) |
| where the merge leaf goes (`main-moved`) | *now* · *at the end* · *not now* |
| anything else | *ok*, with a why. Or `ask`: hand it to you |
| an agent's own question, a leaf that is a question | the options it was written with, or words |

## 7. One walk

**What is set on a task holds for everything under it** (line 4). To know what holds for a task, walk up:

```
 built in  →  the project (.vnoc/vnoc.toml)  →  this clone (settings.toml)  →  the top task  →  …  →  this task
```

| What | How it is put together | Was |
|---|---|---|
| `rules.md`, `skills` | **they add up**, the top first | any task |
| `[run]`: which agent, which model | **the nearest wins** | any task |
| `[when]`: who decides what | the nearest wins, row by row | a root only |
| `experiment` | the nearest wins: every unit under it is an experiment | a root only |
| `[tasks] review`, `recheck`, `bring-in`, `guard` | the nearest wins | the three levels above the tasks only |

`vnoc task config --task <id>` prints what holds for one task and where each line comes from. It is the same walk for all of
them, so it is one function (`tasks/told.rs`).

## 8. What it replaced

| Was | Is | Decision |
|---|---|---|
| a leaf with a `with` ripple, a step, a root's closing review: three things done "as one", each with its rules | closing, at every size (§3) | D45 |
| `[tasks] review = each · at-the-end · both` | `leaf · step · unit`: the smallest thing you are asked to pass | D45 |
| `[tasks] commit = step · root · leaf · marked · never` | the mark `commit`, and nothing else (§4) | D43 |
| `step`: one brief, one check, one review, one commit | `step`: taken together. The rest is closing | D43, D45 |
| the root is the top task, or under a project task its subtasks; `type = "project"` | the mark `unit` on any task (§4) | D46 |
| flags (five rows) and drift (seven), two sets of everything | one table at two times; five families (§5) | D47 |
| about fifty rows in the settings table | fourteen families; a name has a row of its own only when you give it one ([`05`](05-situations-and-settings.md) §2) | D47 |
| `behind-main`, `main-moved`, a merge leaf and `changed-under` for one landing | the merge leaf | D44 |
| `settle`, `drift`, `confirm`, `undo`, `done`; `similar-ok`, `wide-ok`, `untied-ok`, `still-used-ok`; a `situation` record | `answer`; `ok = { … }`; an `answer` record (§6) | D48 |
| `[when]` and `experiment` on a root only; four levels of settings beside the tree | one walk (§7) | D49 |
| the types `question`, `finding`, `by-hand` | one type, `no-code`: a leaf closed by words ([`07`](07-plans-and-tasks.md) §4.2) | D50 |
| done in four levels, one of them "the root is passed" | three, at every size (§3) | D45 |

Kept as they were, on purpose: the **ripple** (a list in place of twelve leaves; `with` is *taken together*, `after` is a need),
the **merge leaf**, **ghosts**, the **draft**, rules on the code and on the task.

Next: [`01-task-and-touch.md`](01-task-and-touch.md)
