# 29 · model 03. Needs, flags, experiments

```
needs, flags, experiments
├── 1. needs                    where they come from · only what is used · what a parent waits for
│                               when one is met · taken from their branch · landed
├── 2. where a task is worked   the worker's choice, recorded · one place, two places · what you control
├── 3. flags: two tasks meet    five kinds · nodes inside nodes · which two touches make which flag · the answers
├── 4. both, at the merge       two tasks that must write one node · nothing lost, nothing doubled
│                               one landing, one message
└── 5. experiments              asleep flags · Keep · Drop
```

## 1. Needs

A need: this task cannot start before that one.

| Comes from | Example | Stored? |
|---|---|---|
| **a ghost**: a leaf reads or changes a node another leaf creates | 2.3 reads `find_discount`; 1.2 creates it | no: computed |
| **what is not planned yet**: a leaf reads a node that a task will create, and that task is still a draft | 2.1 reads `Post`, `from` the draft *add post* | the `from` on the touch, until a leaf creates the node. Then it is the row above |
| **a removal**: a leaf removes a node that another open task reads, changes or names ([`01`](01-task-and-touch.md) §3) | the removal after its users | no: computed |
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
| **the split answers each expected node, one of three ways:** it creates it, as named · it gives it under another name or place (`gives`, with a why: the reader follows, [`02`](02-ghosts-and-new-code.md) §1) · it says it will not exist (`not-given`, with a why: the reader's read is deleted, and the log's `touch removed` keeps the why). A split that leaves one unanswered is refused, each one named | the one who splits knows; the one who waits must not find out a week later |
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
| *landed*, and the asker's branch is older than that | met | **not met**: it is brought in when main is (§4) |

"Landed" is not "you have it": a branch that is behind does not have the code yet.

**A leaf in hand whose need stops being met** (its plan gained a read of something not built; what it read was opened again): its
holder is told in one line, at once. `finish` is refused until the need is met, and names it. An agent holds one leaf at a time
([`../agents/02`](../agents/02-commands.md) §8), so it either keeps the leaf and goes on with what does not need the missing node,
or hands it back (`hand-back --why waiting`: it is `todo` again, waiting, and the agent keeps what it holds above it) and takes the next ready leaf.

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
| a task that is taken when what it needs is finished on another branch **starts from that branch**, under the same question | "branch from the post branch": the same thing, at the start |
| V-NOC runs neither. The brief has the command | it never changes your branches |
| **what is taken is a commit.** The mark stays the only thing that makes one ([`00`](00-one-rule.md) §4): `plan`'s answer names every leaf that a task elsewhere in the plan waits for and that has no commit point of its own: *"1.1 is needed by 2.1 (add comment) and is committed only with 1. Put `commit` on it to give it early."* | git merges only what is committed. Whoever writes the plan decides; a planner that forgets is told |
| **the taker lands after the giver**, and that order is computed and shown on both: `add comment · lands after add post` | its branch holds their commits |
| if the needed leaf is opened again after it was taken, the taker's leaves that read it have the drift `read-changed` or `changed-under`, and the brief says *take it again* | [`04`](04-drift-and-as-built.md) §3 |
| if the giver is dropped or never lands: the situation `giver-gone` on the taker: *built on what did not land* | the one risk of this, said when it happens |
| **what came in with their branch is not the taker's work**: as built leaves out the nodes that the taken commits changed | else all of *add post* shows as *not in the plan* of *add comment* **[check]** TK13: the taken commits are known by `git merge-base` |

The other way stays open and is sometimes better: when three features need `Post`, cut it out as a task of its own that lands
first.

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
The leaf's `finish` keeps the hash of each node the leaf wrote (§4 of [`04`](04-drift-and-as-built.md)); to tell the two cases apart,
the kept hash must also be searched for in main's history of that file, which was not measured.

Which branch is "main": `[tasks] main` in `vnoc.toml`, else the branch `origin/HEAD` points at, else `main`, else `master`.

## 2. Where a task is worked

**The agent or the person decides where a task is worked, and the claim records it** ([`00`](00-one-rule.md) §4). The plan does
not say it, and the core does not control it.

