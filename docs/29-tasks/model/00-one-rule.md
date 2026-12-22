# 29 · model 00. One rule, repeated

```
one rule
├── 1. the rule                        five lines
├── 2. what each line gives
├── 3. the same rule, at every size    a leaf · a parent · the top · closing
├── 4. taking, and three lines         a claim on any task · commit · review · branch
├── 5. two relations                   two tasks meet on a node · a task is based on what it saw
├── 6. one question, one answer        a situation is a question the core asks
├── 7. one walk                        what is set above a task holds for it · kinds
├── 8. the rules that always hold      in one write · computed · the writes that touch several tasks
└── 9. one purpose for each word
```

The design works like a fractal: when a plan grows, it repeats the same simple rule. This file is the rule, said once.
The files after it are the rule used again; where one of them says more than this file, or another thing, this file wins.

**The test for every addition.** A rule is not added when it depends on how deep a task is, on a special type of task, on a
count, or when it makes the core write tasks by itself. One case treated as special becomes a second path in the code, and every
path has its own edge cases. How the work is done (which branch, which worktree, how much one agent takes at once) is the choice
of the person or the agent: the core records it and never controls it.

## 1. The rule

> 1. **A task has a title and a description, and the node it touches.**
> 2. **It is split into tasks of the same shape, or it is worked.**
> 3. **A parent is its children added up.**
> 4. **What is set on a task holds for everything under it.**
> 5. **When its last child is finished, a task closes: its check runs, and it is reviewed and committed if it says so.**

Two relations go across the tree (§5), and one way of asking (§6). Nothing else is a rule of its own.

## 2. What each line gives

| Line | What it gives, with nothing added |
|---|---|
| 1 | every task, at every level, reads the same way: a title, and one line that says what it is for. It is the node of a dendrogram: general at the top, specific at the bottom |
| 2 | a draft is a task not yet split or given its write ([`07`](07-plans-and-tasks.md) §4.1). A plan is shaped in place, one layer at a time: the rough layer is there, and it gets sharper where work is near. A worked task, a **leaf**, writes one node, or none |
| 3 | a parent's state, its progress, its touches, what it waits for ([`03`](03-needs-flags-experiments.md) §1), what it meets (§5). Nothing about a parent is stored |
| 4 | the description, documents, a kind, a check's place, who reviews, who it is assigned to, who decides what, a claim: one walk up the tree (§7) |
| 5 | the check of a parent, a review, a commit: one act, at every level (§3) |

**A task.** The same few lines at every level; everything but the first two is optional.

| A task has | |
|---|---|
| a title, a **description** | the description is one line: what this task does. A leaf's title may be empty: its node's name is shown. A task with no description has the one of the nearest task above it (line 4): twelve small leaves under *update all callers* need no line each |
| a parent, a place among its siblings | or no parent: the top |
| a state | [`01`](01-task-and-touch.md) §2 |
| children, **or** one write | never both. A leaf with no write is a draft, unless it says `no-code = true`: then it writes no code, and is done when whoever it is assigned to says so, with a line ([`07`](07-plans-and-tasks.md) §4.2) |
| reads, each with a `why` | the nodes its worker must look at, and why ([`09`](09-context-rules-skills.md) §2) |
| a check | the command that proves it |
| documents | any number of files and pages, with any names ([`07`](07-plans-and-tasks.md) §4.4) |
| a kind | your word for it, with an icon and an instruction (§7) |
| `assigned` | who does it: `"you"`, or an agent's name. A task assigned to you is in *Your turn*; `next` gives an agent only what is assigned to it or to nobody. Nothing is refused |
| `no-code = true` | it writes no code ([`07`](07-plans-and-tasks.md) §4.2). With `options` it is a question |
| `commit`, `review`, `branch` | §4 |

