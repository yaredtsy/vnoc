# 29 · model 10. Later: designed, not in the model

```
later
├── 1. what this file is
├── 2. a change passed down by one reader     with its hold
├── 3. what is learned goes up
├── 4. the lead, and the ladder                who speaks for a task · a question goes up one lead at a time
├── 5. an agent as a stage of a review
├── 6. a branch that work lands on
├── 7. which program, which model: `[run]`    comes with the agent hooks
└── 8. marks read from the code                done, checked · landed · planned and as built
```

## 1. What this file is

Designs that are worked out and **not part of the model**. Nothing in [`00`](00-one-rule.md) to [`09`](09-context-rules-skills.md)
depends on them, no step of the build is scheduled for them, and each must pass the test of [`00`](00-one-rule.md) (no rule by
depth, no special type, no task made by the core) before it is brought in. They are kept here so that the model files hold only
what is built or about to be.

In the build, until one of these is brought in: a change above a task is the quiet mark `parent-changed`, and nothing waits ·
`ask` goes to you · a review's stages are `command` and `you` · `[lead]` is a table the files keep and nothing reads · `[run]` is not a key of a task · the answer
`lead` of the settings is read as `you` · a leaf is done when `finish` says so.

## 2. A change passed down by one reader

When the words or the documents of a task change and several agents work under it, each of them reading the change alone is
many readers and no agreement.

| Rule | Why |
|---|---|
| **a change is passed down by one reader, not read by everyone.** When the words or the rules of a task change and open tasks are under it, one job appears on that task: **pass it down**. It is done by the task's **lead** (below), or by you when it has none | six agents that each read the same paragraph reach six conclusions, and nobody checks that they fit. Which tasks a paragraph is about cannot be read from it by a program: someone must read it once, for all |
| **the answer of that job is one proposal**: for each open task under it, *still right*, with a why, or a change to that task's plan (a touch, a why, a new task, a drop). It is all written or none of it, and approved as one (the family `plan-change`) | one yes for the whole consequence of a change. The difference is shown node by node (§4.1) |
| **it goes down one level of leads at a time.** A task under it that has a lead of its own gets one line of the proposal, and that lead passes it down inside its own part | a big task is planned by its own planner; the top's lead does not rewrite leaves it never read |
| **only the tasks whose plan really changed are told**, each with the difference of its own leaf: the message a changed plan always gives ([`../agents/01`](../agents/01-reaching-the-agent.md) §2). The others lose their mark and hear nothing | one reader, then two precise messages |
| **while it is not passed down, the tasks under it are held at a break**: work in hand goes on · `finish` waits · `next` gives no new leaf under the changed task. Each says why: *"the plan of Miniblog changed and is being passed down"* (`[tasks] on-change = "hold"`, the default; `"go-on"` holds nothing) | an agent is not stopped in the middle of a step, and nothing is closed, committed or started on the old words |
| **an agent whose plan was changed may object, once**, with a why (`vnoc task object "<why>"`). It is a question like any other: it starts at the lead above that task and goes up the ladder below (the name `objected`) | agree, or say why not, and someone decides. Agents that answer each other back cost much and seldom end |

## 3. What is learned goes up

When a task returns, its result is put back beside the parent's plan, and what is left of that plan is looked at again
([`../research/02`](../research/02-methods.md)).

| Rule | Why |
|---|---|
| **when a task closes, what its finish notes call `unexpected` or `left out` is added up onto its parent** | a parent is its children added up; so are their notes. Nothing new is stored: it is read from the finish records under it |
| **the next task beside it is told**: its brief has `LEARNED  2.1: the store has no delete; codes are only ever disabled` | 2.2 was planned before 2.1 found that out |
| **the drafts beside it get the quiet mark `learned`**, and whoever splits one reads those lines first | the layer under a draft is painted with what the layer beside it showed |
| a finished task beside it is not reopened by it: its own check, run again, says whether it broke ([`08`](08-done-and-wrong.md) §4) | words do not undo work; a failing check does |
| it stops at the task that was taken: what is learned in one place reaches another only as a note you or an agent leaves (`vnoc task note --on <id>`) | two branches do not share a plan |
| **a change that a task needs above itself is asked for, not made**: `vnoc task ask "comments need an author: who makes User?" --option … --pick 1 --why "…"` (the name `asked-up`). In the first build it goes to you. The answer is a change at the level that owns it, and it is passed down as every change is | an agent owns the task it took and nothing above it. So a change only ever travels down; what travels up is a question, or what was learned |
| nothing is started again because of it. A task that is affected gets a change to its plan; a finished leaf is opened for a new round only when its own node must change ([`08`](08-done-and-wrong.md) §4) | work is kept wherever the change does not reach it |