| A task can be worked | You get | You do not get |
|---|---|---|
| on a branch of its own, in a worktree of its own | two pieces of work at the same time; everything in this file | |
| on a branch of its own, in this checkout | a branch for each piece of work; *landed* when the branch is merged | two at once: the checkout is on one branch at a time |
| in this checkout, on the branch it is on | no git act at all; it is how a project with no git works | a branch of its own: the task's work is told from the rest by the hashes kept at each `finish`, and its review is against the commit it started at |

| Rule | Why |
|---|---|
| **a place is a worktree and its branch.** The claim keeps both, as they were when `next` or `take` was run | read, never chosen |
| **the core makes no branch and no worktree, switches none, and refuses no place.** A brief may have the command | it never changes your branches, and it does not decide how you work |
| `branch` on a task, or on one above it, is a line of the brief: *this work is meant for the branch `search`*. Nothing checks it | [`00`](00-one-rule.md) §4 |
| **two tasks in one place** are worked one after the other, in the plan's order. Nobody is asked anything | one checkout, one line of work |
| **two tasks in two places** that touch one node meet: §3 | |
| a claim on a task covers everything under it. Whoever asks for a leaf under a held task is told who has it | [`00`](00-one-rule.md) §8, S5 |
| a worktree that holds a claim and is now on another branch than the claim's is a situation, `off-branch`: shown | the record no longer says where the work is |

**What you control**: what runs at the same time, and what runs one after another.

| You want | You do |
|---|---|
| two things at the same time | take them in two places: two worktrees, two agents. The tree says where the two meet before you start (§3) |
| one after the other | the order of the plan (`move`): `next` follows it |
| one after the other, where the code says so | nothing: a read is the need. `need`, for what the code cannot say |
| one piece early, because others wait | nothing: `next` takes first what others wait for |
| at most so many agents at once | not in the plan: you start the agents. A limit belongs with `run`, phase 4 |

## 3. Flags: two tasks meet

A flag is a meeting that is **planned**; a drift ([`04`](04-drift-and-as-built.md) §3) is the same meeting when it has
**happened**. They are one table, with five families ([`00`](00-one-rule.md) §5), and both are answered with one command
([`05`](05-situations-and-settings.md) §6).

Computed from every pair of open leaves that meet on a node and are not already in order by a need. *Open* is `proposed`,
`todo`, `doing`, `review`, and `done` until landed. It is shown on both leaves and added up on every parent: *add post and add
comment meet on 2 nodes*.

**A flag is a question only while both of its tasks are in hand in two places** ([`00`](00-one-rule.md) §5, C10). Before that it
is information: it says which pieces of a plan can be worked at the same time, and where they would meet. Anyone may answer
one early.

| Flag | The situation's name | When |
|---|---|---|
| **both change it** | `both-change` | two writes on one node, at least one of them a `changes` (for a node inside the other: below) |
| **both add to it** | `both-add` | two `adds` on one node; or two `creates` inside one file or class, which each add to it. **Mild**: §4 |
| **read while changed** | `read-while-changed` | one reads what the other writes |
| **both create it** | `both-create` | two `creates` on one **named** address. (Two tasks that each write a node into one missing file, that no task creates: no flag. Each creates the file if it is not there, and the merge joins them) |
| **used while removed** | `used-while-removed` | one removes what the other reads or changes |

A flag never stops anyone by itself, except where the settings say `you` or `confirm` for it ([`05`](05-situations-and-settings.md)).

Which two touches, of two tasks, on one node, make which flag:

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

| Task A | Task B | |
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
| **both, at the merge** | nobody waits. The flag is *parked*, and comes back as a line of the message to whoever lands second (§4) |

Later (phase 5): *one task for both* and *ask the agents*.

| Rule | Why |
|---|---|
| an answer is kept with who gave it and a line of why, in the store's `answers.jsonl` | a settled thing stays settled |
| a flag comes back only when one of its two touches changes: the role, the node, the `why` | a settled thing is asked again only when what it was about has changed |
| who may answer is not a rule of the model: it is the settings table. An agent **proposes** an answer with a reason (`vnoc task answer <q> <option> --why "…"`); the table says whether that closes the flag (`agent`), waits for your click (`confirm`), or is only a note under your choice (`you`) | [`05`](05-situations-and-settings.md) |

