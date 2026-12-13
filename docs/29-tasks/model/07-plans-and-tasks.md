# 29 · model 07. A top-down plan, held as tasks

```
plans and tasks
├── 1. the aim
├── 2. what a plan is made of            fourteen kinds of thing, and what holds each
├── 3. the shape                         a tree that grows from the top
├── 4. six things that make the tree hold a plan
│   ├── a draft: a branch that is not split yet     shaped into tasks in place, when work is near
│   ├── leaves that write no code         a question · a finding · a thing done by hand
│   ├── the step                          its leaves are taken together
│   ├── where the words live              the tree · plan.md · a document in the repository · a note on a node
│   ├── down and up                       a change at the top is pushed down · what is learned goes up
│   └── the top of the tree               a feature · or a project, above its units
├── 5. the three cases                    a new project · changing what exists · adding a feature
├── 6. the challenges
├── 7. a plan, as tasks                   this folder
└── 8. where it is built
```

## 1. The aim

A plan is top-down, like a dendrogram: the promise, then its branches, then theirs, down to steps. Task management must be able to
hold a plan like that, for a new project, for changing an existing one, and for adding a feature.

The task tree is a dendrogram already: one top, free depth, one parent each, and a parent is its children added up
([`00`](00-one-rule.md)). What a plan needs beyond "work on a code node" is in §4. None of it is a second model: a plan is tasks.

## 2. What a plan is made of

Read from `docs/26-tours/`, `docs/28-reliable-tests/` and this folder. Fourteen kinds of thing, and what holds each:

| In a plan | Example here | Held as |
|---|---|---|
| the promise, one sentence | `00-outline.md`, level 0 | the top task's title and `plan.md` |
| branches, level by level | A plan · B work · C watch | parents |
| a branch not worked out yet | "phases 3 to 5 are tables until phase 2 is used" | a **draft** (§4.1) |
| a design text | `storage/01-where-it-lives.md` | a document in the repository; the task points at it (§4.4) |
| a decision | D3: the shared folder | a question that was answered (§4.2) |
| a question for you | Q2, Q3 | a leaf that is a question (§4.2) |
| a check before building | TK0: eight checks, `[check]`, `[measure]` | a finding (§4.2) |
| research | `research/01-other-tools.md` | a finding |
| a build step | TK2: the store. Four files, tests, one commit message | a **step** with `commit` (§4.3) |
| the rules for every step | `build/01-order.md` §2 | `rules.md` on the task above them ([`09`](09-context-rules-skills.md) §4) |
| a trial, a pass by hand | TK11, TK28 | a thing done by hand (§4.2) |
| a stop point | "stop 1: a real agent plans and works a feature" | a parent: it closes when its children are finished |
| the outline | the tree at the top of every file, `00-outline.md` | the task tree itself, printed (`vnoc task outline`). Nobody types it |
| a step's stable name | TK17a, put between TK17 and TK18 so that nothing is renumbered | `key` (§4.3) |

## 3. The shape

| | |
|---|---|
| **a tree** | any depth, one parent. Parents touch nothing; they are their children added up |
| **it grows from the top** | the top first, agreed; then one branch opened, agreed; then the next. Most branches stay closed for a long time, on purpose |
| **a leaf is one of two things** | one write on one node, or something that writes no code |
| **the unit handed over** | the step: one prompt, and the branch green after it |
| **long words** | in the repository, where they are kept and read. The store is not in the repository |

## 4. Six things that make the tree hold a plan

### 4.1 A draft: a branch that is not split yet

**A plan is not a second thing beside tasks. A piece of a plan is a task in the state `draft`.** The plan is like a painting in
layers: the rough layer is there from the start, and it is shaped into the real tasks as the agent goes down into it.

| A draft | |
|---|---|
| is a task | the same folder, the same `task.toml`, the same log. No new model, no new file |
| has a title and words (`plan.md`), and no children and no write yet | it says what is wanted, not which nodes |
| may say which code it is about: `about` touches. That is its **scope** | "this is about `app/inventory.py`" |
| can be anywhere in the tree, at any depth | the top of a plan is a few drafts; so is every branch nobody has opened |
| is never *ready* for a worker. It shows **Split it ▶** | nobody can take words |

