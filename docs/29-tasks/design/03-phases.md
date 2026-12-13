# 03 The order of work

```
phases
├── 1. the rule: a mockup before a line of code
├── 2. five mockups
├── 3. the fixture
├── 4. then the build, in seven steps
└── 5. what is left out on purpose
```

## 1. The rule

The same as for the tours. Each mockup answers one question about **use**; you go on only if the answer is yes. The architecture is
written after a mockup is liked, for what that mockup showed, not before.

## 2. Five mockups

Rewritten 2026-11-26. Two are built. The Tasks page comes next, before the agents: it is the surface the other two are played on.

| # | Question | You can | Faked | |
|---|---|---|---|---|
| **1** **Read a plan** | Is a plan easier to understand as a tree and a blueprint than as a markdown file? | unfold the tree · open a root · read a task in the dock · meet ghosts in MAIN | everything is static | built: `mockup-1.html` ([04](04-mockup-1.md)) |
| **2** **Three views** | On the code, on a board, or as a blueprint? | switch the canvas between the three; one click from a task to its node | static | built: `mockup-2.html` ([05](05-views-experiment.md)) |
| **3** **The Tasks page** | With a board, a backlog and a timeline, do I know in ten seconds what waits for me, and reach any card's code in one click? | the four views · boards generated from fields · the panel with the fields · read a handoff note · answer a question · pass a review by a drag · the page beside the canvas | one moment, 11:08; a few things you do change it | built: `mockup-3.html` ([09](09-mockup-3.md)); second cut 2026-11-27: roots first and the focus, the Agents view |
| **4** **Two agents** | Do I see a collision in time, and can I settle it in one click? | watch agent B's plan arrive · `!` on both roots and on `checkout_order` · the five answers and what each does · a ghost turn real · a question arrive in *Your turn* while you watch · a claim go quiet | the agents are a clock, as in the tour mockup | was M2 |
| **5** **Plan, work, check** | Can I hand work to an agent and verify it without reading everything? | approve a proposed plan · hand a task to an agent (`▶`) · leaves go `◐` then `◎` · review one: the finish note, planned and as built, a node not in the plan · send one back · **take over a quiet task and see the next agent start from the handoff note** | the clock; the diffs are two hand-written ones | was M3 |

Each mockup is one file in this folder, grown from the one before.

## 3. The fixture

Minicart, real files (`ide/v-noc/examples/minicart/app/`). Three root tasks.

**Add discount codes** · agent A · worktree `discount-codes`

| # | Role and node | Words | Reads | State |
|---|---|---|---|---|
| 1 | *Store and look up codes* | | | |
| 1.1 | `+ app/discounts.py::Discount` | a code, a percentage | | done on `discount-codes` |
| 1.2 | `+ app/discounts.py::find_discount` | by code; `None` when unknown | `Discount` | doing |
| 2 | *Apply a discount* | | | |
| 2.1 | `✎ models.py::OrderRequest` | adds `code: str \| None` | | todo |
| 2.2 | `✎ models.py::OrderRequest.total` | subtracts the discount | `Discount`, `find_discount` | waiting for 1.2 |
| 2.3 | `✎ checkout.py::checkout_order` | refuses an unknown code before reserving | `find_discount` | waiting for 1.2 |
| 3 | *Record it on the order* | | | |
| 3.1 | `✎ orders.py::CompletedOrder` | adds `discount_code` | | todo |
| 3.2 | `✎ orders.py::create_order` | copies it | `OrderRequest` | todo |

**Give the stock back on any payment error** · agent B · worktree `fix-stock-leak`

| # | Role and node | Words | Reads | State |
|---|---|---|---|---|
| B.1 | `✎ checkout.py::checkout_order` | catches every error, not only a timeout | `charge_payment` | doing |
| B.2 | `✎ payments.py::retry_charge` | waits between attempts | `OrderRequest.total` | done |
| B.3 | `+ tests/test_checkout.py::test_cancel_on_error` | | `checkout_order` | todo |

**Clean up logging** · agent C · proposed · four leaves, one of them `✎ checkout_order` (M3 only).

| Flag | Between | Kind | The answer the mockup starts without |
|---|---|---|---|
| F1 | 2.3 and B.1 on `checkout_order` | both change it | — |
| F2 | B.2 reads `OrderRequest.total`, 2.2 changes it | read while changed | "no effect": retry sends whatever the total is |

Each task needs a `plan.md` of two to six lines; the roots a little more. They are written when M1 is briefed.

Mockup 3 shows the same plan an hour and a half later, with a day of log behind it and four ideas in the backlog ([09](09-mockup-3.md) §4).

## 4. Then the build

Only after the mockups. Each step ends in something you can use.

| # | Step | You can then | Leans on |
|---|---|---|---|
| **1** | **Tasks, fields and touches, one checkout.** The task file, the shared ref on one machine, the CLI to add, show, list. The tree and the dock | write a plan as tasks on nodes and read it back | M1 |
| **2** | **Ghosts and needs.** Addresses for nodes that do not exist; ghosts in the structure and on the canvas; computed needs; ready and waiting | plan code that is not written, and see what waits for what | M1, M2 |
| **3** | **The Tasks page: board and backlog.** The tab, the panel, generated views, ideas and the line | see all the work, rank what is next | M3 |
| **4** | **Claims and the log, across worktrees.** `next`, notes, steps, finish, hand back, ask and answer, quiet, *Your turn*; the brief; the skill | give an agent an id and nothing else; take a task over without losing anything | M3, M5, [08](08-agents-and-handoff.md) |
| **5** | **Flags and answers.** The four flags between roots, the five answers, kept | run two agents in two worktrees and be told where they meet | M4 |
| **6** | **As built, and review.** The branch's changed nodes beside the plan; *found* touches; the read half of the handoff; the review tab | verify an agent's leaf in seconds | M5 |
| **7** | **Timeline and insights.** Drawn from the ref's history | see what happened while you were away, and where you are the slow part | M3 |

Later, when the above is liked in real use: other machines (pushing and fetching the ref), agents answering flags among themselves,
`▶` that starts an agent itself (`run`), a lead agent, a root mirrored to a GitHub issue, a tour made from a task ("walk me through
what 2.3 changed").

## 5. Left out on purpose

- Estimates, points, due dates, sprints. Size is computed; the backlog's order is the priority; the timeline's future is an order.
- Limits on how many cards a column may hold. Nothing to limit until several people share a board.
- Assigning tasks to agents automatically. You hand a task over; an agent takes the next ready leaf under it.
- Locks. A flag informs; only a need makes a task wait.
- A *failed* state, and a silent task going back to the queue by itself ([06](06-from-vercel-board.md) §3).
- Channels, permissions, Slack: one clone, one person.
- The storage format beyond the sketch in [01](01-model.md) §9, the merge rules of the ref, the CLI's exact commands. After the mockups.

No longer left out (2026-11-26): the board, labels, and a kind on a task. You asked for them, and with fields a board costs nothing
to make ([07](07-tasks-page.md) §4).

Back: [`README.md`](README.md)