**How many children.** A parent has from two to five children: a list of twenty is hard to read and hard to understand, and a
parent with one child is not a split. It is a setting, `[tasks] children = { min = 2, max = 5 }`, and `children` on any task
(§7): a task that is a plain list (*update all references*, a backlog) says `children = "any"`. It is **said, never refused**:
`plan`'s answer names each parent outside the limit (*"9 children under 2: group them"*, the situation `wide`; fewer than
the minimum: `single`), and a plan may answer it in advance: `ok = { wide = "<why>" }`.

## 3. The same rule, at every size

| | Is | Split or worked | Closes when |
|---|---|---|---|
| **a leaf** | the smallest thing: it touches one node, or none | worked | it is finished |
| **a parent** | a task with children | split | its last child is finished |
| **the top** | the task with no parent: a project, a feature, a fix | split | its last child is finished |

**Closing** is one act, the same for all three, and one function in the code (`tasks::act::close`):

| When a task closes | |
|---|---|
| **its check runs**, if it has one | a check runs where it is written. A parent's check is the check of everything under it, together |
| **what was built under it is added up**: each node once, as it is now | the net: three rounds on one leaf are one difference |
| **it is reviewed**, if it has `review` (§4), by its reviewers (`[[reviewer]]`, below) | Pass on any task passes everything under it that is not passed yet |
| **it is committed**, if it has `commit` (§4) | |

**Who reviews is a list of stages**, `[[reviewer]]`, run in order. A task is passed when its last stage passes.

| A stage, `by` | Who passes it |
|---|---|
| `"command"` | a command, with `run = "…"`: the core runs it when the task closes. Exit 0 passes |
| `"you"` | you |

The default is one stage, `you`. A stage that fails sends the task back to its worker with one line, and the stages after it do
not start. The list is set on any task and holds for everything under it (§7), by whoever writes the plan, or by you at any time
([`08`](08-done-and-wrong.md) §6). An agent as a stage is in [`10`](10-later.md).

**Done has three levels**, at every size: *finished* (the agent says so) · *passed* (its last reviewer says so, on that task or on
one above it; a task with no `review` on it or above it is passed when it is finished) · *landed* (read from the code; only this
one is final).

## 4. Taking, and three lines

### A claim

**A claim is set on any task, and it holds for everything under it** (line 4). **Holding is not starting**: a claim reserves, and one
leaf at a time is started.

| Rule | Why |
|---|---|
| **a claim on a parent reserves everything under it.** Its leaves stay `todo`: nobody else can take one, and none of them is being worked yet | how much one agent reserves is its choice, or yours. Nothing in the plan says it. What is `doing` is what someone is working on now |
| **starting is one leaf's**: only that leaf becomes `doing`. `take` on a parent claims it and starts one leaf; `take` on a leaf claims and starts that one | a session is given one leaf's brief at a time |
| `next` starts the next ready leaf under what the caller holds; with nothing held, it claims and starts the next ready leaf that nobody holds. While a leaf is started it asks about that one first. A leaf that was handed back comes after the other ready ones | |
| **a command with no id means the started leaf** under what the caller holds. With two, it asks which | the agent types the least, and never writes on the wrong task |
| **`finish` finishes that leaf, and the parent closes with its last one** (§3); then its claim is let go. `finish <parent>` finishes everything left under it | the same closing, whoever holds what |
| **a claim that is taken over keeps what was started**: that leaf stays `doing`, and the new holder is told which it is, and that it was not finished | the code of it may be half written |
| **on any path from the top down to a leaf there is one claim, or none.** A task under a held task, or above one, cannot be taken by another: the command says who has it | one write wins ([`../storage/02`](../storage/02-the-files.md) §6) |
| **where it is worked is recorded, never chosen by the core**: the claim keeps the worktree and the branch the command was run in | a worktree, a branch, or this checkout as it is: the agent or the person decides. The core makes no branch and refuses no place |
| two tasks worked in **one place** (the same worktree and branch) are simply done one after the other. Two tasks worked in **two places** can meet: §5 | |

