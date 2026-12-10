# 29 · model 03. Needs, flags, experiments

```
needs, flags, experiments
├── 1. needs                    where they come from · only what is used · what a parent waits for
│                               when one is met · taken from their branch · landed
├── 2. inside a unit            a sequence, computed · sequence and parallel · what you control
├── 3. flags, between units     five kinds · nodes inside nodes · which two touches make which flag · the answers
├── 4. both, at the merge       two units that must write one node · the merge leaf · nothing lost, nothing doubled
│                               one landing, one message: bring it in now, at the end, or not now
└── 5. experiments              asleep flags · Keep · Drop
```

## 1. Needs

A need: this task cannot start before that one.

| Comes from | Example | Stored? |
|---|---|---|
| **a ghost**: a leaf reads or changes a node another leaf creates | 2.3 reads `find_discount`; 1.2 creates it | no: computed |
| **what is not planned yet**: a leaf reads a node that a task will create, and that task is still a draft | 2.1 reads `Post`, `from` the draft *add post* | the `from` on the touch, until a leaf creates the node. Then it is the row above |
| **order inside a unit** (§2): two leaves of one unit write one node, or into one new file | 1.2 after 1.1 | no: computed |
| **an answer** to a flag: *this one first* | B.1 needs 2.3 | yes, with the answer |
| **you**, by hand | "not before legal says yes" | yes, in `task.toml` |

A loop is refused when it is made, with the loop named.

### Only what is used

For blocking, only the needed tasks are tracked. *Add comment* does not have *add post* as a blocker. Somewhere in *add comment*
a subtask has "create a post" as a blocker: something it will use.

