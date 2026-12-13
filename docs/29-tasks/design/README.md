# Tasks: a plan that knows which code it touches

Written 2026-11-15. The start of the plan: does the idea hold, what the model is, what it looks like, in what order to try it. No
implementation detail yet. As with the tours, the first thing to exist is a mockup you can click; nothing is built before you like it.

**Second pass, 2026-11-26** (§7): a main surface for tasks (board, backlog, timeline, insights), fields on every task, and how agents
take work, ask and hand over, after reading Vercel Board. Start at §7 if you have read the rest.

Read for it: your brainstorm, the two drafts from the web ("Phase 4: tasks", "Phase 5: handoff and the agent skill"), the web prototype's
`plan/task-management/`, and [`../ui-redesign/`](../ui-redesign/) and [`../walkthrough/`](../walkthrough/) for the surfaces this has to fit.

```
tasks
├── README (this file)        does it hold · the idea in one picture · the decisions · your open question · the second pass
├── 01-model.md               task · states · fields · touch · ghost node · needs · flag · planned and as built · where it lives
├── 02-screens.md             the sidebar and the canvas: the task tree, the blueprint, the dock, ghosts, a flag, review
├── 03-phases.md              five mockups first, then the build in seven steps
├── 04-mockup-1.md            the brief for the first mockup: read a plan. The fixture, with every task's plan text
├── 05-views-experiment.md    after mockup 1: three ways to see tasks behind one switch (on the code · board · blueprint), and mockup 2
├── 06-from-vercel-board.md   what Vercel Board is and is not · take, change, leave · what we have that it does not
├── 07-tasks-page.md          the main surface: the focus · board · generated boards · backlog · timeline · insights · the panel · agents
├── 08-agents-and-handoff.md  the claim · three ways to stop · the log · the handoff note · a question and Your turn · the brief
├── 09-mockup-3.md            the brief for mockup 3: the Tasks page at 11:08, and what changed after you tried it
├── 10-from-linear.md         what Linear has: eight things to take (proposed, your yes or no), what we have already, what to leave
├── mockup-1.html             read a plan
├── mockup-2.html             three views
└── mockup-3.html             the Tasks page: roots first and the focus, agents, backlog, timeline, insights
```

## 1. Does it hold?

Yes. The idea that carries everything is one sentence: **a task says which nodes it will create, change and read.** Once that is written
down, the rest is not designed, it is computed:

| You want | It is |
|---|---|
| see where two agents collide before they do | two open tasks whose touches meet on one node |
| "this task must wait for that one" | a task reads or changes a node that another task creates |
| new code visible before it exists | the nodes a task creates, drawn as ghosts |
| a blueprint you can look at | a task's touches, drawn on the canvas |
| verify what an agent did | the touches it planned, beside the nodes its branch really changed |
| handoff with one id | the task: its plan, its notes, its nodes and their docs |

Four places where it can fail, and what each needs:

