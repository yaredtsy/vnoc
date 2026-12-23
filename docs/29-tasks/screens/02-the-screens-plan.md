# 29 · screens 02. The screens, as one plan

```
the screens
├── 1. what this file is
├── 2. what the screens are for       planning a project · managing it
├── 3. the surfaces, and the one selection
├── 4. the look                       one set of parts, drawn the same everywhere
├── 5. the Tasks page                 the frame · the focus
│   ├── 5.1 Overview                  the general view: the whole project, or one part of it, on one screen
│   ├── 5.2 List                      the plan as a table
│   ├── 5.3 Board                     where the work is
│   ├── 5.4 Order                     what comes after what
│   ├── 5.5 Backlog                   what to do next
│   ├── 5.6 Timeline                  what happened
│   ├── 5.7 Insights                  how it is going, in numbers
│   └── 5.8 Agents                    who is doing what
├── 6. the panel                      one task, in full
├── 7. tasks on the code              ghosts · marks on real nodes · the lens
├── 8. from a node to its tasks       the filter, three ways in
├── 9. what is easy to forget
└── 10. the order                     each piece, what it needs from the core, what you do by hand
```

## 1. What this file is

[`../design/`](../design/README.md) is the picture: the playground's pages and its three mockups. [`01`](01-first-screens.md) says
which screen is which step. **This file is the plan of the screens as a whole**: what each one is for, how the same task looks on
each, which is built when, and the things nobody drew. Where it and `design/` differ, this file is what is built.

Three things it changes:

| Change | Why |
|---|---|
| **the Tasks page is built before stop 1** | V-NOC tasks is for planning a project and managing it. Whether that works on screen is what the build must answer first (D26), and a tree in a narrow sidebar cannot answer it |
| **two views are new**: the Overview (§5.1) and the Order (§5.4); and the List (§5.2) is a view of its own | the playground has a board for the work and a backlog for ideas, and nothing that shows the whole project at once or the sequence of a plan |
| **the look is a rule** (§4), not a by-product | the first panel was built from the text the command line prints, and reads like a terminal |

## 2. What the screens are for

Two jobs, and the questions of each. Every view below answers some of them; a question no view answers is a gap.

| Job | Question | Answered by |
|---|---|---|
| **planning** | what is in this project, and how is it cut | Overview · List · the outline |
| | what should be done next, and in what order of importance | Backlog |
| | what must come before what; what is the longest chain | Order |
| | how big is it | the size on every row: leaves, nodes, files. Computed, never typed |
| | what will it make and change in the code | the code (§7): ghosts and marks |
| | what will it run into | the code: two tasks on one node · later, flags (TK14) |
| | what does whoever does it need to know | the panel: the plan, the rules, the documents |
| **managing** | where is the work now | Overview · Board |
| | what waits for me | *Your turn*, on every surface |
| | what is stuck, and on what | Overview (*stuck*) · Board (waiting, dim) · Order |
| | who has what | Board · Agents |
| | what happened while I was away | Overview (*lately*) · Timeline · a task's log |
| | did it come out as planned | the panel's Review · Insights |
| | is the plan getting done, or only growing | Insights |

**How a project is held.** One tree, the same from the top to a leaf, and each level has its view:

| Level | Is | Example | Where you see it first |
|---|---|---|---|
| the project | everything in the store | Miniblog | Overview at the top |
| a top task | a goal, an area or a release that holds units. It is never worked itself | *Readers can react to posts* | a row of the Overview; a group of the Backlog |
| a unit | what is approved, worked and reviewed as one, by one agent on one branch | *Add likes* | a card of the Board |
| a part | a step of a unit | *1 Store likes* | a row of the List |
| a leaf | one write on one node | `1.2 + save_like` | a card of the Board, inside its unit; a mark on the node |

**One parent.** A release, a goal and an area are each a top task; there is no milestone of its own. A task has one parent, so
it is under one of them. A second way to group is a label (`area = "readers"`): the List groups by it (§5.2). A release's date is its top
task's `due`.

## 3. The surfaces, and the one selection

| Surface | Where | Is for | Built |
|---|---|---|---|
| **the outline** | TASKS in the sidebar | where a task is in the plan. Folding, and jumping to another branch | yes (TK22) |
| **the panel** | under the canvas; on the right of the Tasks page. **One component**, standing in two places. When both are open, both show the one selected task; each closes on its own ✕ | everything about one task, and your verbs on it (§6) | yes (TK23, TK24), its look in §4 |
| **the Tasks page** | an editor tab, **V-NOC Tasks**, that can stand beside the canvas | the project: all the work at once (§5) | §10 |
| **the code** | the structure tree and the canvas | what the plan will make and change, in the place where it will be (§7) | §10 |
| **the status bar** | `V-NOC ◐ 2 · your turn 5` | is anything waiting for me, from any file I am in | with TK24's count; the click opens the page on *Your turn* |

**One selection.** There is one selected task and one selected node in the window, and every surface shows them.

