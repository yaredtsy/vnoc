# 29 · screens 01. The first screens

```
first screens
├── 1. the rule                 the playground draws them; this file says which, and when
├── 2. what is built in phase 3 tree · panel · Your turn · ghosts · marks on nodes · review · a flag · settings
├── 3. what is new on them      the why · drift · experiment · sent back · the agent's proposal
├── 4. Your turn                the one list, with the settings table behind it
├── 5. what waits               the Tasks page and its five views
└── 6. where the logic is
```

## 1. The rule

The brainstorm's `02-screens.md` and `07-tasks-page.md` (in `vnoc_playground/tasks/`) are the design of the screens, and its three mockups are how it was judged. They are not
redrawn here. When the first screen is built (TK21, increment 1 of [`../build/01`](../build/01-order.md) §1), `vnoc_playground/tasks/` is copied into this folder as `design/`, as the tours' design was
(`26-tours/design/`), and from then on it is not edited: a change to what the screen does is written in this file.

## 2. What is built in phase 3

| Screen | The playground | Step | Notes |
|---|---|---|---|
| **the TASKS tree** in the sidebar | 02 §2 | TK22 | units first, folded; marks, numbers, `needs 1.2`, `! 2`, who has it. The filter *All · Mine · On the selected node · Your turn* |
| **the task panel** | 02 §4 (the dock under the canvas) and 07 §8 (the panel) | TK23 | **one component, in the dock's place** in the first build. Tabs: Brief · Log · Review. The Tasks page will stand the same component up on its right side later |
| **Your turn** | 08 §6 | TK24 | §4 |
| **ghosts** in the structure and on the canvas | 02 §5 | TK25 | dashed; `planned` · `on <branch>` · `experiment`. `Show Planned Nodes`, on by default |
| **task marks on a real node** | 02 §5, 07 §9 | TK25 | `▣ 2` on the row and the card; a click filters the tree to *On the selected node* |
| **review** | 02 §7 | TK26 | planned and as built; Pass · Send back · Show the changes |
| **a flag** | 02 §6 | TK27 | the two leaves side by side, each with its `why`; the answers of the first build (this one first · that one first · no effect); an agent's proposal when there is one |
| **the settings** | new | TK27 | one page: the table of [`../model/05`](../model/05-situations-and-settings.md) §2 |
| **a proposed plan** | 02 §8 | TK24 | Approve · Approve without… · Send back with a note · Delete |
| the blueprint (a task as a context on the canvas) | 02 §3 | **after** | the lens (playground 05 §3: a selected task lights its nodes on the canvas) is in TK25 and costs little. The blueprint as its own context is a second canvas mode: phase 5, if the lens is not enough |

## 3. What these screens show that the mockups do not

Each is one line or one mark.

| Thing | Where it shows | How |
|---|---|---|
| **the why** of a touch | the panel's TOUCHES; a ghost's card; both sides of a flag | after the node: `✎ checkout_order · refuse an unknown code before reserving` |
| **a ripple** | the tree: one row under its leaf, `2.3↳ ripple · with · 7 of 12`. The panel: a RIPPLE part, the nodes grouped by tie, each with its mark (`✓` read from the code · `○` · `–` skipped, with why). The canvas: small cards joined to the leaf's card, or one chip `+9 callers · 6 ✓` | [`../model/01`](../model/01-task-and-touch.md) §4 |
| **adds** | wherever a role is drawn | its own mark, `⊕` |
| **a parked flag** (*both, at the merge*) | on the node and on both leaves: a quiet `⇄`, not `!`. Its tooltip: *both add to it; put together at the merge* | it is not in *Your turn* |
| **a merge leaf** | the last row of its unit: `⇄ merge main into refunds`; its panel shows each node with both sides' whys; its review shows the node with both additions | [`../model/03`](../model/03-needs-flags-experiments.md) §4 |
| **the widest ripples** | on a proposed plan, above Approve: the ripples with the most nodes, each with its why and the line it gave for `wide-ripple` | abuse is one glance |
| **an implied ghost** (a file nobody was given) | the structure, the canvas | dashed like any ghost; its meta line: `created by the first of 1.1, 1.2` |
| **rest of file** | the Review tab | a small grey row under the file: `rest of file · +2 lines` |
| **drift** | a leaf's row: `~` after its mark. The panel: a strip above the plan, *CHANGED SINCE PLANNED*, each node with **Still right** · **Open the change** · **Edit the plan** | the same words as the brief ([`../agents/02`](../agents/02-commands.md) §3) |
| **an experiment** | the unit's row and card: a small flask and the word; its ghosts say `experiment`; `would meet 2` where a normal unit shows `! 2`; **Keep** · **Drop** in its panel | |
| **sent back** | `↩ 1` on the row; the panel opens on the line you wrote | |
| **an agent's proposal** (`confirm`) | the flag, or the drift, with the agent's pick chosen and its reason beside it: **Confirm** · **Send back** | the shape a question has |
| **decided by an agent** (`agent`) | *Your turn*, in its own folded group, each with **Undo** | |
| **`[run]`** | the panel's FIELDS: `with claude · sonnet`, two dropdowns; `▶` copies the line of [`../agents/03`](../agents/03-agent-and-model.md) §2 | |