**A draft is turned into a task. It is not kept beside it.** The first thing is a rough sketch. When an agent is about to start,
it turns the sketch into tasks, by going through it and bringing it up to date. A first draft that may be wrong is not held
anywhere: a plan is changed whenever something changes, so it is never stale.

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
| **its words are brought up to date in the same act**: whoever turns it into tasks rewrites its `plan.md` so that it says what is meant now | no first draft is shown anywhere as "the plan" |
| what it said before is in its log, as every change is | history, if you ever want it. Never a second plan to keep true |
| **it happens when work is about to start**, not before: `next` on a branch that is still a draft gives the agent that job first: *"this is a draft: read the code, turn it into tasks (`vnoc task plan --under <id>`), bring its words up to date"*. The brief has what others expect from it (`EXPECTED`, [`03`](03-needs-flags-experiments.md) §1) and what was learned beside it | the lower levels of a branch you will reach in a month are wrong by then |
| **a draft may be split one piece deep**: the one leaf others are waiting to read, and a draft for the rest | a feature that needs `User` from a draft gets `+ User` split out, and nothing more ([`03`](03-needs-flags-experiments.md) §1) |
| the result is *proposed* on that branch, and you approve it or send it back. Whether an agent may go on without your yes is the family `expand` of the settings. **A split you write yourself** is approved as written, unless `your-plan` is `"you"` ([`01`](01-task-and-touch.md) §2) | a unit can be approved at level 1 while level 3 does not exist |
| `plan --file` with a whole tree still works | a small change does not need three rounds |
| **a plan that turns out wrong is changed, at the level where it is wrong**: its words are edited, and what hangs under it is done again for the part nobody has started (`plan --under <id> --replace`) | |
| **a leaf that is too big goes back to being a draft**: handed back as *too big*, it is split before anyone takes it again ([`08`](08-done-and-wrong.md) §7) | the same layering, used once more: split further only where the work showed it is needed |
| **its write and its ripple become its scope.** The leaf's write, and each node of its ripple, become `about` touches of the draft, each with `was`: the role it had, and its tie. The ripple task is dropped with the line *its leaf became a draft*; its flags go with it, and come back when the split writes those nodes again | a draft has no write, and a ripple hangs on a leaf ([`00`](00-one-rule.md) §8, S2, S3). Nothing new is stored: it is the scope a draft already has |
| **the split must answer each of them**: the brief of the job lists them under EXPECTED, *was your write*, *was in your ripple*. Each is written by a task of the split, or answered `not-given`, with a why. A split that leaves one unanswered is refused, each one named | what the leaf was for must not be lost by splitting it. It is the rule for a node others read from a draft ([`03`](03-needs-flags-experiments.md) §1), used for the leaf's own nodes |

After a big change a plan can be hard to recognise, or to check. Two things, both computed:

| Check | How | Says |
|---|---|---|
| **what changed** | a leaf writes one node, so the tasks before and after a change can be compared **node by node** | the answer of `--replace`, and the proposal you see: `= ✎ checkout_order · the why changed` · `+ ✎ cancel_checkout` · `− ✎ retry_charge (was 2.2, not started)` · `2.1 done: kept` |
| **what was already built** | subtasks that are doing, in review or done are never removed by a change; they are kept and marked *from before the change* | a big change cannot throw away work, and cannot hide it |

A draft may also say which code it is about (`about`: its scope). Then a third thing is told for free: a part of that code that
none of its subtasks writes, and a subtask that writes outside it (`out-of-scope`). A split covers its draft.

### 4.2 Leaves that write no code

A leaf that writes no code has **one type, `no-code`**: it is closed by words, not read from the code. It comes in three looks,
told apart by two fields:

| Field | Then it is | Shown |
|---|---|---|
| `options = ["…", "…"]` | a **question**: something to decide | `?` |
| `closes = "agent"` | a **finding**: an agent writes the answer, and you pass it | `⌕` |
| neither | **by hand**: you close it, with a line | `✋` |

All three are closed with the one verb, `vnoc task answer <id> <option>` or `--text "…"` ([`00`](00-one-rule.md) §6).

