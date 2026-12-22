# 29 · model 07. A top-down plan, held as tasks

```
plans and tasks
├── 1. the aim
├── 2. what a plan is made of            fourteen kinds of thing, and what holds each
├── 3. the shape                         a tree that grows from the top
├── 4. six things that make the tree hold a plan
│   ├── a draft: a branch that is not split yet     shaped into tasks in place, when work is near
│   ├── leaves that write no code         a question · research · a thing done by hand
│   ├── taking a parent                   all of it, in one sitting · its brief is the prompt
│   ├── where the words live              the tree · a task's documents · the repository · a note on a node
│   ├── a change above a task             a quiet mark
│   └── the top of the tree               a feature · or a project
├── 5. the three cases                    a new project · changing what exists · adding a feature
├── 6. the challenges
├── 7. a plan, as tasks                   this folder
└── 8. where it is built
```

## 1. The aim

A plan is top-down, like a dendrogram: the promise, then its branches, then theirs, down to single writes. At every level a node is a title and one line, and has two to five
children ([`00`](00-one-rule.md) §2). Task management must be able to
hold a plan like that, for a new project, for changing an existing one, and for adding a feature.

The task tree is a dendrogram already: one top, free depth, one parent each, and a parent is its children added up
([`00`](00-one-rule.md)). What a plan needs beyond "work on a code node" is in §4. None of it is a second model: a plan is tasks.

## 2. What a plan is made of

Read from `docs/26-tours/`, `docs/28-reliable-tests/` and this folder. Fourteen kinds of thing, and what holds each:

| In a plan | Example here | Held as |
|---|---|---|
| the promise, one sentence | `00-outline.md`, level 0 | the top task's title and description |
| branches, level by level | A plan · B work · C watch | parents |
| a branch not worked out yet | "phases 3 to 5 are tables until phase 2 is used" | a **draft** (§4.1) |
| a design text | `storage/01-where-it-lives.md` | a document in the repository; the task points at it (§4.4) |
| a decision | D3: the shared folder | a question that was answered (§4.2) |
| a question for you | Q2, Q3 | a leaf that is a question (§4.2) |
| a check before building | TK0: eight checks, `[check]`, `[measure]` | research (§4.2) |
| research | `research/01-other-tools.md` | research |
| a build step | TK2: the store. Four files, tests, one commit message | a parent with a check and `commit`, held by one session (§4.3) |
| the rules for every step | `build/01-order.md` §2 | a document marked `always` on the task above them (§4.4) |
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
| **what is handed over** | any task: a leaf, or a parent held by one session, and the branch green after it |
| **long words** | in the repository, where they are kept and read. The store is not in the repository |

## 4. Six things that make the tree hold a plan

### 4.1 A draft: a branch that is not split yet

**A plan is not a second thing beside tasks. A piece of a plan is a task in the state `draft`.** The plan is like a painting in
layers: the rough layer is there from the start, and it is shaped into the real tasks as the agent goes down into it.

| A draft | |
|---|---|
| is a task | the same folder, the same `task.toml`, the same log. No new model, no new file |
| has a title, a description, maybe documents, and no children, no write and no `no-code` yet | it says what is wanted, not which nodes |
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
| **its words are brought up to date in the same act**: whoever turns it into tasks rewrites its description and its documents so that they say what is meant now | no first draft is shown anywhere as "the plan" |
| what it said before is in its log, as every change is | history, if you ever want it. Never a second plan to keep true |
| **it happens when work is about to start**, not before: `next` on a branch that is still a draft gives the agent that job first: *"this is a draft: read the code, turn it into tasks (`vnoc task plan --under <id>`), bring its words up to date"*. The brief has what others expect from it (`EXPECTED`, [`03`](03-needs-flags-experiments.md) §1) and what was learned beside it | the lower levels of a branch you will reach in a month are wrong by then |
| **a draft may be split one piece deep**: the one leaf others are waiting to read, and a draft for the rest | a feature that needs `User` from a draft gets `+ User` split out, and nothing more ([`03`](03-needs-flags-experiments.md) §1) |
| the result is *proposed* on that branch, and you approve it or send it back. Whether an agent may go on without your yes is the family `expand` of the settings. **A split you write yourself** is approved as written, unless `your-plan` is `"you"` ([`01`](01-task-and-touch.md) §2) | a feature can be approved at level 1 while level 3 does not exist |
| `plan --file` with a whole tree still works | a small change does not need three rounds |
| **a plan that turns out wrong is changed, at the level where it is wrong**: its words are edited, and what hangs under it is done again for the part nobody has started (`plan --under <id> --replace`) | |
| **a leaf that is too big goes back to being a draft**: handed back as *too big*, it is split before anyone takes it again ([`08`](08-done-and-wrong.md) §7) | the same layering, used once more: split further only where the work showed it is needed |
| **its write becomes its scope**: an `about` touch on the node it was to write. Nothing else is kept | a draft has no write ([`00`](00-one-rule.md) §8, S2). It is the scope a draft already has |