| Risk | Why it is real | What the design does |
|---|---|---|
| **the plan rots** | an agent finds the plan was wrong and edits other nodes; nobody updates the task | the touches are **checked against the branch** (K8): what changed without being planned shows by itself |
| **flags become noise** | "reads" is cheap to declare; ten tasks read `OrderRequest`; every change to it flags ten times | a flag is quiet (a count, never a popup), settled once and remembered (K7), and only between tasks that are open and not already ordered |
| **too many small tasks** | one node per task makes forty leaves for a feature | only root tasks are in front; a parent shows a count; you zoom in (K2, K9) |
| **the shared place** | a git ref is shared by the worktrees of one clone for free, but another machine needs a push and a fetch, and two writers need a merge | one file per task and edges written on the child make merges trivial (the old draft's point, kept); the remote comes last ([03](03-phases.md)) |

## 2. The idea in one picture

Two agents, two worktrees, one shared plan. Agent A adds discount codes; agent B fixes a stock leak.

```
  refs/vnoc/tasks  (one place, seen by every worktree)
  ┌────────────────────────────────────────────────────────────────────────────────────────────────────┐
  │ Add discount codes                agent A · worktree discount-codes                                │
  │ ├ 1 Store and look up codes                                                                        │
  │ │   ├ 1.1  + Discount            creates   app/discounts.py::Discount        ✓ done on its branch  │
  │ │   └ 1.2  + find_discount       creates   app/discounts.py::find_discount   ◐ doing               │
  │ ├ 2 Apply a discount                                                                               │
  │ │   ├ 2.1  ✎ OrderRequest        changes   · adds the code field                                   │
  │ │   ├ 2.2  ✎ OrderRequest.total  changes   · reads Discount, find_discount   ⊘ needs 1.2           │
  │ │   └ 2.3  ✎ checkout_order      changes   · reads find_discount             ⊘ needs 1.2    ! F1   │
  │ └ 3 Record it on the order       …                                                                 │
  │                                                                                                    │
  │ Give the stock back on any payment error      agent B · worktree fix-stock-leak                    │
  │ ├ B.1  ✎ checkout_order          changes                                     ◐ doing        ! F1   │
  │ ├ B.2  ✎ retry_charge            changes   · reads OrderRequest.total        ✓ done         ! F2   │
  │ └ B.3  + test_cancel_on_error    creates                                                           │
  └────────────────────────────────────────────────────────────────────────────────────────────────────┘
        │ computed, never typed in
        ▼
   ghosts    Discount (exists on A's branch only) · find_discount · test_cancel_on_error (planned)
   needs     2.2 and 2.3 wait for 1.2: they read a node that 1.2 creates
   F1        2.3 and B.1 both change checkout_order            → someone decides the order, or makes it one task
   F2        B.2 reads OrderRequest.total, 2.2 changes it      → probably no effect: dismissed once, remembered
```

## 3. The decisions

**ask** = I am choosing between two real options; say yes or no.

| # | Decision | Why |
|---|---|---|
| **K1** | **One model: a task.** A plan, a step, an epic are tasks. A task has one parent or none | your top-down way of writing: a root, its children, their children. Kept from the drafts |
| **K2** **ask** | **A leaf task writes one node** (creates it or changes it) and reads as many as it needs. A parent task touches nothing itself: what it touches is what its children touch | this is your open question; §4 |
| **K3** | **A touch has a role: creates · changes · removes · reads.** Replaces the drafts' plain "anchor" | the role is what makes ghosts, needs and flags computable |
| **K4** | **A node a task creates is a ghost** until the code exists where you are. It has an address (`app/discounts.py::find_discount`), a kind, and its task. It is drawn on the canvas and in the structure, dashed, in its future place | you can plan against code that is not there, and see it coming |
| **K5** | **"Needs" is computed where it can be.** A task that reads or changes a ghost needs the task that creates it. You can also say "needs" by hand | the blocker you described, without anyone remembering to add it |
| **K6** | **A flag is computed from two open tasks meeting on a node**: both write it · one writes what the other reads · both create the same address · one removes what the other uses | conflict caught at planning time, not at merge time |
| **K7** | **A flag is settled once, by one of five answers**, and the answer is kept: this one first · that one first · one task for both · no effect · ask the agents | "no effect" is the dismiss you asked for; "one task for both" is your merge idea; a kept answer means it does not come back |
| **K8** | **Planned and as built, side by side.** For a task with a branch, the nodes the branch really changed are read from the code and set beside the touches it planned | this is how a human verifies an agent in seconds, and how a wrong plan shows |
| **K9** | **A task is a folder.** It holds its `plan.md`, its notes, its docs. Its children are inside it in every view | "tasks hold md files", "tasks are like folders" |
| **K10** **ask** | **The plan lives in one git ref, not in the branches.** Every worktree sees every task the moment it is written. What is *done* is said per branch: "done on `discount-codes`", and it counts as landed when that branch is merged | the drafts kept tasks in each branch and could not warn across worktrees until "phase 6". Sharing is your whole point, so it is first here. The cost: the plan no longer travels inside a branch |
| **K11** | **An agent proposes, you approve.** A plan an agent wrote is *proposed* until you say yes; its ghosts and flags are already shown | you see what it would touch and collide with before it starts |
| **K12** | **A task opens as a context**, like a tour: a chip on the bar, the canvas draws its blueprint | one way of "being somewhere else", already built twice |

## 4. Your open question: one node per task?

**At the leaves, yes. Above them, no.** (K2)

| | A task may touch many nodes | A leaf writes one node |
|---|---|---|
| a flag says | "these two tasks collide somewhere" | "these two **steps** collide on `checkout_order`" |
| settling it | you reorder whole tasks | you reorder two leaves, or make them one |
| progress | a feeling | leaves done out of leaves |
| handoff | "I did part of it" | each leaf is done or not |
| the cost | none | more tasks: hidden by the tree, which shows roots first |

And your "if two tasks touch one node, make it its own task that both need" is then not a special case. It is answer three of K7:

```
   before                                   after "one task for both"
   2.3  ✎ checkout_order  (agent A)         2.3  ✎ checkout_order: the discount check and the catch-all
   B.1  ✎ checkout_order  (agent B)   →          under "Add discount codes", one owner
                                            B    needs 2.3
```

Three things keep this from being a cage:

- **Reads are free.** A leaf reads whatever it needs. Only writing is one node.
- **A node can be big.** "Change `OrderRequest`" is one leaf whether it is one field or five. A file or a folder is a node too.
- **It is a rule for plans, not a wall.** A leaf that ends up writing two nodes is shown with a mark and an offer to split. For an agent's
  plan the core insists; for yours it only says so.

## 5. What changed from the drafts

| Draft | Here |
|---|---|
| anchors: a task is "about" some nodes | **touches with a role** (K3) |
| hot node: two open tasks on a node | **flags**, of four kinds, each settled and remembered (K6, K7) |
| tasks are files in each branch; other worktrees see nothing until phase 6 | **one shared ref from the start** (K10) |
| `blocked_by`, typed in | **needs**, computed from ghosts, plus typed in (K5) |
| nothing about new code | **ghost nodes** (K4) |
| a subtask can have several parents | **one parent** (K1): a tree stays a tree; sharing is "needs" |
| `done` needs a note | kept, and **as built** is read from the branch (K8) |
| no board, a tree and a detail view | a tree, and **the blueprint on the canvas** (K12) |
| kept as they are | one model · the file per task · edges on the child · proposed until approved · the work loop of phase 5 · reveal on demand |

## 6. Decided (2026-11-15)

| # | Question | Your answer |
|---|---|---|
| **B1** | K2: a leaf writes one node? | **yes** |
| **B2** | K10: the plan in one shared ref? | **yes** |
| **B3** | Which reads are declared? | **what the step calls or needs.** When the node read does not exist yet, the read points at **the ghost node**, and the wait for the task that creates it is computed from that: you see both, the ghost among the touches and the task among the needs ([01](01-model.md) §5) |
| **B4** | Who may settle a flag? | **you, always; and the two agents, by agreeing.** One proposes an answer with a reason, the other accepts or counters. What they settle is marked *settled by the agents* and you can undo it. Joining two leaves loses nothing ([01](01-model.md) §6.1) |
| **B5** | First mockup? | **reading one plan** ([04](04-mockup-1.md)) |

## 7. The second pass (2026-11-26)

You asked for three things: look at Vercel Board and take what is good, above all for agents and handoff notes; give tasks a main
surface with a board, a backlog and something over time; make every task carry fields so that a board is easy to generate, and keep
it all tied to the nodes.

**What Vercel Board turned out to be.** Not a board. It is a message store and a work queue for agents, with no columns, no backlog
and no charts ([06](06-from-vercel-board.md)). So it gave nothing for the screens, and a lot for the part this plan had in two lines:
how an agent takes a task, stops, asks a person, and hands over. The screens come from the web prototype's task plan and from
[05](05-views-experiment.md), made to fit the nodes.

**The second pass in one picture.**

```
                           refs/vnoc/tasks: tasks · fields · touches · logs · views          (one place, every worktree)
                                    │ everything below is computed from it
        ┌───────────────────────────┼─────────────────────────────┬──────────────────────────────┐
  sidebar: TASKS tree        Tasks page (a tab)               canvas: the lens              an agent
  the outline                ├ Board     where is the work    what a task touches,          next → the brief
  your turn 5                ├ Backlog   what is next         on the code                   note · step
                             ├ Timeline  what happened                                      ask → needs you
                             ├ Insights  where it is slow     ◀── one click, both ways ──▶  finish → review
                             └ panel     one task: brief · log · review                     hand back → handoff note
```

**The new decisions.** **ask** as before.

| # | Decision | Why | Where |
|---|---|---|---|
| **K13** **ask** | **Tasks get a tab of their own, "V-NOC Tasks"**, like the canvas and the docs tab. The sidebar tree stays as the outline. The board is no longer a face of the canvas (05) | `ui-redesign/01` §5 made the web's tabs VS Code's tabs; and a tab can sit beside the canvas, so a card and its node are seen together | [07](07-tasks-page.md) §1 |
| **K14** | **Four views of one list: Board · Backlog · Timeline · Insights.** A view never has data of its own. One click from anything to its node, in all four | where is the work · what is next · what happened · where is it slow | [07](07-tasks-page.md) §2 |
| **K15** | **Every task has fields**: `key: value`, on top of its markdown file. Some typed (kind, check, labels), most computed (state, size, times, handed over). A label is any `key=value` | "metadata" without a form to design | [07](07-tasks-page.md) §8 |
| **K16** | **A board is generated**: four choices over the fields (where · columns · rows · order). Saved as a small file in the ref, so an agent can make one | *By agent*, *By file*, *Ready* cost nothing; *By file* shows two tasks in one file | [07](07-tasks-page.md) §4 |
| **K17** | **Ten states, four of them computed.** New: *idea*, *ready*, *quiet*, *needs you*, *dropped*. *Todo* is shown as *ready* or *waiting*. No *failed* | *ready* is what an agent takes; *needs you* and *review* are the two columns that are yours | [01](01-model.md) §2.1 |
| **K18** **ask** | **A need is met when the code is where you work**: on the same branch from *review* on; on another branch when it has landed | your review must not stop the agent that built the thing | [01](01-model.md) §5 |
| **K19** **ask** | **The backlog is roots, ranked by drag.** The rank is the only priority. Size is computed. No estimates, no dates. A planned idea shows what it would collide with before anyone starts | everything typed about the future is wrong; the order and the size are not | [07](07-tasks-page.md) §5 |
| **K20** | **Time is read, never typed.** The history of the ref is the log of what happened; the timeline and the insights are drawn from it. Right of *now* is an order, not dates | no second thing to keep true | [07](07-tasks-page.md) §6 |
| **K21** | **A claim**: one holder, taken in one write that wins or loses, with its worktree and branch. Everything is signed `agent A via you` | from Vercel Board; and the branch travels with the task | [08](08-agents-and-handoff.md) §2 |
| **K22** **ask** | **A silent claim goes *quiet* and is taken over; it does not go back to the queue by itself** | Vercel requeues after 5 minutes; here there is half a change in a worktree, so a person decides who continues | [08](08-agents-and-handoff.md) §2 |
| **K23** | **Three ways to stop: finish · hand back · ask.** Each leaves a note | a task never changes hands without words | [08](08-agents-and-handoff.md) §3 |
| **K24** | **A handoff note is half read from the code, half written.** Read: leaves done, the branch, as built, the check, open flags. Written, three parts: next · tried, did not work · watch out. The **brief** gives the next one this note first | an agent that forgets to write, or dies, still leaves a handoff | [08](08-agents-and-handoff.md) §5, §7 |
| **K25** | **A question comes with options and the agent's pick; you answer in one click.** *Your turn* is one list: questions, reviews, plans, flags, quiet claims | the agent stops one leaf, not itself; you see everything that waits for a person in one place | [08](08-agents-and-handoff.md) §6 |
| **K26** | **Text is never permission; a task has a check.** Only your click approves, passes, answers, drops. The check is the command that proves a leaf | Vercel's two best rules | [08](08-agents-and-handoff.md) §9 |
| **K27** | **Flags are between roots only** (K6 made sharper) | one root is one branch; its own leaves on one node are a sequence | [01](01-model.md) §6 |
| **K28** (2026-11-27, yours) | **The page has a focus: a path of tasks.** With no focus you see the roots. Focus one: its children; and so on down to the leaves. `[←]` is one level up. All four views follow it. A parent is a card with a bar cut by state, in the column of what most needs a look inside it | a big plan cannot list every leaf; and it is MAIN's focus (R2) again, so nothing new to learn | [07](07-tasks-page.md) §2, §3 |
| **K29** (2026-11-27, yours) | **A fifth view, Agents: one card for each agent.** Its state, what it is on now, its strip of today, what of its work waits for you, what it takes next, its last word. Nothing typed: it is the claims and the log | the board says where the work is; this says what each agent is doing and what it needs from you | [07](07-tasks-page.md) §11 |

**Changed from the first pass.**

| Was | Now |
|---|---|
| tasks live in the sidebar, the dock and on the canvas | and on a page of their own (K13) |
| "a board, priorities, labels: left out" ([03](03-phases.md) §5) | a board, a backlog and labels are in; estimates, points and dates stay out |
| a status: proposed · todo · doing · review · done | ten states (K17) |
| "who has it" | a claim (K21), and *quiet* |
| notes: changed · left out · unexpected | the log; the finish note keeps those three; the handoff note is new (K24) |
| `▶` copies "Work on task 2.3 of …" | `▶` copies the id and one command; the brief is the handover |
| the filter *Waiting for me* | **Your turn** (*waiting* is a state now), with questions, plans and quiet claims added |
| a flag between any two open tasks | between roots (K27) |

**What you still have to decide.**

| # | Question | My default | The other choice |
|---|---|---|---|
| **C1** | K13: where is the board? | a tab of its own, beside the canvas | a second face of the canvas, as in mockup 2: one tab less, but never both at once |
| **C2** **decided 2026-11-27** | What is a card on the board? | ~~a leaf, in rows by root~~ | **yours: roots first, then go in** (K28). A card is one level under the focus; `show: leaves` keeps the other look |
| **C3** | K18: may an agent build on a leaf you have not reviewed? | yes, on its own branch | no: a need is met only when you passed it. Safer, and agents wait for you |
| **C4** | K19: is the rank enough? | yes | also a `priority` field (high · medium · low) to filter and colour by |
| **C5** | K22: a silent agent | *quiet* after 10 minutes, and you say who continues | Vercel's way: back to *ready* by itself, and the next agent takes it with the handoff note |
| **C6** | Insights: four pictures | done against planned · waiting for you · planned and as built · busy nodes | say which you would not look at; or add the chart of leaves by state over time |
| **C7** | The next mockup | the Tasks page, one moment ([09](09-mockup-3.md)) | the agents first (flags, a clock), on mockup 2's canvas |

I did not have your verdict on `mockup-2.html` (A on the code, B board, C blueprint). This pass assumes: A stays as the canvas's lens,
B grows into the page, C goes. Say so if that is wrong.

Next: [`01-model.md`](01-model.md)