| Look | Is | Done when | Who closes it | Example |
|---|---|---|---|---|
| *(a leaf that writes)* | one write on one node | the code is there | read from the code; you pass it | `✎ checkout_order` |
| **question** | something to decide, with options and a pick | answered | **you** | Q2: the plan file, TOML or JSON |
| **finding** | something to find out before building: a check, a measure, a piece of research. It has `reads`, and it may write a scratch file | its answer is written: a few lines in its log, or a document | an agent writes the answer; **you** pass it | TK0 check 4: how long does as built take for 20 files? |
| **by hand** | something a person does: a trial, a pass by hand, a release | you say so, with a line | **you** | TK28: a day of real work on it |

| Rule | Why |
|---|---|
| they write no node, so they make no ghost and raise no flag | they are in the plan, not in the code |
| **anything can need them.** `needs` on a question: the leaves under "storage" wait until the question of where tasks live is answered | otherwise that wait is in your head, or in a line of a README |
| an answered question is **a decision**, kept with who and when and why. The decisions of a unit are its answered questions, listed: nobody keeps that table by hand | |
| a finding's answer is put where it was asked: the task that needs it shows it in its brief | |
| writing a document **is** work on a node: `+ docs/29-tasks/README.md`, kind `file` | a file is a node |
| these are the only leaves whose *done* is said and not read | they are yours to close, for that reason |

### 4.3 The step

**A step is a subtask (a task that has children) with one mark on it, `step = true`, that says: the leaves under me are taken
together.** Nothing else about it changes: it has a title, a plan, children. Any task whose children are all leaves can be a
step. Usually it is the lowest level of the plan that still has a name of its own: TK1, TK2.

One check, one review and a commit are not the step's own: they are what closing gives any task ([`00`](00-one-rule.md) §3), and a
commit only where `commit` is.

| | A subtask | The same subtask, as a step |
|---|---|---|
| the agent takes | one leaf: `next` → 2.1 | the subtask: `next` → 2, with 2.1, 2.2, 2.3 in one brief |
| it works | 2.1, `finish` · `next` → 2.2, `finish` · `next` → 2.3, `finish` | 2.1, 2.2, 2.3 in order, a note after each · **one `finish`** |
| the check runs | each leaf's own, three times; the subtask's when it closes | the subtask's, **once**, when it closes |
| commits | where a task has `commit` | the same: where a task has `commit`. A step usually has one |
| you review | under `review = "leaf"`: three leaves. Else with the unit | under `review = "step"`: **the subtask, once**. As built still shows each leaf's node by itself |
| the code between 2.1 and 2.2 | must pass 2.1's check | may be broken: nobody looks until the end |
| right when | each leaf stands by itself: three separate changes | the leaves only make sense together: a new module in four files; a build step |

| So | |
|---|---|
| **a leaf** | the smallest thing that touches **one node**. What flags, drift and as built are about |
| **a step** | the smallest thing that is **handed over** as one. What a session of an agent is about |
| **a unit** | one feature, on one branch |

A leaf's side effects are its ripple; a step's leaves are different pieces of the same job. They do not replace each other.

| When to mark a subtask as a step | `plan` says so when |
|---|---|
| its leaves have no check of their own, and it has one | *"3 leaves with no check under a subtask with one: is this a step?"* |
| its leaves create the files of one new module | |
| you would never review one of its leaves without the others | |