After a big change a plan can be hard to recognise, or to check. Two things, both computed:

| Check | How | Says |
|---|---|---|
| **what changed** | a leaf writes one node, so the tasks before and after a change can be compared **node by node** | the answer of `--replace`, and the proposal you see: `= ✎ checkout_order · the why changed` · `+ ✎ cancel_checkout` · `− ✎ retry_charge (was 2.2, not started)` · `2.1 done: kept` |
| **what was already built** | subtasks that are doing, in review or done are never removed by a change; they are kept and marked *from before the change* | a big change cannot throw away work, and cannot hide it |

A draft may also say which code it is about (`about`: its scope). Then a third thing is told for free: a part of that code that
none of its subtasks writes, and a subtask that writes outside it (`out-of-scope`). A split covers its draft.

### 4.2 Leaves that write no code

**A task with `no-code = true` writes no code, and is done when whoever it is assigned to says so, with a line** (`vnoc task
answer <id> <option>` or `--text "…"`, [`00`](00-one-rule.md) §6). One that is not a question is also finished by whoever
started it, and by you: the answer says whom it is assigned to. Two lines say what it is; neither is a type:

| Lines | Then it is | Example |
|---|---|---|
| `no-code = true` | **something done, not coded**: a trial, a pass by hand, a release; or something to find out before building, with `reads` and maybe a scratch file | TK28: a day of real work on it · TK0 check 4: how long does as built take for 20 files? |
| `no-code = true`, `options = ["…", "…"]` | **a question**: something to decide, with a pick | Q2: the plan file, TOML or JSON |

Who does it is `assigned` ([`00`](00-one-rule.md) §2): `assigned = "you"` puts it in *Your turn*; an agent's name, or nobody,
leaves it to an agent. To look at the answer before it counts, `review = true`, as anywhere. A leaf with no write and no
`no-code` is a draft (§4.1). The kinds bring the lines ([`00`](00-one-rule.md) §7): `research` (`no-code`), `by-hand`
(`no-code`, assigned you), `question` (`no-code`, assigned you), each with its icon.

| Rule | Why |
|---|---|
| they write no node, so they make no ghost and raise no flag | they are in the plan, not in the code |
| **anything can need them.** `needs` on a question: the leaves under "storage" wait until the question of where tasks live is answered | otherwise that wait is in your head, or in a line of a README |
| an answered question is **a decision**, kept with who and when and why. The decisions under a task are its answered questions, listed: nobody keeps that table by hand | |
| a piece of research has its answer put where it was asked: the task that needs it shows it in its brief | |
| writing a document **is** work on a node: `+ docs/29-tasks/README.md`, kind `file` | a file is a node |
| these are the only leaves whose *done* is said and not read | whoever they are assigned to closes them, or who started one, or you: never an agent that only holds it |

### 4.3 Taking a parent

**Any task can be taken. Taking a parent reserves all of it, and starts one leaf** ([`00`](00-one-rule.md) §4). Nothing in the plan
says how much one agent reserves at once: the agent, or you, picks the task.

| | Taking the leaves one by one | Taking their parent |
|---|---|---|
| the agent holds | one leaf: `next` → 2.1 | the parent: `take 2` → 2.1 is started; 2.2 and 2.3 are reserved, and still `todo` |
| it works | 2.1, `finish` · `next` → 2.2, `finish` · `next` → 2.3, `finish` | the same: each leaf's brief when it is started, each leaf's `finish`. Or all that is left at once: `finish 2` |
| somebody else | may take 2.2 in between | cannot, until 2 closes or is handed back |
| the check runs | each leaf's own, if it has one; the parent's when it closes | the same: a check runs where it is written ([`01`](01-task-and-touch.md) §5) |
| commits, reviews | where a task has `commit`, `review` | the same |
| right when | each leaf stands by itself: three separate changes | the leaves only make sense together: a new module in four files; a change and all its callers |

