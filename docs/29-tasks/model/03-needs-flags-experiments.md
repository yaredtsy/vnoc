# 29 · model 03. Needs, flags, experiments

```
needs, flags, experiments
├── 1. needs                    where they come from · only what is used · what a parent waits for
│                               when one is met · taken from their branch · landed
├── 2. inside a root            a sequence, computed · sequence and parallel · what you control
├── 3. flags, between roots     five kinds · which two touches make which flag · the answers
├── 4. both, at the merge       two roots that must write one node · the merge leaf · nothing lost
│                               when the first one lands: bring it in now, at the end, or not now
└── 5. experiments              asleep flags · Keep · Drop
```

## 1. Needs

A need: this task cannot start before that one. The playground's three sources (01 §5), and one more.

| Comes from | Example | Stored? |
|---|---|---|
| **a ghost**: a leaf reads or changes a node another leaf creates | 2.3 reads `find_discount`; 1.2 creates it | no: computed |
| **what is not planned yet**: a leaf reads a node that a task will create, and that task is still a draft | 2.1 reads `Post`, `from` the draft *add post* | the `from` on the touch, until a leaf creates the node. Then it is the row above |
| **order inside a root** (§2): two leaves of one root write one node, or into one new file | 1.2 after 1.1 | no: computed |
| **an answer** to a flag: *this one first* | B.1 needs 2.3 | yes, with the answer |
| **you**, by hand | "not before legal says yes" | yes, in `task.toml` |