| A step | Rule | Why |
|---|---|---|
| is taken whole | `next` gives the step, not one leaf: one brief with all its leaves in order | it is one piece of work for one session |
| is usually a commit point | when it has `commit = "tasks TK2: the store…"`: one commit when the step closes, told to the agent at `finish`. It is the mark that decides, not the step ([`00`](00-one-rule.md) §4) | "each step is one commit and leaves the branch green" is a habit, not a rule of the model |
| **its brief is the prompt** | `vnoc task show <step> --prompt` prints what you paste into a coding session: the files to read (the leaves' `reads`), what to build (each leaf, its node and its why), the tests, the check, the commit message, and the rules | it is the prompt written by hand for every step of docs 17, 20, 21, 26 and 28 |
| has a stable name | `key = "TK17a"`, shown in place of the number; unique in its unit; yours to choose | a number computed from the place moves when a task is put in |

Inside a step, a leaf is still one write on one node, with its ripple. For **new code** a leaf is usually a file
(`+ tasks/store.rs`, kind `file`): a file of twelve new functions is one piece of work, and twelve leaves would be noise. For
**a change to code that exists** a leaf is a function. The planner picks the size; the skill says this.

### 4.4 Where the words live

A plan's words have four homes. Each is for one thing.

| Home | Is | For | Lives |
|---|---|---|---|
| **the tree** | titles, whys, keys, order | the structure. **The outline is this, printed:** `vnoc task outline` gives the tree at the top of every file, at any depth, with states | the store |
| **`plan.md`** of a task | short working text | what whoever takes it must know and the code does not say | the store. It ends with the task |
| **a document in the repository** | a long design text | what should be kept, read by people, and reviewed in a pull request | the repository. The task **points** at it, with a why, as a read does: a `[[doc]]` with `path = "docs/29-tasks/storage/01-where-it-lives.md"` and `why = "where the store is, and why there"`; the panel opens it; the brief names it |
| **a note on a node** (V-NOC's own docs, `.vnoc/nodes/…`, with the tags `plan`, `decision`, `done` that `tags.toml` describes) | the why of a piece of code | what stays true after the task is forgotten | the repository, on the node |

| Rule | Why |
|---|---|
| **the tree is the truth for structure and state; a document is the truth for prose.** Neither is copied into the other | two copies of an outline disagree by the second week |
| **a task may point at several documents, and at a page outside the repository** (`url` in place of `path`): the pages of a service it integrates, an example to follow. Each has a why, and may have a `name` | what an agent must read that is neither code nor a rule has one home. A pointer with a why costs one line; a text costs every session |
| **a task may have a home folder in the repository**: `home = "docs/29-tasks/"`. Its documents are files there (a `path` is read from it): the plan's own texts, its research, its pages. An `.html` file is a document like any other, opened as V-NOC opens an HTML page | it is a plan as you keep one: a folder, shared by git with the code. A plan is a task with a folder; there is no second kind of thing |
| **a task under it points at the documents it needs, by name**: `docs = ["storage", "locks-research"]`, of any task above it. Its brief names those, its own, and every document above it that is marked `always = true`; a task that names none sees its own and those marked `always`. The top shows all of them | a sub-task is shown what it needs and no more. A document every task must read (how the work is organised) is marked once |
| nothing is copied into a sub-task: its `task.toml` holds the names | one text, one place |
| `plan`'s answer lists the documents of a task that nothing under it points at, and the leaves that point at none | a document nobody reads, and a leaf that reads nothing, are both worth one look |
| **`export` writes the tree into the home folder** as one file, `plan.toml`, when you ask; `import` reads it on another clone. The store stays the truth for the tree and its states; the file is what was true when it was written | the whole plan travels by git: its documents as they are, its tree as a file. Claims and logs do not travel until the ref does ([`../storage/01`](../storage/01-where-it-lives.md) §5) |
| nothing reads a document to make tasks | free text cannot be parsed into touches honestly. An agent reads the document and writes a plan file |
| **Keep**, when a leaf lands: its plan and its why are saved as a note on its node, tagged `decision`, by the attach flow, as your act | the reason a function is the way it is stays on the function |
| later: `vnoc task export --docs <folder>` writes a unit as a folder like this one: a README, the outline, one file per branch | the plan of a finished feature, kept in the repository, generated and not typed. Phase 5 |

### 4.5 Down and up

A plan moves under a task from two sides: someone changes the words above it, and someone learns something beside it. Both are the
task being **based on** something that moved ([`00`](00-one-rule.md) §5).

**Down: a change at the top is pushed down.** A change is made at the highest level it belongs to; what hangs on no branch is cut.

| Rule | Why |
|---|---|
| a task keeps a hash of **its parent's plan** as it was when the task was written. When the parent's `plan.md`, title or scope changes, its children are marked `~ the parent changed`: the name `parent-changed` | as `seen` does for the code under a task |
| **who sees the mark, and when:** a task nobody holds: in its brief when it is taken, under CHANGED SINCE PLANNED. A leaf in hand: one line in its holder's inbox at the next command, with what changed; it stops nothing, and `finish` says it again while it is not answered ([`../agents/01`](../agents/01-reaching-the-agent.md) §2) | quiet means nobody is interrupted, not that the holder finishes on the old words without having seen the new ones |
| the answers are a drift's: *still right* · *planned again* (the branch is opened again with `plan --under --replace`, for what nobody started) · ask | |
| a branch with no children and nothing started under it can be cut in one act: `drop` | |

**Passed down by one reader: built after stop 2 (TK20).** The rows above are the whole of the first build: a change above a task
is the quiet mark, and nothing waits. What follows is the design for more agents at work under one change.

| Rule | Why |
|---|---|
| **a change is passed down by one reader, not read by everyone.** When the words or the rules of a task change and open tasks are under it, one job appears on that task: **pass it down**. It is done by the task's **lead** (below), or by you when it has none | six agents that each read the same paragraph reach six conclusions, and nobody checks that they fit. Which tasks a paragraph is about cannot be read from it by a program: someone must read it once, for all |
| **the answer of that job is one proposal**: for each open task under it, *still right*, with a why, or a change to that task's plan (a touch, a why, a new task, a drop). It is all written or none of it, and approved as one (the family `plan-change`) | one yes for the whole consequence of a change. The difference is shown node by node (§4.1) |
| **it goes down one level of leads at a time.** A task under it that has a lead of its own gets one line of the proposal, and that lead passes it down inside its own part | a big task is planned by its own planner; the top's lead does not rewrite leaves it never read |
| **only the tasks whose plan really changed are told**, each with the difference of its own leaf: the message a changed plan always gives ([`../agents/01`](../agents/01-reaching-the-agent.md) §2). The others lose their mark and hear nothing | one reader, then two precise messages |
| **while it is not passed down, the tasks under it are held at a break**: work in hand goes on · `finish` waits · `next` gives no new leaf under the changed task. Each says why: *"the plan of Miniblog changed and is being passed down"* (`[tasks] on-change = "hold"`, the default; `"go-on"` holds nothing) | an agent is not stopped in the middle of a step, and nothing is closed, committed or started on the old words |
| **an agent whose plan was changed may object, once**, with a why (`vnoc task object "<why>"`). It is a question like any other: it starts at the lead above that task and goes up the ladder below (the name `objected`) | agree, or say why not, and someone decides. Agents that answer each other back cost much and seldom end |

**Up: what is learned goes up** (built after the core: [`../build/05`](../build/05-phases-3-to-5.md), *What is not scheduled*, where its sharing across units is designed). When a task returns, its result is put back beside the parent's plan, and what is left of that
plan is looked at again ([`../research/02`](../research/02-methods.md)).

| Rule | Why |
|---|---|
| **when a task closes, what its finish notes call `unexpected` or `left out` is added up onto its parent** | a parent is its children added up; so are their notes. Nothing new is stored: it is read from the finish records under it |
| **the next task beside it is told**: its brief has `LEARNED  2.1: the store has no delete; codes are only ever disabled` | 2.2 was planned before 2.1 found that out |
| **the drafts beside it get the quiet mark `learned`**, and whoever splits one reads those lines first | the layer under a draft is painted with what the layer beside it showed |
| a finished task beside it is not reopened by it: its own check, run again, says whether it broke ([`08`](08-done-and-wrong.md) §4) | words do not undo work; a failing check does |
| it stops at the unit: what one unit learned reaches another only as a note you or an agent leaves (`vnoc task note --on <id>`) | two branches do not share a plan |
| **a change that a task needs above itself is asked for, not made**: `vnoc task ask "comments need an author: who makes User?" --option … --pick 1 --why "…"` (the name `asked-up`). In the first build it goes to you. The answer is a change at the level that owns it, and it is passed down as every change is | an agent owns its unit and nothing above it. So a change only ever travels down; what travels up is a question, or what was learned |
| nothing is started again because of it. A task that is affected gets a change to its plan; a finished leaf is opened for a new round only when its own node must change ([`08`](08-done-and-wrong.md) §4) | work is kept wherever the change does not reach it |

**The lead and the ladder are built after stop 2 (TK20).** In the first build the lead of every task is you: `ask` goes to you,
`[lead]` is kept in the file, and the answer `lead` is read as `you`.

**The lead.** A task may name an agent that speaks for it and for everything under it: `[lead]`, with `agent` and `model`, as
`[run]` names a worker ([`../agents/03`](../agents/03-agent-and-model.md) §1).

| A lead | |
|---|---|
| has three jobs | passes a change down · answers what the settings give to `lead` ([`05`](05-situations-and-settings.md) §1) · settles an objection, and a question asked up |
| holds no leaf, no branch and no claim | it plans and decides; it writes no code. Its jobs are listed by `vnoc task lead <id>` |
| is the nearest one above a task | set on the top, on a unit, on any task. Nearest wins ([`00`](00-one-rule.md) §7) |
| **there is always one above.** A task's lead is the nearest agent named above it; not every level names one. Above every top task is the project, and its lead is `[tasks.lead]` in the settings. Where nobody is named, it is you | a question always has somewhere to go, and the ladder always ends. Several top tasks need no task above them to hold them together: the project's lead is that, and it is who a question between two of them reaches. A small plan names nobody and works as it did |
| is never trusted more than an agent is: what it decided is on the list of things decided without you, and can be opened again | |

**The ladder.** A question goes up one lead at a time, until one decides. What comes down depends on the decision.

```
 q41  comments need an author: who makes User?                 asked by C on 2.1
      ↑ lead of add comment   passed up: "a new model is outside this unit"
      ↑ lead of Miniblog      decided:   a new unit `users`

 a change:   Miniblog gets the unit ─▶ add comment's plan changes ─▶ 2.1 reads User        step by step, to whoever it concerns
 a no:       lead of Miniblog ─▶ lead of add comment ─▶ C                                  only down the path it came up
```

| Rule | Why |
|---|---|
| **the asker never picks a lead.** `ask` goes to the nearest lead above the leaf | a leaf does not know whether its question is about its unit or about the project |
| **a question about one node starts at the lowest task that has every task touching that node under it**: a rename ([`02`](02-ghosts-and-new-code.md) §1) | a rename inside one unit does not leave it; one that another unit reads is decided above both |
| **a lead decides, or passes it up with a line of why**. It is never sent to several leads at once | decided at the lowest level that can, and by one reader at a time: a lead lower down may settle it, or stop it, before anyone above has spent anything on it |
| **a question is one thread**, kept with the question: each lead that passes it adds a line, and the next reads all of it | nothing a lead added is lost. Where the question is now is the thread's last line: no route is stored anywhere else |
| **a decision that changes the plan comes down step by step.** The lead that decides changes the plan at its own level. At the next level, whoever it concerns is told, or their plan is changed; then their children; and so on down (*pass it down*, above). It reaches every task it concerns, not only the path the question came up | a change concerns whoever it touches, not only who asked |
| a lead that agrees does not answer and then change: the change of plan is the answer, and the thread is named in it | one act |
| **a decision that changes nothing (a no) goes down only along the path the question came up**: each lead that passed it up, then the asker. Nobody else is told | nobody else was concerned |
| **an objection may come from any task the change reaches.** It is a question like any other: it starts at the lead above that task, and goes up from there | nobody can say beforehand where a change will be found wrong |
| you may decide any question at any step, and that ends its way up | the ladder is for your time, not against your say |

### 4.6 The top of the tree: a feature, or a project

A new project needs one task on top that says what the project is, and how the tasks under it organise what belongs together.
For an existing project the feature is the top.

| | The top task | Under it |
|---|---|---|
| **an existing project** | **the feature** (or the bug, or the refactor): a unit | its subtasks, steps, leaves |
| **a new project** | **one project task**: what the project is, what it is made of, how it is organised. It is above the units | its **features**, each a unit |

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
| is **the top task, above the units**. It needs no type: a task above units is never taken, because there is nothing to take | the same rule at every depth ([`00`](00-one-rule.md) §4) | no new model |
| **holds the plan of the whole**: its `plan.md` says what the project is and what it is made of; it is kept up to date like any plan | something must say what the project is |
| **holds how things are organised**: its `rules.md` (where code goes, how things are named, what may depend on what) is printed in the brief of every task under it | an agent on the checkout feature reads the same rules as the one on payments |
| **the tasks under it that have the mark `unit` are the units of work**: each is worked on one branch, in one worktree, by one agent at a time, and flags are raised between them. Usually they are its direct subtasks | with nothing marked, the top task is the unit |
| its first subtask is usually *the project's folders and files* ([`02`](02-ghosts-and-new-code.md) §2), worked alone; the others wait for it | until the structure exists there is nothing for two agents to be apart on |
| its subtasks start as drafts and are turned into tasks one at a time, when each is about to be worked (§4.1) | a project is planned from the top, and not all at once |
| what belongs together across features is said by what each **reads**: a subtask of checkout reads what the cart will create (`from`), and the tree shows *checkout waits on the cart*, computed ([`03`](03-needs-flags-experiments.md) §1). Nobody types "checkout needs the cart". And by the rules | one parent each; no second kind of link; a need only on what is used |
| it shows the whole: every feature with its state and its progress, the drafts not started, what waits for you | the one place to look at a project |
| it is optional, and **it can happen again further down**: a feature that grew too big for one agent gives its mark to its parts and becomes, for them, what the project task is for the features | the same rule, one level down. A bug fix needs no project above it |

## 5. The three cases

The same tree. What differs is which levels exist and what the leaves are.

| | **A new project** | **Changing what exists** | **Adding a feature** |
|---|---|---|---|
| the upper levels | many: what it is · what ships first · the parts it is made of · the phases | few: what changes and why · the order that keeps it running | few: what it does · the parts |
| questions and findings | many, at the top: the language, the storage, the formats that cannot change later | findings first: who uses this, how slow is it now | a few |
| leaves | `creates`, of **files** and folders. Everything is a ghost: the plan draws the program before it exists ([`02`](02-ghosts-and-new-code.md) §6) | `changes` and `removes` of **functions**, with ripples | `creates` for the new part, `adds` where it is wired in, a few `changes` |
| what matters most | the order (needs between ghosts), not planning too far down, and names that move ([`02`](02-ghosts-and-new-code.md) §1) | ripples, drift, steps that each pass | *both, at the merge*; `similar` (it exists already?) |
| two trees | the plan is by phase; the code is by folder. At the bottom they are nearly the same leaves, grouped two ways | the plan is by step; the code does not move | |
| steps | by file or by module | by behaviour kept green | by slice |
| git | maybe none yet: one checkout, until the first commit | everything | everything |

## 6. The challenges

Said plainly, with what each needs.

| # | Challenge | Why it is real | What helps |
|---|---|---|---|
| 1 | **two trees.** A plan is ordered by purpose and time; code is ordered by place. One leaf is in both | a planner (an agent above all) will make the plan a copy of the folders: "1 models, 2 views, 3 tests". That is a list of files, not a plan | the tree is never built from the folders. The skill: *branch by what the user can do after it*. Both views are always there: TASKS by purpose, STRUCTURE with ghosts by place |
| 2 | **planning too far down, too early.** The lower levels of a branch you will reach in a month are wrong by then | the plan becomes much bigger than the product | §4.1: closed branches are normal and visible (`◌`). `plan --under` opens the one about to be worked. A count on the unit: *3 drafts* is a healthy plan, not a late one |
| 3 | **approval at every level is many clicks** | level by level is right for a new project and tiresome for a bug | a setting: the family `expand`. `you`: each opening waits for you. `agent`: an agent may open an approved branch down to leaves without asking, as long as it stays in the branch's scope; you see it and can undo |
| 4 | **an agent that plans top-down needs several turns**: write level 1, wait for you, open a branch, wait | a planner that waits is a session held open, or a cold start each time | the planner is started per branch (**Split it ▶** with the planning model, [`../agents/03`](../agents/03-agent-and-model.md) §1). The branch's own text, its parent's, and what was learned beside it are its whole context, so a cold start is enough |
| 5 | **leaves that are not code cannot be read from the code** | everything else in tasks is "read, never told" ([`../agents/05`](../agents/05-going-around.md) §3). A finding's "done" is words | they are yours to close (§4.2). A finding names where its answer must be written, so "done" has something to look at |
| 6 | **the prose drifts from the tree.** A document says one thing, the tasks under it do another | no program can check prose | keep long prose high in the tree, where it changes slowly; at the bottom a leaf is its why and nothing more. `parent-changed` (§4.5) for the store's own texts. For a repository document: its hash is kept like a node's, so a changed document marks the tasks that point at it |
| 7 | **the size of a leaf** differs by case: a file for new code, a function for a change | an agent will be uneven: one leaf per function in a new file of twelve | the skill's rule, and `plan`'s answer: *"12 leaves create functions in one new file: is that one leaf on the file?"* |
| 8 | **what crosses branches does not fit a tree**: the rules for every step, a setting that every part uses, a name used everywhere | one parent each | rules: `rules.md`, added up down the plan. A shared piece: its own unit, and reads of it from the others. Nothing gets two parents |
| 9 | **the plan is not in the repository.** It is in `.git/vnoc/`; a clone does not carry it | a plan is worth keeping after the work | documents are in the repository already (§4.4); *Keep* puts the whys on the nodes; `export --docs` writes the rest. The ref, later, carries the live plan to another machine |
| 10 | **a plan is changed while it is worked** | a real plan changes several times a day | the top can change at any time; what is under it is marked, not thrown away (§4.5). What an agent holds is told at once ([`../agents/01`](../agents/01-reaching-the-agent.md) §2) |
| 11 | **a plan as big as this folder** would be one unit with 37 steps: one agent at a time for all of it | | a plan that big has a **project task** on top (§4.6): its phases are its units, each with its own branch and agent, joined by what they read of each other |

## 7. A plan, as tasks

This folder, as it would be held. Not to be built: to see whether it fits.

```
 ▣ Tasks: a plan that knows which code it touches            doc: docs/29-tasks/README.md      rules.md: build/01 §2
 ├ ? Q2  the plan file: TOML or JSON                         question · open                    ← TK5 needs it
 ├ ▸ the model                                               doc: model/   (ten documents)      approved
 ├ ▸ storage                                                 doc: storage/                      approved
 ├ ▾ phase 0: checks                                         unit · step TK0
 │   ├ ⌕ 1  the common folder                                finding · reads place rules · answer → storage/01 §2
 │   ├ ⌕ 4  as built, measured                               finding · answer → model/04 §4
 │   └ …
 ├ ▾ phase 1: files and commands                             unit · approved, opened
 │   ├ ▾ TK1  the records and the fold                       step · commit "tasks TK1: …" · check cargo test -p vnoc tasks
 │   │   ├ + crates/vnoc/src/tasks/task.rs                   file · task.toml ⇄ TaskFile
 │   │   ├ + crates/vnoc/src/tasks/log.rs                    file · the records
 │   │   ├ + crates/vnoc/src/tasks/plan.rs                   file · the fold
 │   │   └ ⊕ crates/vnoc/src/lib.rs                          adds · the module
 │   ├ ▸ TK2  the store                                      step · needs TK0.1, TK0.3
 │   └ ✋ TK11 the trial                                      by hand · stop 1
 ├ ◌ phase 3: the screens                                    a draft (on purpose: after TK20)   Split it ▶
 └ ◌ phase 5: the page, and beyond                           a draft
```

Three things it shows:

- **`vnoc task show TK1 --prompt` is the prompt** that is otherwise written by hand for TK1.
- "TK5 needs Q2" is in the tree, and TK5 is *waiting* until you answer. Otherwise that sentence is at the end of a chat.
- The outline file, the decisions table and "where it stands" are all this tree, printed three ways.

## 8. Where it is built

The first three rows touch the shape of `task.toml`, so they belong in TK1.

| What | Step | Cost |
|---|---|---|
| the state `draft` at any depth; `proposed` on any branch; a draft is turned into a task in place, and `next` on a draft gives that job | TK1 (the fold), TK3 (never ready), TK6 (approve a branch) | small |
| the type `no-code` (a question, a finding, a thing done by hand); `needs` on them; a unit's decisions | TK1 (the type), TK3 (needs), TK8 (answer, pass) | small: a question leaf is TK8's `ask` without a holder |
| the marks `step`, `unit`, `commit`; `key`; `doc` | TK1 (the fields), TK3 (`unit_of`), TK4 (`show --prompt`, `outline`), TK7 (`next` gives a step, and never a task above units) | medium: `--prompt` is a second way to print a brief |
| `plan --under <id>`: split a draft; `--replace` with the difference node by node; the split against the draft's scope | TK5 | small: `plan` with another parent, and one comparison |
| `rules.md` printed in briefs; what was learned beside a task (§4.5) | TK4 | small |
| a leaf handed back as too big becomes a draft | TK8 | small |
| `parent-changed`, `learned`; a document's hash | TK16 (drift) | small: the same code as `seen` |
| the families `expand` and `plan-change` (`out-of-scope`) | TK12 | small |
| **Keep** as a note on the node | phase 3 (TK26, review) | medium: the attach flow, from a task |
| `export --docs` | phase 5 | its own small plan |

Next: [`08-done-and-wrong.md`](08-done-and-wrong.md)
