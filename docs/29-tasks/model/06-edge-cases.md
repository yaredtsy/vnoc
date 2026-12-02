# 29 · model 06. Edge cases

```
edge cases
├── 0. how to read this
├── A. a change that reaches many nodes
├── B. two roots, one node
├── C. the code changes outside the plan
├── D. ghosts
├── E. the plan, and people
├── F. git, and the store
└── G. what to decide
```

## 0. How to read this

You asked (2026-12-01) for the cases like the two you found, what the plan does about each, and what it should do. 59 of them: three were added on 2026-12-02 by the first story
([`../stories/03`](../stories/03-story-1-post-and-comment.md)).

| Mark | Means |
|---|---|
| **in** | the plan handles it. The file is named |
| **new** | it did not; it does since 2026-12-01, because of your questions. The file and the step are named |
| **open** | it does not. The last column is my suggestion and the step it would join. **None of these is in a build step yet**: §G asks |

What happens after a task is finished and turns out wrong (reopen it, change its plan, or a new task) has a file of its own, with
fourteen more situations: [`08`](08-done-and-wrong.md).

The suggestion column says what it **should** do even when that is already what it does, in one line, so the table can be read alone.

## A. A change that reaches many nodes

| # | Case | Now | What it should do |
|---|---|---|---|
| **A1** | a function's arguments change, and twelve callers with it | **new** | the leaf keeps one write; the callers are its **ripple** ([`01`](01-task-and-touch.md) §4), `with` or `after`. TK1, TK5 |
| **A2** | the agent puts unrelated work into the ripple | **new** | four nets: the tie is checked by text · a wide `with` must say why · the widest are on top of the proposal · a node that outgrew its leaf opens the review. TK5, TK17 |
| **A3** | the agent forgets callers | **new** | `plan` says in how many nodes the name is found beside how many the ripple lists; what is still missed is a *found* touch. TK5 |
| **A4** | a new caller lands on main while the ripple is open | **new** | `ripple-grew`: the list is held against the code again when the ripple is taken and when main moves. TK17 |
| **A5** | a ripple node needs no change after all | **new** | `skip`, with why: the one mark an agent types. TK7 |
| **A6** | a ripple node is also written by another root | **in** | a flag on that node only, like any write ([`03`](03-needs-flags-experiments.md) §3) |
| **A7** | the ripple is half done and the agent is gone | **in** | the marks are read from the code, so whoever takes it sees `7 of 12` and which ([`04`](04-drift-and-as-built.md) §4) |
| **A8** | the change is so wide that the ripple is most of the code base (a rename used in 200 places) | **open** | above a number (say 30 nodes) the ripple names **the folder** and the tie, not each node, and its marks are counted by `named_in` going down to zero: *"`OrderRequest.code` → `discount_code`: 184 of 200 places"*. It flags on the folder, which is honest: a rename that wide meets everyone. TK17 |

## B. Two roots, one node

| # | Case | Now | What it should do |
|---|---|---|---|
| **B1** | both rewrite one function | **in** | *both change it*; an order, or no effect ([`03`](03-needs-flags-experiments.md) §3) |
| **B2** | both add to one file or function (a route, a registration) | **new** | `adds` + *both, at the merge*: nobody waits; the second to land gets a merge leaf; nothing lost is checked ([`03`](03-needs-flags-experiments.md) §4). TK14, TK17a |
| **B3** | the first lands while the second still works on that node | **new** | `main-moved`: bring it in **now** (the node not yet written), **at the end** (already written), or **not now**; picked by where the second root is, decided by the settings ([`03`](03-needs-flags-experiments.md) §4). TK17a |
| **B4** | the second root **rebases** instead of merging | **new**, partly | the commits each leaf was taken and finished at are gone. The core finds the branch's new start and shows changed nodes on the root, not per leaf; `bring-in = "merge"` is the default so that this is a choice. TK13 |
| **B5** | **numbered files**: both roots add a migration `0042_…`. Different files, so no node meets, and the merge breaks | **open** | a folder can be declared a **sequence** (`[tasks] sequence = ["migrations/"]`): two roots that create anything in it are *both add to it* on the folder, and the merge leaf's brief says *renumber yours after theirs*. TK14 |
| **B6** | **lock files, generated files, snapshots**: both roots change `package-lock.json` | **open** | `[tasks] ignore = ["*.lock", "dist/**"]`: such files never flag and are never *not in the plan*. They are listed grey in as built. TK12 | The list starts from what is known: the lock files by name (`package-lock.json`, `pnpm-lock.yaml`, `Cargo.lock`, `*.lock`) and every folder a driver asks the scan to skip (`skipDirs`: `node_modules`, 30 §4.3).
| **B7** | one root **renames or moves** a node the other uses | **open** | a `changes` touch gets `to = "<new address>"`: the new address is a ghost, the old one is *going*. For the other root it is *used while removed* with one more answer, **follow the rename**: when the rename lands, its touch's address is changed for it. TK14 |
| **B8** | three roots on one node | **in** | each one that lands gives a merge leaf to those still open ([`03`](03-needs-flags-experiments.md) §4) |
| **B9** | a landed root is **reverted** on main | **in**, mostly | the nodes are gone again, so every need on them is unmet by itself (the ghost rule). **open:** the root should say *landed, then reverted* instead of *landed*. TK13 |
| **B10** | two roots change two functions that **call each other** (no shared node, a shared behaviour) | **in**, as far as declared | it is *read while changed* if the caller's leaf declared the read. If it did not, nothing sees it. **open:** the call tree could add the reads nobody declared (*"`checkout_order` calls `charge_payment`, which 4.1 changes"*), shown as a weaker mark. After the first build | In TypeScript a call tree loads the whole program (70 to 400 MB): one more reason it is not in the first build.
| **B11** | a leaf needs a leaf of **another feature** that is finished and has not landed | **new** | it does not wait for the whole feature: it takes the code from their branch, or its unit starts from that branch; it then lands after them ([`03`](03-needs-flags-experiments.md) §1). TK13 |

