# 29 · model 07. A top-down plan, and tasks

```
plans and tasks
├── 1. the question
├── 2. what one of your plans is made of      read from docs/26, docs/28 and this folder
├── 3. is the task tree enough?               the shape: yes · what it can hold: not yet
├── 4. five things it needs
│   ├── a draft: a branch that is not split yet     your word, and your model: a plan is a draft task
│   ├── leaves that write no code             a question · a finding · a thing done by hand
│   ├── the step                              one commit, one check, one review, one prompt
│   ├── where the words live                  the tree · plan.md · a document in the repository · a note on a node
│   ├── a change at the top is pushed down    the parent changed
│   └── the top of the tree                   an existing project: the feature · a new project: one project task that holds the plan
├── 5. the three cases                        a new project · changing what exists · adding a feature
├── 6. the challenges
├── 7. one of your plans, as tasks            this folder
└── 8. what it changes in the build, and what to decide
```

## 1. The question

Yours, 2026-12-01: your plan folders are top-down, like a dendrogram: the promise, then its branches, then theirs, down to steps.
You want task management to be able to hold a plan like that, for a new project, for changing an existing one, and for adding a
feature. How do the plan and the tasks go together, and is the structure we have enough?

**Short answer: the shape is right, and it is too narrow.** The task tree is already a dendrogram: one root, free depth, one
parent each, and a parent is its children added up. But as designed it can hold only **work on code that is already planned down
to its nodes**. A plan of yours is mostly other things, and it grows from the top, one level at a time. Five additions make the
tree able to hold it. None of them changes what is there.

## 2. What one of your plans is made of

Read from `docs/26-tours/`, `docs/28-reliable-tests/` and this folder. Fourteen kinds of thing:

| In your plan | Example here | Is it work on a code node? | The task tree today |
|---|---|---|---|
| the promise, one sentence | `00-outline.md`, level 0 | no | a root's title and `plan.md`: **fits** |
| branches, level by level | A plan · B work · C watch | no | parents: **fits** |
| a branch not worked out yet | "phases 3 to 5 are tables until phase 2 is used" | no | **does not fit**: only a root can be an idea; below it a task with no children must write a node |
| a design text | `storage/01-where-it-lives.md` | no (it is a document) | a parent's `plan.md`, which lives outside the repository: **half fits** |
| a decision | D3: the shared folder | no | an answer to a question is kept (K25), but a question exists only on a leaf an agent is working: **half fits** |
| a question for you | A8, A9 | no | the same: **half fits** |
| a check before building | TK0: eight checks, `[check]`, `[measure]` | it writes an example program and eight answers | a leaf must write one node: **does not fit** |
| research | `research/01-other-tools.md` | no | **does not fit** |
| a build step | TK2: the store. Four files, tests, one commit message | yes: several nodes, **one commit** | several leaves, each finished and reviewed alone: **fits badly** |
| the rules for every step | `build/01-order.md` §2 | no | `rules.md` on a root is read; nothing writes it: **nearly fits** |
| a trial, a pass by hand | TK11, TK28 | no | **does not fit** |
| a stop point | "stop 1: a real agent plans and works a feature" | no | a parent that is done when its children are: **fits** |
| the outline | the tree at the top of every file, `00-outline.md` | no | **it is the task tree itself, printed.** Nobody should type it |
| a step's stable name | TK17a, put between TK17 and TK18 so that nothing is renumbered | no | the number `2.3` is computed from the place and moves when a task is put in: **does not fit** |

Three rows fit, and the outline is the tree itself. The other ten do not fit, or only half. That is the gap.

## 3. Is the task tree enough?

| | |
|---|---|
| **the shape** | **yes.** A tree, any depth, one parent (K1). Parents touch nothing; they are their children added up. Roots first, one level at a time (K28). That **is** a dendrogram, and the focus of the Tasks page is how one is read |
| **how it grows** | **no.** `plan` sends a whole tree down to the leaves in one write. Your plans are written the other way: the top first, agreed, then one branch opened, agreed, then the next. Most branches stay closed for a long time, on purpose |
| **what a leaf can be** | **no.** A leaf is one write on one node. Half of a plan's leaves are questions, checks and things done by hand |
| **the unit of work** | **not quite.** Your unit is the step: one prompt, one commit, the branch green after it. The tree's unit is the leaf |
| **the words** | **not quite.** A plan's long texts belong in the repository, where they are kept and read. The store is not in the repository |