| So | |
|---|---|
| **a leaf** | the smallest thing that touches **one node**. What flags, drift and as built are about |
| **a parent with a check and no check on its leaves** | the code may be broken between its leaves: nobody looks until it closes. Whoever plans says it by where the check is |
| **a task that is held** | one piece of work for one session of an agent |

| A parent handed over whole | Rule | Why |
|---|---|---|
| **its brief is the prompt, when you ask for it** | `vnoc task show <task> --prompt` prints what you paste into a coding session with no plugin: the files to read (the leaves' `reads`), what to build (each leaf, its node and its description), the tests, the check, the commit message, and what reaches it from above | it is the prompt written by hand for every step of docs 17, 20, 21, 26 and 28 |
| has a stable name, when you give one | `key = "TK17a"`, shown in place of the number; unique under its top task; yours to choose | a number computed from the place moves when a task is put in |
| `plan` says so when a parent has a check and none of its leaves has | *"3 leaves with no check under 2, which has one: take 2, not its leaves"* | the plan's shape already says how it is best worked |

For **new code** a leaf is usually a file (`+ tasks/store.rs`, kind `file`): a file of twelve new functions is one piece of work,
and twelve leaves would be noise. For **a change to code that exists** a leaf is a function. The planner picks the size; the
skill says this.

### 4.4 Where the words live

A plan's words have four homes. Each is for one thing.

| Home | Is | For | Lives |
|---|---|---|---|
| **the tree** | titles, descriptions, keys, order | the structure. **The outline is this, printed:** `vnoc task outline` gives the tree at the top of every file, at any depth, with states | the store |
| **a task's own files** | short working text, in the task's folder: one file, or several, with any names (`plan.md`, `spec.md`, `notes.md`) | what whoever takes it must know and the code does not say | the store. They end with the task |
| **a document in the repository** | a long design text | what should be kept, read by people, and reviewed in a pull request | the repository. The task **points** at it, with a why, as a read does |
| **a note on a node** (V-NOC's own docs, `.vnoc/nodes/…`, with the tags `plan`, `decision`, `done` that `tags.toml` describes) | the why of a piece of code | what stays true after the task is forgotten | the repository, on the node |

**A task has documents: none, one, or many.** No file name means anything: a plan can be its own rules, one person keeps one
file, another keeps a spec, a plan and notes.

```toml
[[doc]]
file = "spec.md"                           # a file in this task's folder
[[doc]]
file   = "conventions.md"
always = true                              # it reaches everything under this task
[[doc]]
path = "docs/payments/webhooks.md"         # a file in the repository
why  = "the events we must handle, and their order"
[[doc]]
url  = "https://docs.example.com/api/webhooks"
why  = "the provider's own list of events"
```

| Rule | Why |
|---|---|
| **a document is one of three: `file`** (in the task's own folder) **· `path`** (in the repository) **· `url`** (a page outside it). Each may have a `name`, and a `why` | what an agent must read that is neither code nor a note has one home |
| **every `.md` file in a task's folder is its document**, with no line needed | one file and nothing typed is the common case |
| **`always = true`: it reaches everything under the task** ([`00`](00-one-rule.md) §7). This is what a rule for one piece of work is ([`09`](09-context-rules-skills.md) §4) | "rules" is not a kind of file: it is any text that must hold below |
| **a brief prints the task's own files; of the tasks above it, the files marked `always`**, the top first, 40 lines in all, and by name past that. A `path` or a `url` is named, with its why, never printed | a brief that carries documents hides the task ([`09`](09-context-rules-skills.md) §6) |
| **an `.html` document is for people**: a diagram, a flow, an interactive view of the plan. Any `.html` file in a task's folder is one, as a `.md` is. A brief names it and never prints it (*a page for people: open it on screen*), and it is not counted in the 40 lines; on screen it opens live, its scripts running in a sandboxed frame. Anyone writes one, an agent too | a picture of a plan is read by a person at a glance; an agent reads the tasks and the documents in words |
| **the tree is the truth for structure and state; a document is the truth for prose.** Neither is copied into the other | two copies of an outline disagree by the second week |
| **a task may have a home folder in the repository**: `home = "docs/29-tasks/"`. Its documents are files there (a `path` is read from it): the plan's own texts, its research, its pages. An `.html` file is a document like any other | it is a plan as you keep one: a folder, shared by git with the code. A plan is a task with a folder; there is no second kind of thing |
| **a task under it points at the documents it needs, by name**: `docs = ["storage", "locks-research"]`, of any task above it. Its brief names those, its own, and every document above it marked `always`. The top shows all of them | a sub-task is shown what it needs and no more |
| nothing is copied into a sub-task: its `task.toml` holds the names | one text, one place |
| `plan`'s answer lists the documents of a task that nothing under it points at, and the leaves that point at none | a document nobody reads, and a leaf that reads nothing, are both worth one look |
| **`export` writes the tree into the home folder** as one file, `plan.toml`, when you ask; `import` reads it on another clone. The store stays the truth for the tree and its states; the file is what was true when it was written | the whole plan travels by git: its documents as they are, its tree as a file. Claims and logs do not travel until the ref does ([`../storage/01`](../storage/01-where-it-lives.md) §5) |
| nothing reads a document to make tasks | free text cannot be parsed into touches honestly. An agent reads the document and writes a plan file |
| **Keep**, when a leaf lands: its description and its files are saved as a note on its node, tagged `decision`, by the attach flow, as your act | the reason a function is the way it is stays on the function |
| later: `vnoc task export --docs <folder>` writes a task as a folder like this one: a README, the outline, one file per branch | the plan of a finished feature, kept in the repository, generated and not typed. Phase 5 |

### 4.5 A change above a task

A plan moves under a task when someone changes the words above it. That is the task being **based on** something that moved
([`00`](00-one-rule.md) §5). A change is made at the highest level it belongs to; what hangs on no branch is cut.

| Rule | Why |
|---|---|
| a task keeps a hash of **what its parent said** when the task was written. When the parent's title, description, documents or scope change, its children are marked `~ the parent changed`: the name `parent-changed` | as `seen` does for the code under a task |
| **who sees the mark, and when:** a task nobody holds: in its brief when it is taken, under CHANGED SINCE PLANNED. A leaf in hand: one line in its holder's inbox at the next command, with what changed; it stops nothing, and `finish` says it again while it is not answered ([`../agents/01`](../agents/01-reaching-the-agent.md) §2) | quiet means nobody is interrupted, not that the holder finishes on the old words without having seen the new ones |
| the answers are a drift's: *still right* · *planned again* (the branch is opened again with `plan --under --replace`, for what nobody started) · ask | |
| a branch with no children and nothing started under it can be cut in one act: `drop` | |
| **a change that a task needs above itself is asked for, not made**: `vnoc task ask "comments need an author: who makes User?" --option … --pick 1 --why "…"` (the name `asked-up`). It goes to you | whoever holds a task owns it and nothing above it. A change only ever travels down; what travels up is a question |
| nothing is started again because of a change. A task that is affected gets a change to its plan; a finished leaf is opened for a new round only when its own node must change ([`08`](08-done-and-wrong.md) §4) | work is kept wherever the change does not reach it |

One reader that passes a change down to many agents, what is learned going up, and an agent that speaks for a task (the lead)
are designs for later: [`10`](10-later.md).

### 4.6 The top of the tree: a feature, or a project

The top is the task with no parent. It is a task like any other.

| | The top task | Under it |
|---|---|---|
| **an existing project** | **the feature** (or the bug, or the refactor) | its parts, down to leaves |
| **a new project** | **one project task**: what the project is, what it is made of, how it is organised | its **features**, each a task |

```
 an existing project                         a new project
 ▣ Add discount codes        feature         ▣ Minicart                         the project task
 ├ 1  Store and look up codes                │   "a small shop: a cart, a checkout, payments. Python, no database yet."
 └ 2  Apply a discount                       │   conventions.md, always: one folder per part · tests beside the code
                                             ├ ▸ the project's folders and files          worked first, alone
 ▣ Give the stock back …     bug             ├ ◌ the cart                                 a feature, a draft
                                             ├ ◌ checkout          waits on the cart      a feature, a draft
                                             └ ◌ payments                                 a feature, a draft
```

| A project task | Rule | Why |
|---|---|---|
| **holds the plan of the whole**: its description says what the project is; its documents say what it is made of, and are kept up to date like any plan | something must say what the project is |
| **holds how things are organised**: a document marked `always` (where code goes, how things are named, what may depend on what) is printed in the brief of every task under it | an agent on the checkout feature reads the same rules as the one on payments |
| its first child is usually *the project's folders and files* ([`02`](02-ghosts-and-new-code.md) §2), worked alone; the others wait for it | until the structure exists there is nothing for two agents to be apart on |
| its children start as drafts and are turned into tasks one at a time, when each is about to be worked (§4.1) | a project is planned from the top, and not all at once |
| what belongs together across features is said by what each **reads**: a leaf of checkout reads what the cart will create (`from`), and the tree shows *checkout waits on the cart*, computed ([`03`](03-needs-flags-experiments.md) §1). Nobody types "checkout needs the cart" | one parent each; no second kind of link; a need only on what is used |
| where two features would meet is shown before either is started: *the cart and checkout meet on 2 nodes* ([`03`](03-needs-flags-experiments.md) §3) | which of them can be worked at the same time, in two places, is read off the tree |
| it shows the whole: every feature with its state and its progress, the drafts not started, what waits for you | the one place to look at a project |
| **it is the same one level down, and one level up**: a feature that grows gets parts, each a task that can be taken in its own place; several projects can hang under one task | one rule, at every size |

## 5. The three cases

The same tree. What differs is which levels exist and what the leaves are.

| | **A new project** | **Changing what exists** | **Adding a feature** |
|---|---|---|---|
| the upper levels | many: what it is · what ships first · the parts it is made of · the phases | few: what changes and why · the order that keeps it running | few: what it does · the parts |
| questions and research | many, at the top: the language, the storage, the formats that cannot change later | research first: who uses this, how slow is it now | a few |
| leaves | `creates`, of **files** and folders. Everything is a ghost: the plan draws the program before it exists ([`02`](02-ghosts-and-new-code.md) §6) | `changes` and `removes` of **functions**, each with the leaves for its callers | `creates` for the new part, `adds` where it is wired in, a few `changes` |
| what matters most | the order (needs between ghosts), not planning too far down, and names that move ([`02`](02-ghosts-and-new-code.md) §1) | every caller found, drift, pieces that each pass | *both, at the merge*; `similar` (it exists already?) |
| two trees | the plan is by phase; the code is by folder. At the bottom they are nearly the same leaves, grouped two ways | the plan is by step; the code does not move | |
| what is taken whole | a file or a module | a behaviour kept green | a slice |
| git | maybe none yet: one checkout, until the first commit | everything | everything |

## 6. The challenges

Said plainly, with what each needs.

| # | Challenge | Why it is real | What helps |
|---|---|---|---|
| 1 | **two trees.** A plan is ordered by purpose and time; code is ordered by place. One leaf is in both | a planner (an agent above all) will make the plan a copy of the folders: "1 models, 2 views, 3 tests". That is a list of files, not a plan | the tree is never built from the folders. The skill: *branch by what the user can do after it*. Both views are always there: TASKS by purpose, STRUCTURE with ghosts by place |
| 2 | **planning too far down, too early.** The lower levels of a branch you will reach in a month are wrong by then | the plan becomes much bigger than the product | §4.1: closed branches are normal and visible (`◌`). `plan --under` opens the one about to be worked. A count on the top task: *3 drafts* is a healthy plan, not a late one |
| 3 | **approval at every level is many clicks** | level by level is right for a new project and tiresome for a bug | a setting: the family `expand`. `you`: each opening waits for you. `agent`: an agent may open an approved branch down to leaves without asking, as long as it stays in the branch's scope; you see it and can undo |
| 4 | **an agent that plans top-down needs several turns**: write level 1, wait for you, open a branch, wait | a planner that waits is a session held open, or a cold start each time | the planner is started per branch (**Split it ▶** with the planning model, [`../agents/03`](../agents/03-agent-and-model.md) §1). The branch's own text, its parent's, and what was learned beside it are its whole context, so a cold start is enough |
| 5 | **leaves that are not code cannot be read from the code** | everything else in tasks is "read, never told" ([`../agents/05`](../agents/05-going-around.md) §3). Research is "done" by words | they are yours to close (§4.2). A piece of research names where its answer must be written, so "done" has something to look at |
| 6 | **the prose drifts from the tree.** A document says one thing, the tasks under it do another | no program can check prose | keep long prose high in the tree, where it changes slowly; at the bottom a leaf is its why and nothing more. `parent-changed` (§4.5) for the store's own texts. For a repository document: its hash is kept like a node's, so a changed document marks the tasks that point at it |
| 7 | **the size of a leaf** differs by case: a file for new code, a function for a change | an agent will be uneven: one leaf per function in a new file of twelve | the skill's rule, and `plan`'s answer: *"12 leaves create functions in one new file: is that one leaf on the file?"* |
| 8 | **what crosses branches does not fit a tree**: the rules for every step, a setting that every part uses, a name used everywhere | one parent each | rules: a document marked `always`, added up down the plan. A shared piece: its own task, and reads of it from the others. Nothing gets two parents |
| 9 | **the plan is not in the repository.** It is in `.git/vnoc/`; a clone does not carry it | a plan is worth keeping after the work | documents are in the repository already (§4.4); *Keep* puts the whys on the nodes; `export --docs` writes the rest. The ref, later, carries the live plan to another machine |
| 10 | **a plan is changed while it is worked** | a real plan changes several times a day | the top can change at any time; what is under it is marked, not thrown away (§4.5). What an agent holds is told at once ([`../agents/01`](../agents/01-reaching-the-agent.md) §2) |
| 11 | **a plan as big as this folder** has 37 build steps: as a flat list nobody reads it, and one agent cannot hold it | | it is a tree like any other: two to five children at each level ([`00`](00-one-rule.md) §2), so 37 steps are three levels. Any branch of it can be taken by its own agent, in its own place, and the tree shows where two branches meet |

## 7. A plan, as tasks

This folder, as it would be held. Not to be built: to see whether it fits.

```
 ▣ Tasks: a plan that knows which code it touches            doc: docs/29-tasks/README.md      always: build/01 §2
 ├ ? Q2  the plan file: TOML or JSON                         question · open                    ← TK5 needs it
 ├ ▸ the model                                               doc: model/   (ten documents)      approved
 ├ ▸ storage                                                 doc: storage/                      approved
 ├ ▾ phase 0: checks                                         key TK0 · check, commit
 │   ├ ⌕ 1  the common folder                                research · reads place rules · answer → storage/01 §2
 │   ├ ⌕ 4  as built, measured                               research · answer → model/04 §4
 │   └ …
 ├ ▾ phase 1: files and commands                             approved, opened
 │   ├ ▾ TK1  the records and the fold                       commit "tasks TK1: …" · check cargo test -p vnoc tasks
 │   │   ├ + crates/vnoc/src/tasks/task.rs                   file · task.toml ⇄ TaskFile
 │   │   ├ + crates/vnoc/src/tasks/log.rs                    file · the records
 │   │   ├ + crates/vnoc/src/tasks/plan.rs                   file · the fold
 │   │   └ ⊕ crates/vnoc/src/lib.rs                          adds · the module
 │   ├ ▸ TK2  the store                                      needs TK0.1, TK0.3
 │   └ ✋ TK11 the trial                                      by hand · stop 1
 ├ ◌ phase 3: the screens                                    a draft (on purpose: after TK20)   Split it ▶
 └ ◌ phase 5: the page, and beyond                           a draft
```

Three things it shows:

- **`vnoc task show TK1 --prompt` is the prompt** that is otherwise written by hand for TK1.
- "TK5 needs Q2" is in the tree, and TK5 is *waiting* until you answer. Otherwise that sentence is at the end of a chat.
- The outline file, the decisions table and "where it stands" are all this tree, printed three ways.

## 8. Where it is built

Built up to increment 8 in the words of before; what changes in the code is [`../build/06`](../build/06-the-one-rule-again.md).

| What | Step | Cost |
|---|---|---|
| the state `draft` at any depth; `proposed` on any branch; a draft is turned into a task in place, and `next` on a draft gives that job | TK1 (the fold), TK3 (never ready), TK6 (approve a branch) | small |
| a leaf with no write (a question, research, a thing done by hand); `needs` on them; the decisions under a task | TK1, TK3 (needs), TK8 (answer, pass); no `type`: FR3 | small: a question leaf is TK8's `ask` without a holder |
| `commit`, `review`, `branch`; `key`; documents | TK1 (the fields), TK4 (`show --prompt`, `outline`), FR6, FR7; TK7 (`take` on a parent) | medium: `--prompt` is a second way to print a brief |
| `plan --under <id>`: split a draft; `--replace` with the difference node by node; the split against the draft's scope | TK5 | small: `plan` with another parent, and one comparison |
| documents marked `always` printed in briefs | TK4; any file name: FR7 | small |
| a leaf handed back as too big becomes a draft | TK8 | small |
| `parent-changed`; a document's hash | TK16 (drift) | small: the same code as `seen` |
| the families `expand` and `plan-change` (`out-of-scope`) | TK12 | small |
| **Keep** as a note on the node | phase 3 (TK26, review) | medium: the attach flow, from a task |
| `export --docs` | phase 5 | its own small plan |

Next: [`08-done-and-wrong.md`](08-done-and-wrong.md)