## C. The code changes outside the plan

| # | Case | Now | What it should do |
|---|---|---|---|
| **C1** | you edit a node by hand, or a pull changes it, under a waiting leaf | **in** | drift `changed-under`: whoever takes the leaf answers before its first write ([`04`](04-drift-and-as-built.md) §3) |
| **C2** | an agent works **with no task** at all | **new** | the worktree's changed nodes are read anyway, held against every open leaf, shown as a row with **Adopt** ([`../agents/05`](../agents/05-going-around.md) §4). TK17b |
| **C3** | an agent holding a leaf edits nodes outside its plan | **in** | *not in the plan*: a found touch, flagged like any other; reminded or held before the edit by `guard` |
| **C4** | **a formatter runs over the whole repository**: every node's hash changes | **open** | one commit that drifts more than ten touches is **one** situation, `mass-change`, for you: *"`9b21d04` changed 140 nodes that tasks touch"* with **Still right, all**. Not 140 messages. TK16 |
| **C5** | you edit in the agent's worktree while it works | **in** | it counts as that leaf's work: the code cannot say whose hands. Said in [`04`](04-drift-and-as-built.md) §4 |
| **C6** | several leaves are finished with nothing committed between them | **new** | it is the normal case now: commits are made at commit points, not at every leaf, and a leaf's as built is told by the hashes kept at each `finish` ([`04`](04-drift-and-as-built.md) §6). What no commit point covers is said. TK7, TK17 |
| **C7** | the agent's worktree is switched to another branch | **new** | `off-branch`: said at the next command; as built waits until it is back. TK13 |
| **C8** | two agents are started in **one** worktree | **new** | one worktree holds one root: the second `next` is refused, with who has it ([`03`](03-needs-flags-experiments.md) §2). TK7 |
| **C9** | the worktree's folder is moved or renamed | **open** | the claim's path heals itself: `here.toml` travels with the worktree, and the next command from there writes the new path. Until then: *its worktree is gone*. TK13 |
| **C10** | the agent does the next leaf's work while holding this one | **in** | *not in the plan* for this leaf; `already-there` or drift for that one when it is taken. **open:** review could offer **Give these nodes to 2.4**. TK26 |
| **C11** | the check itself changes files (a formatter, a snapshot update) | **open** | what changed while the check ran is as built too, marked *by the check*. TK17 |
| **C12** | a function is removed while something still uses it | **new** | `still-used`: `plan` looks for every node that names it; each must be changed first by this plan or be in the removal's ripple. Looked at again when the removal is taken. TK5, TK16 |
| **C13** | a folder is removed and it carried rule notes | **new** | named in the brief and in review: move them, or let them go (`notes-on-removed`). TK17 |

## D. Ghosts

| # | Case | Now | What it should do |
|---|---|---|---|
| **D1** | the file is not there | **in** | one leaf alone in a new file creates it with its own write; a new file or folder that more than one leaf needs has a creation leaf, which the core appends when the plan left it out ([`02`](02-ghosts-and-new-code.md) §2) |
| **D2** | **built under another name**, or in another file: the plan said `find_discount`, the code has `find_discount_by_code` | **new** | at the leaf's `finish`, a *planned, not created* beside a *created, not planned* of the same kind is asked about: **the same?** A yes changes the touch's address, and every touch that reads the ghost follows it ([`02`](02-ghosts-and-new-code.md) §1). TK17 |
| **D3** | the leaf that creates a ghost is **dropped** while others wait for it | **new** | `drop` says who waits (*"2.3 and 3.1 read what this creates"*), and those touches are `gone` ([`02`](02-ghosts-and-new-code.md) §1). TK6 |
| **D4** | the same thing planned twice | **in** | refused inside a root; *both create it* between roots; `similar` for the same name elsewhere ([`02`](02-ghosts-and-new-code.md) §5) |
| **D5** | the creator is at the bottom | **in** | `next` takes first what others wait for. Pulling it forward: phase 5 |
| **D6** | the code exists already on a branch V-NOC has no task for | **new** | seen once that branch is a worktree of the clone (C2). A branch with no worktree is not read until it lands; then `already-there` |
| **D7** | a real root needs an experiment's ghost | **in** | `needs-experiment` ([`03`](03-needs-flags-experiments.md) §5) |
| **D8** | a leaf reads a node that **nothing plans yet**: the feature that will make it is still a draft | **new** | the read says which task will give it (`from`); the need is on that draft and moves down to the right leaf when the draft is split; a split that makes no such node must say so ([`03`](03-needs-flags-experiments.md) §1). TK3, TK5 |
| **D9** | a planned node's **address is changed in the plan** before it is built | **new** | every touch that reads it follows. A task not started is updated when it starts; one in hand is told at once, in one line ([`02`](02-ghosts-and-new-code.md) §1). TK5 |