## 4. Five things it needs

### 4.1 A draft: a branch that is not split yet

Your words of 2026-12-01: *the whole plan, yes, as a tree; but no new model: the task one, with types of task. A plan is like a
draft task. When it is turned into tasks it may be split into several subtasks; and after a big change it may be hard to recognise,
or hard to check.*

That is the design, and "draft" is the better word for what I called "not planned yet". **A plan is not a second thing beside
tasks. A piece of a plan is a task in the state `draft`.**

| A draft | |
|---|---|
| is a task | the same folder, the same `task.toml`, the same log. No new model, no new file |
| has a title and words (`plan.md`), and no children and no write yet | it says what is wanted, not which nodes |
| may say which code it is about: `about` touches. That is its **scope** | "this is about `app/inventory.py`" |
| can be anywhere in the tree, at any depth | the top of a plan is a few drafts; so is every branch nobody has opened |
| is never *ready* for a worker. It shows **Split it ▶** | nobody can take words |
| replaces `idea`: an idea was a draft that is a root | one word less |

**A draft is turned into a task. It is not kept beside it.** Yours, 2026-12-01: *convert is best. The first thing is a draft
task, a rough sketch. When an agent is about to start, it turns it into tasks, by going through it and updating it. If the plan was
wrong at the start it is updated; there is no point holding a first draft that may be wrong or out of date. I work this way: my
plans are updated whenever something changes, so they are never stale.*

So there is no "original plan" and "the tasks made from it". There is one task, and it changes:

```
 a rough sketch                      turned into tasks, when work is about to start          and one level further
 ◌ B  work        draft              ◇ B  work                 the same task: its      ✓ B  work
       "an agent takes a leaf,       ├ ◌ B.1 the store         words brought up to     ├ ✓ B.1 the store
        works, and stops with        ├ ◌ B.2 the verbs         date, not kept as       │   ├ + tasks/place.rs
        words"                       └ ◌ B.3 the brief         they were               │   └ + tasks/store.rs
                                                                                       ├ ◌ B.2 the verbs
                                                                                       └ ◌ B.3 the brief
```

| Rule | Why |
|---|---|
| **turning a draft into tasks changes that task**: it gets subtasks (which may be drafts again, one level down), or it becomes a leaf with its one write. Same id, same place in the tree | convert, not copy. Nothing is linked, because there are not two things |
| **its words are brought up to date in the same act**: whoever turns it into tasks rewrites its `plan.md` so that it says what is now meant | a plan that is always current, as yours are. No first draft is shown anywhere as "the plan" |
| what it said before is in its log, as every change is | history, if you ever want it. Never a second plan to keep true |
| **it happens when work is about to start**, not before: `next` on a branch that is still a draft gives the agent that job first: *"this is a draft: read the code, turn it into tasks (`vnoc task plan --under <id>`), bring its words up to date"* | your way: "when the agent is going to start, it turns them into tasks" |
| the result is *proposed* on that branch, and you approve it or send it back. Whether an agent may go on without your yes is the row `expand` of the settings | the root can be approved at level 1 while level 3 does not exist |
| `plan --file` with a whole tree still works | a small change does not need three rounds |
| **a plan that turns out wrong is changed, at the level where it is wrong**: its words are edited, and what hangs under it is done again for the part nobody has started (`plan --under <id> --replace`) | "the plans are updated when changed" |

**Your earlier worry: after a big change it is hard to recognise, or to check.** Two things, both computed:

| Check | How | Says |
|---|---|---|
| **what changed** | a leaf writes one node, so the tasks before and after a change can be compared **node by node** | the answer of `--replace`, and the proposal you see: `= ✎ checkout_order · the why changed` · `+ ✎ cancel_checkout` · `− ✎ retry_charge (was 2.2, not started)` · `2.1 done: kept` |
| **what was already built** | subtasks that are doing, in review or done are never removed by a change; they are kept and marked *from before the change* | a big change cannot throw away work, and cannot hide it |

A draft may also say which code it is about (`about`: its scope). Then a third thing is told for free: a part of that code that
none of its subtasks writes, and a subtask that writes outside it (`out-of-scope`). It is optional, and it is brought up to date
with the words.