| From | Gesture | Result, everywhere |
|---|---|---|
| a leaf, on any surface (a row, a card, a bar, a line of the panel) | click | the task is selected: its row in the outline, its row or card on the page, the panel. **Its node is brought into view on the canvas and ringed** |
| a parent | click | selected; all the nodes under it are lit on the canvas, the rest dim |
| a node (a card, a structure row) | click its task mark | that task is selected, as above |
| a parent | `⌖`, `Enter` on a selected one; on the page, a double-click too | **focus**: the page and the TASKS tree show only what is under it (§5). In the tree a double-click opens the page |
| a task | `↗`, `Ctrl/Cmd+Enter` | the node's code. A ghost has none: dim, *not written yet* |

Nothing opens by itself: a click selects, and never moves you to another tab.

## 4. The look

**One set of parts, used by every surface**, so a task looks the same in the outline, on a card, in the list and in the panel. A
screen that draws a task its own way is a mistake of the step.

| Part | Is | Used in |
|---|---|---|
| **the state mark** | `◇` proposed · `○` ready · `⊘` waiting · `◐` doing · `?` needs you · `◎` review · `✓` done · `◌` draft · `✕` dropped. One colour each, from the editor's theme: doing blue, *needs you* and review amber, done green, the rest dim | everywhere |
| **the role mark** | `+` creates · `✎` changes · `⊕` adds to · `−` removes · `·` reads | a leaf's row and card, a touch, a mark on a node |
| **a node's name** | the kind's icon and colour the canvas already uses (class, function, file, folder), then the name. The full address in the tooltip. **The only text in the editor's font**, with commands and ids | a leaf, a touch, a need |
| **the bar** | one piece for each leaf under a parent, coloured by state | a parent's card and row |
| **a chip** | a small count with its mark: `! 2` flags · `? 1` a question · `◎ 1` a review · `↩ 1` sent back · `▣ 2` tasks on a node | cards, rows, nodes |
| **a task row** | mark · number · role · name or title · right side (who has it, or what it waits for). **The name comes first**: when the row is narrow, the bar goes first, then the right side is cut; a name is never cut below 12 characters. **A row of the outline that can have buttons (`⌖ + ⋯`, each only where the core allows it) keeps a column for them at its end, empty until the row is hovered: hovering covers nothing.** Below 240 px, where a row has no right side, the buttons float over its end | the outline, the list, *Under it* in the panel, *Your turn* |
| **a task card** | the row, on two lines, with the bar for a parent. Built with its first user, the Overview (B2) | the board, the overview |
| **a due date** | `due 20 Dec` on the task that carries it; *due soon* and *late* in the theme's warning and error colours. Under it, a row shows a date only when it is late or has its own. A child due after its parent: a dim *due after Add likes (Dec 20)* | a task row and card, the panel's head |

| Rule | Why |
|---|---|
| **the brief is drawn from its parts as data**, never from the lines the command line prints (§6) | the terminal look came from drawing those lines |
| words are in the window's font; only addresses, commands and ids are in the editor's font | one font for everything reads as a terminal |
| every colour is a variable of the editor's theme | light, dark and high contrast work without a line of ours |
| the core still says every word and every count (P1, [`01`](01-first-screens.md) §6); the page chooses only how a field is drawn | the look is not logic |
| **a legend**: `?` in the head of TASKS and of the page lists the marks with their words. The words are the core's, sent with the tree, the same the rows use | nine marks and five roles are not learned by guessing |
| a step of a screen names the section of `design/` or of this file it must look like, and its report has a screenshot of what was built. The review puts the two side by side | the look is checked before you see it |

## 5. The Tasks page

An editor tab. It is opened by `⊞` on the title of TASKS, by the status bar, and by `V-NOC: Open Tasks`.

```
┌ V-NOC Tasks ──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [ Overview │ List │ Board │ Order │ Backlog │ Timeline │ Insights │ Agents ]                                  │
│ [←]  ⌖ Miniblog › Add likes › 1 Store likes            code: All ▾   Search tasks… ( / )   Your turn 5   ?  + │
├─────────────────────────────────────────────────────────────────────────────────┬─────────────────────────────┤
│  the view                                                                       │  the panel (§6): the        │
│                                                                                 │  selected task. Closed      │
│                                                                                 │  until one is selected      │
└─────────────────────────────────────────────────────────────────────────────────┴─────────────────────────────┘
```

| Thing | Rule |
|---|---|
| **the views** | pictures of **one** list of tasks. The focus, the code filter, the search, the selection and the panel stay when you switch. A view that is not built yet is not on the bar |
| **the focus** | the second line is a path of tasks. **At the top there is no path and no `[←]`**: the line shows the project's name as a title, not a link (`Miniblog · 7 units · 231 leaves`): the top task's title when the store has one, else the repository's folder. Focused, the path starts with that name, the way back: `[←] Miniblog › Add likes`. Focus a top task: its units. A unit: its parts. A part: its leaves. **Every view shows only what is under the focus.** `[←]` and `Backspace` go one level up; a crumb jumps to it |
| what the focus is for | a big project. Four hundred leaves are fifteen cards, and you open the one you care about. `⌖` on a row of the outline focuses it there, and the page with it: the TASKS tree and the page have **one focus**, as the Structure tree and the canvas have, and the tree shows only what is under it, below a focus bar |
| `code ▾` | which code: All · Under the canvas's focus · On the selected node (§8) |
| search | title, number, id, node name, label. It filters the view and keeps the parents of what it found |
| **Your turn 5** | everything that waits for a person, in one list that drops over the view from the head ([`01`](01-first-screens.md) §4): the task rows of *Your turn*, each with *Look*. A click selects the task and closes the list; the view under it keeps its scroll, and its focus unless the task is outside it: then the focus goes to the top, as for every selection (the window has one selection and one focus) |
| `+` | a new task: an idea into the backlog, or a child of the selected task (TK24a) |
| what is kept | the view, the focus, the fold state, the sort and the filter are kept for the workspace: closing and opening the page comes back to them |

