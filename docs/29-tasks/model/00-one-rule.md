# 29 · model 00. One rule, repeated

```
one rule
├── 1. the rule                        five lines
├── 2. what each line gives
├── 3. the same rule, at every size    a leaf · a subtask · a unit · the top · closing
├── 4. three marks                     step: taken together · unit: its own branch · commit: commit here
├── 5. two relations                   two tasks meet on a node · a task is based on what it saw
├── 6. one question, one answer        a situation is a question the core asks
├── 7. one walk                        what is set above a task holds for it
├── 8. the rules that always hold      in one write · computed · the writes that touch several tasks
└── 9. one purpose for each word
```

The design is meant to work like a fractal: when a plan grows, it repeats the same simple rule. This file is the rule, said once.
The files after it are the rule used again; where one of them says more than this file, this file wins.

## 1. The rule

> 1. **A task has a why, and the nodes it touches.**
> 2. **It is split into tasks of the same shape, or it is worked.**
> 3. **A parent is its children added up.**
> 4. **What is set on a task holds for everything under it.**
> 5. **When its last child is finished, a task closes: its check runs, it is reviewed, and it is committed if it says so.**

Two relations go across the tree (§5), and one way of asking (§6). Nothing else is a rule of its own.

## 2. What each line gives

| Line | What it gives, with nothing added |
|---|---|
| 2 | a draft is a task not yet split or given its write ([`07`](07-plans-and-tasks.md) §4.1). A plan is shaped in place, one layer at a time, like a painting: the rough layer is there, and it gets sharper where work is near |
| 3 | a parent's state, its progress, its touches, **what it waits for** ([`03`](03-needs-flags-experiments.md) §1), and **what was learned under it** ([`07`](07-plans-and-tasks.md) §4.5). Nothing about a parent is stored |
| 4 | rules, skills, which agent and model, who decides what: one walk up the tree (§7) |
| 5 | the check of a parent, the review of a step, the closing review of a feature, a commit: one act, at every level (§3) |

## 3. The same rule, at every size

| | Is | Split or worked | Closes when |
|---|---|---|---|
| **a leaf** | the smallest thing that touches one node | worked | it is finished |
| **a subtask** | a task with children | split | its last child is finished |
| **a unit** | a task with the mark `unit` (§4): a feature, a fix | split | its last child is finished |
| **the top** | the task with no parent: a project, or the feature itself | split | its last child is finished |

**Closing** is one act, the same for all four, and one function in the code (`tasks::act::close`):

| When a task closes | |
|---|---|
| **its check runs**, if it has one | a check runs where it is written. A parent's check is the check of everything under it, together |
| **what was built under it is added up**: each node once, as it is now | the net: three rounds on one leaf are one difference |
| **what was learned under it is added up**: what its finish notes call unexpected or left out | it goes up to the parent and across to the next task ([`07`](07-plans-and-tasks.md) §4.5) |
| **it is reviewed**, if a review is asked for at this size (`[tasks] review`, below), by its reviewers (`[[reviewer]]`, below) | Pass on any task passes everything under it that is not passed yet |
| **it is committed**, if it has `commit` (§4) | |

A leaf with a `with` ripple closes once for both. A step closes once for its leaves. A unit closes once for the feature.

| `[tasks] review` | You are asked to pass |
|---|---|
| `"unit"` (the default) | each unit, once, when it closes. A leaf or a step shows up before that only when something about it needs you |
| `"step"` | each step when it closes, and the unit |
| `"leaf"` | each leaf when it is finished, and the unit |

**Who reviews is a list of stages on the task**, `[[reviewer]]`, run in order. A task is passed when its last stage passes.

| A stage, `by` | Who passes it |
|---|---|
| `"command"` | a command, with `run = "…"`: the core runs it when the task closes. Exit 0 passes |
| `"agent"` | an agent that did not build it, named with `agent` and `model` as `[run]` is. Built after stop 2; read as `you` until then |
| `"you"` | you |

The default is one stage, `you`. No stage at all (`reviewer = []`) is *no review*. A stage that fails sends the task back to its
worker with one line, and the stages after it do not start. It is set on any task and holds for everything under it (§7), by
whoever writes the plan, or by you at any time ([`08`](08-done-and-wrong.md) §6).