### Three lines

Each is one optional line on a task. They do not depend on each other.

| Line | On | Means |
|---|---|---|
| **`commit = "<message>"`** | any task | **commit here**: when this task closes, the agent commits, with this message |
| **`review = true`** | any task | **review here**: when this task closes, it is reviewed by its reviewers (§3) |
| **`branch = "<name>"`** | any task | **the branch this work is meant for.** It holds for everything under it; the nearest wins. It is shown in the brief, and nothing more: the core makes no branch and checks none. It is kept for later ([`10`](10-later.md)) |

| Rule | Why |
|---|---|
| **a commit point is a task with `commit`. Nothing else makes one** | a check mark: *commit here* |
| the commit is made **when that task closes**; `finish` tells the agent: *commit now, with this message* | |
| at any other finish the agent is told: *not yet: the next commit point is 2 (after 2.3)* | an agent that is not told commits after everything |
| `commit = true`: the message is made from the title (`[tasks] commit-message`) | |
| **no `commit` anywhere: the agent never commits. No `review` on a task or above it: nobody is asked to pass it.** `plan`'s answer says each once | it may be what you want; it is never a surprise |
| who places them: whoever writes the plan. A **kind** usually brings them (§7): a feature and a bug are reviewed when they close; a spike is not | |
| you may pass, or send back, any task at any time, whatever the lines say | a risky leaf deserves a look when it is fresh |
| nothing in tasks depends on a commit, but one thing: code is taken from another branch only as a commit ([`03`](03-needs-flags-experiments.md) §1) | |

## 5. Two relations

**Two tasks meet** when their touches name one node. **A task is based on** what it saw when it was written: the nodes it
touches, and the words above it.

They are one table, read at two times. The left column is a *flag*; the right one is a *drift*.