### 5.1 Overview

**The general view: what you see when you open the page, and the home of whatever is in focus.** It is one screen that answers
*where are we* without a click. At the top it is the project; focused on a unit it is that unit.

```
 Miniblog                                         3 units · 10 leaves      ▰▰▰▱▱▱▱▱▱▱  3 done · 1 doing · 2 ready · 4 waiting

 YOUR TURN 2                                                              NEXT UP                    ready, most waited for first
 ◇ Follow users        a plan · claude-b · 3 leaves      18 min  Look     ○ 1.2 + save_like          2 wait for it
 ? C.1 ✎ Post          a question · claude-c            46 min  Answer    ○ 2.1 + like_post

 THE WORK                                                                 STUCK
 ▣ Add likes           ◐ doing     ▰▰▰▱▱▱  3/6   claude-a    5 nodes      ⊘ 1.3 + count_likes        needs 1.2 · 40 min
 ▣ Rename Post.body    ? needs you ▱       0/1   claude-c    5 nodes      ⊘ B.2 ✎ build_feed         reads Post, which C.1 changes
 ◇ Follow users        proposed    ▱▱▱     0/3   claude-b    3 nodes
 ▸ 4 ideas in the backlog                                                 BUSY NODES
                                                                          ƒ rank_posts               2 tasks
 LATELY                                                                   ◆ Post                     2 tasks · 1 question
 10:44  claude-a finished 1.1 + Like
 10:42  you approved Add likes                                            DOCUMENTS
 10:40  claude-a proposed Add likes                                       likes.md  what a like is, and what it is not
```

| Part | Shows | Rule |
|---|---|---|
| **the head** | the focus's title, its size, and one bar for everything under it, with the counts by state | the bar and the counts are the same on every level |
| **Your turn** | the first rows of the list that waits for you, longest first, each with its button | never hidden and never below the fold. Empty: *nothing waits for you* |
| **late · due soon** | the tasks under the focus that are late, then the ones due within 7 days, each with its date | under *Your turn*; not drawn when there is none |
| **the work** | one row for each task directly under the focus: mark, title, state, bar, who has it, size. Proposed ones after the ones in work; drafts as one line, *n drafts, not planned yet*, that goes to the Backlog (until the Backlog is built, to the List grouped by state) | a click selects; `⌖` or a double-click goes in |
| **next up** | the ready leaves under the focus, the one most others wait for first: the order `next` gives an agent | "what can start now" is the most asked question of a plan |
| **stuck** | **what will not move unless someone acts**, longest first: a leaf that waits for a proposed or draft task (your yes, or a plan, is needed), or for a dropped one; with TK8, a leaf with an open question; with TK7, a unit nobody has. A leaf that waits for a task that can move is not stuck: waiting is the plan working | each row names what would move it (*needs your yes on Follow users*), and a click goes there. With nothing stuck, the box says *nothing is stuck* |
| **busy nodes** | the nodes with the most open tasks under the focus | where two tasks meet is where a plan goes wrong. A click reveals the node |
| **lately** | the newest lines of the logs under the focus, from everyone | "what happened while I was away" without opening a task |
| **documents** | the documents of the focused task and of the tasks above it ([`../model/07`](../model/07-plans-and-tasks.md) §4.4), each with its line of what it is. Focused on a unit: its plan text first | a click opens it; an `.html` document opens as a page |

**Its look** (the user, 2026-12-14): **each part is a box with a visible edge**, its name and count in its head. A box is at most about
eight rows high; a longer part **scrolls inside its box** and the page stays still, so the Overview stays one screen. The core sends
every row of a part; the count in the head says how many there are. The page's head and the Overview's title are one line: the
project's name, or the focus, is shown once.
**Each box has a `?` in its head** (the user, 2026-12-16): a click opens a small card over the box that says what it shows, in what order, and what a click on a row does. Its words are the core's, sent with the part (`about`); one card is open at a time, `Esc` closes it. Nothing else explains a box in its head.

### 5.2 List

The plan as a table. It is the view for reading and for finding, and it works before any agent has taken a leaf.

```
 ⌖ Miniblog › Add likes                                     6 leaves · 1 done · 1 ready            group: the plan ▾   show: all ▾
   #      Task                             State        Who / waits for    Size                 Kind      Changed
 ▾ 1      Store likes                      ▰▱▱ 1/3                         3 nodes · 2 files    feature   today
   1.1    + ◆ Like                         ✓ done       claude-a           blog/models                    10:44
   1.2    + ƒ save_like                    ○ ready                         blog/store                     10:40
   1.3    + ƒ count_likes                  ⊘ waiting    needs 1.2          blog/store                     10:40
 ▸ 2      Show them                        ▱▱ 0/2                          2 nodes · 2 files              10:40
```