**Done has three levels**, at every size: *finished* (the agent says so) · *passed* (its last reviewer says so, on that task or on
one above it) · *landed* (read from the code; only this one is final).

## 4. Three marks

A mark is one line on a task. There are three, and they do not depend on each other.

| Mark | On | Means |
|---|---|---|
| **`step = true`** | a task whose children are all leaves | **taken together.** One agent takes all of it in one sitting: one brief (it is the prompt), one finish. The check, the review and the commit come from closing, as for any task |
| **`unit = true`** | any task | **worked by one agent at a time, in one place**: a worktree of its own, a branch in this checkout, or this checkout as it is ([`03`](03-needs-flags-experiments.md) §2). Inside a unit, tasks that meet are put in an order. Between units they are a question (§5) |
| **`commit = "<message>"`** | any task | **commit here**: when this task closes, the agent commits, with this message |

### The unit

| Rule | Why |
|---|---|
| **a unit is where the mark is, not how deep it is** | a rule that changes with the depth is not a rule that repeats |
| with no mark anywhere under a top task, **the top task is the unit** | a plan of one feature needs no mark |
| a task **above** units is never taken: there is nothing to take. It holds words and rules for what is under it | the top task of a project is this ([`07`](07-plans-and-tasks.md) §4.6). It needs no type |
| **when a unit grows too big for one agent, the mark moves down to its parts.** The task that had it becomes a task above units | the same rule, one level down (the picture below) |
| no unit inside a unit; a leaf that writes code under no unit, when there are units beside it: both refused when the plan is written | one branch has one owner. A leaf with no branch has nowhere to be worked |

```
 ▣ Miniblog                    the top: words and rules              ▣ Miniblog
 ├ ▣ add post        unit                                            ├ ▣ add post             unit
 └ ▣ add comment     unit      ── it grew: two agents can ──▶        └ ▣ add comment          words and rules for its two parts
     ├ 2.1 + Comment               work on it at once                    ├ ▣ the model   unit
     └ 2.3 + add_comment                                                 └ ▣ the api     unit
```

Where to put the mark: where the links are fewest. Parts that read and write much of each other's code are one unit; parts that
meet on a node or two are two ([`../research/02`](../research/02-methods.md): near decomposability). `plan`'s answer counts the
needs and the meetings that would cross each unit's edge.

### The commit

| Rule | Why |
|---|---|
| **a commit point is a task with `commit`. Nothing else makes one** | a check mark: *commit here* |
| the commit is made **when that task closes**; `finish` tells the agent: *commit now, with this message* | |
| at any other finish the agent is told: *not yet: the next commit point is 2 (after 2.3)* | an agent that is not told commits after everything |
| `commit = true`: the message is made from the title (`[tasks] commit-message`) | |
| **no mark anywhere: the agent never commits.** The plan's answer says so once | it may be what you want |
| work that is under no commit point is said when the plan is written and when the unit closes (`uncommitted`) | told, never trusted |
| who places the marks: whoever writes the plan. The skill: *put one where the branch should be green and the work is worth a look by itself* | a stable piece is one that survives being interrupted |
| nothing in tasks depends on a commit, but one thing: code is taken from another branch only as a commit ([`03`](03-needs-flags-experiments.md) §1) | |

## 5. Two relations

**Two tasks meet** when their touches name one node. **A task is based on** what it saw when it was written: the nodes it
touches, and the words above it.

They are one table, read at two times. The left column is a *flag*; the right one is a *drift*.