## 4. Both, at the merge

Two features are built in two places, each on its own branch. Each adds an API service, and each must register its route **in
the same function**.

```
 Add discount codes   (branch discount-codes)        Refund an order   (branch refunds)
 4.1 + api/discounts.py::discounts_router            2.1 + api/refunds.py::refunds_router
 4.2 ⊕ api/app.py::create_app                        2.2 ⊕ api/app.py::create_app
       "register the discounts router"                     "register the refunds router"
```

Treated as *both change it*, none of the answers fits:

| Answer | Why it is wrong here |
|---|---|
| this one first | the refunds work waits for discount codes to land, for one line. The two features have nothing to do with each other |
| no effect | not true: on two branches, two lines are added at the same place, and git will stop at the merge with a conflict nobody was told about |
| settle it now | there is nothing to settle now. Each branch is right by itself. **The meeting happens at the merge, so that is where it is resolved** |

So:

**1. The plan says so.** Both touches are `adds` ([`01`](01-task-and-touch.md) §3). Two `adds` on one node are the flag *both add
to it*, and its usual answer is **both, at the merge**. In the preset `balanced` nobody is even asked: the flag is parked by itself
(the row `both-add = "show"`, [`05`](05-situations-and-settings.md) §2).

**2. Nobody waits.** A parked flag makes no need. Both work to the end, in parallel.

**3. Whoever lands second is told, once.** When one side lands and the other is still open in another place, the holder of the
open task gets one message (below). No task is made for it: the merge is the holder's act, or yours.

**4. Nothing lost, nothing doubled.** A merge that git calls clean is not proof: it can take one side, and it can apply the same
line twice ([`../research/02`](../research/02-methods.md)). The core checks both, on the node, when the second side has main's
commit in its branch, and again when it lands:

| Check | How | If it fails |
|---|---|---|
| **nothing lost** | every line the landed side added to that node (read from main: the node before it landed, and after) is in the merged node | `merge-lost`, always yours: *"the merge dropped `app.register_blueprint(discounts_router)` from `create_app`"* |
| **nothing doubled** | a line that both sides added, the same text, is in the merged node once | `merge-doubled`, shown: *"`register(posts_router)` is in `create_app` twice"*. It may be right; review opens on it |

What the two additions mean together (two routes on one path) is not something the core can read; that is what the task's check
is for.

**5. Said adds, and changed.** If one side did more than add (it reordered `create_app`, it renamed an argument), as built sees it
when that leaf is finished ([`01`](01-task-and-touch.md) §3): its touch becomes `changes`, the parked flag wakes as *both change
it*, and it is settled like one, while there is still time.

| Rule | Why |
|---|---|
| *both, at the merge* may also be given to a *both change it* flag, by you: "they change two different ends of a long function" | your judgement; the two checks then cover it the same way |
| it is not offered for *used while removed* | there is no "both" |
| three pieces of work on one node: each one that lands gives a message to those still open | the same rule, applied again |
| an experiment's parked flags are asleep like its others (§5) | |
| with no git there is no merge: the flag is shown and nothing more | |

What this is not: V-NOC resolving a conflict. It does not merge, and it does not edit code. It makes sure that both sides' words
are in front of whoever does the merge, and that what the merge did to the node is checked.

### One landing, one message

A landing can be noticed four ways: something you need is on main now (`behind-main`), main changed a node you write
(`main-moved`), a parked flag's other side landed, and after the merge the node is not what you planned against
(`changed-under`). All four ask for one `git merge`. So the holder of each open task that must bring main in gets **one message**,
and the four are its lines:

```
 ✉ add post landed (3fa9c1e): bring main into add-comment
   GIVES      2.1 and 2.3 are ready after it: Post and get_post are on main        ← what you needed from main
   KEEP BOTH  ✎ blog/api/app.py::create_app                                        ← the parked flag
                yours: "register the comment router" · theirs: "register the post router"
   WHEN       now: you have not written create_app yet                             ← the advice for main-moved
   HOW        git merge main
```