| Rule | Why |
|---|---|
| a row is a task row (§4) with more columns: number · task · state · who has it or what it waits for · size, or the node's folder · due · kind and labels · when it last changed | a column is added when its field is: the check's result with TK7, flags with TK14 |
| it shows what is under the focus, **all levels**, folded as a tree; `show: leaves` makes it flat | the one place where every leaf can be seen at once |
| a click on a column's head sorts by it, inside each parent; flat, over all | |
| **group by**: the plan · state · the node's file · who has it · kind · a label · due (late · this week · later · none) | "what is ready", "what is in this file", "what has claude-a", "the bugs", each in one click. Saved views come later ([`../design/07`](../design/07-tasks-page.md) §4) |
| columns can be hidden; the choice is kept | a narrow window keeps number, task and state |
| the rows are drawn only for what is on screen | a plan of a thousand tasks scrolls like one of ten |
| your verbs are in the selected row's menu and in the panel, the same ones (TK24, TK24a). A verb acts on one task; moving or dropping a parent carries what is under it. Several rows selected at once come later ([`../build/05`](../build/05-phases-3-to-5.md), *What is not scheduled*) | one way to act, on every surface |

### 5.3 Board

Where the work is. Columns are states; **a card is a task one level under the focus**.

```
 Miniblog                                                                             3 units · 10 leaves
   Todo 1                Doing 1                 Needs you 1           Review 0         Done 0
                                                 ▒ yours               ▒ yours
   ┌─────────────────┐   ┌───────────────────┐   ┌──────────────────┐
   │ ▣ Follow users ⌖│   │ ▣ Add likes     ⌖ │   │ ▣ Rename Post… ⌖ │
   │ ▱▱▱  0/3        │   │ ▰▰▰▱▱▱ 3/6 · c-a  │   │ ▱ 0/1 · ? 1      │
   └─────────────────┘   └───────────────────┘   └──────────────────┘
   ◇ Clean up logging    proposed by claude-c · 4 leaves                                    Approve…
```

| Rule | Why |
|---|---|
| columns: **Todo · Doing · Needs you · Review · Done**. In Todo the *ready* cards are on top, the *waiting* ones under them, dim, saying for what | five columns that mean something. Waiting is computed: a card leaves it by itself |
| *Needs you* and *Review* are tinted: they are yours. Empty means nothing under the focus waits for you | |
| a parent's card is in the column of the state that most needs a look under it (the roll-up the outline has) | a unit with one question in it is in *Needs you*, and you go in to find it |
| a proposed unit is one line with **Approve…**, not a card; a draft and a dropped task are not on the board | their leaves are not work |
| **the board moves by itself.** You drag a leaf for three things only: Review → Done is *pass* · Review → Doing is *send back*, and asks for a line · Todo → Doing is *take it yourself* or *hand to an agent*. Everything else is in the panel | a drag is one of your verbs, or it is nothing. A parent's card does not drag |
| hover a leaf's card: the cards on the same node light up | two tasks on one node is what V-NOC is for |
| `show: leaves`: every leaf under the focus, in rows by the focus's children. `rows: file` puts the leaves of one file in one row | right for a small unit; and "two cards in one row" is two tasks in one file |

The board needs states to show. It is built **read only** first (TK35: every column, card and light, no drag), and its drags come with the verbs (TK7, TK8). Until then `tools/tasks-try --worked` writes a few states by hand so that there is something to see.

### 5.4 Order

What comes after what. **Order, not time**: nobody estimated anything. A due date is only a mark at the end of a lane.

```
 Miniblog                                                      now │ then                         │ after that
 Add likes       ✓ 1.1 Like ─▶ ◐ 1.2 save_like ───────────────────▶│ ○ 2.1 like_post ─────────────▶│ ○ 2.2 rank_posts
                              └▶ ⊘ 1.3 count_likes ─────────────────┼──────────────────────────────▶┘
 Follow users    ◇ B.1 User ──────────────────────────────────────▶│ ◇ B.2 build_feed ─▶ ◇ B.3 test
 Rename Post     ? C.1 Post                                         │         ▲ B.2 reads Post, which C.1 changes
                                                                    ● commit 1: after 1.3
```