## 4. Your turn

The one list of what waits for a person. With the settings table, what is on it is not a fixed set of kinds: **it is
every open situation whose answer is `you` or `confirm`, plus the three things that are always yours.**

```
 YOUR TURN 6                                                                    longest first ▾
 ◎ 1.2  + find_discount         review · claude-A · check passes        60 min     Review
 ? 2.1  ✎ OrderRequest          question · claude-A · 3 options         46 min     Answer
 ◇ Clean up logging             a plan · claude-C · 4 steps · ! 1       18 min     Look
 ! checkout_order               both change it · 2.3 and B.1 · claude-A proposes "B.1 first"   Confirm
 ~ B.3  + test_cancel_on_error  the node it creates exists already      (confirm)  Look
 ◔ B.1  ✎ checkout_order        claude-D quiet for 14 min · 1 file not committed   Hand on · Take · Wait
 ▸ decided by an agent 2        read-while-changed · changed-under                 Undo
```

| Always yours | From the table (`you`, `confirm`) |
|---|---|
| a plan to approve · a leaf to review · a question | flags · drift · `quiet` · `similar` · `needs-experiment` · … |

| Rule | Why |
|---|---|
| a row says in brackets why it is here when that is a setting: `(confirm)` | "why am I asked this" has an answer, and the row's menu has **Do not ask me about this kind** → the settings page, on that row |
| the count is in the status bar and on the TASKS title | |
| nothing here is a notification by itself. A VS Code notification when something enters the list is a setting, off (Linear's small take) | |

## 5. What waits

| Screen | The playground | Phase |
|---|---|---|
| the Agents view | 07 §11 | after stop 1 ([`02`](02-the-screens-plan.md) §10, G); with `run` in 4 |
| the Tasks page: every view, in the order of [`02`](02-the-screens-plan.md) §10 | 07 | 3, increments 4 to 10; the Timeline, the Insights, the Agents after stop 1 |
| generated boards, saved views | 07 §4 | 5 |
| the blueprint as a context | 02 §3 | 5 |

Everything they draw is written from phase 1 on (the log has every time; the claim has every agent). Building them later loses no
day of history.

## 6. Where the logic is

P1 of this project, as for tours (26.06 §1): **no logic in TypeScript.** The core answers with a view that is ready to draw:

| The core gives | The page only |
|---|---|
| the tree: each row with its number, its mark, its right-side text, its counts | draws rows, folds and unfolds |
| the panel of one task: the brief's parts as data, the log's entries with their texts, the review table | draws them |
| *Your turn*: the rows, sorted, each with its buttons' verbs | sends the verb back |
| the ghosts, already placed under their parents in the structure's own tree | draws a dashed row |
| the settings table: each row's answer and where it comes from | sends a changed row |

If a step finds itself computing a need, comparing a hash, sorting *Your turn* or deciding whether a button is shown in the
extension or a page, that belongs in `crates/vnoc/src/tasks/`.

Next: [`02-the-screens-plan.md`](02-the-screens-plan.md): the screens as one plan, and the order they are built in