| What the other side does | It is **planned** (another unit's touch) | It **happened** (the code or the words moved) | The family |
|---|---|---|---|
| writes what I write | `both-change` | `changed-under` | **`both-write`** |
| adds where I add | `both-add` | — (git merges it, or the merge leaf does) | **`both-add`** |
| writes what I read | `read-while-changed` | `read-changed` · `parent-changed` · `rules-changed` · `learned` | **`read-write`** |
| creates what I create | `both-create` | `already-there` | **`both-create`** |
| removes what I use | `used-while-removed` | `gone` | **`remove-use`** |

| Rule | Why |
|---|---|
| **one record for a meeting**: the task, the node, the other side, the name | |
| **a touch also counts, weakly, on every node above its own**: its class, its file, its folders. Two weak marks never meet. A weak mark meets a touch on the whole node | two functions of one file do not meet. A change to a function and a read, a change or a removal of its whole file do. It is the one rule for nodes inside nodes, for every pair of roles ([`03`](03-needs-flags-experiments.md) §3) |
| inside one unit a planned meeting is **an order**, computed, and nobody is asked | [`03`](03-needs-flags-experiments.md) §2 |
| the words above a task are something it reads: a changed plan, a changed rule, or something learned beside it is a `read-write` that happened | the plan can move under a task as the code can |
| **one landing is one message**: when a unit lands and an open unit must bring main in, that unit gets its **merge leaf** and nothing else. What it gains from main, where the two meet, and whether to merge now or at the end are lines in the merge leaf's brief | one `git merge` is one act ([`03`](03-needs-flags-experiments.md) §4) |
| **a flag warns; it does not lock.** The merge and the as-built check are what catch a mistake | a table of warnings may err on the quiet side; a noisy one is not read |

## 6. One question, one answer

**A situation is a question the core asks.** It has the shape an agent's own question has: a few options, a pick, a why.

```
 ? q41  both-change · blog/api/app.py::create_app · add post (1.4) and add comment (2.3)
        1 add post first     2 add comment first     3 both, at the merge     4 no effect
 vnoc task answer q41 3 --why "two routes, two lines"
```

| Rule | Why |
|---|---|
| **one verb: `vnoc task answer <q> <option> --why "…"`**, for a flag, a drift, an agent's question, a leaf that is a question | the skill teaches one thing |
| who may answer is the settings table: `agent` (it counts) · `confirm` (it is a proposal; your `answer <q>` with no option takes the agent's pick) · `you` (it is a note under your choice) | [`05`](05-situations-and-settings.md) §1 |
| `answer <q> --reopen "<why>"` opens an answered one again | |
| **one record**: `answer`, with the question it answers. A question the core asks is computed and never stored; only its answer is | [`../storage/02`](../storage/02-the-files.md) §4 |
| a question that can be answered when the plan is written is answered **in the plan file**: `ok = { similar = "<why>" }` on the task, or on a ripple's node | one key for every check of a plan |
| a new situation is a name, a family and a list of options. Not a command | |

**The options.**

| The question is | Options |
|---|---|
| a meeting that is planned | *this one first* · *that one first* · *both, at the merge* (not for `remove-use`) · *no effect* |
| a meeting that happened | *still right* · *the plan changed* (after the touch or the words are edited) |
| where the merge leaf goes (`main-moved`) | *now* · *at the end* · *not now* |
| code that is finished on another branch and not landed (`take-from-branch`) | *take* · *wait* |
| anything else | *ok*, with a why. Or `ask`: hand it to you |
| an agent's own question, a leaf that is a question | the options it was written with, or words |

## 7. One walk

**What is set on a task holds for everything under it** (line 4). To know what holds for a task, walk up:

```
 built in  →  the project (.vnoc/vnoc.toml)  →  this clone (settings.toml)  →  the top task  →  …  →  this task
```

| What | How it is put together |
|---|---|
| `rules.md`, `skills` | **they add up**, the top first |
| `[run]`: which agent, which model | **the nearest wins** |
| `[lead]`: which agent speaks for a task and what is under it (built after stop 2; until then it is you) | the nearest wins |
| `[when]`: who decides what | the nearest wins, row by row |
| `experiment` | the nearest wins: every unit under it is an experiment |
| `[[reviewer]]`: the stages of a review | the nearest wins, the whole list |
| `due`: when it must be done | the nearest wins; a ripple has its leaf's |
| `[tasks] review`, `recheck`, `bring-in`, `guard` | the nearest wins |

`vnoc task config --task <id>` prints what holds for one task and where each line comes from. It is the same walk for all of
them, so it is one function (`tasks/told.rs`).

## 8. The rules that always hold

One list. A generated story ([`../stories/01`](../stories/01-stories.md) §5) is checked against it after every event, and every
write to the store must leave it true.

**In one write.** These are about what is stored. A write that would break one is refused.

| # | Always |
|---|---|
| S1 | a task has one parent or none, and the tree has no loop |
| S2 | a task with children has no write of its own; a leaf of the type `work` has exactly one |
| S3 | a ripple hangs on a leaf that exists, and has no children and no ripple |
| S4 | no unit inside a unit; a leaf that writes code is under exactly one unit |
| S5 | a unit has one claim or none; one checkout holds one unit at a time |
| S6 | a log only grows, and every stored change has its record in the same write |
| S7 | a task's stored state moves only along the arrows of [`01`](01-task-and-touch.md) §2 |
| S8 | a task that has landed never changes again |
| S9 | every write touch a plan writes has a why, its own or its ripple's; a `from` names a task that exists |
| S10 | the needs, typed and computed together, have no loop |
| S11 | an id is never used twice |
| S12 | a task is never passed by the agent that finished it, or that finished anything under it |

**Computed.** These are about what the core says. A view that breaks one is a bug in the computing, never a state to repair.

| # | Always |
|---|---|
| C1 | everything shown of a parent is its children's, added up |
| C2 | a task is *ready* only when every need on it is met and nobody else holds its unit |
| C3 | inside a unit, two open writes that meet are in an order |
| C4 | the same touches give the same questions; an answered question stays answered until one of its touches changes |
| C5 | a question of the family `yours` is never answered by an agent |
| C6 | an address that has code where you are is not a ghost there |
| C7 | a task is closed only while every task under it is finished: a reopened child opens what is above it |
| C8 | a mark that can be read from the code is read from the code: a ripple's ✓, *landed*, *as built* |
| C9 | while a change above a task is not passed down, the task is not *ready* and no leaf under it is finished (unless `on-change` is `go-on`). It comes with the hold, built after stop 2 |

**The writes that touch several tasks.** Most writes change one task. These change several, and each is one `Change`: all of it
is written, or none of it ([`../build/03`](../build/03-phase-1-files-and-commands.md) TK2).

| Write | Tasks it changes |
|---|---|
| a plan is sent; a draft is split | every task of the plan, or of the split |
| approve; pass on a parent; drop | the task and everything under it |
| a planned node's address changes ([`02`](02-ghosts-and-new-code.md) §1) | the leaf, and every task that reads the node |
| a merge leaf is made ([`03`](03-needs-flags-experiments.md) §4) | the new leaf, and the leaf that now waits for it |
| a leaf is reopened | the leaf, and its `with` ripple |
| an answer between two units | no task: one line in `answers.jsonl` |

## 9. One purpose for each word

A word that has no purpose of its own, or two, is cut. This is the test for every addition to the model.

| Word | Its one purpose |
|---|---|
| **task** | a piece of work that can be split |
| **touch** | says which node a leaf will create, change, add to, remove or read |
| **why** | says the reason of one touch, where the next reader needs it |
| **ghost** | gives planned code a place before it exists |
| **need** | orders two tasks by what one uses of the other |
| **unit** | gives a piece of the plan one branch and one owner |
| **step** | hands several leaves to one agent at once |
| **commit** | marks where the branch should be whole |
| **ripple** | holds a leaf's side effects as a list, not as leaves |
| **draft** | holds a piece of the plan that is not sharp yet |
| **flag**, **drift** | one meeting on a node, before it happens and after |
| **question** | anything someone must decide, with its options |
| **family** | lets one setting answer many questions of a kind |
| **round** | keeps going back to a finished leaf inside that leaf |
| **claim** | says who has a unit now |
| **lead** | speaks for a task and what is under it: passes a change down, and decides what is given to it |
| **reviewer** | one stage of a task's review: a command, another agent, or you |
| **brief** | all an agent needs for one task, on one screen |
| **experiment** | lets a unit run without making the others wait |
| **merge leaf** | gives bringing main in an owner, a check and a review |
| **story** | tests the design with events in a row |

Next: [`01-task-and-touch.md`](01-task-and-touch.md)
