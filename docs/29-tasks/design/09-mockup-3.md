# 09 Mockup 3: the Tasks page

```
mockup 3
├── 1. the question, and what it is
├── 2. what works, what is a picture
├── 3. the window
├── 4. the fixture: the same plan at 11:08
├── 5. the frames to reach
└── 6. not to build
```

For whoever builds `tasks/mockup-3.html`. Read first: [`07-tasks-page.md`](07-tasks-page.md) (every screen), then
[`08-agents-and-handoff.md`](08-agents-and-handoff.md) §5 to §7 (the handoff note, the question, Your turn, the brief).
[`01-model.md`](01-model.md) §2 has the states and the fields.

## 1. The question

**With a board, a backlog and a timeline in front of me, do I know in ten seconds what waits for me, and can I get from any card to its
code in one click?** Nothing moves by itself: it is one moment, 11:08. A few things you do change it (§2).

One file, plain HTML, CSS and JS, codicons from the CDN. **Grow it from [`mockup-2.html`](mockup-2.html)**: its window, sidebar, TASKS
tree, canvas with the lens (view A), dock, cards and colours stay. Its Board face (view B) is the start of the new board and leaves the
canvas's switch; the Blueprint face goes.

## 2. What works, what is a picture

| Works | A picture |
|---|---|
| two editor tabs, `V-NOC Tasks` and `V-NOC canvas`, and **side by side** (the strip under the window: *Layout: tabs · side by side*) | dragging a tab |
| the page's bar: the four views, `view ▾`, `scope ▾`, search, **Your turn 5**, keys `1` to `4`, `/`, `Y`, `Esc` | `+` (a message) |
| **Board**: columns, rows that fold, ready above waiting, the two tinted columns, the proposed row, `Backlog 4 ›`, hover lights the same node, `show: leaves · roots` | |
| the three drags: Review → Done · Review → Doing (asks for a line) · Todo → Doing (asks which agent) | any other drag: the card goes back |
| **generated boards**: `view ▾` with *By state · By agent · By file · Ready*, and the four choices with columns `state · agent · kind` and rows `root · agent · file · none` | saving a view; `where` beyond the search box |
| **Backlog**: the four sections, drag to rank under the line, drag *Expire a discount code* over the line (its three leaves appear on the board, ready) | **Plan it ▶** (a message); dragging a not-planned idea up: *"Plan it first"* |
| **Timeline**: lanes by root, by agent, by node; bars with their end marks; the hatched *waiting for you* lane; the *you* lane; right of now; click a bar | zoom: an hour only |
| **Insights**: the number row and the four pictures, drawn from the fixture; a click on a busy node reveals it | `today ▾`, `all roots ▾` |
| **the panel**: Brief · Log · Review for any task; the handoff banner on B.1; the fields; `⊞` and `↗` on a touch | Edit, Run, `+ label`, Settle, the line to write in the log |
| **Your turn**: the list over the view; **Answer** on the question works: pick an option, 2.1 becomes ready, the count is 4, the log has your answer, the hatched bar ends | Review, Look, Settle: they select the task and open the panel on the right tab |
| **one click to the node**, from a card, a row, a bar, a line in Your turn: side by side, the canvas rings the node with the lens on that task; in tabs, nothing opens, and `⊞` switches to the canvas | |
| the status bar: `V-NOC ◐ 2 · your turn 5`, a click opens Your turn | |
| the sidebar's TASKS tree, as in mockup 2, with the new marks (`?` `◎` `↩1` `◔`), the filter *Your turn*, and `⊞` to open the page | |

## 3. The window

As mockup 2: activity bar, a 300 px sidebar, the editor area, the status bar. The editor area has a tab strip. In *tabs* layout the page
fills it; in *side by side* the page is the left two thirds and the canvas the right third, each with its own tab. The panel is 360 px,
inside the page, closed until a task is selected. Dark and light, as before.

## 4. The fixture

Minicart, and the plan of [04](04-mockup-1.md) §4: the same tasks, touches and plan texts. It is 11:08 on 2026-11-26.

**The leaves now**

| # | Writes | State | Who · since | Marks |
|---|---|---|---|---|
| 1.1 | `+ Discount` | `✓` done | agent A · passed 09:40 | |
| 1.2 | `+ find_discount` | `◎` review | agent A · since 10:08 | check passes |
| 2.1 | `✎ OrderRequest` | `?` needs you | agent A · asked 10:22 | a question |
| 2.2 | `✎ OrderRequest.total` | `◐` doing | agent A · since 10:24 | |
| 2.3 | `✎ checkout_order` | `○` ready | | `!` F1 |
| 3.1 | `✎ CompletedOrder` | `○` ready | | |
| 3.2 | `✎ create_order` | `○` ready | | |
| B.1 | `✎ checkout_order` | `◐` doing | agent D · since 10:40 | `↩1` · `!` F1 · check 1 failing · `✎ cancel_checkout` *found* |
| B.2 | `✎ retry_charge` | `✓` done | agent B · passed 09:40 | `!` F2 |
| B.3 | `+ test_cancel_on_error` | `⊘` waiting | needs B.1, by hand | |

Roots: *Add discount codes* · feature · agent A · `discount-codes` · 1/7 · check `pytest tests/`. *Give the stock back on any payment
error* · bug · agent D (was B) · `fix-stock-leak` · 1/3 · check `pytest tests/test_checkout.py`. *Clean up logging* · chore ·
`◇` proposed by agent C at 10:50 · 4 steps. Ghosts: `discounts.py`, `Discount` and `find_discount` are *on a branch*;
`test_cancel_on_error` is *planned*. Flags F1 and F2 as in 04.