| Rule | Why |
|---|---|
| a lane is a task one level under the focus; in it, its leaves from left to right in the order they can be done | the order is computed from what each leaf reads and creates ([`../model/03`](../model/03-needs-flags-experiments.md) §1). Nothing is typed |
| the columns are *now* (ready or in work), *then* (waits only for something in *now*), and so on | "how many steps away is this" at a glance |
| an arrow is a need. Inside a lane it is short; **between two lanes it is drawn in full** | a unit that waits for another unit is what a manager must see |
| **the longest chain** under the focus is drawn stronger, and its length is in the head: `the longest chain: 4 leaves` | it is what the plan cannot go faster than |
| the leaf most others wait for carries its count: `3 wait for it` | it is the one to start first, and the one whose delay costs most |
| a commit point is a mark on the lane, with its message | where the work will be saved |
| a click on a leaf selects it; a click on an arrow selects both ends and says the reason: *"2.1 reads `save_like`, which 1.2 creates"* | every wait has a reason you can read |
| a need you give by hand (`need`) is drawn dashed | you can tell the code's order from your own |
| **a lane folds** like a row of the tree (▸ ▾): folded, it is one band over the columns where it has leaves, with how many stand in each, and a line under its name (`55 leaves · waits on 4 Search the blog (5)`). Nothing inside a folded lane is drawn or sent. Opening a unit whose children are parts shows them as lanes under it, folded by the same rule. The first time, a lane of more than 6 leaves is folded, at every level (Miniblog's units and parts are open; `--big`'s units are folded, and opened, *4.0* of 6 leaves is open and its parts of 10 are folded); which lanes are open is kept for the workspace. The picture is [`mockups/order-folding.html`](mockups/order-folding.html) | a plan of hundreds of leaves is read one unit at a time, with the whole project still on screen, and only what is open costs anything |
| **between a folded lane and anything else, one arrow for each pair**, with how many needs it stands for (`5 needs`); it starts or ends at a leaf when that leaf's lane is open, at the band when it is folded | a unit that waits for another is one line, not fifty |
| **an arrow is drawn only when no other way gives the same order**: `4.1.3` waits for `4.1.2` and `4.1.1`, but `4.1.2` already waits for `4.1.1`, so only `4.1.2 → 4.1.3` is drawn. Every need is still in the panel, in a leaf's column and in a chain | the same order with a fraction of the lines |
| a lane whose task has a due date ends with it: `due 20 Dec`, in the warning or error colour when due soon or late | a date says when, not how long: the lane stays an order |

### 5.5 Backlog

What to do next. The board is about leaves; **the backlog is about units**, and about what is not a unit yet.

```
 ▾ IN WORK     2 units · 7 leaves
   ◐ Add likes                  feature  ▰▰▰▱▱▱ 3/6   claude-a   5 nodes · 4 files   ? 0
   ? Rename Post.body to text   chore    ▱ 0/1        claude-c   5 nodes · 5 files   ? 1
 ▾ PROPOSED    1                                                              a plan: your yes
   ◇ Follow users               feature  3 leaves     by claude-b  3 nodes · 3 files           Approve…
 ══════════════════════════════════════════ the line ══════════════════════════════════════════════
 ▾ NEXT        drag to rank
 1 ◌ Comments can be edited     feature  not planned                                           Plan it ▶
 2 ◌ Tags on a post             feature  not planned   ~ blog/models/tag.py                    Plan it ▶
 3 ◌ Move the store to SQLite   chore    not planned   ~ blog/store                            Plan it ▶
   + Add an idea…
 ▸ DROPPED     1
```

| Rule | Why |
|---|---|
| **above the line**: what is going on, and the plans that wait for your yes | |
| **below the line**: ideas, in the order you want them. **The order is the priority; there is no other** | one field nobody has to keep in step with a second one |
| an idea is a **draft unit**: a draft directly under a top task or the project, a title and a few lines. It may point at the nodes it is about (`~`). A draft part inside a unit is not an idea: it stays in its unit's plan and is never in the backlog | it is on the code from the first minute, and shows in *Tasks on This Node*. Which drafts are ideas is computed from where they are; nothing new is stored |
| an idea may have a due date. It is shown on its row; **the order stays the priority** | a date is not a rank |
| **Plan it ▶** copies the line that hands the idea to an agent to plan, the core's: *Plan task <id> as tasks: run `vnoc guide task`, then `vnoc task show <id>`*. It comes back with its parts and leaves, proposed: **above the line**, with every plan that waits for your yes. The line is *planned or not* | planning is a job you hand out; what waits for your yes is in one place, as in *Your turn* |
| a planned idea shows its size, and later what it would meet (TK14) | you see the collision before anyone starts |
| approving a plan moves it from PROPOSED to IN WORK. Dropping it moves it to DROPPED, with its line of why | |
| **one ranked list for each top task**: an idea's rank is its place among its siblings ([`../storage/02`](../storage/02-the-files.md) §2), so ideas under one parent are ranked together. An idea with no release is under the project's task. Moving an idea into a release is a drag, as in the tree | a release or an area has its own backlog; a rank across two parents is not stored, so it is not drawn |
| `New Task Here…` in a node's menu adds an idea about that node at the bottom of NEXT | |

### 5.6 Timeline

What happened. **Nothing on it is typed in**: it is drawn from the logs, which are written since the first step.

| Rule | Why |
|---|---|
| a lane is a task one level under the focus. `lanes ▾`: by task · by who · by node | the last is the history of one piece of code: every task that ever touched it |
| a bar is one leaf, from the moment someone took it to the moment they stopped; its end says how: finished, handed back, asked, still going | |
| **waiting for you** is a lane of its own: one hatched bar for each thing that waited for a person, as long as it waited | the lane you can make shorter |
| **you** is a lane: your approvals, passes, answers | |
| right of *now* there is no time: the Order (§5.4) is what is left | |
| a due date that has passed is a vertical line across the lanes it holds for; one still ahead is named at the lane's end, as on the Order | right of *now* stays an order |
| zoom: an hour · a day · a week | |

