# 07 The Tasks page: board, agents, backlog, timeline, insights

```
tasks page
├── 1. where it lives
├── 2. the frame
├── 3. the board
├── 4. a board is generated
├── 5. the backlog
├── 6. the timeline
├── 7. insights
├── 8. the task panel: the fields
├── 9. from a node
├── 10. keys
└── 11. the agents
```

**Changed 2026-11-27, after you tried `mockup-3.html`:** the page has a **focus**. The board starts with the roots; you go into one and
see its children, and into one of those, to the leaves (§2, §3, K28). Listing every leaf of a big project was the problem.
And a fifth view, **Agents**: one card for each agent (§11, K29).

Written 2026-11-26. Until now tasks were a tree in the sidebar and marks on the canvas. This file gives them a main surface. The example
is the same plan as before, an hour and a half later, at 11:08 ([09](09-mockup-3.md) §4 has every time and every text).

## 1. Where it lives

A tab of its own, **V-NOC Tasks**, in the editor area, like the canvas tab and the docs tab (K13).

| Part | Where | Is for |
|---|---|---|
| **the outline** | the TASKS tree in the sidebar ([02](02-screens.md) §2), unchanged | folding, zooming in, always there |
| **the Tasks page** | an editor tab | the state of the work: what is where, what is next, what waits for you, what happened |
| **the lens** | the canvas ([05](05-views-experiment.md) §3) | what a task touches, on the code |

Why a tab and not a second face of the canvas (the idea in 05 §4): `ui-redesign/01` §5 already decided that the web's
`Code · Docs · Canvas · Tasks` become VS Code's editor tabs. And a tab can sit **beside** the canvas: you click a card on the board and
its node is ringed on the canvas next to it. A face that replaces the canvas can never show both.

```
┌ side bar ──────────┐┌ group 1: V-NOC Tasks ─────────────────┐┌ group 2: V-NOC canvas ───────┐
│ STRUCTURE          ││ board · backlog · timeline · insights ││ the code, with the lens on   │
│ TASKS   your turn 5││                                       ││                              │
└────────────────────┘└───────────────────────────────────────┘└──────────────────────────────┘
```

The six verbs of `ui-redesign/01` §4 hold here too. Nothing new to learn:

| Gesture on a task (card, row, bar) | Verb | Result |
|---|---|---|
| click | Select | the panel shows it. If the canvas is visible, its nodes are lit there (05 §2). Nothing opens |
| `⌖` · double-click, on a task that has children | **Focus** | the page shows only what is under it (§2). The same verb, button and Back as in MAIN |
| `⊞` | Open in Canvas | the canvas opens beside the page, lens on this task |
| `↗` | Go to Code | the node's code. A ghost has none |
| click a node's task mark, anywhere | Select | the page (if open) selects that task |

| Who opens the page | How |
|---|---|
| the TASKS section | `⊞` in its title, as STRUCTURE opens the canvas |
| the status bar | `V-NOC ◐ 2 · your turn 5` : opens the page on *Your turn* |
| the palette | `V-NOC: Open Tasks` |

## 2. The frame

```
┌ V-NOC Tasks ───────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [ Board │ Agents │ Backlog │ Timeline │ Insights ]  view: By state ▾  code: All ▾  Search tasks… ( / )  Your turn 5  + │
│ [←]  ⌖ All tasks › Add discount codes › 2 Apply a discount                                      3 leaves under it      │
├──────────────────────────────────────────────────────────────────────────────────────────────┬─────────────────────────┤
│                                                                                              │                         │
│  the view                                                                                    │  the task panel (§8)    │
│                                                                                              │  the selected task      │
│                                                                                              │                         │
└──────────────────────────────────────────────────────────────────────────────────────────────┴─────────────────────────┘
```