A loop is refused when it is made, with the loop named (the playground's rule).

**Only what is used.** Yours, 2026-12-02: *for blocking, only the needed tasks are tracked. Comment does not add post as a
blocker. Somewhere in comment a subtask adds "create a post" as a blocker: something it will use.*

| Rule | Why |
|---|---|
| **a need is on the task that gives what is used, and on nothing wider** | "add comment needs add post" holds five leaves for the sake of two. It was the rough need of story 1 ([`../stories/03`](../stories/03-story-1-post-and-comment.md), finding 3), and it is not written any more |
| it comes from what a leaf **reads**: nobody types it | a read of `Post` is the need on whoever creates `Post` |
| **when the giver is still a draft**, the read says which task will give it: `from = "<task>"`. The need is on that draft | a feature can be split while what it uses is not split yet (finding 1). Without `from`, a read of a node nothing creates is refused, and the refusal names the drafts that could |
| **when that draft is split, the need moves down** to the leaf that creates the node, by itself | the layers: a need is as sharp as the plan under it |
| if the split creates no such node, its answer says so and must be answered: *"2.1 (add comment) expects `Post` from here"*: name the node that is it (the reader follows, [`02`](02-ghosts-and-new-code.md) §1), or say it will not exist (the reader's touch is `gone`) | the one who splits knows; the one who waits must not find out a week later |
| a need typed by hand stays, for what the code cannot say | "not before legal says yes" |

**What a parent waits for.** Computed, with the rule a parent has for everything: **a parent's needs are the needs under it that
point outside it, added up.** At every level the same.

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
| a parent with something ready under it is not only *waiting*: the row has both counts | story 1, finding 2: one ready leaf was hidden |
| a draft shows the needs its reads' `from` give, the same way | |
| the other side shows it too: `1.1 + Post · 2.1 waits for this` | whoever holds *add post* sees what to do first; `next` already takes first what others wait for ([`02`](02-ghosts-and-new-code.md) §5) |
| on the canvas and in the structure the ghost says who reads it; a selected task lights what it waits on | [`../screens/01`](../screens/01-first-screens.md) |

**When is a need met?** One rule, and it is the ghost rule used again:

> A need on a leaf is met, for whoever asks, when **the nodes that leaf writes are in the code where the asker works**, as that leaf left them.

| The needed leaf is | The asker works on the same branch | on another branch |
|---|---|---|
| `todo`, `doing` | not met | not met |
| `review`, `done` | **met**: the code is under its hands | not met: the ghost is *on a branch* |
| *landed*, and the asker's branch has main's commit | met | **met** |
| *landed*, and the asker's branch is older than that | met | **not met**, and the brief says: *"`find_discount` is on main since `3fa9c1e`. Your branch is behind: merge main."* |

This is K18 with its hole closed (crack 8): "landed" did not mean "you have it".

**Taken from their branch.** Story 1, finding 4, and yours of 2026-12-02 (*meet them half way: branch from the post branch, or
something*). The table above makes a leaf on another branch wait until the **whole** of the other feature has landed: a need on
one leaf became a need on all of it. The rule's own sentence asks for less: the nodes must be in the code where the asker works.
So there is a third way to have them.

| The needed leaf is | The asker, on another branch |
|---|---|
| `review` or `done`, not landed | **can take it**: the brief says *"`Post` is finished on `add-post` @ `c1f0a2e` (1.1). To have it: `git merge add-post`. You then land after add post."* |
| and the asker's branch has that commit | **met** |

| Rule | Why |
|---|---|
| **met is read from the code**: the node, where the asker works, has the hash the needed leaf left at its finish | the same check for a merge, a branch started from theirs, or a landing. Nothing is told |
| a unit that starts when what it needs is finished on another branch **starts from that branch** | "branch from the post branch": the same thing, at the start. The brief of its first leaf says from where |
| V-NOC runs neither. The brief has the command | it never changes your branches |
| **the taker lands after the giver**, and that order is computed and shown on both units: `add comment · lands after add post` | its branch holds their commits |
| whether an agent may do it without asking is the row `unreviewed-need` | it **is** building on a leaf you have not passed, on another branch. No new row |
| if the needed leaf is opened again after it was taken, the taker's leaves that read it have the drift `read-changed` or `changed-under`, and the brief says *take it again* | [`04`](04-drift-and-as-built.md) §3. Nothing new |
| if the giver is dropped or never lands: the situation `giver-gone` on the taker: *built on what did not land* | the one risk of this, said when it happens |
| **what came in with their branch is not the taker's work**: as built leaves out the nodes that the taken commits changed | else all of *add post* shows as *not in the plan* of *add comment* **[check]** TK13: the taken commits are known by `git merge-base` |

The other way stays open and is sometimes better: when three features need `Post`, cut it out as a unit of its own that lands
first.

Building on a leaf that is in `review` and not yet passed is allowed by default, and it is a situation, `unreviewed-need`, so the
settings table can forbid it (ask A6, [`05`](05-situations-and-settings.md)).

**Landed** is read from the code, not from a commit's hash: a done leaf is landed when every node it wrote is on the main branch
with the hash the leaf left it with, or was changed there *after* (git's log of the file says which). A squash merge lands a leaf;
a commit that never reaches main by its hash does not matter. **[check]** TK0: the cost of this for 50 done leaves. If it is too slow,
landed is asked once per leaf and recorded, as a tour's check is (tours D8).

Which branch is "main": `[tasks] main` in `vnoc.toml`, else the branch `origin/HEAD` points at, else `main`, else `master`.

## 2. Inside a root

**One root is worked on one branch, in one worktree, by one agent at a time** (D12). Its leaves run in the plan's order.

A *root* here, and everywhere in this folder, is **a unit**: a task with the mark `unit`, or, when nothing under a top task has
the mark, that top task ([`00`](00-one-rule.md) §4). A task above units is never worked: it holds words and rules.

Your question 7: conflicts inside the same task should be registered. They are, as an **order**:

| Two leaves of one root | Computed |
|---|---|
| both write one node (2.1 adds a field to `OrderRequest`, 2.4 adds another) | the later needs the earlier. The tree shows `after 2.1` |
| both write into one file that does not exist yet | both wait for the leaf that creates the file ([`02`](02-ghosts-and-new-code.md) §2); between the two, the same |
| one removes what the other reads or changes | the reader or changer comes first; if the plan's order says otherwise, `plan` **refuses** it: *"3.2 changes `hello`, which 1.4 removes before it."* |
| one writes a node, the other writes its file or folder | the same as writing one node |

Nothing to settle, nobody is asked: inside one root an order is always the right answer, and the plan already has one.

**Sequence and parallel.** Your question 12.

| | Where | In the first build |
|---|---|---|
| **sequence** | inside a root: leaf after leaf, on one branch | yes. `next` gives the first ready leaf in the plan's order (after the rule of [`02`](02-ghosts-and-new-code.md) §5: what others wait for goes first) |
| **parallel** | between roots: each in its own worktree | yes |
| **parallel inside a root**: two agents, two worktrees, one root | | **no.** It needs a branch per part, a merge between them, and flags inside a root. The plan's own answer is easier: make the two parts two roots, and say `needs` where one uses the other's code |

**What you control.** Your question of 2026-12-02: is there a way to say what runs at the same time and what runs one after
another?

| You want | You do |
|---|---|
| two things at the same time | make them two units: each has its own branch and its own agent |
| one after the other, in one unit | the order of the plan (`move`) |
| one after the other, across units | nothing, where the code says it: a read is the need. `need`, for what the code cannot say |
| part of a unit early, because others wait | nothing: `next` takes first what others wait for |
| at most so many agents at once | not in the plan: you start the agents. A limit belongs with `run`, phase 4 |

A claim on a root covers all of it (the playground, 08 §2). A second agent that asks for a leaf of a held root is told who has it.

**One worktree holds one root at a time.** `next <root>` in a worktree that holds another root is refused, with who and what:
two roots on one branch would mix their changes, and as built could not say which root changed what. A worktree is free again
when its root is done, handed back, or dropped.

## 3. Flags, between roots

A flag is a meeting that is **planned**; a drift ([`04`](04-drift-and-as-built.md) §3) is the same meeting when it has
**happened**. They are one table, with five families ([`00`](00-one-rule.md) §5), and both are answered with one command
([`05`](05-situations-and-settings.md) §6).

Computed from every pair of open leaves under **different roots** that meet on a node and are not already in order by a need.
*Open* is `proposed`, `todo`, `doing`, `review`, and `done` until landed.

| Flag | The situation's name | When |
|---|---|---|
| **both change it** | `both-change` | two writes on one node, at least one of them a `changes`, or one inside the other (a function and its file) |
| **both add to it** | `both-add` | two `adds` on one node; or two `creates` inside one file or class, which each add to it. **Mild**: §4 |
| **read while changed** | `read-while-changed` | one reads what the other writes |
| **both create it** | `both-create` | two `creates` on one **named** address. (Two roots that each need one missing file for different nodes in it: that is *both add to it*, on the file) |
| **used while removed** | `used-while-removed` | one removes what the other reads or changes |

A flag never stops anyone by itself, except where the settings say `you` or `confirm` for it ([`05`](05-situations-and-settings.md)).

Which two touches, of two roots, on one node, make which flag:

| | **reads** | **adds** | **changes** | **removes** |
|---|---|---|---|---|
| **reads** | — | — | read while changed | used while removed |
| **adds** | — | **both add** | both change | used while removed |
| **changes** | read while changed | both change | both change | used while removed |
| **removes** | used while removed | used while removed | used while removed | — (the second finds it gone: *nothing to do*) |

`creates` is not in the table: on its own address it meets only another `creates` (*both create*); on the file or class it is put
into, it is an `adds`.

**The answers of the first build.** Three of the playground's five (K7), and one new:

| Answer | Effect |
|---|---|
| **this one first** / **that one first** | a need between the two leaves; the flag is closed. Whoever is second gets the first one's code by the rule of §1 |
| **no effect** | closed; nothing changes |
| **both, at the merge** | nobody waits. The flag is *parked*, and comes back as work for whoever lands second (§4) |

Later (phase 5): *one task for both* and *ask the agents*.

| Rule | Why |
|---|---|
| an answer is kept with who gave it and a line of why, in the store's `answers.jsonl` | a settled thing stays settled |
| a flag comes back only when one of its two touches changes: the role, the node, the `why` | the playground's rule |
| who may answer is not a rule of the model: it is the settings table. An agent **proposes** an answer with a reason (`vnoc task answer <q> <option> --why "…"`); the table says whether that closes the flag (`agent`), waits for your click (`confirm`), or is only a note under your choice (`you`) | D17 |

## 4. Both, at the merge

Your second edge case of 2026-12-01. Two roots build two features, each on its own branch. Each adds an API service, and each must
register its route **in the same file**. Or each creates a function that the same existing function must call.

```
 Add discount codes   (branch discount-codes)        Refund an order   (branch refunds)
 4.1 + api/discounts.py::discounts_router            2.1 + api/refunds.py::refunds_router
     ↳ list  ⊕ api/app.py::create_app                    ↳ list  ⊕ api/app.py::create_app
             "register the discounts router"                     "register the refunds router"
```

As the plan stood, this was *both change it*, and none of its answers fits:

| Answer | Why it is wrong here |
|---|---|
| this one first | the refunds root waits for discount codes to land, for one line. The two features have nothing to do with each other |
| no effect | not true: on two branches, two lines are added at the same place, and git will stop at the merge with a conflict nobody was told about |
| settle it now | there is nothing to settle now. Each branch is right by itself. **The meeting happens at the merge, so that is where it is resolved** |

So (D29, yours since 2026-12-01):

**1. The plan says so.** Both touches are `adds` ([`01`](01-task-and-touch.md) §3). Two `adds` on one node are the flag *both add
to it*, and its usual answer is **both, at the merge**. In the preset `balanced` nobody is even asked: the flag is parked by itself
(the row `both-add = "show"`, [`05`](05-situations-and-settings.md) §2).

**2. Nobody waits.** A parked flag makes no need. Both roots work to the end, in parallel.

**3. Whoever lands second gets a merge leaf.** When one root lands and the other is still open, the core adds one leaf to the open
root:

```
 Refund an order
 ├ 1 …                                                        ✓
 ├ 2 …                                                        ✓
 └ ⇄ merge main into refunds                                  ○ ready      type = "merge"
       ✎ api/app.py::create_app     keep both: yours "register the refunds router",
                                    on main since 3fa9c1e "register the discounts router" (4.1, Add discount codes)
       check: the root's
```

| The merge leaf | Rule | Why |
|---|---|---|
| is made | by the core, **once for a landing and an open unit**, when that unit must bring main in: it has a parked flag whose other side landed · or main changed a node it writes · or something it needs is on main now. One leaf for all of it | it is real work with a real owner; a note in a log would be forgotten |
| its touches | a `changes` on each parked node, the `why` written by the core from **both sides' whys** | whoever does the merge reads what each side meant, without opening either plan |
| its brief | *"Merge `main` into `refunds`. In `create_app`, keep both."* and the two whys. `LEAVE`: everything else | a cold agent can do it |
| who does it | the root's agent with `next`, like any leaf. If the root has none: it is ready for anyone, and in *Your turn* when the settings say so (`merge-needed`, by default `agent`) | |
| it is done when | the branch contains main's commit, the root's check passes, and **nothing was lost** (below) | |
| it is reviewed | like any leaf: planned and as built, on that one node. You see `create_app` with both lines | a merge is where code is lost quietly; here it is a row in a review |
| it is not needed | when you merge the branch yourself (a pull request, by hand): once the root has landed, an open merge leaf is closed by the core, *merged outside* | V-NOC never merges for you, and never stands in the way of your own merge |

**4. Nothing lost.** The classic mistake of a merge is to take one side. The core checks it: every line the landed root added to
that node (read from main: the node before that root landed, and after) must be in the node as the merge leaf leaves it. If one is
missing: the situation `merge-lost`, always yours: *"the merge dropped `app.register_blueprint(discounts_router)` from
`create_app`"*.

**5. Said adds, and changed.** If one side did more than add (it reordered `create_app`, it renamed an argument), as built sees it
when that leaf is finished ([`01`](01-task-and-touch.md) §3): its touch becomes `changes`, the parked flag wakes as *both change
it*, and it is settled like one, while there is still time.

| Rule | Why |
|---|---|
| *both, at the merge* may also be given to a *both change it* flag, by you: "they change two different ends of a long function" | your judgement; the merge leaf and *nothing lost* then cover it the same way |
| it is not offered for *used while removed* | there is no "both" |
| three roots on one node: each one that lands gives a merge leaf (or one more touch on the open merge leaf) to those still open | the same rule, applied again |
| an experiment's parked flags are asleep like its others (§5) | |
| with no git there is no merge: the flag is shown and nothing more | |

What this is not: V-NOC resolving a conflict. It does not merge, and it does not edit code. It makes sure the merge **has an owner,
a brief, a check and a review**, and that both sides' words are in front of whoever does it.

### When the first one lands: now, at the end, or not now

**One landing, one message** (D44, yours since 2026-12-02; story 1, finding 6). A landing used to reach an open unit four times:
`behind-main` (what you need is on main), `main-moved` (main changed a node you write), the merge leaf (a parked flag), and after
the merge `changed-under` (the node is not what you planned against). All four asked for one `git merge`. Now the open unit gets
**its merge leaf and nothing else**, and the other three are lines in its brief:

```
 ⇄ merge main into add-comment                                 ready · first
   WHY        add post landed (3fa9c1e)
   GIVES      2.1 and 2.3 are ready after it: Post and get_post are on main        ← was behind-main
   KEEP BOTH  ✎ blog/api/app.py::create_app                                        ← the parked flag
                yours: "register the comment router" · theirs: "register the post router"
   WHEN       now: you have not written create_app yet                             ← was main-moved
   CHECK      pytest
```

| Rule | Why |
|---|---|
| `main-moved` is still the name of the question *now, at the end, or not now*, and still a row of the table. It is asked **in** the merge leaf, not beside it | who decides did not change; how often it is said did |
| finishing the merge leaf answers `changed-under` and `read-changed` on the nodes it names, as *still right*, with the merge as the why | the agent just read both sides to merge them |
| alone, each still works: a hand edit is `changed-under`; a need on main with nothing else to bring in is `behind-main` | they are joined only where they were four names for one act |


Your question of 2026-12-01: two agents update the same node (a file, or a function); one of them is merged. Should the second be
told to bring the new change in, or go on without it? It needs a decision.

It is one situation, **`main-moved`**: a root landed, and main now has a change to a node that an open root also writes (whether
the flag was parked, settled, or never raised because the first change was not planned). It has three answers:

| Answer | What happens | It is right when |
|---|---|---|
| **now** | the merge leaf is put **before** the open root's next leaf. The agent brings main in first, runs the check, then goes on | the open root has **not yet written** that node. Every line written on the old version makes the merge worse |
| **at the end** | the merge leaf is the root's last leaf | the open root **has written** that node already. The conflict is what it is; stopping in the middle gains nothing |
| **not now** | nothing, with a line of why. Asked once more when the root's last leaf is finished | an experiment · a root you are about to drop · the change on main is in a part of the node this root does not care about |

What is picked when nobody decides, and what an agent's proposal starts from:

| The open root's leaf on that node is | Picked |
|---|---|
| `todo`: not started | **now**: that leaf gets a need on the merge leaf |
| `doing` | **at the end**. Its agent is told at once (it is also the drift `changed-under`, [`04`](04-drift-and-as-built.md) §3) and may say **now** |
| `review`, `done` | **at the end** |
| a read only | no merge leaf. It is the drift `read-changed`: *still right*, or bring it in |

Who decides is the row `main-moved` of the table ([`05`](05-situations-and-settings.md) §2): by default the agent, starting from
the pick above; in `hands-on`, you.

| Rule | Why |
|---|---|
| **how main is brought in is a setting with three values:** `[tasks] bring-in = "merge"` (the default: the late one merges main and resolves) \| `"rebase"` \| **`"ask"`** (you are asked each time, with both commands). Your answer of 2026-12-01: the one that merges late rebases, or resolves, or the user is prompted | a rebase writes the branch's commits again. The commit each leaf was taken at and finished at no longer exist, so as built can no longer say which **leaf** changed a node, only which root. With `rebase` the core finds the new start of the branch by itself and shows the nodes on the root |
| V-NOC runs neither. The merge leaf's brief has the command | it never changes your branches |
| a root that lands while another is `doing` on the same node tells that agent within one tool use (the hook) or at its next command (the inbox) | [`../agents/01`](../agents/01-reaching-the-agent.md) |

## 5. Experiments

Your question 6: an experimental task touches nodes other branches need; it must not force checks on them, because it may never be
merged; and its state must be tracked.

**A root can be an experiment** (D15): `experiment = true` in its `task.toml`. It is asked for when the plan is made
(`vnoc task plan --experiment`), or switched on a root that nobody has started.

| For an experiment | Rule | Why |
|---|---|---|
| **its flags against other roots** | computed, and **asleep**: not in *Your turn*, no `!` on the other root, never `you` or `confirm` for anyone. On the experiment's own row: `would meet 2` | the others must not wait for a thing that may be thrown away. You still see what keeping it would cost |
| **its ghosts** | drawn dashed with the mark `experiment`; found in search with the same mark | |
| **a read of its ghost by another root** | a need is **not** computed. `plan` answers: *"`find_discount` is planned by an experiment (k9d1). It may never exist."* The other root's leaf gets the situation `needs-experiment` (by default: shown to you) | a real root must not hang on a spike |
| **inside the experiment** | everything as in any root: the order of §2, the needs between its leaves, the check, as built, drift | your "in the same task, conflicts should be registered" |
| **drift** against it | told to its agent only, never to you (its preset is `hands-off` unless you set another, [`05`](05-situations-and-settings.md) §3) | an experiment should not fill your list |
| **two experiments** that meet | asleep on both | |

**Its states.** An experiment is a normal root with one more thing to decide at the end.

```
 proposed ─▶ todo ─▶ doing ─▶ review ─┬─▶ Keep  ─▶ a normal root: its flags wake up, all at once, in Your turn
                                      │            the roots that read its ghosts get their needs
                                      └─▶ Drop  ─▶ dropped, with a line of why. Its ghosts and asleep flags go
                                                   its branch and worktree are left alone: they are yours to delete
```

| Rule | Why |
|---|---|
| **Keep** and **Drop** are yours, at any time, not only at the end | you may know after two leaves |
| Keep is refused while it has a flag of the kind `used-while-removed` awake against a `doing` leaf of another root, until that one is settled first | the one flag that cannot wait |
| a review of an experiment's leaf says `experiment` on top; passing its leaves does not keep it | "the code is fine" and "we want this" are two decisions |
| an experiment cannot be *landed*. If its branch is merged to main while it is still an experiment, that is a situation, `experiment-merged`: by default you are asked to Keep it | the code says it was kept; the plan should agree |

Next: [`04-drift-and-as-built.md`](04-drift-and-as-built.md)