The picture is [`../design/07`](../design/07-tasks-page.md) §6. It has bars only once leaves are taken (TK7).

### 5.7 Insights

Small on purpose: a row of numbers and four pictures, all computed, for what is under the focus
([`../design/07`](../design/07-tasks-page.md) §7).

| Picture | Question |
|---|---|
| **done against planned** | are we getting there, and is the plan growing |
| **waiting for you** | am I the slow part: what waits now and for how long; how fast you answered |
| **planned and as built** | how good are the plans: of the leaves built, how many came out as planned (TK17) |
| **busy nodes** | where in the code is the work piling up |

### 5.8 Agents

One card for each agent that has a claim, or had one today: what it is on, for how long, what it waits for from you, what it takes
next, its last word ([`../design/07`](../design/07-tasks-page.md) §11). It is *Your turn* and the Board, cut by agent. With TK7 it
has the claims; with the beats (TK18) it knows who is quiet.

## 6. The panel

One task, in full. Under the canvas it lies down; on the page it stands on the right. Tabs: **Brief · Log · Review**.

**Its look is layout A of [`mockups/panel-layouts.html`](mockups/panel-layouts.html)** (the user, 2026-12-14): each part below is a block of its own, with its name, its count, space and a thin line, in this order. In the dock the words (sent back, handoff, why, plan) stand on the left and the other blocks on the right; on the page they are one column.

```
┌ 1.2  + ƒ save_like ───────────────────────────── ○ ready ┐
│ Add likes › 1 Store likes · nobody has it         ▶  ⋯   │
│ [ Brief │ Log 2 │ Review ]                               │
│ WHY                                              ✎ Edit  │
│ keep one like of one user on one post                    │
│ PLAN                                                     │
│ A like is a pair (user, post). Saving it twice is one…   │
│ WRITE                                                    │
│ + creates ƒ save_like    blog/store/likes.py     planned │
│ READS                                                    │
│ · ◆ Like    what a like holds · planned 1.1 · waits for it│
│ WAITS FOR                                                │
│ ✓ 1.1 + Like             done · claude-a                 │
│ WAITED FOR BY                                            │
│ ○ 2.1 + like_post        reads save_like                 │
│ CHECK    pytest tests/test_likes.py          not run yet │
│ RULES                                                    │
│ stage files by path                     the project      │
│ a like is never deleted by a post's author   Add likes   │
│ DOCUMENTS                                                │
│ likes.md   what a like is, and what it is not            │
│ FROM CONNECTED TASKS                                     │
│ the store has no delete        likes 1.1 · not landed    │
│ FIELDS                                                   │
│ id k7f3 · kind feature · made by claude-a 2 h ago        │
└──────────────────────────────────────────────────────────┘
```

| Part | Drawn as |
|---|---|
| **sent back** and **handoff** | first, above the why, only when there is one: your line of a send-back, with when; what an agent left when it handed the task back (next, tried, watch out, its branch). They are what a person reads first, as in the agent's brief |
| **why** and **plan** | the why as one line, whole; `plan.md` rendered, open: a plan longer than 8 lines shows them and **Show all**. `✎` edits them (TK24a) |
| **write** · **reads** | two blocks, as the brief has. **Write**: the one node, its role in words (*creates*), its place, and the line about a file that does not exist yet. **Reads**: one row each, the node, its why, and *planned 1.1 · waits for it* while another task has still to make it. A draft has neither: its nodes are **about**. A click selects the node on the canvas; a planned node says *not shown* while **Show Planned Nodes** is off |
| **waits for** · **waited for by** | task rows. A click selects that task. Each says the reason in a few words. **Grouped by where they are** (the user, 2026-12-16; the rule of [`../model/03`](../model/03-needs-flags-experiments.md) §1, *what a parent waits for*): a task that is a sibling of the selected one is its own row; any other is folded under its ancestor one level below where its path and the selected task's meet, and a group opens one level at a time, as the tree does. For `4.0.1 + gen` of `tools/tasks-try --big`: `4.0.2` … `4.0.6` as they are, then `4.1` … `4.5`, then `5`, `6`, `7`, each with how many are in it. A group of one is that task's own row, so a small plan reads as before. A switch in the block's head, *tree · flat*, is kept for the workspace; grouped is the first |
| **check** | one code chip, and its last result when there is one (TK7) |
| **rules** | a list, open, one line per rule (a rule note of several lines: its first, and the rest on a click); where each comes from is a dim tag at its right, and **a link**: a task's title selects that task, a node reveals it on the canvas. **✎ Edit rules** opens the task's own `rules.md` in an editor tab, saved through `edit --rules-file` (as the plan is); a rule from a task above is edited on that task, a rule note on the code with the notes |
| **documents** | links; one line of what each is |
| **from connected tasks** | **after the core** (the user, 2026-12-13): what other tasks learned on the nodes this one touches, each with where it comes from ([`../model/07`](../model/07-plans-and-tasks.md) §4.5, [`../build/05`](../build/05-phases-3-to-5.md) *What is not scheduled*). No step builds it now |
| **fields** | id, kind, labels, who made it and when; the skills that hold and which agent and model (`[run]`); the id can be copied |
| not drawn | what only the agent needs: LEAVE, rest of file, MORE, a context's command. They are in *As the agent reads it* |
| **As the agent reads it** | a link at the panel's foot: the text `vnoc task show <id>` prints, whole, in a read-only editor tab (`vnoc-task:/<id>/brief.txt`), so it can be searched and kept beside the code |
| **a parent** | its plan; then *Under it*: its children as task rows with their bars; the count of what was dropped |
| **the head** | number, role, node or title, state; under it where it is in the plan and who has it, and its due date with the task it comes from (`due 20 Dec, from Add likes`); `▶` hands it to an agent; your verbs for its state, the first one filled |