| Rule | Why |
|---|---|
| **it is a message, not a task and not a question.** It is read first by the holder (the inbox, [`../agents/01`](../agents/01-reaching-the-agent.md) §2), and it is in the brief of a task nobody holds, when it is taken | one `git merge` is one act, said once. When to do it is the worker's choice |
| **WHEN is advice, computed:** *now*, while the open task has not written the node (every line written on the old version makes the merge worse) · *at the end*, once it has (the conflict is what it is; stopping in the middle gains nothing) | it is what a careful person would do; nothing holds the task either way |
| **it is over when the branch has main's commit**: read from git. The drifts it named (`changed-under`, `read-changed`) are then looked at against the merged code, like any drift | nobody says "merged" |
| **HOW is a setting:** `[tasks] bring-in = "merge"` (the default) or `"rebase"`. The line has the command; V-NOC runs neither | a rebase writes the branch's commits again: the commit each leaf was taken at and finished at no longer exist, so a team that rebases says so once |
| alone, each still works: a hand edit is `changed-under`; a need on main with nothing else to bring in is `behind-main` | they are joined only where they were four names for one act |
| work that lands while a task is `doing` on the same node tells that holder within one tool use (the hook) or at its next command (the inbox) | [`../agents/01`](../agents/01-reaching-the-agent.md) |

## 5. Experiments

An experimental task touches nodes other branches need. It must not force checks on them, because it may never be
merged; and its state must be tracked.

**A task can be an experiment** (D15): `experiment = true` on it, or on a task above it ([`00`](00-one-rule.md) §7). The kind
`spike`, as V-NOC writes it, brings it. It is asked for when the plan is made (`vnoc task plan --experiment`), or switched on a task that nobody has
started.

| For an experiment | Rule | Why |
|---|---|---|
| **its flags against other work** | computed, and **asleep**: not in *Your turn*, no `!` on the other task, never `you` or `confirm` for anyone. On the experiment's own row: `would meet 2` | the others must not wait for a thing that may be thrown away. You still see what keeping it would cost |
| **its ghosts** | drawn dashed with the mark `experiment`; found in search with the same mark | |
| **a read of its ghost from outside it** | a need is **not** computed. `plan` answers: *"`find_discount` is planned by an experiment (k9d1). It may never exist."* The reading leaf gets the situation `needs-experiment` (by default: shown to you) | real work must not hang on a spike |
| **inside the experiment** | everything as in any task: the plan's order, the needs between its leaves, the check, as built, drift | your "in the same task, conflicts should be registered" |
| **drift** against it | told to its agent only, never to you (its preset is `hands-off` unless you set another, [`05`](05-situations-and-settings.md) §3) | an experiment should not fill your list |
| **two experiments** that meet | asleep on both | |

**Its states.** An experiment is a normal task with one more thing to decide at the end.

```
 proposed ─▶ todo ─▶ doing ─▶ review ─┬─▶ Keep  ─▶ a normal task: its flags wake up, all at once, in Your turn
                                      │            the tasks that read its ghosts get their needs
                                      └─▶ Drop  ─▶ dropped, with a line of why. Its ghosts and asleep flags go
                                                   its branch and worktree are left alone: they are yours to delete
```

| Rule | Why |
|---|---|
| **Keep** and **Drop** are yours, at any time, not only at the end | you may know after two leaves |
| Keep is refused while it has a flag of the kind `used-while-removed` awake against a `doing` leaf outside it, until that one is settled first | the one flag that cannot wait |
| a review of an experiment's leaf says `experiment` on top; passing its leaves does not keep it | "the code is fine" and "we want this" are two decisions |
| an experiment cannot be *landed*. If its branch is merged to main while it is still an experiment, that is a situation, `experiment-merged`: by default you are asked to Keep it | the code says it was kept; the plan should agree |

Next: [`04-drift-and-as-built.md`](04-drift-and-as-built.md)