## 4. The lead, and the ladder

**The lead.** A task may name an agent that speaks for it and for everything under it: `[lead]`, with `agent` and `model`, as
`[run]` names a worker ([`../agents/03`](../agents/03-agent-and-model.md) §1).

| A lead | |
|---|---|
| has three jobs | passes a change down · answers what the settings give to `lead` ([`05`](05-situations-and-settings.md) §1) · settles an objection, and a question asked up |
| holds no leaf, no branch and no claim | it plans and decides; it writes no code. Its jobs are listed by `vnoc task lead <id>` |
| is the nearest one above a task | set on the top, or on any task. Nearest wins ([`00`](00-one-rule.md) §7) |
| **there is always one above.** A task's lead is the nearest agent named above it; not every level names one. Above every top task is the project, and its lead is `[tasks.lead]` in the settings. Where nobody is named, it is you | a question always has somewhere to go, and the ladder always ends. Several top tasks need no task above them to hold them together: the project's lead is that, and it is who a question between two of them reaches. A small plan names nobody and works as it did |
| is never trusted more than an agent is: what it decided is on the list of things decided without you, and can be opened again | |

**The ladder.** A question goes up one lead at a time, until one decides. What comes down depends on the decision.

```
 q41  comments need an author: who makes User?                 asked by C on 2.1
      ↑ lead of add comment   passed up: "a new model is outside this feature"
      ↑ lead of Miniblog      decided:   a new task `users`

 a change:   Miniblog gets the task ─▶ add comment's plan changes ─▶ 2.1 reads User        step by step, to whoever it concerns
 a no:       lead of Miniblog ─▶ lead of add comment ─▶ C                                  only down the path it came up
```

| Rule | Why |
|---|---|
| **the asker never picks a lead.** `ask` goes to the nearest lead above the leaf | a leaf does not know whether its question is about its own task or about the project |
| **a question about one node starts at the lowest task that has every task touching that node under it**: a rename ([`02`](02-ghosts-and-new-code.md) §1) | a rename inside one feature does not leave it; one that another feature reads is decided above both |
| **a lead decides, or passes it up with a line of why**. It is never sent to several leads at once | decided at the lowest level that can, and by one reader at a time: a lead lower down may settle it, or stop it, before anyone above has spent anything on it |
| **a question is one thread**, kept with the question: each lead that passes it adds a line, and the next reads all of it | nothing a lead added is lost. Where the question is now is the thread's last line: no route is stored anywhere else |
| **a decision that changes the plan comes down step by step.** The lead that decides changes the plan at its own level. At the next level, whoever it concerns is told, or their plan is changed; then their children; and so on down (*pass it down*, above). It reaches every task it concerns, not only the path the question came up | a change concerns whoever it touches, not only who asked |
| a lead that agrees does not answer and then change: the change of plan is the answer, and the thread is named in it | one act |
| **a decision that changes nothing (a no) goes down only along the path the question came up**: each lead that passed it up, then the asker. Nobody else is told | nobody else was concerned |
| **an objection may come from any task the change reaches.** It is a question like any other: it starts at the lead above that task, and goes up from there | nobody can say beforehand where a change will be found wrong |
| you may decide any question at any step, and that ends its way up | the ladder is for your time, not against your say |

## 5. An agent as a stage of a review

A third stage beside `command` and `you` ([`00`](00-one-rule.md) §3): `by = "agent"`, with `agent` and `model`, named as a worker
is. Its job is `vnoc task review <id>`: the closing review you would get (the check, as built, each description), printed as a
brief. It ends with `pass <id> --why "…"` or `send-back <id> "<line>"`. It is never the agent that built the task (S12). Until it
is built, a stage `agent` in a file is read as `you`.

## 6. A branch that work lands on