| Thing | Rule |
|---|---|
| the five views | five pictures of **one** list of tasks (K14): by state, by who, by what is next, over time, in numbers. A filter, the scope, the selection and the panel stay when you switch |
| `view ▾` | which generated board or list (§4). Only on Board and Backlog |
| **the focus** (the second line) | a path of tasks, as MAIN's focus is a path of nodes (`ui-redesign` R2). Empty: all tasks, and what you see are the **roots**. Focus a root: its children. Focus one of those: its children, down to the leaves. `[←]` is one level up; a crumb jumps up to it. All four views show only what is under the focus (K28) |
| what the focus is for | a big plan. Fifteen roots are fifteen cards, not four hundred leaves; you open the one you care about |
| `code ▾` | which code: **All** · **Under MAIN's focus** (tasks that touch a node under it) · **On the selected node**. The page follows the code you are looking at. It was called *scope*; with a focus of tasks on the same bar the word was unclear |
| search | title, number, id, node name, label. `/` puts the cursor in it |
| **Your turn 5** | everything that waits for a person, in one list ([08](08-agents-and-handoff.md) §6): questions, reviews, plans to approve, flags. A click opens the list over the view |
| `+` | a new idea, into the backlog |
| the panel | closed until a task is selected. `Esc` closes it |

## 3. The board

Where the work is. Columns are states. **A card is a task one level under the focus**: a root, then a part of it, then a leaf.

```
 ⌖ All tasks                                                                                  2 roots · 10 leaves

   Todo 0          Doing 1                     Needs you 1                  Review 0        Done 0
                                               ▒ your turn                  ▒ your turn
                   ┌─────────────────────────┐ ┌─────────────────────────┐
                   │ ▣ Give the stock back ⌖ │ │ ▣ Add discount codes  ⌖ │
                   │ ▰▱▱                     │ │ ▰▰▰▰▱▱▱                 │      the bar is cut in pieces,
                   │ 1/3 · 3 leaves · D ↩1   │ │ 1/7 · 3 tasks · A       │      one colour for each state
                   │ ! 2                     │ │ ? 1 · ◎ 1 · ! 2         │
                   └─────────────────────────┘ └─────────────────────────┘
   ◇ Clean up logging     proposed by agent C · 4 steps · ! 1                                       Approve…
   Backlog 4 ›
```

Double-click *Add discount codes*, or its `⌖`:

```
 [←]  ⌖ All tasks › Add discount codes                                                        7 leaves under it

   Todo 1                     Doing 0     Needs you 1                 Review 1                    Done 0
   ┌───────────────────────┐              ┌─────────────────────────┐ ┌─────────────────────────┐
   │ ▣ 3 Record it on th ⌖ │              │ ▣ 2 Apply a discount  ⌖ │ │ ▣ 1 Store and look u… ⌖ │
   │ ▱▱                    │              │ ▰▰▱                     │ │ ▰▰                      │
   │ 0/2 · 2 leaves        │              │ 0/3 · 3 leaves · A      │ │ 1/2 · 2 leaves · A      │
   └───────────────────────┘              │ ? 1 · ! 2               │ │ ◎ 1                     │
                                          └─────────────────────────┘ └─────────────────────────┘
```

And into *2 Apply a discount*: the leaves, each on its node.

```
 [←]  ⌖ All tasks › Add discount codes › 2 Apply a discount                                   3 leaves under it

   Todo 1  ready 1     Doing 1             Needs you 1         Review 0        Done 0
   ┌────────────────┐  ┌────────────────┐  ┌────────────────┐
   │✎ checkout_ord… │  │✎ OrderRequest… │  │✎ OrderRequest  │
   │2.3           ! │  │2.2  A  44m     │  │2.1 A ?  46m    │
   └────────────────┘  └────────────────┘  └────────────────┘
```