**The day** (everything on the timeline and in the logs comes from this)

| Time | Who | What |
|---|---|---|
| 09:02 | you | made *Give the stock back…*, gave it to agent B |
| 09:05 | agent A | proposed *Add discount codes*, 7 leaves |
| 09:10 | agent B | took B.2 |
| 09:12 | you | approved agent A's plan |
| 09:14 | agent A | took 1.1 |
| 09:34 | agent B | finished B.2 |
| 09:36 | agent A | finished 1.1 · agent B took B.1 |
| 09:37 | agent A | took 1.2 |
| 09:40 | you | passed 1.1 and B.2 |
| 10:08 | agent A | finished 1.2. *Changed: find_discount in app/discounts.py, and a dict with WELCOME10 and HALF50. Left out: nothing. Unexpected: nothing.* Check passes |
| 10:09 | agent A | took 2.1 |
| 10:22 | agent A | asked on 2.1 ([08](08-agents-and-handoff.md) §6, the text as it is there) |
| 10:24 | agent A | took 2.2 |
| 10:29 | agent B | step on B.1: *"Moved the body into the try. Ran the check: 1 failing."* |
| 10:31 | agent B | handed B.1 back, out of context ([08](08-agents-and-handoff.md) §5, the note as it is there) |
| 10:40 | you | gave B.1 to agent D |
| 10:41 | agent D | note on B.1: *"Read the handoff. Moving check_stock and reserve_stock out of the try."* |
| 10:50 | agent C | proposed *Clean up logging* |

**The backlog, under the line**

| Rank | Idea | Kind | Planned | About |
|---|---|---|---|---|
| 1 | Expire a discount code | feature | 3 steps: `✎ Discount` · `✎ find_discount` · `+ tests/test_discounts.py::test_expired_code`. Meets *Add discount codes* | |
| 2 | Refund an order | feature | no | |
| 3 | Keep the stock in a database | chore | no | `~ app/inventory.py` |
| 4 | Limit checkout to 5 a minute | feature | no | `~ api.py::checkout` |

Dropped: *Send an email when stock is low* · 2026-11-25 · *"not now"*.

**Your turn**, **the number row**, **Insights**: as drawn in [07](07-tasks-page.md) §7 and [08](08-agents-and-handoff.md) §6. You
answered four things today, after 7, 4, 6 and 9 minutes.

## 5. The frames to reach

| Frame | How |
|---|---|
| the board at 11:08: two tinted columns with one card each, *Your turn 5* | load |
| a card selected: the panel's Brief; side by side, its node ringed on the canvas | click 2.3 |
| `checkout_order` lit in two rows | hover 2.3 or B.1 |
| the handoff: the banner, the note in two halves, `cancel_checkout` *not in the plan* on the read side | click B.1, **Read it ›** |
| the question, answered: 2.1 leaves *Needs you*, the count is 4 | *Your turn* → **Answer** |
| a review passed by a drag | 1.2, Review → Done |
| *By file*: `app/checkout.py` with two cards in its row | `view ▾` |
| *By agent*: a column *nobody* with what no one has | `view ▾` |
| the backlog; an idea that says what it would meet; started by a drag | Backlog, drag rank 1 over the line |
| the timeline: B.1 in two colours; two hatched bars under them | Timeline |
| the history of `checkout_order` as a lane | `lanes ▾` → by node |
| insights: *Waiting for you* says 60 minutes | Insights |
| scope: only the work in `app/checkout.py` | focus the file in MAIN, `scope ▾` → Under the focus |
| the page gone, the canvas with its marks, as in mockup 2 | the canvas tab |

## 6. Not to build

- Agents doing anything by themselves, a clock, a card that moves without you: mockup 4.
- Settling a flag, approving a plan, the review tab's buttons: mockups 4 and 5.
- Creating or editing a task, a label, a view.
- Real markdown, a layout engine, a chart library: the four pictures are drawn by hand from the fixture.

After trying it, tell me: which view you opened first, whether the page beside the canvas or the page alone felt right, whether you
read the handoff note or skipped it, and what you looked for on a card and did not find.

## 7. After the first cut (2026-11-27)

`mockup-3.html` was built and tried. What you said, and what changed in the file:

| You said | Changed |
|---|---|
| the first thing should be the roots; tasks are nested, and nested again | the fixture got its middle level back (*1 Store and look up codes*, *2 Apply a discount*, *3 Record it on the order*: the first cut had dropped it). The board opens on the roots as cards ([07](07-tasks-page.md) §3) |
| focus on one task, see its children, and go on down; a big project cannot list everything | the focus: `⌖` or a double-click on a parent card, a crumb line with `[←]`, `Backspace`. Board, Backlog, Timeline and the number row follow it. `show: leaves` keeps the old board |
| nested in a list | the sidebar tree and the Backlog's NOW rows unfold: root, part, leaf |
| the board by file and by agent is the good part | kept; both draw the leaves under the focus |
| a better way to see the agents and their progress | a fifth view, **Agents** ([07](07-tasks-page.md) §11): a card for each agent with now, today, waits for you, next, last word. Answer and Review work from the card; Stop… and Give it a task are pictures |
| | `⌖` now means Focus, as in MAIN. Open in Canvas is `⊞` |

Not changed: the fixture has two roots, so *All tasks* is two cards and a proposed line. It shows the way in and out, not how fifteen
roots feel.

Back: [`README.md`](README.md)