`branch` on a task is, in the model, a line shown in the brief ([`00`](00-one-rule.md) §4). What it could become: the place work
under it lands. A big task on the branch `search` has parts worked at the same time, each on a branch of its own, landing on
`search`; `search` lands on main when the task closes. *Landed* for a task would then be read against the nearest `branch` above
it, and against `[tasks] main` where there is none. It needs no new rule, only the walk of [`00`](00-one-rule.md) §7. It is not
built, because nothing yet shows that the core must know it: the people and agents doing the merges already do.

## 7. Which program, which model: `[run]`

Who does a task is `assigned` ([`00`](00-one-rule.md) §2). Which program starts that agent, and with which model, is
`[run] agent` and `model`, designed in [`../agents/03`](../agents/03-agent-and-model.md): `▶` would copy the whole command
(`claude --model sonnet "Work on task k7f3: …"`), and `vnoc task run` would start it. It comes with the agent hooks: until then
nothing starts an agent, and `▶` copies only the line for it, with no program in front.

## 8. Marks read from the code

In the model a task is done because whoever worked it says so ([`00`](00-one-rule.md) §3). Three marks could be read from the code
instead, or beside it. All three are designed and measured, and none is in the first build: **the code cannot say whose change a change
was**. Two agents in one checkout, or you and an agent, and the answer is a guess.

| Mark | Says | Built when this was seen, and counted ([`../loop/5-build/1-slices.md`](../loop/5-build/1-slices.md), L9) |
|---|---|---|
| **done, checked** | the node of a finished leaf did change since the leaf was started | tasks finished with nothing done |
| **as built** | what changed, beside what was planned | work outside the plan that nobody said |
| **landed** | a done task's code is on the main branch | a task taken for finished everywhere while its code was on one branch only |

Two rules of the list in [`00`](00-one-rule.md) §8 come with them, under their numbers:

| # | Always |
|---|---|
| S8 | a task that has landed never changes again |
| C8 | a mark that can be read from the code is read from the code: *done* for a leaf that writes, *landed*, *as built* |

### Done, checked

| Mark | Means | Comes from |
|---|---|---|
| `✓` | this leaf's node was changed since the leaf was started | the code (as built, below) |
| `○` | not yet | the same |
| `–` | not needed after all, with a line of why | `finish --nothing "<why>"`: the code cannot say *I looked, and it was fine* |

It would stand beside `finish`, never in its place: *finished, and its node did not change* is a line for you to read.

**Not committed**, a mark on a task whose commit point was passed with its files still changed in git, belongs here too
([`04`](04-drift-and-as-built.md) §6).

### Landed

**Landed** is read from the code, not from a commit's hash: a done leaf is landed when every node it wrote is on the main branch
with the hash the leaf left it with, or was changed there *after* (git's log of the file says which). A squash merge lands a leaf;
a commit that never reaches main by its hash does not matter. **Measured** (TK0 check 4, `tasks_checks built landed`, httpx, 50 nodes in
18 files: 25 from files changed between the kept commit and main, 25 from files that were not; each file `git show`n at main, outlined,
each node found by ID then address, its hash compared to the kept one): **83 ms** (min 82, max 87; median of 5; the driver already
running), and **95 ms** when, for each file whose nodes differ, one `git log kept..main -- <file>` is asked whether a commit touched it
since. Found: 44 the same, 5 differ, 1 gone. So **landed is computed when asked, for all the leaves under a task at once, and needs no record**:
it is one outline per file, about 5 ms a file, and the `git show` is most of that. What it cannot say: a node that differs on main may
have landed and been changed after, or never landed; the hash alone does not tell, and the `git log` says only that the *file* moved on.
The leaf's `finish` keeps the hash of each node the leaf wrote (*as built*, below); to tell the two cases apart,
the kept hash must also be searched for in main's history of that file, which was not measured.

Which branch is "main": `[tasks] main` in `vnoc.toml`, else the branch `origin/HEAD` points at, else `main`, else `master`.

A landed task is final: it is not reopened, sent back or dropped, and what is wrong with it is a new task ([`08`](08-done-and-wrong.md)).

### Planned and as built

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
| a unit's leaves share one branch, so a changed node is given to **the leaf whose `finish` first saw it changed**: at every `finish` the core keeps the hash of every node the branch has changed, and a node that is new in that list, or has a new hash, is that leaf's. No commit is needed for it ([`04`](04-drift-and-as-built.md) §6) | a leaf's as built must not show the leaf before it, and must not depend on how often anyone commits |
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