### 4.2 Leaves that write no code

A leaf that writes no code has **one type, `no-code`** (D50): it is closed by words, not read from the code. Until 2026-12-02 it
was three types. They are three looks of one thing, told apart by two fields:

| Field | Then it is | Shown |
|---|---|---|
| `options = ["…", "…"]` | a **question**: something to decide | `?` |
| `closes = "agent"` | a **finding**: an agent writes the answer, and you pass it | `⌕` |
| neither | **by hand**: you close it, with a line | `✋` |

All three are closed with the one verb, `vnoc task answer <id> <option>` or `--text "…"` ([`00`](00-one-rule.md) §6). The table
below is how each look behaves, beside a leaf that writes:

| Kind | Is | Done when | Who closes it | Example |
|---|---|---|---|---|
| **work** (today's leaf) | one write on one node | the code is there | read from the code; you pass it | `✎ checkout_order` |
| **question** | something to decide. Options, and a pick, as an agent's question has (K25) | answered | **you** | A8: is a side effect a task of its own? |
| **finding** | something to find out before building: a check, a measure, a piece of research. It has `reads`, and it may write a scratch file | its answer is written: a few lines in its log, or a document | an agent writes the answer; **you** pass it | TK0 check 4: how long does as built take for 20 files? |
| **by hand** | something a person does: a trial, a pass by hand, a release | you say so, with a line | **you** | TK28: a day of real work on it |

| Rule | Why |
|---|---|
| the three write no node, so they make no ghost and raise no flag | they are in the plan, not in the code |
| **anything can need them.** `needs` on a question: the leaves under "storage" wait until A1 is answered | today that wait is in your head, or in a line of a README |
| an answered question is **a decision**, kept with who and when and why. The decisions of a root are its answered questions, listed: nobody keeps that table by hand | your `README §3` tables |
| a finding's answer is put where it was asked: the task that needs it shows it in its brief | "a step that settles a `[check]` writes the answer into the file that asked" |
| writing a document **is** work on a node: `+ docs/29-tasks/README.md`, kind `file`. No new kind | a file is a node |
| these three are the only leaves whose *done* is said and not read | they are yours to close, for that reason |

### 4.3 The step

Your question of 2026-12-01: you are not sure how a step works; should the subtask be a step?

**Yes: a step is not a new kind of task. It is a subtask (a task that has children) with one mark on it, `step = true`, that
says: "the leaves under me are done in one go".** Nothing else about it changes: it has a title, a plan, children. Any task whose
children are all leaves can be a step. Usually it is the lowest level of the plan that still has a name of its own: your TK1, TK2.

Since 2026-12-02 (D43, D45) the mark has one meaning: **taken together**. One check, one review and a commit are not the step's:
they are what closing gives any task ([`00`](00-one-rule.md) §3), and a commit only where `commit` is.

The same subtask, without the mark and with it:

| | A subtask (today) | The same subtask, as a step |
|---|---|---|
| the agent takes | one leaf: `next` → 2.1 | the subtask: `next` → 2, with 2.1, 2.2, 2.3 in one brief |
| it works | 2.1, `finish` · `next` → 2.2, `finish` · `next` → 2.3, `finish` | 2.1, 2.2, 2.3 in order, a `step` note after each · **one `finish`** |
| the check runs | each leaf's own, three times | the subtask's, **once**, at the end |
| commits | where a task has `commit` | the same: where a task has `commit`. A step usually has one |
| you review | three leaves, or the root at the end | **the subtask, once**: as built still shows each leaf's node by itself |
| the code between 2.1 and 2.2 | must pass 2.1's check | may be broken: nobody looks until the end |
| right when | each leaf stands by itself: three separate changes | the leaves only make sense together: a new module in four files; your build steps |

| So | |
|---|---|
| **a leaf** | the smallest thing that touches **one node**. What flags, drift and as built are about |
| **a step** | the smallest thing that is **handed over, committed and reviewed** as one. What a session of an agent is about |
| **a root** | one feature, on one branch |

A leaf's side effects are its ripple; a step's leaves are different pieces of the same job. They do not replace each other.

| When to mark a subtask as a step | `plan` says so when |
|---|---|
| its leaves have no check of their own, and it has one | *"3 leaves with no check under a subtask with one: is this a step?"* |
| its leaves create the files of one new module | |
| you would never review one of its leaves without the others | |

| A step | Rule | Why |
|---|---|---|
| is taken whole | `next` gives the step, not one leaf: one brief with all its leaves in order | it is one piece of work for one session |
| is usually a commit point | when it has `commit = "tasks TK2: the store…"`: one commit when the step closes, told to the agent at `finish`. It is the mark that decides, not the step ([`00`](00-one-rule.md) §4) | "each step is one commit and leaves the branch green" is your habit, not a rule of the model |
| is one check | the step's check, run when it closes. Any parent's does ([`00`](00-one-rule.md) §3) | the leaves of a step are not green alone |
| is one review | its leaves arrive together; **Pass** is on the step, when `[tasks] review` is `"step"`; else it is passed with its unit. As built is per leaf, as always | you review a step, not five functions |
| **its brief is the prompt** | `vnoc task show <step> --prompt` prints what you paste into a coding session: the files to read (the leaves' `reads`), what to build (each leaf, its node and its why), the tests, the check, the commit message, and the rules | it is the prompt you have written by hand for every step of docs 17, 20, 21, 26 and 28 |
| has a stable name | `key = "TK17a"`, shown in place of the number; unique in its root; yours to choose | a number computed from the place moves when a task is put in. Your own plans name their steps so that it does not |

`rules.md` on any task holds rules for that piece of work and everything under it; they add up down the plan. Rules that must last are notes on the code ([`09`](09-context-rules-skills.md)). On a root (the name is taken already, [`../storage/02`](../storage/02-the-files.md) §3) it holds the rules for every step
of that root: *stage files by path · the full suites once, at the end*. It is printed in every brief under it. With steps it is
needed in the first build, not later.

Inside a step, a leaf is still one write on one node, with its ripple. For **new code** a leaf is usually a file
(`+ tasks/store.rs`, kind `file`): a file of twelve new functions is one piece of work, and twelve leaves would be noise. For
**a change to code that exists** a leaf is a function. The planner picks the size; the skill says this.

### 4.4 Where the words live

A plan's words have four homes. Each is for one thing.

| Home | Is | For | Lives |
|---|---|---|---|
| **the tree** | titles, whys, keys, order | the structure. **The outline is this, printed:** `vnoc task outline` gives the tree you put at the top of every file, at any depth, with states | the store |
| **`plan.md`** of a task | short working text | what whoever takes it must know and the code does not say | the store. It ends with the task |
| **a document in the repository** | a long design text | what should be kept, read by people, and reviewed in a pull request | the repository. The task **points** at it: `doc = "docs/29-tasks/storage/01-where-it-lives.md"`; the panel opens it; the brief names it |
| **a note on a node** (V-NOC's own docs, `.vnoc/nodes/…`, with the tags `plan`, `decision`, `done` that `tags.toml` already describes) | the why of a piece of code | what stays true after the task is forgotten | the repository, on the node |

| Rule | Why |
|---|---|
| **the tree is the truth for structure and state; a document is the truth for prose.** Neither is copied into the other | two copies of an outline disagree by the second week |
| nothing reads a document to make tasks | free text cannot be parsed into touches honestly. An agent reads the document and writes a plan file |
| **Keep**, when a leaf lands: its plan and its why are saved as a note on its node, tagged `decision`, by the attach flow, as your act | a tour's Keep (27 §4). It closes V-NOC's own loop: the reason a function is the way it is stays on the function |
| later: `vnoc task export --docs <folder>` writes a root as a folder like this one: a README (what it is, the decisions, the open questions), the outline, one file per branch | the plan of a finished feature, kept in the repository, generated and not typed. Phase 5 |

### 4.5 A change at the top is pushed down

Your rule: a change is made at the highest level it belongs to and pushed down; what hangs on no branch is cut.

| Today | Needed |
|---|---|
| a task keeps a hash of the **code** it was planned against (`seen`), and drift says when the code moved | a task also keeps a hash of **its parent's plan** as it was when the task was written. When the parent's `plan.md`, title or scope changes, its children are marked `~ the parent changed`: the situation `parent-changed` |
| | the answers are a drift's: *still right* · *planned again* (the branch is opened again with `plan --under --replace`, for what nobody started) · ask |
| every task has one parent, so nothing hangs on no branch | kept. A branch with no children and nothing started under it can be cut in one act: `drop` |

It is drift, pointed the other way: the code can move under a task, and so can the plan above it.

### 4.6 The top of the tree: a feature, or a project

Yours, 2026-12-01: *we need a root task. For a new project there has to be something that explains what the project is, and how
the subtasks organise what belongs together. For an existing project it is simple: the feature is the root. For a new project
there must be one root task that holds the plan.*

(I had proposed a link here, `serves`, so that a task could be "for" several parts of a plan. You did not see what it was for, and
with plans that are turned into tasks and kept up to date, it is not needed. It is taken out.)

| | The top task | Under it |
|---|---|---|
| **an existing project** | **the feature** (or the bug, or the refactor). What this folder has called a *root* | its subtasks, steps, leaves |
| **a new project** | **one project task**: what the project is, what it is made of, how it is organised | its **features**. Each one is what a root is everywhere else in this folder |

```
 an existing project                         a new project
 ▣ Add discount codes        a unit          ▣ Minicart                         the project task: the top, above the units
 ├ S  new folders and files                  │   "a small shop: a cart, a checkout, payments. Python, no database yet."
 ├ 1  Store and look up codes                │   rules.md: one folder per part · tests beside the code · no part imports api/
 └ 2  Apply a discount                       ├ ▸ S  the project's folders and files       a unit: the first one, alone
                                             ├ ◌ the cart                                 a unit, a draft
 ▣ Give the stock back …     a unit          ├ ◌ checkout          waits on the cart      a unit, a draft
                                             └ ◌ payments                                 a unit, a draft
```

| A project task | Rule | Why |
|---|---|---|
| is **the top task, above the units**. It needs no type (D46): a task above units is never taken, because there is nothing to take | the same rule at every depth ([`00`](00-one-rule.md) §4) | your rule: no new model |
| **holds the plan of the whole**: its `plan.md` says what the project is and what it is made of; it is kept up to date like any plan | "something that explains what the project is" |
| **holds how things are organised**: its `rules.md` (where code goes, how things are named, what may depend on what) is printed in the brief of every task under it | "how the subtasks should organise stuff when related". An agent on the checkout feature reads the same rules as the one on payments |
| **is never taken by an agent, and has no branch** | it is not work; it is what the work is for |
| **the tasks under it that have the mark `unit` are the units of work**: each is worked on one branch, in one worktree, by one agent at a time, and flags are raised between them. Usually they are its direct subtasks | everything this folder says about a *root* (D12, D13, flags, experiments, the merge) is said about these. With nothing marked, the top task is the unit, as before |
| its first subtask is usually *the project's folders and files* ([`02`](02-ghosts-and-new-code.md) §2), worked alone; the others wait for it | until the structure exists there is nothing for two agents to be apart on |
| its subtasks start as drafts and are turned into tasks one at a time, when each is about to be worked (§4.1) | a project is planned from the top, and not all at once |
| what belongs together across features is said by what each **reads**: a subtask of checkout reads what the cart will create (`from`), and the tree shows *checkout waits on the cart*, computed ([`03`](03-needs-flags-experiments.md) §1). Nobody types "checkout needs the cart". And by the rules | one parent each; no second kind of link; a need only on what is used |
| it shows the whole: every feature with its state and its progress, the drafts not started, what waits for you | the one place to look at a project |
| it is optional, and **it can happen again further down**: a feature that grew too big for one agent gives its mark to its parts and becomes, for them, what the project task is for the features | the fractal: the same rule, one level down. A bug fix needs no project above it |

This also settles the size problem (§6, row 11): a plan as big as this folder is a project task with its phases as features, each
on its own branch with its own agent.

## 5. The three cases

The same tree. What differs is which levels exist and what the leaves are.

| | **A new project** | **Changing what exists** | **Adding a feature** |
|---|---|---|---|
| the upper levels | many: what it is · what ships first · the parts it is made of · the phases | few: what changes and why · the order that keeps it running | few: what it does · the parts |
| questions and findings | many, at the top: the language, the storage, the formats that cannot change later | findings first: who uses this, how slow is it now | a few |
| leaves | `creates`, of **files** and folders. Everything is a ghost: the plan draws the program before it exists ([`02`](02-ghosts-and-new-code.md) §6) | `changes` and `removes` of **functions**, with ripples | `creates` for the new part, `adds` where it is wired in, a few `changes` |
| what matters most | the order (needs between ghosts), and not planning too far down | ripples, drift, steps that each pass | *both, at the merge*; `similar` (it exists already?) |
| two trees | the plan is by phase; the code is by folder. At the bottom they are nearly the same leaves, grouped two ways | the plan is by step; the code does not move | |
| steps | by file or by module | by behaviour kept green | by slice |
| git | maybe none yet: one checkout, until the first commit | everything | everything |

## 6. The challenges

Said plainly, with what each needs.

| # | Challenge | Why it is real | What helps |
|---|---|---|---|
| 1 | **two trees.** A plan is ordered by purpose and time; code is ordered by place. One leaf is in both | a planner (an agent above all) will make the plan a copy of the folders: "1 models, 2 views, 3 tests". That is a list of files, not a plan | the tree is never built from the folders. The skill: *branch by what the user can do after it*. Both views are always there: TASKS by purpose, STRUCTURE with ghosts by place |
| 2 | **planning too far down, too early.** The lower levels of a branch you will reach in a month are wrong by then | `docs/README`: "the plan is much bigger than the product" | §4.1: closed branches are normal and visible (`◌`). `plan --under` opens the one about to be worked. A count on the root: *3 drafts* is a healthy plan, not a late one |
| 3 | **approval at every level is many clicks** | level by level is right for a new project and tiresome for a bug | a setting, as everything: the row `expand` of the table. `you`: each opening waits for you. `agent`: an agent may open an approved branch down to leaves without asking, as long as it stays in the branch's scope; you see it and can undo |
| 4 | **an agent that plans top-down needs several turns**: write level 1, wait for you, open a branch, wait | a planner that waits is a session held open, or a cold start each time | the planner is started per branch (**Split it ▶** with the planning model, [`../agents/03`](../agents/03-agent-and-model.md) §1). The branch's own text and its parent's are its whole context, so a cold start is enough: the reason plans are written for a stranger |
| 5 | **leaves that are not code cannot be read from the code** | everything else in tasks is "read, never told" ([`../agents/05`](../agents/05-going-around.md) §3). A finding's "done" is words | they are yours to close (§4.2). A finding names where its answer must be written, so "done" has something to look at |
| 6 | **the prose drifts from the tree.** A document says one thing, the tasks under it do another | no program can check prose | keep long prose high in the tree, where it changes slowly; at the bottom a leaf is its why and nothing more. `parent-changed` (§4.5) for the store's own texts. For a repository document: its hash is kept like a node's, so a changed document marks the tasks that point at it |
| 7 | **the size of a leaf** differs by case: a file for new code, a function for a change | an agent will be uneven: one leaf per function in a new file of twelve | the skill's rule, and `plan`'s answer: *"12 leaves create functions in one new file: is that one leaf on the file?"* |
| 8 | **what crosses branches does not fit a tree**: the rules for every step, a setting that every part uses, a name used everywhere | one parent each (K1) | rules: `rules.md`, inherited. A shared piece: its own branch, and `needs` from the others. Nothing gets two parents |
| 9 | **the plan is not in the repository.** It is in `.git/vnoc/`; a clone does not carry it | a plan is worth keeping after the work | documents are in the repository already (§4.4); *Keep* puts the whys on the nodes; `export --docs` writes the rest. The ref, later, carries the live plan to another machine |
| 10 | **a plan is changed while it is worked** | yours are: this folder changed four times today | the top can change at any time; what is under it is marked, not thrown away (§4.5). What an agent holds is told at once ([`../agents/01`](../agents/01-reaching-the-agent.md) §2) |
| 11 | **a step and a root are both "one unit"**. One root is one branch and one agent at a time (D12) | a plan like this one would be one root with 37 steps: one agent at a time for all of it | a plan that big is a **project task** (§4.6): its phases are its features, each a unit of work with its own branch and agent, joined by `needs` where one waits for another |

## 7. One of your plans, as tasks

This folder, as it would be held. Not to be built: to see whether it fits.

```
 ▣ Tasks: a plan that knows which code it touches            doc: docs/29-tasks/README.md      rules.md: build/01 §2
 ├ ? A1  where do tasks live                                 question · answered: the shared .git folder (you, 2026-12-01)
 ├ ? A8  is a side effect a task of its own                  question · answered: a ripple
 ├ ? A9  the role adds, and both at the merge                question · open                    ← TK1 needs it
 ├ ▸ the model                                               doc: model/   (six documents)      approved
 ├ ▸ storage                                                 doc: storage/                      approved · needs A1
 ├ ▾ phase 0: checks                                         step TK0
 │   ├ ⌕ 1  the common folder                                finding · reads place rules · answer → storage/01 §2
 │   ├ ⌕ 4  as built, measured                               finding · answer → model/04 §4
 │   └ …
 ├ ▾ phase 1: files and commands                             approved, opened
 │   ├ ▾ TK1  the records and the fold                       step · commit "tasks TK1: …" · check cargo test -p vnoc tasks · needs A9
 │   │   ├ + crates/vnoc/src/tasks/task.rs                   file · task.toml ⇄ TaskFile
 │   │   ├ + crates/vnoc/src/tasks/log.rs                    file · the records
 │   │   ├ + crates/vnoc/src/tasks/plan.rs                   file · the fold
 │   │   └ ⊕ crates/vnoc/src/lib.rs                          adds · the module
 │   ├ ▸ TK2  the store                                      step · needs TK0.1, TK0.3
 │   └ ✋ TK11 the trial                                      by hand · stop 1
 ├ ◌ phase 3: the screens                                    a draft (on purpose: after TK20)   Split it ▶
 └ ◌ phase 5: the page, and beyond                           a draft
```

It fits, with the five additions and without anything else. Three things it shows:

- **`vnoc task show TK1 --prompt` would have been the prompt** I am about to write by hand for TK1.
- "TK1 needs A9" is in the tree, and TK1 is *waiting* until you answer. Today that sentence is at the end of a chat.
- The outline file, the decisions table and "where it stands" are all this tree, printed three ways.

## 8. What it changes in the build, and what to decide

You said yes to A10 and A11 on 2026-12-01, so these are in the build steps now ([`../build/03`](../build/03-phase-1-files-and-commands.md), under each step: *the whole plan*). The first three touch the shape of
`task.toml`, so they belong in TK1 or they cost a change of format later.

| Addition | Step | Cost |
|---|---|---|
| the state `draft` at any depth (it replaces `idea`); `proposed` on any branch; a draft is turned into a task in place, and `next` on a draft gives that job | TK1 (the fold), TK3 (never ready), TK6 (approve a branch) | small: it removes a rule more than it adds one |
| the type `no-code` (a question, a finding, a thing done by hand); `needs` on them; a unit's decisions | TK1 (the type), TK3 (needs), TK8 (answer, pass) | small: a question leaf is TK8's `ask` without a holder |
| `key`; `step`, `commit`; `doc` | TK1 (the fields), TK4 (`show --prompt`, `outline`), TK7 (`next` gives a step) | medium: `--prompt` is a second way to print a brief |
| `plan --under <id>`: split a draft; `--replace` with the difference node by node; the split against the draft's scope | TK5 | small: `plan` with another parent, and one comparison |
| `rules.md` printed in briefs | TK4 | small |
| the mark `unit`; a task above units is never taken; its `rules.md` and words reach every brief under it | TK1 (the mark), TK3 (`unit_of`), TK4 (the brief), TK7 (`next` never gives it) | small: one question, "what is the unit", asked in one place |
| `parent-changed`; a document's hash | TK16 (drift) | small: the same code as `seen` |
| the row `expand`, `out-of-scope` | TK12 | small |
| **Keep** as a note on the node | phase 3 (TK26, review) | medium: the attach flow, from a task |
| `export --docs`; `kind = "plan"` over roots | phase 5 | each its own small plan |

| # | Question | Your answer (2026-12-01) |
|---|---|---|
| **A10** | Should the tree hold a whole plan, or only code work? | **The whole plan, as a tree, with the task model and no new one: types of task, and a plan is a draft task** |
| **A11** | The step: a subtask whose leaves are taken, checked, committed and reviewed as one? | **Yes** |
| — | How much of it in the first build? | the first five rows of the table above |
| **A14** | Keep the plan and link tasks to it, or turn it into tasks? | **Turn it into tasks, and keep it up to date. No link.** And one project task on top for a new project |

Next: [`08-done-and-wrong.md`](08-done-and-wrong.md)