| What the other side does | It is **planned** (another task's touch) | It **happened** (the code or the words moved) | The family |
|---|---|---|---|
| writes what I write | `both-change` | `changed-under` | **`both-write`** |
| adds where I add | `both-add` | — (git merges it) | **`both-add`** |
| writes what I read | `read-while-changed` | `read-changed` · `parent-changed` · `rules-changed` | **`read-write`** |
| creates what I create | `both-create` | `already-there` | **`both-create`** |
| removes what I use | `used-while-removed` | `gone` | **`remove-use`** |

| Rule | Why |
|---|---|
| **a meeting is computed for any two tasks**, at any level: a parent's meetings are those of the tasks under it with tasks outside it, added up (line 3); two tasks under one parent that meet show it on themselves, not on the parent. *"add post and add comment meet on 2 nodes"* is read off the tree | which pieces can be worked at the same time is seen before anyone starts, with no line in the plan saying so |
| **a planned meeting is information until both sides are in hand in two places.** Then it is a question (§6). Two tasks in one place are worked one after the other, in the plan's order, and nobody is asked | a meeting hurts only when two branches both hold the node. Anyone may answer one earlier |
| **a meeting makes no need by itself.** A need comes from what a task uses ([`03`](03-needs-flags-experiments.md) §1), from an answer (*this one first*), or from you | |
| **one record for a meeting**: the two tasks, the node, the name | |
| **a touch also counts, weakly, on every node above its own**: its class, its file, its folders. Two weak marks never meet. A weak mark meets a touch on the whole node | two functions of one file do not meet. A change to a function and a read, a change or a removal of its whole file do ([`03`](03-needs-flags-experiments.md) §3) |
| the words above a task are something it reads: a changed plan or a changed document above it is a `read-write` that happened | the plan can move under a task as the code can |
| **one landing is one message**: when work lands and an open task in another place must bring main in, its holder gets one message: what it gains from main, where the two meet, and how to bring it in. No task is made for it | one `git merge` is one act ([`03`](03-needs-flags-experiments.md) §4) |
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
| a question that can be answered when the plan is written is answered **in the plan file**: `ok = { similar = "<why>" }` on the task | one key for every check of a plan |
| a new situation is a name, a family and a list of options. Not a command | |

**The options.**

| The question is | Options |
|---|---|
| a meeting that is planned | *this one first* · *that one first* · *both, at the merge* (not for `remove-use`) · *no effect* |
| a meeting that happened | *still right* · *the plan changed* (after the touch or the words are edited) |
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
| the description | the nearest: a task's own, else the one above it |
| documents marked `always`, the instructions of kinds, `skills` | **they add up**, the top first |
| `assigned`: who does it | **the nearest wins** |
| `no-code` | the nearest wins: nothing under it writes code, and a write there is refused by `plan` |
| `[when]`: who decides what | the nearest wins, row by row |
| `[[reviewer]]`: the stages of a review | the nearest wins, the whole list |
| `experiment` | the nearest wins: everything under it is an experiment ([`03`](03-needs-flags-experiments.md) §5) |
| `branch`, `due`, `children` | the nearest wins |
| a claim | the nearest: the one on the task, or on a task above it |
| `[tasks] recheck`, `bring-in`, `guard` | the nearest wins |

`vnoc task config --task <id>` prints what holds for one task and where each line comes from. It is the same walk for all of
them, so it is one function (`tasks/told.rs`).

### A kind

**A kind is a word on a task, and a table in the settings that says what the word brings.** It is how the tool is fitted to the
way you work: nothing about a bug, a spike or a spec is built into the core.

```toml
# .vnoc/vnoc.toml          the kinds V-NOC starts a project with are written here: edit them, remove them, add your own
[tasks.kind.spike]
icon        = "beaker"
description = "an experiment: find out whether something works"
instruction = "Answer the question in your finish note. The code may be thrown away."
experiment  = true
reviewer    = []

[tasks.kind.bug]
icon        = "bug"
description = "something is wrong, and is put right"
instruction = "Write the failing test first. Say in your finish note what caused it."
review      = true
```

| Rule | Why |
|---|---|
| a kind has an `icon`, a `description` (for whoever picks it) and an `instruction` (printed in the brief of the task and of everything under it) | a tag, and the words that say what to do with it |
| **it may hold any line a task may have** (`review`, `commit`, `[[reviewer]]`, `experiment`, `children`, `assigned`, `no-code`, `[when]`, `check`). `kind = "spike"` on a task reads as if the kind's lines were written on that task; a line on the task itself wins | one walk: a kind is a set of lines, written once and used by name |
| **every kind is in the configuration, the default ones too.** V-NOC starts a project with seven, written into `.vnoc/vnoc.toml` as tables like the two above: `feature` · `bug` · `spike` · `question` · `research` · `by-hand` · `list` (`children = "any"`). Each is yours to edit or remove, and you add your own beside them: `spec`, `release`, `migration` | a default you cannot see cannot be changed, and one the core keeps for itself is a second place to look. The file is the one place a kind is read from |
| **the core has no kind of its own.** `vnoc init` writes the seven; in a project whose `vnoc.toml` has none, `vnoc task kinds --defaults` writes them (your command, and a button on the settings page). `plan`'s answer says once when a project has no kinds | writing into your repository is your act, never a side effect of a plan |
| `vnoc task kinds` lists the kinds in force, each with its icon, its lines and the file it is from. On screen they are a list on the settings page, edited there | |
| a kind is set on any task. A word with no table is kept, shown with a plain icon, and named once in `plan`'s answer | |
| a kind never changes what the core computes: needs, meetings, drift and as built come from the touches alone | a kind is words and settings, so a new one needs no code |

## 8. The rules that always hold

One list. A generated story ([`../stories/01`](../stories/01-stories.md) §5) is checked against it after every event, and every
write to the store must leave it true. The numbers are names: S3, S4, C3 and C9 are not in use.

**In one write.** These are about what is stored. A write that would break one is refused.

| # | Always |
|---|---|
| S1 | a task has one parent or none, and the tree has no loop |
| S2 | a task with children has no write of its own; a leaf has one write, or none |
| S5 | on any path from the top down to a leaf there is one claim, or none |
| S13 | a leaf is `doing` only under a claim, on it or on a task above it. A claim alone changes no state |
| S6 | a log only grows, and every stored change has its record in the same write |
| S7 | a task's stored state moves only along the arrows of [`01`](01-task-and-touch.md) §2 |
| S8 | a task that has landed never changes again |
| S9 | every task has a description, its own or one above it; every read has a why; a `from` names a task that exists |
| S10 | the needs, typed and computed together, have no loop |
| S11 | an id is never used twice |
| S12 | a task is never passed by the agent that finished it, or that finished anything under it |

**Computed.** These are about what the core says. A view that breaks one is a bug in the computing, never a state to repair.

| # | Always |
|---|---|
| C1 | everything shown of a parent is its children's, added up |
| C2 | a task is *ready* only when every need on it is met and nobody else holds it, or a task above it. A leaf under a claim is ready for its holder only: for everyone else it is reserved |
| C4 | the same touches give the same questions; an answered question stays answered until one of its touches changes |
| C5 | a question of the family `yours` is never answered by an agent |
| C6 | an address that has code where you are is not a ghost there |
| C7 | a task is closed only while every task under it is finished: a reopened child opens what is above it |
| C8 | a mark that can be read from the code is read from the code: *done* for a leaf that writes, *landed*, *as built* |
| C10 | a planned meeting is a question only while both of its tasks are in hand in two places |

**The writes that touch several tasks.** Most writes change one task. These change several, and each is one `Change`: all of it
is written, or none of it ([`../build/03`](../build/03-phase-1-files-and-commands.md) TK2).

| Write | Tasks it changes |
|---|---|
| a plan is sent; a draft is split | every task of the plan, or of the split |
| approve; pass on a parent; drop | the task and everything under it |
| a planned node's address changes ([`02`](02-ghosts-and-new-code.md) §1) | the leaf, and every task that reads the node |
| a task is taken | the task, for the claim; and the one leaf that starts |
| a task is taken over | the task the claim is on. The leaf that was started is not changed |
| the last leaf under a parent is finished | the leaf, and each task above it that closes with it |
| a parent is finished by its id | the parent, and each leaf left under it |
| a parent is handed back | the parent, and each leaf that was started |
| an answer between two tasks | no task: one line in `answers.jsonl` |

## 9. One purpose for each word

A word that has no purpose of its own, or two, is cut. This is the test for every addition to the model.

| Word | Its one purpose |
|---|---|
| **task** | a piece of work that can be split |
| **description** | says in one line what a task does, where the next reader needs it |
| **touch** | says which node a leaf will create, change, add to, remove or read |
| **why** | says the reason of one read |
| **ghost** | gives planned code a place before it exists |
| **need** | orders two tasks by what one uses of the other |
| **claim** | says who has a task now, and where it is worked |
| **commit**, **review** | mark where the work should be committed, and where it should be looked at |
| **branch** | says which branch a piece of the plan is meant for |
| **draft** | holds a piece of the plan that is not sharp yet |
| **meeting**: **flag**, **drift** | two tasks on one node, before it happens and after |
| **question** | anything someone must decide, with its options |
| **family** | lets one setting answer many questions of a kind |
| **kind** | fits a task to the way you work: an icon, an instruction, its settings |
| **document** | holds a task's longer words, under any name |
| **round** | keeps going back to a finished leaf inside that leaf |
| **reviewer** | one stage of a task's review: a command, or you |
| **brief** | all an agent needs for one task, on one screen |
| **experiment** | lets a piece of work run without making the others wait |
| **story** | tests the design with events in a row |

Next: [`01-task-and-touch.md`](01-task-and-touch.md)