| Thing | Rule |
|---|---|
| columns | **Todo · Doing · Needs you · Review · Done.** In Todo the *ready* cards are on top and full, the *waiting* ones under them, dim, saying for what (`⊘ B.1`). A waiting card becomes ready by itself |
| the two tinted columns | **Needs you** and **Review** are yours. If they are empty, nothing under the focus waits for you |
| a **parent** card | its title · `⌖` · its bar, one piece for each leaf, coloured by state · `done/all` · how many are inside · who is on it · what is in it: `? 1` a question, `◎ 1` a review, `! 2` flags, `↩1` handed over |
| a parent's column | the state that most needs a look among what is under it: needs you, then quiet, review, doing, waiting, ready, done ([01](01-model.md) §2.1). So a root with one question in it is in *Needs you*, and you go in to find it |
| a **leaf** card, line 1 | the role and **the node**, as in the tree |
| a leaf card, line 2 | the number · who has it · how long in this state · marks: `!` a flag · `?` a question · `↩1` handed over once · `✓ch` `✗ch` the check · `◔` quiet |
| going in and out | `⌖` or a double-click on a parent card: focus it. `[←]`, `Backspace` or a crumb: up. The sidebar tree does the same with `⌖` on a row |
| a proposed root | one line with **Approve…**; not a card. Its leaves are not work yet. Only at *All tasks* |
| the backlog | **never on the board.** `Backlog 4 ›` goes to the Backlog view. A board with a column that only grows hides the four that mean something |
| hover a leaf card | cards on the **same node** light up |
| click | §1: selected, the panel shows it, the canvas (if visible) lights its nodes: one for a leaf, all of them for a parent |
| `show: this level ▾` | **leaves**: every leaf under the focus, in rows by the focus's children. The first mockup's board; right for a small task, too long for a big one |

The same board with `show: leaves`, at *Add discount codes*:

```
                        Todo 3          Doing 1         Needs you 1     Review 1        Done 1
 ▾ 1 Store and look… ⌖                                                  + find_disc…    + Discount
 ▾ 2 Apply a disco…  ⌖  ✎ checkout_… !  ✎ …total  A     ✎ OrderRequ… ?
 ▾ 3 Record it on…   ⌖  ✎ Completed…
                        ✎ create_or…
```

**The board moves by itself.** Agents move the cards. You drag a **leaf** for three things only (a parent card does not drag: its
column is computed):

| Drag | Means | Asks for |
|---|---|---|
| Review → Done | pass it | nothing |
| Review → Doing | send it back | a line of why, which the agent reads |
| Todo → Doing | hand it to an agent, or take it yourself | which agent (`▶`) |

Dropping a task and answering a question are not drags: they are in the panel.

## 4. A board is generated

Every task has fields (§8). A board is a few choices over the fields, and nothing else (K16). It always draws what is under the focus:

```
 where  [ kind=bug ]  [ + ]      columns  [ state ▾ ]      rows  [ file ▾ ]      order  [ plan ▾ ]      show  [ leaves ▾ ]
```