The Log is every line of the task's log, newest first, with a line to say something. The Review is planned and as built, with Pass
and Send back (TK8, TK26).

## 7. Tasks on the code

A plan is shown on the code it is about, so you meet it while browsing and not only inside a task.

| Thing | In the structure tree | On the canvas |
|---|---|---|
| **a ghost**: a node a leaf will create | a dim italic row in its place, its state at the right: `planned` · `on <branch>` (TK13) · `experiment` (TK15). Hover: the leaf, its why, who has it | a dashed card in its place. Its second line: the state, the leaf's number, who has it. Its why under it |
| **a ghost file or folder** | the same, with its ghosts under it. One nobody was given a leaf for: `created by the first of 1.1, 1.2` | a dashed box |
| **a real node with open tasks** | `▣ 2` on its row | `▣ 2` in the card's foot. Opened (`▣`), one line for each leaf: role, number, state, the first lines of its why |
| **what `▣ n` counts** | its open tasks (not done, not dropped), every role, a read too, and a ripple that has the node; its lines put the tasks that write it first, then those that read it. The same count as the Overview's *busy nodes* | the same |
| **a node a leaf will remove** | its row struck through, `−` and the leaf's number | the card with `−`, dim, struck through |
| **a node a leaf changes or adds to** | `✎` or `⊕` and the leaf's number | the same on the card |
| **a ripple's nodes** | no mark of their own until the leaf is selected | small marks joined to the leaf's node, or one chip `+9 · 6 ✓` |

| Rule | Why |
|---|---|
| **the lens**: a selected task lights its nodes and dims the rest. **Its nodes are what it writes, and its ripples' nodes**; what it only reads is not lit (the panel lists it, and a click reveals it). A leaf: its node, ringed and brought into view. A parent: every node under it, and the canvas fits them. Nothing selected: nothing is dim, and every node with an open task shows its marks | a task is a selection, not a place to enter |
| **only its nodes**, a switch on the canvas's bar while a task is selected: what the task does not touch is hidden | the playground's blueprint, one click away and back. Built after the core ([`../build/05`](../build/05-phases-3-to-5.md), *What is not scheduled*); until then the lens dims |
| a ghost can be selected and focused like a node. It has no code: `↗` is dim, *not written yet* | |
| a ghost is never in search results as code, and never counted in a folder's `3 files`. It is counted beside it: `+2 planned` | the structure stays the truth about the code |
| `Show Planned Nodes`, **off by default**: a button in the structure's title bar and on the canvas's top bar that shows its state, and the item in the structure's `⋯`. On: the ghosts and the marks. Off: the code and nothing else | the code is what you open V-NOC for; the plan is drawn on it when you ask |
| ghosts come placed from the core, under their parents in the structure's own tree | no logic in TypeScript |
| **a ghost stands after its parent's real children**, ghosts in the plan's order, in the structure and on the canvas | the real code does not move when a plan adds or drops a ghost |
| reads are not drawn as edges in the first build. The panel lists them, and a click reveals the node | edges for every read of `Post` would cover the canvas |

## 8. From a node to its tasks

You are in the code and want to know what is planned for what you are looking at.