## E. The plan, and people

| # | Case | Now | What it should do |
|---|---|---|---|
| **E1** | a plan is approved days after it was written | **new** | at approval, the drift since it was written is shown first; approving takes the hashes again. TK16 |
| **E2** | you change a leaf's plan while an agent works on it | **new** | a must-read for its holder: touches, ripple, and `plan.md` (by a hash kept when the leaf was taken). TK7 |
| **E3** | a leaf is sent back after later leaves were built on it | **new** | `built-on-sent-back` for those leaves; their agent is told ([`05`](05-situations-and-settings.md) §2). TK12 |
| **E4** | a task is dropped with its code already written | **open** | `drop` says what stays on the branch (*"3 nodes changed on `refunds` are still there"*); nothing is reverted by V-NOC. TK6 |
| **E5** | the plan was wrong: the approach does not work | **in**, weakly | the agent hands back with *tried, did not work*, or asks. **open:** `vnoc task replan <parent>`: an agent proposes a new subtree for a part nobody started; only that part is *proposed* again, the rest goes on. TK5, after the trial |
| **E6** | a question is never answered | **in** | it is on top of *Your turn* with how long and what it holds up; the agent went on to its next leaf |
| **E7** | the agent says the check passes, and it does not | **in** | the core runs the check at `finish`. What the agent says is a note |
| **E8** | the agent stops in silence | **in** | quiet; the hook at stop; the handoff's first half is written from the code |
| **E9** | a leaf is too big for one session | **in** | hand back, *out of context*; the next one starts from the handoff. **open:** after two such handoffs on one leaf, the card says *split this*. TK8 |
| **E10** | an agent approves its own plan | **in** | not on its allow list; its tool asks you (D22) |
| **E11** | the same plan sent twice (an agent retries after a timeout) | **open** | `plan` on a file whose text is the same as a proposed root's is answered with that root, not made again. TK5 |

## F. Git, and the store

| # | Case | Now | What it should do |
|---|---|---|---|
| **F1** | a squash merge | **in** | landed is read from the nodes on main, not from a commit ([`03`](03-needs-flags-experiments.md) §1) |
| **F2** | no git, or no commit yet | **in** | one checkout: tasks, ghosts, needs, drift by hash. What needs branches says *needs git* |
| **F3** | an agent edits the store's files | **new** | `store-edited`: a file that disagrees with its log ([`../agents/05`](../agents/05-going-around.md) §5). TK18 |
| **F4** | the repository's folder is deleted | **in**, weakly | `vnoc task export` is the backup. **open:** export by itself, once a day, to a folder you name. Later |
| **F5** | a monorepo with `.vnoc/` in a sub folder; a submodule | **in** | the store belongs to the git repository. A root cannot span two repositories |
| **F6** | a branch is deleted with its root still open | **open** | the claim says *its branch is gone*; the root's leaves that were `doing` or `review` are yours to drop or hand on. TK13 |
| **F7** | a stale lock: V-NOC crashed mid-write | **in** | the lock is an open file, gone with its process; a half write is a temp file never renamed ([`../storage/02`](../storage/02-the-files.md) §5) |

## G. What to decide

The **open** rows, by how much they are worth. Say which to put into the build; the rest stay here as a list to come back to.

| Worth doing in the first build | Why |
|---|---|
| **C4** a mass change | one `ruff format` would otherwise fill *Your turn*; it will happen in the first week |
| **B6** files that never flag | lock files are in every real project; every pair of roots would meet on them |
| **E4** what `drop` says of the code that stays | cheap, and a silent drop is how a plan rots |
| **E11** the same plan twice | cheap; agents retry |

| Soon after | Why |
|---|---|
| **B5** numbered files | real for any project with migrations; needs a setting |
| **B7** a rename others use | common in refactors; needs one more answer |
| **A8** a very wide rename | rare, and then it is the whole plan |
| **C6**, **C9**, **C11**, **F6**, **B9** | small marks that make odd states readable |

| Later | Why |
|---|---|
| **B10** reads nobody declared | needs call trees across the project (21.08 §3, way C) |
| **E5** replan a part | wait for the trial to show how often plans are wrong |
| **C10**, **E9**, **F4** | conveniences |

Next: [`07-plans-and-tasks.md`](07-plans-and-tasks.md)