| Choice | From | Examples |
|---|---|---|
| **where** | any field or label | `kind=bug` · `agent=A` · `state=ready` · `touches=app/checkout.py` · `handed over>0` |
| **columns** | a field with few values | state (default) · agent · kind · root · any label |
| **rows** | the same, or none | task (the focus's children) · agent · **file** · **folder** · worktree |
| **order** | inside a column | the plan's order (default) · time in state · rank |
| **show** | | this level (default, §3) · leaves. A board by agent or by file is about leaves, so it shows the leaves under the focus |

The boards that come with it:

| View | Columns | Rows | Answers |
|---|---|---|---|
| **By state** (default) | state | none: this level | where is the work |
| **By agent** | agent (and *nobody*) | state | who has what; who has nothing |
| **By file** | state | the file of the node | where in the code the work is. Two cards in one row are two tasks in one file |
| **Ready** | root | none | `where state=ready`: what an agent can take now |

```
 By file                Todo            Doing           Needs you       Review          Done
 app/checkout.py        2.3 !           B.1 D !
 app/models.py                          2.2 A           2.1 ?
 app/discounts.py                                                       1.2             1.1
 app/orders.py          3.1   3.2
 app/payments.py                                                                        B.2 !
 tests/test_checkout.py B.3 ⊘
```

| Rule | Why |
|---|---|
| a view is saved as a small file beside the tasks, in the same ref | every worktree has it, and **an agent can make one**: "show me a board of the bugs by agent" is one command |
| a view stores the four choices, never the cards | it cannot go stale |
| a computed field (state, size, time in state, the node's file) can be used like a stored one | most of what you want to group by is computed |
| dragging between columns that are not states sets that field: onto *agent D* hands it to D; onto `kind=bug` sets the kind | one gesture, whatever the board |

## 5. The backlog

What to do next. The board is about leaves; **the backlog is about roots.**

```
 ▾ NOW       2 roots · 10 leaves · 2 agents
   ◐ Add discount codes                  feature  ▰▱▱▱▱▱▱ 1/7   A      7 nodes · 4 files   ! 2  ? 1
   ◐ Give the stock back on any paymen…  bug      ▰▱▱ 1/3       D ↩1   3 nodes · 3 files   ! 2
 ▾ PROPOSED  1                                                                       an agent's plan: your yes
   ◇ Clean up logging                    chore    4 steps       by C   6 nodes · 5 files   ! 1      Approve…
 ════════════════════════════════════════════ the line ═════════════════════════════════════════════════════
 ▾ NEXT      drag to rank
 1 ◌ Expire a discount code              feature  planned · 3 steps    3 nodes · 2 files   meets Add discount codes
 2 ◌ Refund an order                     feature  not planned                                        Plan it ▶
 3 ◌ Keep the stock in a database        chore    not planned          ~ app/inventory.py            Plan it ▶
 4 ◌ Limit checkout to 5 a minute        feature  not planned          ~ api.py::checkout            Plan it ▶
   + Add an idea…
 ▸ DROPPED   1
```

| Thing | Rule |
|---|---|
| **above the line** | what is going on: the roots on the board, and the plans that wait for your yes |
| **below the line** | **ideas** (`◌`), in the order you want them. The order is the priority; there is no other (K19) |
| an idea, **not planned** | a title and a few lines. It may point at nodes it is about (`~`, [01](01-model.md) §3), so it is on the code from the first minute |
| **Plan it ▶** | hand the idea to an agent to plan. It comes back with children, touches and ghosts, still below the line |
| an idea, **planned** | shows its size (steps, nodes, files) and **what it would meet**: the open roots its touches collide with. You see the collision before anyone starts |
| drag across the line | upward: start it. Its leaves become ready or waiting, and it is on the board. Downward: park it; allowed only when nobody has any of it |
| a row | title · kind · bar or *planned / not planned* · who · **size** · marks. A click selects; the panel shows the root |
| a row above the line **unfolds** | `▸` shows its children under it, and theirs: the plan as a nested list, with the same marks. `⌖` on any of them focuses the page there |
| size | computed: leaves, nodes, files. It is the only estimate, and nobody types it |
| DROPPED | folded. Each keeps its line of why |

`New Idea Here…` in a node's menu (card, row, editor) adds an idea about that node at the bottom of NEXT.

## 6. The timeline

What happened, and what is left. **Nothing on it is typed in**: it is drawn from the log ([08](08-agents-and-handoff.md) §4).

```
                       09:00     09:30     10:00     10:30     11:00 now │ left, in order
 Add discount codes    ·├ 1.1 ──┤◎✓├ 1.2 ─────┤◎  ├2.1┤?  ├ 2.2 ───────◐ │ 2.3 !   3.1   3.2
   A · discount-codes
 Give the stock back   ├ B.2 ───┤◎✓├ B.1 ─ B ─────────┤↩   ├ B.1 ─ D ──◐ │ B.3 ⊘ B.1
   fix-stock-leak
 waiting for you                             ░░ 1.2 review ░░░░░░░░░░░░░░ 60 min
                                                  ░░ 2.1 question ░░░░░░░ 46 min
 you                  ▲ approved A's plan  ▲ passed 1.1, B.2      ▲ gave B.1 to D
```

| Thing | Rule |
|---|---|
| a lane | a child of the focus: at *All tasks* a root (one root is worked on one branch), inside a root one of its parts, inside a part a leaf. `lanes ▾`: by task · by agent · **by node** |
| a bar | one leaf, from the moment someone took it to the moment they stopped. Its colour is who had it |
| the end of a bar | how it stopped: `◎` finished · `↩` handed back · `?` asked · `◐` still going. A `✓` after `◎` is your pass |
| a handoff | the same leaf, two bars, two colours: `B.1 ─ B ─┤↩  ├ B.1 ─ D` |
| **waiting for you** | one hatched bar for each thing that waits for a person, as long as it has waited. The lane you can make shorter |
| **you** | your clicks: approved, passed, sent back, answered, settled, handed over |
| right of *now* | **order, not time.** What each lane has left, in the order it can be done, with `⊘` where it waits. No dates: nobody estimated anything (K20) |
| zoom | an hour · a day · a week. A day shows one bar per root |
| click a bar | selects the leaf. Click a mark on the *you* lane: the entry in the log |

**Lanes by node** is the history of the code: one lane per node, every task that ever touched it.

```
 checkout_order        ├ B.1 ─ B ─────────┤↩   ├ B.1 ─ D ──◐ │ 2.3 !
 OrderRequest                     ├2.1┤?
 OrderRequest.total                        ├ 2.2 ─ A ──────◐ │
```

## 7. Insights

Small on purpose. A row of numbers and four pictures, all computed, for what is under the focus. Each answers one question.

```
 open 8 · ready 3 · doing 2 · your turn 5 · quiet 0 · handed over 1                        today ▾   all roots ▾

 ┌ DONE AGAINST PLANNED ─────────────┐ ┌ WAITING FOR YOU ─────────────────┐ ┌ PLANNED AND AS BUILT ────────────┐
 │ leaves                            │ │ now                              │ │ of 4 leaves built                │
 │ 10    ╭──────────────────── 10    │ │ ◎ 1.2 review            60 min   │ │ as planned            3          │
 │       │  planned                  │ │ ? 2.1 question          46 min   │ │ + a node not planned  1  B.1     │
 │  3 ───╯                           │ │ ◇ Clean up logging      18 min   │ │ planned, not touched  0          │
 │           ╭──────────────── 2     │ │ today: 4 answered · median 6 min │ │                                  │
 │  0 ───────╯  done                 │ │        longest 60 min (open)     │ │ by agent  A 2/2 · B 1/2 · D –    │
 │    09:00       10:00      11:00   │ │                                  │ │                                  │
 └───────────────────────────────────┘ └──────────────────────────────────┘ └──────────────────────────────────┘
 ┌ BUSY NODES ─────────────────────────────────────────────────────────────────────────────────────────────────┐
 │ ƒ checkout_order       3 tasks · 1 flag · 1 handoff        ƒ OrderRequest.total   2 tasks · 1 flag          │
 │ ◆ OrderRequest         2 tasks · 1 question                ƒ find_discount        3 tasks                   │
 └─────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

| Picture | Question | Read it as |
|---|---|---|
| **Done against planned** | are we getting there, and is the plan growing? | the top line is leaves planned: it steps up when a plan is approved or grows. The bottom is leaves done |
| **Waiting for you** | am I the slow part? | what waits now and for how long; how fast you answered today |
| **Planned and as built** | how good are the plans? | of the leaves built: as planned, with a node that was not planned, with a planned node not touched. By agent |
| **Busy nodes** | where in the code is the work piling up? | nodes with the most tasks, flags, questions and handoffs. A click reveals the node |

A cumulative chart by state (how many leaves in each column over time) is left out until one of these four is not enough.

## 8. The task panel

The right side of the page: the selected task. It is the dock of [02](02-screens.md) §4 standing up; under the canvas the dock stays as it is.

```
┌ B.1  ✎ checkout_order ───────────────────── ◐ doing ┐
│ agent D via you · fix-stock-leak · 28 min    ▶  ⋯   │
│ [ Brief │ Log 6 │ Review ]                          │
│ ↩ handed over once · B → D · 10:40   Read it ›      │
│                                                     │
│ PLAN                                        ✎ Edit  │
│ Catch Exception, not only TimeoutError; call        │
│ cancel_checkout; raise again. Keep the order of     │
│ the steps.                                          │
│                                                     │
│ TOUCHES                                             │
│ ✎ checkout_order                           ⊞  ↗     │
│ · charge_payment                                    │
│ ✎ cancel_checkout          found, not in the plan   │
│                                                     │
│ CHECK   pytest tests/test_checkout.py               │
│ ✗ 1 failing · run 10:29 by agent B          Run     │
│                                                     │
│ FLAGS   ! both change it · 2.3, agent A    Settle   │
│                                                     │
│ FIELDS                                              │
│ id k7f3 · kind bug · root Give the stock back…      │
│ branch fix-stock-leak @ 3fa9c1e                     │
│ made by you 09:02 · first taken 09:36               │
│ size 1 node · handed over 1                         │
│ labels  area=checkout   + label                     │
└─────────────────────────────────────────────────────┘
```

| Tab | Shows |
|---|---|
| (a parent) | the Brief of a root or a part: its plan, **what is inside** as rows with their marks, its check, and `⌖` to focus on it |
| **Brief** | what whoever takes it needs: the plan, the touches, the needs, the check, the flags, the fields. The same thing an agent is given ([08](08-agents-and-handoff.md) §7) |
| **Log** | what happened, newest first: notes, questions and answers, handoffs, your clicks. A line at the bottom to say something |
| **Review** | planned and as built ([02](02-screens.md) §7). Only when there is something built |

**The fields.** Every task has them; a view can filter, group and order by any of them (§4).

| Field | Example | Typed or computed |
|---|---|---|
| id | `k7f3`. Never changes. What you give an agent | made once |
| number | `B.1`. Its place in the tree | computed |
| title | *checkout_order* (a leaf: its node, unless you name it) | typed, or the node |
| kind | feature · bug · chore, or any word. Set on a root, the same for what is under it | typed |
| state | [01](01-model.md) §2.1 | set by what happens; four of the ten are computed |
| who has it | `agent D via you`, worktree, branch, since when | the claim |
| check | the command that proves it. A child without one uses its parent's | typed |
| touches, needs, flags | | typed · mostly computed · computed |
| labels | `area=checkout`. Any `key=value`; one value for a key | typed |
| size | leaves · nodes · files | computed |
| times | made · first taken · finished · in this state · waited for you | computed from the log |
| handed over | how many times it changed hands | computed |
| branch, pull request | where the code is | from the claim |

No due date, no estimate, no points. They would be typed, and would be wrong.

## 9. From a node

A task is always one step from its code; the code is one step from its tasks.

| On a node | Shows | Click |
|---|---|---|
| its task marks, on the card and the row | `✎ 2.3 ○` `✎ B.1 ◐`: the open leaves that touch it (05 §3) | selects that task, on the page too |
| `▣ 2` | how many open tasks | the page, scope *On the selected node* |
| **Task History** in its menu | every task that ever touched it, newest first, with who and when: the lane of §6 as a list | a task |
| `New Idea Here…` in its menu | | an idea about this node, in the backlog |

On the page, `scope: Under the focus` is the same thing the other way: focus `app/checkout.py` in MAIN, and the board is the work in that file.

## 10. Keys

| Key | Does |
|---|---|
| `1` `2` `3` `4` `5` | Board · Agents · Backlog · Timeline · Insights |
| `/` | search |
| arrows | move between cards, rows, bars |
| `Enter` | select; on a selected parent, focus it |
| `Backspace` | the focus, one level up |
| `Ctrl/Cmd+Enter` | Go to Code |
| `Y` | Your turn |
| `Esc` | close the panel, then the list, then clear the search |

## 11. The agents

Added 2026-11-27: you asked for a better way to see the agents and how far each one is. The board answers "where is the work"; this
view answers **"what is each agent doing, and what does it need from me"**. One card for each agent that has a claim, or had one today.

```
 2 working · 1 waiting for you · 0 quiet · 1 stopped · 0 idle · 0 ready, no one has

 ┌ ● agent A  via you ──────────────────────── ◐ working ┐   ┌ ● agent D  via you ────────────────────── ◐ working ┐
 │ ⑂ discount-codes   [ Add discount codes ]             │   │ ⑂ fix-stock-leak   [ Give the stock back on any… ]  │
 │ ▰▰▰▰▱▱▱                                               │   │ ▰▰▱                                                 │
 │ NOW                                                   │   │ NOW                                                 │
 │ [ ◐ 2.2 ✎ OrderRequest.total ]   44 min               │   │ [ ◐ B.1 ✎ checkout_order ! ]   28 min               │
 │ TODAY · 09:00 TO NOW                                  │   │ TODAY · 09:00 TO NOW                                │
 │ ·▇1.1▇▇ ▇▇1.2▇▇▇▇ ▇2.1 ▇▇▇▇2.2▇▇▇▇▇▇▇                 │   │                               ▇▇▇▇B.1▇▇▇▇           │
 │ WAITS FOR YOU                                         │   │ NEXT, IN ORDER                                      │
 │ [ ◎ 1.2 + find_discount ]  60 min   Review            │   │ [ ⊘ B.3 + test_cancel_on_error  ⊘ B.1 ]             │
 │ [ ? 2.1 ✎ OrderRequest ]   46 min   Answer            │   │ LAST WORD                                           │
 │ NEXT, IN ORDER                                        │   │ 10:41 · note on B.1: "Read the handoff. Moving      │
 │ [ ○ 2.3 … ! ] → [ ○ 3.1 … ] → [ ○ 3.2 … ]             │   │ check_stock and reserve_stock out of the try."      │
 │ LAST WORD   10:24 · took 2.2                          │   │ today: 0 finished · as built –                      │
 │ today: 2 finished · 1 question · as built 2/2         │   │                     Log   Stop…   Give it a task    │
 │                     Log   Stop…   Give it a task      │   └─────────────────────────────────────────────────────┘
 └───────────────────────────────────────────────────────┘
 ┌ ● agent B  via you ───────────────────────── ↩ stopped ┐  ┌ ● agent C  via you ──────────────── ? waiting for you ┐
 │ ⑂ fix-stock-leak   now with agent D                    │  │ no worktree yet   [ Clean up logging ]                │
 │ NOW   handed B.1 back at 10:31 · out of context        │  │ NOW   proposed a plan at 10:50 · 4 steps · ! 1        │
 │       Read the handoff ›                               │  │       nothing starts before your yes                  │
 │ ▇▇B.2▇▇ ▇▇▇▇▇▇B.1▇▇▇▇▇▇                                │  │ WAITS FOR YOU   [ Clean up logging ]  18 min   Look   │
 │ today: 1 finished · 1 handed back · as built 1/2       │  │ today: 0 finished · 1 plan                            │
 └────────────────────────────────────────────────────────┘  └───────────────────────────────────────────────────────┘
```

| Part of a card | Is | From |
|---|---|---|
| the head | the agent, through whom, and **its state**: working · waiting for you (everything it has waits for a person) · quiet · stopped · idle | the claims; *quiet* from its worktree ([08](08-agents-and-handoff.md) §2) |
| the second line | its worktree, the root it is on, and that root's bar cut by state | |
| **Now** | the leaf it has, and for how long. A stopped agent: how it stopped, and its handoff note | |
| **Today** | its own strip of the timeline: one bar for each leaf it worked on | the log |
| **Waits for you** | its questions and its reviews, each with how long and the button. This is *Your turn*, cut by agent | |
| **Next, in order** | what it will take after this one, with flags and waits marked. It is where you see that an agent is about to run into another | the plan's order, the needs |
| **Last word** | its newest line in the log | |
| the foot | today: finished, questions, handoffs; **as built**: how many of its leaves came out as planned | the log, the branch |
| **Log** · **Stop…** · **Give it a task** | the log of what it is on · ask it to hand back (it writes the handoff note; the leaf is ready again, with its branch) · hand it a ready leaf or a root | |
| a card **no one** | ready leaves under a root that nobody holds, with **Hand to an agent ▶** | |

| Rule | Why |
|---|---|
| a card with something that waits for you has a blue edge and is first | the agents you are holding up are the ones to look at |
| every chip is a task: a click selects it, the panel and the canvas follow; a double-click on a root focuses it | one click to the node holds here too |
| the view follows the focus: only the agents with work under it | "who is on *Add discount codes*" |
| nothing on a card is typed in | it is the claims and the log; an agent does nothing extra to appear here |

What this view is not: a place to start or configure agents. `▶` copies a line for an agent today ([08](08-agents-and-handoff.md) §8);
starting one from here comes with `run`, later.

Next: [`08-agents-and-handoff.md`](08-agents-and-handoff.md)