| Way in | Does |
|---|---|
| `▣ 2` on a node | selects the node and sets the filter *On the selected node* |
| the filter in the head of TASKS: **All · On the selected node · Your turn** (and *Mine* with TK7) | the outline shows only the tasks that touch the selected node, each with its parents above it so its place is clear |
| `code ▾` on the Tasks page: **All · Under the canvas's focus · On the selected node** | every view of the page follows the code you are looking at |
| a node's menu (card, row, editor): **Tasks on This Node** · **New Task Here…** | the first is the filter; the second adds an idea or a leaf with the node filled in |
| **New Task Here…** | a quick pick, first: *an idea about this node* (a draft under the top task, its scope `about` the node: it is in the drafts' line, later the Backlog, and in the node's `▣`) or *a leaf on it* (TK24a's add, the part asked, the node filled in) |

| Rule | Why |
|---|---|
| *touches* means any role, a read too, and a node of a ripple. Each row says which: `✎ 2.2` · `· reads B.2` · `↳ ripple of C.1` | a read is the meeting most often missed |
| **a selected file or folder counts everything in it**; a selected class counts its methods | "what is planned in `blog/store`" is the usual question |
| in the filtered list, **the tasks that write come first**, then the ones that only read, then a ripple's | what will change the code is on top; the order is the core's, as every order is |
| the filter says what it is filtering by, and one click clears it: `On blog/feed.py::rank_posts ✕` | a filter you forgot looks like missing tasks |
| the filter follows the selection while it is on. A node with no tasks shows *nothing planned here*, and **New Task Here…** | |
| done tasks are not shown by it. **Task History**, in the node's menu, is every task that ever touched the node, with the Timeline. Built with the Timeline, piece G (§10) |

## 9. What is easy to forget

| Thing | Rule |
|---|---|
| **no plan yet** | TASKS and the page say what a plan is in two lines, and give the line to hand an agent: *"Plan this as tasks: run `vnoc guide task` first"*, with a copy button |
| **no store** (not a git repository) | one line saying why, no error |
| **problems in the files** | a quiet line on top, `2 tasks could not be read`, that opens the list of them. The rest of the plan is still drawn |
| **a big plan** | rows drawn only when on screen; units folded at first; the focus. Checked by hand with a plan of a hundred tasks or more, and by a test with a thousand |
| **a long title, a long address** | an address is cut in the middle (`blog/…/likes.py::save_like`), a title at its end; whole in the tooltip |
| **the screen changing under you** | when the store changes: the selection, the fold state, the focus and the scroll stay. A selected task that was deleted closes the panel with one line saying so |
| **a write that failed** | the refusal's own words, in place, beside the button that was clicked. Never a silent no |
| **undo** | what can be undone says so after the act: `Dropped 1.2 · Undo`. Delete is restored from the TASKS menu |
| **the keyboard** | `1` – `8` the views · arrows move · `Enter` selects, then focuses · `Backspace` up · `/` search · `Y` Your turn · `Esc` closes the panel. Every button is reachable by Tab and has a name for a screen reader |
| **a narrow window** | the page's panel goes under the view below a width. A card never gets narrower than its number and mark |
| **handing a task to an agent** | `▶` on a row, a card and the panel copies *"Work on task k7f3: run `vnoc task show k7f3` first"*. The id can be copied from the same menu |
| **sharing a view of the project** | `Copy as Text` on the Overview and the List: what is on screen, as plain text, for a message or a document. Built after the core ([`../build/05`](../build/05-phases-3-to-5.md), *What is not scheduled*) |
| **where the screen state is kept** | per workspace, in the extension's own state, never in the store |
| **more than one window** on one repository | each follows the store by itself; nothing is locked by a window |
| **commands in the palette** | `V-NOC: Open Tasks` · `Show Your Turn` · `New Task…` · `Tasks on This Node` · `Show Planned Nodes` |
| **estimates, points, a priority field** | there are none. Size is computed, the order of the backlog is the priority, and time is read from the log. A **due date**, yes (D53): typed, never computed |

## 10. The order

Each piece is built with what it needs from the core, and ends with you using it by hand ([`../build/01`](../build/01-order.md) §1).
The step numbers are for [`../build/05`](../build/05-phases-3-to-5.md) to write out.

| # | Piece | Needs from the core | By hand, you |
|---|---|---|---|
| **A** | **the look** (§4) and **the panel** drawn from data (§6); the legend | nothing new is stored: the panel's sections as data (today they reach the page as the command line's lines), a parent's counts by state, the legend's words | open three tasks. Can you read a brief without reading every word? |
| **B1** | **the page: the frame, the focus and the List** (§5, §5.2); the panel on its right; search; the empty and problem states of §9 | what is under a focus; size, last change, kind and labels on a row | load a plan of a hundred tasks or more. Find three tasks: by focus, by search, by group |
| **B2** | **the Overview** (§5.1) | next up, stuck, lately and busy nodes, each computed from what is stored today | say where the project stands from the Overview alone |
| **C** | **tasks on the code** (§7), and **from a node** (§8) | TK9 (ghosts as entries), the tasks of a node | open a plan of new code. Find where each piece will be. Pick a file and say what is planned in it |
| **D** | **planning: the Order and the Backlog** (§5.4, §5.5) | the order and the longest chain (computed today); an idea as a draft, its rank | write five ideas, rank them, have one planned. From the Order, say which leaf to start first and why |
| **E** | **the Board**, with the work verbs (§5.3) | TK7: taking and finishing make *Doing* and *Done* | give a small plan to an agent and watch the cards move. Take one leaf yourself by a drag |
| **F** | **review and questions on the page**: the two tinted columns filled; pass and send back by a drag; the panel's Review | TK8, TK26 | answer one question and pass one leaf without leaving the page |
| **G** | **the Timeline, the Insights, the Agents** (§5.6 – §5.8) | the logs of real work; TK17 for *as built*; TK18 for *quiet* | after a day of real work: read back what happened from the Timeline alone |

A is first because every later piece is drawn with its parts. B is two increments, so the page is used by hand before the Overview is
built on it. B is before C because finding your way in a big project is the first
thing to learn, and it needs almost nothing new from the core. D is before E because planning can be judged before any agent runs.
G is last, after stop 1, because it has nothing to draw until work has been done. Where each piece sits among the other steps is
[`../build/01`](../build/01-order.md) §1.

Back: [`01-first-screens.md`](01-first-screens.md) · [`../README.md`](../README.md)