| Rule | Why |
|---|---|
| **a need is on the task that gives what is used, and on nothing wider** | "add comment needs add post" would hold five leaves for the sake of two |
| it comes from what a leaf **reads**: nobody types it | a read of `Post` is the need on whoever creates `Post` |
| **when the giver is still a draft**, the read says which task will give it: `from = "<task>"`. The need is on that draft | a feature can be split while what it uses is not split yet. Without `from`, a read of a node nothing creates is refused, and the refusal names the drafts that could |
| **when that draft is split, the need moves down** to the leaf that creates the node, by itself | the layers: a need is as sharp as the plan under it |
| **whoever splits the draft is told what is expected of it, before it plans**: the job's brief has `EXPECTED`, each node others read `from` here, with the reader and its why: *"`Post` · 2.1 (add comment): a comment belongs to a post"* | the one who waits wrote down what it needs; the one who splits should plan with that in front of it, not find it in a refusal |
| **the split answers each expected node, one of three ways:** it creates it, as named · it gives it under another name or place (`gives`, with a why: the reader follows, [`02`](02-ghosts-and-new-code.md) §1) · it says it will not exist (`not-given`, with a why: the reader's touch is `gone`). A split that leaves one unanswered is refused, each one named | the one who splits knows; the one who waits must not find out a week later |
| **the reader is told the answer with its why.** A renamed node: a line in its brief, *since planned* (in hand: at once). One that will not exist: the situation `gone` on the reader's leaf, with the splitter's why, for whoever the settings name | a changed promise comes with its reason, to the one it was made to |
| a need typed by hand stays, for what the code cannot say | "not before legal says yes" |

### What a parent waits for

Computed, with the rule a parent has for everything: **a parent's needs are the needs under it that point outside it, added
up.** At every level the same.

```
 ▣ Miniblog
 ├ ◇ add post                  3 of 6
 │   ├ 1.1 + Post              doing
 │   └ 1.3 + get_post          todo
 └ ◇ add comment               waits on add post › 1.1 Post · 1.3 get_post      2 wait · 1 ready
     ├ 2.1 + Comment           waiting · reads Post (1.1)
     ├ 2.3 + add_comment       waiting · reads get_post (1.3)
     └ 2.4 + clean_text        ready
```

| Rule | Why |
|---|---|
| a parent's row says **what** it waits on, named at its own level (*add post*), and unfolds to the leaves | "comment has a blocker in post" is read off the tree, not worked out |
| a parent with something ready under it is not only *waiting*: the row has both counts | a ready leaf must not be hidden by its waiting neighbours |
| a draft shows the needs its reads' `from` give, the same way. And what is expected of it: `◌ add post · 2.1 and 2.3 wait for Post, get_post from here` | |
| the other side shows it too: `1.1 + Post · 2.1 waits for this` | whoever holds *add post* sees what to do first; `next` takes first what others wait for ([`02`](02-ghosts-and-new-code.md) §5) |
| on the canvas and in the structure the ghost says who reads it; a selected task lights what it waits on | [`../screens/01`](../screens/01-first-screens.md) |

### When a need is met

One rule, and it is the ghost rule used again:

> A need on a leaf is met, for whoever asks, when **the nodes that leaf writes are in the code where the asker works**, as that leaf left them.

It is read from the code: the node, where the asker works, has the hash the needed leaf left at its finish.

| The needed leaf is | The asker works on the same branch | on another branch |
|---|---|---|
| `todo`, `doing` | not met | not met |
| `review`, `done` | **met**: the code is under its hands | not met, and it **can be taken** (below) |
| *landed*, and the asker's branch has main's commit | met | **met** |
| *landed*, and the asker's branch is older than that | met | **not met**: it is brought in with the merge leaf (§4) |

"Landed" is not "you have it": a branch that is behind does not have the code yet.

**A leaf in hand whose need stops being met** (its plan gained a read of something not built; what it read was opened again): its
holder is told in one line, at once. `finish` is refused until the need is met, and names it. An agent holds one leaf at a time
([`../agents/02`](../agents/02-commands.md) §8), so it either keeps the leaf and goes on with what does not need the missing node,
or hands it back (`hand-back --why waiting`: it is `todo` again, waiting, and the agent keeps its unit) and takes the next ready leaf.

Building on a leaf of your own branch that is in `review` and not yet passed is allowed by default; it has a name,
`unreviewed-need`, so the settings can forbid it (open question Q3, [`05`](05-situations-and-settings.md)).

### Taken from their branch

A leaf that needs a finished leaf of another feature does not have to wait until the **whole** of that feature has landed. The
rule above asks only that the nodes are in the code where the asker works, so there is a way to have them early: meet half
way, and branch from their branch.

| The needed leaf is | The asker, on another branch |
|---|---|
| `review` or `done`, not landed | **can take it**: the brief says *"`Post` is finished on `add-post` @ `c1f0a2e` (1.1). To have it: `git merge add-post`. You then land after add post."* |
| the same, and its code is **not committed** | **not yet**: *"`Post` is finished on `add-post` and not committed. The next commit point there is 1 (after 1.4)."* |
| and the asker's branch has that commit | **met** |

| Rule | Why |
|---|---|
| **taking is a choice someone makes**: the name `take-from-branch`, with two options: **take** · **wait**. In `balanced` the agent proposes one and you confirm; in `hands-off` the agent decides ([`05`](05-situations-and-settings.md) §2). *wait* closes the question: the leaf shows `waits for add post to land`, and its agent goes on with what is ready. `answer <q> --reopen` asks it again | waiting for the merge is the safer way: real isolation between agents works better than agreements between them ([`../research/02`](../research/02-methods.md)). But without it, the features of a new project run one after another |
| a unit that starts when what it needs is finished on another branch **starts from that branch**, under the same question | "branch from the post branch": the same thing, at the start |
| V-NOC runs neither. The brief has the command | it never changes your branches |
| **what is taken is a commit.** The mark stays the only thing that makes one ([`00`](00-one-rule.md) §4): `plan`'s answer names every leaf that another unit waits for and that has no commit point of its own: *"1.1 is needed by 2.1 (add comment) and is committed only with 1. Put `commit` on it to give it early."* | git merges only what is committed. Whoever writes the plan decides; a planner that forgets is told |
| **the taker lands after the giver**, and that order is computed and shown on both units: `add comment · lands after add post` | its branch holds their commits |
| if the needed leaf is opened again after it was taken, the taker's leaves that read it have the drift `read-changed` or `changed-under`, and the brief says *take it again* | [`04`](04-drift-and-as-built.md) §3 |
| if the giver is dropped or never lands: the situation `giver-gone` on the taker: *built on what did not land* | the one risk of this, said when it happens |
| **what came in with their branch is not the taker's work**: as built leaves out the nodes that the taken commits changed | else all of *add post* shows as *not in the plan* of *add comment* **[check]** TK13: the taken commits are known by `git merge-base` |

The other way stays open and is sometimes better: when three features need `Post`, cut it out as a unit of its own that lands
first.

### Landed

**Landed** is read from the code, not from a commit's hash: a done leaf is landed when every node it wrote is on the main branch
with the hash the leaf left it with, or was changed there *after* (git's log of the file says which). A squash merge lands a leaf;
a commit that never reaches main by its hash does not matter. **Measured** (TK0 check 4, `tasks_checks built landed`, httpx, 50 nodes in
18 files: 25 from files changed between the kept commit and main, 25 from files that were not; each file `git show`n at main, outlined,
each node found by ID then address, its hash compared to the kept one): **83 ms** (min 82, max 87; median of 5; the driver already
running), and **95 ms** when, for each file whose nodes differ, one `git log kept..main -- <file>` is asked whether a commit touched it
since. Found: 44 the same, 5 differ, 1 gone. So **landed is computed when asked, for all of a unit's leaves at once, and needs no record**:
it is one outline per file, about 5 ms a file, and the `git show` is most of that. What it cannot say: a node that differs on main may
have landed and been changed after, or never landed; the hash alone does not tell, and the `git log` says only that the *file* moved on.
The leaf's `finish` keeps the hash of each node the leaf wrote (§4 of [`04`](04-drift-and-as-built.md)); to tell the two cases apart,
the kept hash must also be searched for in main's history of that file, which was not measured.

Which branch is "main": `[tasks] main` in `vnoc.toml`, else the branch `origin/HEAD` points at, else `main`, else `master`.

## 2. Inside a unit

**One unit is worked by one agent at a time, in one place.** Its leaves run in the plan's order.

**The place is a choice** (D51): `[tasks] place`, for the project, this clone, or any task (the nearest wins,
[`00`](00-one-rule.md) §7).

| `place` | The unit is worked | You get | You do not get |
|---|---|---|---|
| `"worktree"` | on a branch of its own, in a worktree of its own | two units at the same time; everything in this file | |
| `"branch"` | on a branch of its own, in this checkout | a branch for each unit; the merge leaf; *landed* when the branch is merged | two units at once: the checkout is on one branch at a time |
| `"here"` | in this checkout, on the branch it is on | no git act at all; it is how a project with no git works, and how phase 1 works | a branch of its own: the unit's work is told from the rest by the hashes kept at each `finish`, and its review is against the commit it started at |
| `"ask"` | you are asked when the unit is first taken | | |
| `"agent"` | the agent that takes it picks one of the three and says why | | |

| Rule | Why |
|---|---|
| **in every place, one checkout works one unit at a time** | two units in one checkout would mix their changes |
| `"worktree"` is also how a worktree is **required**: `next <unit>` in a checkout that is not the unit's own is refused, with the command that makes one | a team that wants every unit apart says so once |
| a unit that is taken keeps its place until it is done, handed back or dropped | the claim says where it is |
| V-NOC makes no branch and no worktree before phase 4, and never switches one: the brief has the command | it never changes your branches |
| flags between two open units are computed in every place: with one checkout they are worked one after another, and the flag says what the second will find | a plan is the early warning, wherever the work is done |

A unit is a task with the mark `unit`, or, when nothing under a top task has
the mark, that top task ([`00`](00-one-rule.md) §4). A task above units is never worked: it holds words and rules.

Two leaves of one unit that meet are registered, as an **order**:

| Two leaves of one unit | Computed |
|---|---|
| both write one node (2.1 adds a field to `OrderRequest`, 2.4 adds another) | the later needs the earlier. The tree shows `after 2.1` |
| both write into one file that does not exist yet | both wait for the leaf that creates the file ([`02`](02-ghosts-and-new-code.md) §2); between the two, the same |
| one removes what the other reads or changes | the reader or changer comes first; if the plan's order says otherwise, `plan` **refuses** it: *"3.2 changes `hello`, which 1.4 removes before it."* |
| one writes a node, the other writes its file or folder | the same as writing one node |

Nothing to settle, nobody is asked: inside one unit an order is always the right answer, and the plan already has one.

**Sequence and parallel.**

| | Where | In the first build |
|---|---|---|
| **sequence** | inside a unit: leaf after leaf, on one branch | yes. `next` gives the first ready leaf in the plan's order (after the rule of [`02`](02-ghosts-and-new-code.md) §5: what others wait for goes first) |
| **parallel** | between units: each in its own worktree | yes |
| **parallel inside a unit**: two agents, two worktrees, one unit | | **no.** It needs a branch per part, a merge between them, and flags inside a unit. The plan's own answer is easier: make the two parts two units, and say `needs` where one uses the other's code |

**What you control**: what runs at the same time, and what runs one after another.

| You want | You do |
|---|---|
| two things at the same time | make them two units: each has its own branch and its own agent |
| one after the other, in one unit | the order of the plan (`move`) |
| one after the other, across units | nothing, where the code says it: a read is the need. `need`, for what the code cannot say |
| part of a unit early, because others wait | nothing: `next` takes first what others wait for |
| at most so many agents at once | not in the plan: you start the agents. A limit belongs with `run`, phase 4 |

A claim on a unit covers all of it. A second agent that asks for a leaf of a held unit is told who has it.

**One worktree holds one unit at a time.** `next <unit>` in a worktree that holds another unit is refused, with who and what:
two units on one branch would mix their changes, and as built could not say which unit changed what. A worktree is free again
when its unit is done, handed back, or dropped.

## 3. Flags, between units

A flag is a meeting that is **planned**; a drift ([`04`](04-drift-and-as-built.md) §3) is the same meeting when it has
**happened**. They are one table, with five families ([`00`](00-one-rule.md) §5), and both are answered with one command
([`05`](05-situations-and-settings.md) §6).

Computed from every pair of open leaves under **different units** that meet on a node and are not already in order by a need.
*Open* is `proposed`, `todo`, `doing`, `review`, and `done` until landed.

| Flag | The situation's name | When |
|---|---|---|
| **both change it** | `both-change` | two writes on one node, at least one of them a `changes` (for a node inside the other: below) |
| **both add to it** | `both-add` | two `adds` on one node; or two `creates` inside one file or class, which each add to it. **Mild**: §4 |
| **read while changed** | `read-while-changed` | one reads what the other writes |
| **both create it** | `both-create` | two `creates` on one **named** address. (Two units that each need one missing file for different nodes in it: that is *both add to it*, on the file) |
| **used while removed** | `used-while-removed` | one removes what the other reads or changes |

A flag never stops anyone by itself, except where the settings say `you` or `confirm` for it ([`05`](05-situations-and-settings.md)).

Which two touches, of two units, on one node, make which flag:

| | **reads** | **adds** | **changes** | **removes** |
|---|---|---|---|---|
| **reads** | — | — | read while changed | used while removed |
| **adds** | — | **both add** | both change | used while removed |
| **changes** | read while changed | both change | both change | used while removed |
| **removes** | used while removed | used while removed | used while removed | — (the second finds it gone: *nothing to do*) |

`creates` is not in the table: on its own address it meets only another `creates` (*both create*); on the file or class it is put
into, it is an `adds`.

**Nodes inside nodes.** A function is in a class or a file, a file in a folder. One rule covers all of it:

> **A touch also counts, weakly, on every node above its own. Two weak marks never meet. A weak mark meets a touch on the whole node.**

| Unit A | Unit B | |
|---|---|---|
| changes `checkout.py::checkout_order` | changes `checkout.py::cancel_checkout` | two weak marks on `checkout.py`: **no flag** |
| changes `checkout.py::checkout_order` | changes, removes or reads **`checkout.py`** | a weak mark against a whole touch: the flag the table gives for the two roles |
| changes `checkout.py::checkout_order` | **adds** to `checkout.py` (a new function, a new constant) | **no flag**: an add to a file takes nothing from the functions in it |
| changes anything under `app/models/` | removes `app/models/` | *used while removed*, on the folder |

A flag warns; it does not lock. What two touches miss is caught at the merge and by as built
([`04`](04-drift-and-as-built.md) §4).

**The answers of the first build.**

| Answer | Effect |
|---|---|
| **this one first** / **that one first** | a need between the two leaves; the flag is closed. Whoever is second gets the first one's code by the rule of §1 |
| **no effect** | closed; nothing changes |
| **both, at the merge** | nobody waits. The flag is *parked*, and comes back as work for whoever lands second (§4) |

Later (phase 5): *one task for both* and *ask the agents*.

| Rule | Why |
|---|---|
| an answer is kept with who gave it and a line of why, in the store's `answers.jsonl` | a settled thing stays settled |
| a flag comes back only when one of its two touches changes: the role, the node, the `why` | a settled thing is asked again only when what it was about has changed |
| who may answer is not a rule of the model: it is the settings table. An agent **proposes** an answer with a reason (`vnoc task answer <q> <option> --why "…"`); the table says whether that closes the flag (`agent`), waits for your click (`confirm`), or is only a note under your choice (`you`) | [`05`](05-situations-and-settings.md) |

## 4. Both, at the merge

Two units build two features, each on its own branch. Each adds an API service, and each must
register its route **in the same file**. Or each creates a function that the same existing function must call.

```
 Add discount codes   (branch discount-codes)        Refund an order   (branch refunds)
 4.1 + api/discounts.py::discounts_router            2.1 + api/refunds.py::refunds_router
     ↳ list  ⊕ api/app.py::create_app                    ↳ list  ⊕ api/app.py::create_app
             "register the discounts router"                     "register the refunds router"
```

Treated as *both change it*, none of the answers fits:

| Answer | Why it is wrong here |
|---|---|
| this one first | the refunds unit waits for discount codes to land, for one line. The two features have nothing to do with each other |
| no effect | not true: on two branches, two lines are added at the same place, and git will stop at the merge with a conflict nobody was told about |
| settle it now | there is nothing to settle now. Each branch is right by itself. **The meeting happens at the merge, so that is where it is resolved** |

So:

**1. The plan says so.** Both touches are `adds` ([`01`](01-task-and-touch.md) §3). Two `adds` on one node are the flag *both add
to it*, and its usual answer is **both, at the merge**. In the preset `balanced` nobody is even asked: the flag is parked by itself
(the row `both-add = "show"`, [`05`](05-situations-and-settings.md) §2).

**2. Nobody waits.** A parked flag makes no need. Both units work to the end, in parallel.

**3. Whoever lands second gets a merge leaf.** When one unit lands and the other is still open, the core adds one leaf to the open
unit:

```
 Refund an order
 ├ 1 …                                                        ✓
 ├ 2 …                                                        ✓
 └ ⇄ merge main into refunds                                  ○ ready      type = "merge"
       ✎ api/app.py::create_app     keep both: yours "register the refunds router",
                                    on main since 3fa9c1e "register the discounts router" (4.1, Add discount codes)
       check: the unit's
```

| The merge leaf | Rule | Why |
|---|---|---|
| is made | by the core, **once for a landing and an open unit**, when that unit must bring main in: it has a parked flag whose other side landed · or main changed a node it writes · or something it needs is on main now. One leaf for all of it | it is real work with a real owner; a note in a log would be forgotten |
| its touches | a `changes` on each parked node, the `why` written by the core from **both sides' whys** | whoever does the merge reads what each side meant, without opening either plan |
| its brief | *"Merge `main` into `refunds`. In `create_app`, keep both."* and the two whys. `LEAVE`: everything else | a cold agent can do it |
| who does it | the unit's agent with `next`, like any leaf. If the unit has none: it is ready for anyone, and in *Your turn* when the settings say so (`merge-needed`, by default `agent`) | |
| it is done when | the branch contains main's commit, the unit's check passes, and **nothing was lost** (below) | |
| it is reviewed | like any leaf: planned and as built, on that one node. You see `create_app` with both lines | a merge is where code is lost quietly; here it is a row in a review |
| it is not needed | when you merge the branch yourself (a pull request, by hand): once the unit has landed, an open merge leaf is closed by the core, *merged outside* | V-NOC never merges for you, and never stands in the way of your own merge |

**4. Nothing lost, nothing doubled.** A merge that git calls clean is not proof: it can take one side, and it can apply the same
line twice ([`../research/02`](../research/02-methods.md)). The core checks both, on the node:

| Check | How | If it fails |
|---|---|---|
| **nothing lost** | every line the landed unit added to that node (read from main: the node before that unit landed, and after) is in the merged node | `merge-lost`, always yours: *"the merge dropped `app.register_blueprint(discounts_router)` from `create_app`"* |
| **nothing doubled** | a line that both sides added, the same text, is in the merged node once | `merge-doubled`, shown: *"`register(posts_router)` is in `create_app` twice"*. It may be right; review opens on it |

Both run for every node that two units added to, **also when you made the merge yourself** and no merge leaf was worked: then
they run when the second unit lands. What the two additions mean together (two routes on one path) is not something the core
can read; that is what the merge leaf's check is for.

**5. Said adds, and changed.** If one side did more than add (it reordered `create_app`, it renamed an argument), as built sees it
when that leaf is finished ([`01`](01-task-and-touch.md) §3): its touch becomes `changes`, the parked flag wakes as *both change
it*, and it is settled like one, while there is still time.

| Rule | Why |
|---|---|
| *both, at the merge* may also be given to a *both change it* flag, by you: "they change two different ends of a long function" | your judgement; the merge leaf and its two checks then cover it the same way |
| it is not offered for *used while removed* | there is no "both" |
| three units on one node: each one that lands gives a merge leaf (or one more touch on the open merge leaf) to those still open | the same rule, applied again |
| an experiment's parked flags are asleep like its others (§5) | |
| with no git there is no merge: the flag is shown and nothing more | |

What this is not: V-NOC resolving a conflict. It does not merge, and it does not edit code. It makes sure the merge **has an owner,
a brief, a check and a review**, and that both sides' words are in front of whoever does it.

### When the first one lands: now, at the end, or not now

**One landing, one message.** A landing can be noticed four ways: something you need is on main now (`behind-main`), main
changed a node you write (`main-moved`), a parked flag's other side landed, and after the merge the node is not what you planned
against (`changed-under`). All four ask for one `git merge`. So the open unit gets **its merge leaf and nothing else**, and the
rest are lines in its brief:

```
 ⇄ merge main into add-comment                                 ready · first
   WHY        add post landed (3fa9c1e)
   GIVES      2.1 and 2.3 are ready after it: Post and get_post are on main        ← what you needed from main
   KEEP BOTH  ✎ blog/api/app.py::create_app                                        ← the parked flag
                yours: "register the comment router" · theirs: "register the post router"
   WHEN       now: you have not written create_app yet                             ← the answer to main-moved
   CHECK      pytest
```

| Rule | Why |
|---|---|
| `main-moved` is the name of the question *now, at the end, or not now*. It is asked **in** the merge leaf, not beside it | one act, said once |
| finishing the merge leaf answers `changed-under` and `read-changed` on the nodes it names, as *still right*, with the merge as the why | the agent just read both sides to merge them |
| alone, each still works: a hand edit is `changed-under`; a need on main with nothing else to bring in is `behind-main` | they are joined only where they were four names for one act |


Two agents update the same node (a file, or a function), and one of them is merged. Should the second be
told to bring the new change in, or go on without it? It is a decision:

It is one situation, **`main-moved`**: a unit landed, and main now has a change to a node that an open unit also writes (whether
the flag was parked, settled, or never raised because the first change was not planned). It has three answers:

| Answer | What happens | It is right when |
|---|---|---|
| **now** | the merge leaf is put **before** the open unit's next leaf. The agent brings main in first, runs the check, then goes on | the open unit has **not yet written** that node. Every line written on the old version makes the merge worse |
| **at the end** | the merge leaf is the unit's last leaf | the open unit **has written** that node already. The conflict is what it is; stopping in the middle gains nothing |
| **not now** | nothing, with a line of why. Asked once more when the unit's last leaf is finished | an experiment · a unit you are about to drop · the change on main is in a part of the node this unit does not care about |

What is picked when nobody decides, and what an agent's proposal starts from:

| The open unit's leaf on that node is | Picked |
|---|---|
| `todo`: not started | **now**: that leaf gets a need on the merge leaf |
| `doing` | **at the end**. Its agent is told at once (it is also the drift `changed-under`, [`04`](04-drift-and-as-built.md) §3) and may say **now** |
| `review`, `done` | **at the end** |
| a read only | no merge leaf. It is the drift `read-changed`: *still right*, or bring it in |

Who decides is the row `main-moved` of the table ([`05`](05-situations-and-settings.md) §2): by default the agent, starting from
the pick above; in `hands-on`, you.

| Rule | Why |
|---|---|
| **how main is brought in is a setting with three values:** `[tasks] bring-in = "merge"` (the default: the late one merges main and resolves) \| `"rebase"` \| **`"ask"`** (you are asked each time, with both commands). | a rebase writes the branch's commits again. The commit each leaf was taken at and finished at no longer exist, so as built can no longer say which **leaf** changed a node, only which unit. With `rebase` the core finds the new start of the branch by itself and shows the nodes on the unit |
| V-NOC runs neither. The merge leaf's brief has the command | it never changes your branches |
| a unit that lands while another is `doing` on the same node tells that agent within one tool use (the hook) or at its next command (the inbox) | [`../agents/01`](../agents/01-reaching-the-agent.md) |

## 5. Experiments

An experimental task touches nodes other branches need. It must not force checks on them, because it may never be
merged; and its state must be tracked.

**A unit can be an experiment** (D15): `experiment = true` in its `task.toml`. It is asked for when the plan is made
(`vnoc task plan --experiment`), or switched on a unit that nobody has started.

| For an experiment | Rule | Why |
|---|---|---|
| **its flags against other units** | computed, and **asleep**: not in *Your turn*, no `!` on the other unit, never `you` or `confirm` for anyone. On the experiment's own row: `would meet 2` | the others must not wait for a thing that may be thrown away. You still see what keeping it would cost |
| **its ghosts** | drawn dashed with the mark `experiment`; found in search with the same mark | |
| **a read of its ghost by another unit** | a need is **not** computed. `plan` answers: *"`find_discount` is planned by an experiment (k9d1). It may never exist."* The other unit's leaf gets the situation `needs-experiment` (by default: shown to you) | a real unit must not hang on a spike |
| **inside the experiment** | everything as in any unit: the order of §2, the needs between its leaves, the check, as built, drift | your "in the same task, conflicts should be registered" |
| **drift** against it | told to its agent only, never to you (its preset is `hands-off` unless you set another, [`05`](05-situations-and-settings.md) §3) | an experiment should not fill your list |
| **two experiments** that meet | asleep on both | |

**Its states.** An experiment is a normal unit with one more thing to decide at the end.

```
 proposed ─▶ todo ─▶ doing ─▶ review ─┬─▶ Keep  ─▶ a normal unit: its flags wake up, all at once, in Your turn
                                      │            the units that read its ghosts get their needs
                                      └─▶ Drop  ─▶ dropped, with a line of why. Its ghosts and asleep flags go
                                                   its branch and worktree are left alone: they are yours to delete
```

| Rule | Why |
|---|---|
| **Keep** and **Drop** are yours, at any time, not only at the end | you may know after two leaves |
| Keep is refused while it has a flag of the kind `used-while-removed` awake against a `doing` leaf of another unit, until that one is settled first | the one flag that cannot wait |
| a review of an experiment's leaf says `experiment` on top; passing its leaves does not keep it | "the code is fine" and "we want this" are two decisions |
| an experiment cannot be *landed*. If its branch is merged to main while it is still an experiment, that is a situation, `experiment-merged`: by default you are asked to Keep it | the code says it was kept; the plan should agree |

Next: [`04-drift-and-as-built.md`](04-drift-and-as-built.md)
