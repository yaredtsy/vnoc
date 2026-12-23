# 29 · build 05. Phases 3 to 5

```
phases 3 to 5
├── after stop 2: the plan passed down, and reviewed by an agent
├── phase 3: the screens          TK21 – TK28    STOP 3: the first build
├── phase 4: starting agents      TK29 – TK32
├── the Tasks page               pieces A to G of screens/02 §10
├── phase 5: beyond               TK36 – TK37
└── what is not scheduled
```

Tables, on purpose. A step's files, tests and commit message are written out, in the form of
[`03`](03-phase-1-files-and-commands.md), when its increment is next ([`01`](01-order.md) §1): what you found by hand in the
increment before it says what the screen must show first.

## After stop 2: the plan passed down, and reviewed by an agent

Designed in [`../model/07`](../model/07-plans-and-tasks.md) §4.5 and [`../model/08`](../model/08-done-and-wrong.md) §6, and not in
the first build. Until they are built: a change above a task is the quiet mark `parent-changed` (TK16) · `ask` goes to you · a
review has the stages `command` and `you` (TK8) · `[lead]` and `[[reviewer]]` are kept in the file and printed (TK1) · the answer
`lead` and a stage `by = "agent"` are read as `you`. The step and its number are written when phase 2 has been used.

| What | Is | Leans on |
|---|---|---|
| **a change is passed down, and the ladder** | the text below | `parent-changed` (TK16), `told.rs`, `when.rs` |
| **V-NOC proposes the ripple of a change from the code** | until then the agent finds the ripple's nodes (`vnoc grep`) and `names` says the word ([`../model/01`](../model/01-task-and-touch.md) §4) | `Code::named_in` |
| **an agent reviews a plan** (the answers `agent` and `confirm` of `your-plan`, [`../model/05`](../model/05-situations-and-settings.md) §2) | designed with the agent as a review stage: stages with an agent and a model, on any task, the nearest parent's winning. Two gaps, from [`../agents/03`](../agents/03-agent-and-model.md): the planner is set only in the settings (`[tasks.run.plan]`): it should also be set on a task and inherited like `[run]` (phase 4, where `[run]` is built) · nothing names who reviews a plan | `when.rs` (TK12), `[[reviewer]]` |
| **an agent as a stage of a review** | `review(id)` prints the closing review as a brief; `pass` by an agent only at a stage `by = "agent"`, with a why, and never by the agent that finished the task or anything under it (S12) | the stages of TK8 |

**A change is passed down, and the ladder.** A changed `plan.md` or `rules.md` with open tasks under it
makes the job *pass it down* on that task, for `lead_of(task)` (the walk of `told.rs`) or for you; `pass-down <id> --file`: one
`Change` with a `still-right` or an edit for each open task under it, stopping at a task that has a lead of its own (that task
gets the job next); approved by the family `plan-change`; `held_by_change(task)` in `compute.rs`: `next` gives nothing under it
and `finish` waits, unless `on-change` is `go-on` (rule C9); `object`, once for each change, and `ask`: both
go up **the ladder**: `lead_of(task)` is the nearest named agent above, then the project's (`[tasks.lead]`), else you; a thread of records kept with the question; `answer <q> up` moves it to the lead above; a decision that changes the plan is made by its lead at its own level and comes down as *pass it down* does, level by level, to every task it concerns; a decision that changes nothing is one record on the thread, in the inbox of each lead that passed it up and of the asker, and of nobody else; `lead <id>` lists a lead's jobs; the answer `lead` in `when.rs`, read as `you` where no
lead is named. Tests (story 8): a rule of the top changes with three leaves in hand: one job; none of the three can finish;
the proposal says *still right* for two and adds a read to the third; after the yes, only the third has a message and all three
can finish; an objection is in the lead's jobs and a second one is refused; a question passed up by the unit's lead and decided at the top with a new unit changes the top, then the unit's plan, then the asker's leaf; decided with a no, it is in the inbox of the unit's lead and of the asker only; the first makes
the job again; with `go-on`, nothing is held.

## Phase 3: the screens

On the same branch. The design is the playground's ([`../screens/01`](../screens/01-first-screens.md)) and [`../screens/02`](../screens/02-the-screens-plan.md), which wins where they differ; the rule is P1: the core
answers with a view that is ready to draw. **The steps below are not built in a row**: each is built in its increment, beside the
step of the core it shows ([`01`](01-order.md) §1). TK21 is built first for the tree and the panel only, and each later screen adds
its own request to it. TK27 is three screens, each built with its piece: the settings with TK12, the flag with TK14, the drift strip
with TK16. TK28 is the by-hand day of stop 1, with TK11.

| Step | What | Leans on |
|---|---|---|
| **TK21** | **the core's requests, and following the store.** `tasks/serve.rs`, `server/tasks.rs`: `vnoc/tasks` (the tree's rows), `vnoc/task` (one task's panel: brief, log, review), `vnoc/tasksTurn`, `vnoc/tasksGhosts` (placed in the structure's tree), `vnoc/tasksDo` (one of your verbs), `vnoc/tasksConfig`; the notification `vnoc/tasksChanged` when `rev` moved (watched or polled, by TK0 check 2). **A task never moves the index's revision**: the test of tours D12, for tasks. The playground is copied into this folder as `design/`. Types in `shared/messages.ts`; nothing drawn yet | tours TR15's shape |
| **TK22** | **the TASKS tree** in the sidebar's webview: units first, folded; the marks, the numbers, the right-side text; the filter. Select, unfold, `⌖` later. The window suite `VNOC_SUITE=tasks` starts here | the playground 02 §2 |
| **TK23** | **the task panel** in the dock's place: Brief · Log; a line to say something in a log; `✎` opens `plan.md` in an editor tab (a real file of the store: it can be edited and saved like any file) | 02 §4, 07 §8 |
| **TK24** | **Your turn, and your verbs on screen:** the list; approve a plan (with *without…*), send back with a line, answer a question in one click, drop; the count on the TASKS title and in the status bar | 08 §6, 02 §8 |
| **TK24a** | **editing on screen:** `+` on a row adds a child (a leaf with its role, node and why, or a part with a title); the panel edits a task's title, a touch's why, and its plan (through `vnoc task edit --body-file`, so the log records it); a row dragged under another parent or among its siblings is `move`; a deleted unit restored. All by TK5's and TK6's commands, by you | TK5 (`add`, `edit`, `move`), TK6 (`restore`) |
| **TK25** | **ghosts and marks:** dashed rows in the structure and dashed cards on the canvas, with their state and their why; `▣ n` on a real node; selecting a task lights its nodes on the canvas (the lens); `Show Planned Nodes` | 02 §5, 05 §3 |
| **TK26** | **review:** the Review tab; Pass, Send back, **Show the changes** (VS Code's diff of the leaf's nodes, the surprising ones first) | 02 §7 |
| **TK27** | **a flag, drift, and the settings:** the two leaves side by side with their whys and the answers; an agent's proposal with Confirm; the drift strip with Still right; Keep and Drop on an experiment; the settings page (the table, a preset picker, the levels as tabs); `[run]` as two dropdowns, and `▶` copying the line | 02 §6, [`../screens/01`](../screens/01-first-screens.md) §3 |
| **TK28** | **by hand** (yours), on a real project of yours and not on Miniblog, for a day: one feature planned by an agent, worked in a second worktree, reviewed on screen. What you could not do without a terminal is the list of fixes. Then the full suites, once | |

**Stop 3, the first build:** you ran a day of real work on it. The branch is ready for a pull request; `README` and `CHANGELOG`
get their lines; the release it goes into is decided then, not here.

## Increment 1, written out: see (TK21, TK22, TK23)

Read-only: the TASKS tree in the sidebar and one task's panel. Nothing can be changed on screen. Each step is one commit; the choices
still open are rows of [`01`](01-order.md) §6, on the step they block.

### TK21 The core answers the tree and the panel

| Files | What |
|---|---|
| `tasks/serve.rs` | the two views, ready to draw (P1, [`../screens/01`](../screens/01-first-screens.md) §6), built from what `list` and `show` already build (`brief.rs`, `turn.rs`): **the rows of the tree** (each task: id, number, mark, the line, the right-side text, `done/all` and how many were dropped on a parent, whether it has children; a draft is a row; a dropped task is none; a ripple's row under its leaf) and **the panel of one task** (the brief's parts as data, as `show --json`; the log's entries, each with its time, who and its text; for a parent, its children as rows, and the ones dropped under it) |
| `protocol.rs`, `server/tasks.rs`, `server/mod.rs` | `vnoc/tasks` (the rows), `vnoc/task { id }` (the panel); the notification `vnoc/tasksChanged` when the store's `rev` moved, found as the row of [`01`](01-order.md) §6 says. **A task never moves the index's revision** (tours D12, for tasks). A read never writes to the store |
| `docs/29-tasks/design/` | `vnoc_playground/tasks/` copied in, as the tours' design was ([`../screens/01`](../screens/01-first-screens.md) §1); not edited from then on |

Tests (`lifecycle.rs`, the real Python driver): `vnoc/tasks` after `vnoc task plan` run in another process; a `plan` from another process
sends `vnoc/tasksChanged` and **no** `indexChanged`, and the index's revision is the same; `vnoc/task` gives every part of the brief
`show --json` gives; a project with no store: no rows, and no folder made; asking twice reads no store file when `rev` did not move.

Commit: `tasks TK21: the core serves the tree and the panel; a task changing is not the index changing`.

### TK22 The TASKS tree

| Files | What |
|---|---|
| `shared/tasks.ts`, `shared/messages.ts` | the types of TK21's answers, checked against its goldens as the tours' were; the page requests `tasks`, `task`; `tasksChanged` passed to the pages |
| `extension/src/tasks.ts`, `relay.ts`, `extension.ts` | asks the core, holds the rows, asks again on `tasksChanged`, passes them to the sidebar; holds the selected task |
| `webview/src/sidebar/tasks/*`, `Sidebar.tsx` | the section of the playground's `02-screens.md` §2: **TASKS**, under TOURS. The roots only, folded; a row is its mark, its number and its line (a leaf: its role and the node it writes; a parent: its title and `done/all`), and on the right one thing (who has it · `needs 1.2` · `proposed`); a ripple's row under its leaf (`1.2.1↳ ripple · with · 0 of 1`). Click selects (the panel of TK23 shows it); unfold, a level at a time. It draws what the core gave: nothing is computed here |
| `extension/src/test/suite/tasks.test.ts` | the window suite `tasks` (`VNOC_SUITE=tasks`). Its folder is a copy of Miniblog made a git repository; its setup makes the store with the built `vnoc task plan` on `miniblog-plan/` |

Tests: the window suite: the three units of Miniblog are there, folded; unfolding likes shows `1.0`, `1.1`, `1.2` and then their leaves with
their numbers and lines; a `plan` run by the test in a terminal appears in the tree; a `drop` run by the test takes its rows away.

Commit: `tasks TK22: the TASKS tree in the sidebar`.

### TK23 The task panel

| Files | What |
|---|---|
| `webview/src/task/Panel.tsx`, `panel/*`, `App.tsx` | the panel of the playground's `02-screens.md` §4 and `07-tasks-page.md` §8, where [`01`](01-order.md) §6 places it. Its head: number, role mark, the line, state, who has it, `▶` (copies *"Work on task <id>: run `vnoc task show <id>` first"*), close. Two tabs: **Brief** (left: PLAN, the task's `plan.md` rendered; right: the brief's other parts in the brief's order, each line as the core gave it; a parent: its children as rows, and the ones dropped under it) and **Log** (the entries, oldest first). It draws what `vnoc/task` gave |
| `extension/src/tasks.ts` | asks `vnoc/task` for the selected task, and again on `tasksChanged` |

Tests: the window suite: selecting `1.1.2 + save_like` shows its WRITE line and what it waits for; a parent shows its children; the Log tab
has the `made` record; a `send-back` run by the test in a terminal on a proposed unit shows its SENT BACK line in the open panel; closing it
leaves the canvas as it was.

Commit: `tasks TK23: one task's panel: its brief and its log`.

### Increment 1, as built: what the steps settled

What the text above leaves open, settled while TK21 – TK23 were built (a look, a word, a size: none is a rule of the model). A line the by-hand pass may change.

| Where | What was settled |
|---|---|
| the tree's top rows | the **units**, as `vnoc task list` has them; the project task (the one above the units) is no row. Miniblog's fixture has three units (likes, follows, rename), where the TK22 test above says four: the test says three |
| a row's right side | one word, first of: who has it (`claude-A`, with `↩n` once it changed hands n times); `needs 1.2`, and `needs 1.2 +1` when it waits for more than one task; `proposed` on a unit; `draft`. A leaf under a proposed unit says nothing (its mark `◇` does) |
| a ripple's row | `ripple · with · 0 of 4`, under its leaf; its count is in the line. A ripple's panel is what `show` gives a ripple (its rules, where it hangs): its nodes are the RIPPLE part of its leaf's panel. **Open for the by-hand pass**: a click on a ripple row may want to open its leaf |
| a dropped unit | no row, and no parent row to count it: the tree says `n dropped` at its foot (`TasksTree.dropped`) |
| the log's order | **oldest first** (build/05 TK23). The playground's 07 §8 says newest first; this file is the later word, as screens/01 §1 says |
| what the views are kept under | the store's `rev` and the index's revision. `vnoc/tasksChanged` is sent when either moved: a ghost the code now has is another row (a task still never moves the index's revision) |
| the poll | starts at the first `vnoc/tasks` or `vnoc/task` and runs for the life of the core (one stat and one short read a second; `VNOC_TASKS_POLL_MS` shortens it in a debug build, for tests). It tells nothing before the editor was given a first answer |
| selecting a task | the host holds it and brings the canvas up without taking the keyboard (the panel is in it). The panel is drawn while MAIN is the active context; a tour's stage has the dock in a tour context |
| the TASKS section | folded until it has rows: rows the page sees for the first time unfold it (a plan that appears, or one there when the window starts); after that the fold is yours. Its share of the sidebar is 0.3, draggable like TOURS'. Which rows are unfolded is not saved |
| the panel's size and words | 260 px high, not draggable yet; left PLAN is `plan.md` rendered, and for a leaf with none its `why` (`TaskPanel.words`); the Log tab has no count; `▶` copies through the host |
| not built, as the increment says | `✎ Edit plan`, and a line to say something in a log: nothing can be changed on screen |
| what `serve.rs` moved out of `cli/task/read.rs` | `NO_TASKS`, `log_words` and `time_of`; `brief.rs` gives its parts as data (`parts`) and `print` is the head and those parts: `list`, `show` and their goldens are unchanged |
| the window suite | `VNOC_SUITE=tasks` has a window of its own on a copy of Miniblog. `VNOC_TEST_DRIVERS` (paths) is written into the window's profile as `vnoc.drivers`, for a build that has only the release drivers |
| seen, not changed | a part with a draft leaf under it is shown `draft` by `compute.rs` (`Show them` with a draft child): the core's rule, drawn as it came |

## Increment 2, written out: decide (TK24)

Your verbs on screen: approve, send back, drop, delete; the list *Your turn*. A question is answered in increment 10 (TK8 builds
`answer`), so it is not here. Every act on screen is yours: an agent cannot click.

### TK24 Your turn, and your verbs on screen

**First, TK6's two fixes** (`tasks/act.rs`), one commit: a `done` leaf may be dropped while it has not landed ([`../model/01`](../model/01-task-and-touch.md) §2; nothing has landed yet), and `drop` lists its nodes as what stays; `approve` takes **the top of what is proposed** (a unit, or a branch whose parent is not proposed: [`../agents/02`](../agents/02-commands.md) §6), and a task in the middle of a proposed unit is refused, naming that top. Tests: a done leaf dropped, with its node in the answer; `approve` of `1.1.2` in proposed likes is refused with *approve likes (<id>)*; a plan of one task made by `add` is approved. Commit:
`tasks TK6: a done leaf may be dropped; approve takes the top of what is proposed`.

| Files | What |
|---|---|
| `tools/tasks-try/` | one command (`pnpm tasks:try`) that makes `../vnoc-tasks-try/miniblog` fresh: a copy of the Miniblog fixture made a git repository, its store made by the built `vnoc task plan` on `miniblog-plan/`, the states the window suite sets; it prints the one line that opens it in the dev build with the release drivers set (`vnoc.drivers`). It writes nothing anywhere else ([`01`](01-order.md) §2) |
| `tasks/serve.rs` | **the rows of *Your turn*** (from `turn.rs`, as `vnoc task turn` has them: a plan to approve, a leaf in review, a question), each with its mark, its line, how long it has waited and **the verbs its buttons send**; **a proposed task's panel** gets the plan's summary line (*4 steps · changes 6 nodes · creates 1 · reads 3*), its widest ripples, and its verbs (Approve · Approve without… · Send back · Delete); every open task's panel has Drop |
| `server/tasks.rs`, `protocol.rs` | `vnoc/tasksTurn` (the rows and the count); `vnoc/tasksDo { verb, id, line?, without? }`: the same functions as the commands of TK6 (`approve`, `send-back`, `drop`, `delete`), by **you**; the answer is the command's text, and a refusal its every reason |
| `shared/tasks.ts`, `shared/messages.ts`, `extension/src/tasks.ts` | the requests; the line of a send-back and the why of a drop asked where [`01`](01-order.md) §6 says; **Approve without…** a pick of the proposed task's children; Delete asks once; the answer or the refusal shown as a message; the count on the TASKS title and in the status bar, from the core |
| `webview/src/sidebar/tasks/*` | the filter *All · Your turn* ([`01`](01-order.md) §6, TK22's row); *Your turn*'s rows, longest waiting first, as the core sorted them; a click selects the task and the panel shows it |
| `webview/src/task/*` | the panel's buttons, for the verbs the core gave and only those; after an act the panel and the tree follow by `tasksChanged` |

Tests: the window suite: Miniblog's three plans are proposed and *Your turn* lists the three, the count is 3 on the title and in the
status bar; **Approve without** `1.1 Store likes` is refused with the need that names it (`1.2.1` reads `save_like`), and **Approve
without** `1.2 Show them` approves the rest: its rows are `todo`, `1.2` is dropped, likes leaves *Your turn*, the count is 2;
**Approve** on the rename: the count is 1; **Send back** on follows with a line: the panel shows SENT BACK with the line and it stays proposed; **Drop** on a todo leaf with a why: its row goes and its parent
counts it; **Delete** on a proposed unit: gone, and `vnoc task restore` in a terminal brings it back; a plan written in a terminal appears
in *Your turn*; a refusal (approve a task in the middle of a proposed unit) is shown with its reason and changes nothing. `tasks:try` run twice gives the same store, and the line it prints opens it.

Commit: `tasks TK24: Your turn, and your verbs on screen`.

### Increment 2, as built: what the steps settled

What the text above leaves open, settled while TK6's fixes and TK24 were built (a look, a word, a size, or a reading of two lines that did not say the same). A line the by-hand pass may change.

| Where | What was settled |
|---|---|
| `drop` of a done leaf | only a done leaf **that is named** is dropped (`model/01` §2: *anything not landed*). Under a parent, what is done is still kept (`agents/02` §6's answer, *1 done kept*). Its nodes are listed as what stays; the answer says `1 done task dropped`. [`03`](03-phase-1-files-and-commands.md) TK6's row on the arrows (*`done` has no arrow to `dropped`*) is superseded |
| `approve` takes the top | a **unit** is a top, whatever the project's task above it says (that task becomes `proposed` when an agent plans under it, and it holds only words and rules, `model/00` §4); so is a task that hangs on what is above units. A task in the middle of a proposed unit is refused with *approve <unit> (<id>)*, naming the unit, not its parent. [`03`](03-phase-1-files-and-commands.md) TK6's row on `approve` (*the target's parent must not be proposed*) is superseded |
| a plan of one task by `add` | in a project that has units, `plan` refuses a leaf under no unit, so a one-task plan is made with `add --unit` (under the project's task). It is the top of what is proposed, and is approved |
| the buttons of a task | asked of the verbs' own function (`act::act`, a dry run): a button is there exactly when its verb works. In the order: Approve · Approve without… · Send back · Delete · Drop. **Approve without…** only when there are two parts or more to choose from; the pick is many (a list with boxes); none picked approves all. **Delete** only on a proposed unit with nothing started. **Drop** only on an open task: a done leaf is dropped by the command, not from a button. **Send back** is offered on any proposed task, as the command allows it |
| what a button asks | the core says it (`ask`: a line, a pick, or one yes); the host asks it in VS Code's input box, a list, or a modal question with one button. Escape sends nothing. The answer is shown as a message: the command's first line when it worked, every reason (the command's own text) when it was refused |
| a row of *Your turn* | its button is **Look**, which selects the task (the panel has the verbs): the playground's. Reviews and questions have no verb of theirs yet (TK8, TK26). A row says: mark · number · line · what it is (`a plan · 6 steps · changes 1 node · creates 5 · reads 5`) · how long it has waited (`<1 min`, `18 min`, `2 h`, `3 days`) · Look. Empty: *nothing waits for you* (the words of `vnoc task turn`) |
| the plan's summary | the leaves under the task that are not dropped: steps, and the distinct nodes each role names (`changes`, `creates`, `adds to`, `removes`, `reads`); a count of nothing is left out |
| the widest ripples | the three ripples with the most nodes, two at least, each with its why and the line it gave for `wide-ripple`. Drawn at the top of the Brief tab's right side, not in the strip with the buttons (the panel is 260 px high) |
| the filter | two tabs under the TASKS title, *All* · *Your turn*; the count is a badge on the title. The title and the status bar hear the same number from `vnoc/tasksTurn` |
| the status bar | `$(checklist) 3`, on the left, after the tour's item; hidden at 0 and with no store; a click shows the TASKS section on *Your turn*. First asked when the core has read the project |
| keeping the time moving | the core keeps *Your turn* under the store's stamp and the minute; the page asks again once a minute |
| an act on screen | by `you`, as the log says. After a write the core tells the screens at once (not at the next look of the poll) |
| the window suite | a window of its own, `turn` (three plans, all by an agent); `VNOC_SUITE=tasks` runs it after `tasks`, `VNOC_SUITE=turn` alone. The suite answers what a button asks through queues of the test api (`answerTaskInputs`, `answerTaskPicks`, `answerTaskMessages`) |
| `tools/tasks-try` | leaves the three plans proposed (the project's task by you, the three by an agent), the profile `../vnoc-tasks-try/profile` with `vnoc.drivers` set to the release Python driver, and prints the line that opens it with the development build. Run twice, the store is the same but for ids and times (ids are made at random) |
| not done | the `--help` line of `drop` (`cli/args.rs`) still says only what is open is dropped |

## Increment 3, written out: edit (TK24a)

Making and changing tasks on screen, by the commands TK5 and TK6 built (`add`, `edit`, `move`, `restore`), by you. The core says
which edits a task allows, as it does for TK24's buttons (P1). Adding a read to a leaf, and the edits an agent may propose, wait.

### TK24a Editing on screen

| Files | What |
|---|---|
| `tasks/serve.rs` | each row and each panel says **which edits it allows** (add a child · title · why · plan · move), found as TK24's buttons are: by trying the command's own check without writing; the trash's entries, for restore |
| `server/tasks.rs`, `protocol.rs` | `vnoc/tasksDo` takes the verbs `add`, `edit` (`title`, `why`, `body`), `move` (`under`, `before`, `after`) and `restore`: the commands' own functions, by you; the answer is the command's text, a refusal its every reason. `vnoc/tasksTrash`: the entries |
| `extension/src/taskActions.ts`, `tasks.ts` | asks what each edit needs, where [`01`](01-order.md) §6 says: the plan in an editor tab, a new task's parts, a move's place, an entry to restore |
| `webview/src/sidebar/tasks/*` | `+` on a row's hover (a child of it); a row moved as §6 says; the TASKS `⋯` menu: *Restore a deleted plan…* |
| `webview/src/task/*` | in the panel: the title and a touch's why edited in place (Enter keeps, Escape cancels); *Edit plan* opens the plan |

Tests: the window suite, on `tools/tasks-try`'s Miniblog: `+` on `1.1 Store likes` adds a leaf `+ blog/store/likes.py::unlike` with a
why, and it is a row under 1.1 with its number, in the state `add` gives it (by you: `model/01` §2); a part with a title only is added the same way; a why left empty is refused
with the rule, and nothing is written; the title of `1.2` edited in the panel is the row's new line; the plan of likes edited and saved:
the panel's PLAN shows it, and its log has the record; `1.1.3` moved before `1.1.2`: the numbers follow; a move that would break a need's
order is refused with the reason; a deleted unit restored from the menu is back with its rows; an edit a task does not allow (a done leaf's
why) has no control on screen.

Commit: `tasks TK24a: making and changing tasks on screen`.

### Increment 3, as built: what the steps settled

What the text above leaves open, settled while TK24a was built (a look, a word, a size, or a reading of two lines that did not say the same). A line the by-hand pass may change. The first two rows are where the docs disagreed or were silent on a **rule**: the first was asked and answered (the user, 2026-12-13), the second is the documented rule the core did not yet hold.

| Where | What was settled |
|---|---|
| which edits a state allows | **None is taken away by a state.** An edit is offered exactly when the command's own check accepts it (`edit::allows`, the one function the commands and the screens use). So the line of TK24a's test above, *(a done leaf's why)*, is read as *(a part's why)*: a part writes nothing, so it has no why to edit. A done leaf's why stays editable, as [`../model/08`](../model/08-done-and-wrong.md) §1 (line 28) and §3 (line 52) say: *the plan is edited, the history is never* (the leaf is opened again: `reopen`, TK8). Nothing in [`../model/01`](../model/01-task-and-touch.md) §2 or [`../agents/02`](../agents/02-commands.md) §1 stated it |
| nothing hangs on a leaf | [`../agents/02`](../agents/02-commands.md) §4 says a task with children has none of `creates`, `changes`, `adds`, `removes`, but `add` and `move` put a task under a leaf and left the plan broken (every later check said *has subtasks and a write*). Both now refuse it (*is a leaf: it writes a node…*, with the part to use), and `allows.add` is false on a leaf and on a ripple. A task under a **dropped** or **done** parent is still allowed: no doc says otherwise |
| a ripple's words | a ripple has no title and no `plan.md` ([`../storage/02`](../storage/02-the-files.md) §2, the ripple's `task.toml`): `edit --title` and `--body-file` on one are refused (*a ripple has no title or plan of its own*), so the screen has no control for them. A ripple cannot be moved (as built) and takes no child. Its nodes' whys are edited as a leaf's are |
| the log of an edit | the docs say the core writes the plan's record (`01` §6) and keep the history (`model/08` §1), but `edit` wrote none for a title or a plan. It now writes a `note` by you: `edited the plan`, and `title was "a", now "b"`. A why is a `touch` record, as before; a move a `note` (`moved to after <id>`), as before |
| the questions of *Add* | `01` §6 lists four. A `creates` also needs what it makes (`node-kind`: [`../agents/02`](../agents/02-commands.md) §4 requires it), so there is a fifth for `creates` only: *a function · a class · a file · a folder*. The questions are: a part or a leaf · (leaf) what it does to its node · the node (`creates`: typed; the others: a quick pick that searches the code by name through `vnoc/search`, the address being the tree's id) · (`creates`) what it makes · the why, or for a part the title |
| `+` on a row | on the hover of a row whose `allows.add` is true (a unit or a part; not a leaf, not a ripple); also the key `+` on the focused row. A part added with a title only is a draft (`◌`), as `add` makes it; a leaf by you is `todo` (your plan is your approval, `model/01` §2), also inside a unit that is still proposed |
| moving | a drop on the upper quarter of a row goes **before** it, on the lower quarter **after** it, in the middle **under** it; a row that takes no child has no middle (the half decides). A unit may be moved (the command allows it). The row's `⋯` menu has *Move to…* (also the key `m`): the host lists every row but the task itself, then *After it · Before it* and, only where the row's `allows.add` is true, *Under it*. A move the core refuses (a task under itself, a removal before a leaf that names its node, a unit in a unit) shows every reason, and writes nothing |
| the panel's edits | a pencil beside the title edits it in place; the **Touches** list (above the brief's parts, below the widest ripples) has each touch's role, node and why, and a pencil on each why where `allows.why` is true; **✎ Edit plan** is at the foot of the PLAN column, which is drawn for a task whose plan may be edited even with no plan yet (*No plan yet.*). Enter keeps, Escape or a click away cancels |
| the plan's editor tab | a file system `vnoc-task:/<id>/plan.md` (a content provider's document cannot be saved), markdown, read from the core (`brief.plan`, empty for none) and saved through `edit` with the whole text. A save the core refuses says its reasons as a message and fails. It is not kept in step with a change made elsewhere while it is open; ✎ again opens what is stored |
| the TASKS `⋯` menu | beside the title, **Restore a deleted plan…**: a pick of `vnoc/tasksTrash`, newest first, each with its title, *n tasks* and *deleted <time> · <ago> ago*. An empty trash says *the trash is empty*. Restoring an entry whose ids exist again is refused with what the trash holds, and nothing is overwritten |
| the protocol | `vnoc/tasksDo` takes `verb: add` (`id` is the parent; `title`, `role`, `node`, `node_kind`, `why`), `edit` (`title`, `why` with `touch`, `body`), `move` (`under` · `before` · `after`) and `restore` (`id` is the entry). Rows and the panel carry `allows` (`add`, `title`, `why`, `plan`, `moves`); the panel also `title` and `touches`. One read of the trash writes nothing |
| a read hides a move from the page | the core tells the editor of a move from what it was **last given**, in one slot for the tree, the panel and *Your turn*: a look at the core by anything but the page (the host's *Move to…* list, a test) before the poll's next look takes the news away from the page for that change. A window suite therefore waits on what the page drew, not on a request to the core. Fixed by the first commit of increment 4 (below) |
| the window suite | a window of its own, `tasksedit` (`VNOC_SUITE=tasks` runs `tasks`, `turn` and it). It answers the quick pick through the queue `answerTaskChoices`, the input box through `answerTaskInputs`, and presses the page through `tasksClick` (`add:<id>`, `moveto:<id>`, `drop:<id>:<place>:<target>`, `restore`, and the panel's `title:<text>`, `why:<n>:<text>`, `editplan`), each only where the page draws the control. The plan's tab is a real document the suite types in and saves. A move that breaks an order is tried on a unit planted by the suite (`Retire rank_posts`: a removal after the leaves that name its node), since the Miniblog plans have no removal |

## Phase 4: starting agents

| Step | What | Leans on |
|---|---|---|
| **TK29** | **`vnoc task start <unit>`:** a branch and a worktree for a unit, by the settings (`[tasks] place`: a worktree, a branch in this checkout, or nothing; `[tasks] worktrees`: where); `--here`; a landed unit's row offers the command that removes its worktree, to copy. V-NOC removes nothing | [`../agents/03`](../agents/03-agent-and-model.md) §3 |
| **TK30** | **`vnoc task run <id>`**, and `▶` doing it: the table of agents as data (TK0 check 5's cells; your own rows in the settings); in VS Code's terminal by default, without a window as a setting; the session's id kept; a run that ended with a leaf in hand writes the handoff's read half; **Stop…** on a running agent | the same; 27's way B |
| **TK31** | **`vnoc task wait`**, and the skill's listening loop; the answer to a question, a sent-back leaf and a met need reach an agent that listens. Built with 27's `tour wait`, whichever comes first: one loop, two prompts | [`../agents/01`](../agents/01-reaching-the-agent.md) §4; 27 §6 |
| **TK32** | **the Agents view, with `run`:** its first form is piece G (the claims, the beats, the log); here it adds the live line and the steps inside a leaf where the agent's output gives them (Linear's P1, P2); **Open** its worktree (P8); *handed, not taken yet* (P3) | the playground 07 §11, 10 |

After TK30, *Plan it ▶* on an idea of the Backlog (piece D, which copies its line) starts the planning agent and model: the same act
as `▶`, with another prompt.

## The Tasks page: pieces A to G

The page and the look of [`../screens/02`](../screens/02-the-screens-plan.md) are built in its order (§10), each piece in its
increment ([`01`](01-order.md) §1), A to F before stop 1 and G after it. Each piece is written out here, in the form of the
increments above, when it is next.

| Piece | What | Increment |
|---|---|---|
| **A** | the look (§4) and the panel drawn from its parts as data (§6); the legend | 4 |
| **B1** | the page: the frame, the focus, the List (§5, §5.2), search, the panel on its right; the empty and problem states of §9; the due date: the key, `edit --due`, the List's column | 5 |
| **B2** | the Overview (§5.1), with *late · due soon*; the task card (§4), its first user | 6 |
| **C** | tasks on the code (§7) and from a node (§8): TK9 and TK25 | 7 |
| **D** | the Order and the Backlog (§5.4, §5.5), with a due date's marks | 8 |
| **E** | the Board, with the work verbs (§5.3), built with TK7 | 9 |
| **F** | review and questions on the page, with TK8 and TK26 | 10 |
| **G** | the Timeline, the Insights, the Agents (§5.6 – §5.8); a due date's line on the Timeline | after stop 1 |

## Increment 4, written out: the look (TK38, piece A)

A task is read the same way on every surface, and the panel is drawn for a person: from its parts as data, never from the lines the
command line prints. What it must look like is [`../screens/02`](../screens/02-the-screens-plan.md) §4 (the parts, the rules) and §6
(the panel), and the playground's [`../design/02`](../design/02-screens.md) §4. Nothing new is stored; the core serves what it already
computes in another shape. The choices still open are rows of [`01`](01-order.md) §6, on TK38.

### TK38 The look, and the panel drawn from data

**First, the fix owed by increment 3** (`tasks/serve.rs`, `server/tasks.rs`), one commit: what the editor was last told (`Kept.told`) is
moved only by the poll and by a write's own notice, and by the first answer while it is empty; a request no longer moves it. Tests: a
store change, then a `vnoc/tasks` from another asker, then the poll's next look: `vnoc/tasksChanged` is sent; with no change, nothing is
sent. Commit: `tasks: a look at the core no longer hides a change from the page`.

| Files | What |
|---|---|
| `tasks/serve.rs` | **the panel's sections, as data**, in the order of `screens/02` §6, each only when it has something: **why** (one line) · **plan** (`plan.md`, as `words` is now) · **touches** (each: role, node, the node's kind (`function` · `class` · `file` · `folder`: from the code for a real node, `node-kind` for a ghost), its file, why, and where it is: *here* or *planned n.n*; a leaf's ripple as its nodes under its write) · **waits for** and **waited for by** (task rows, each with its reason in a few words: *reads `save_like`*) · **check** (the command) · **rules** (each line and where it is from) · **documents** (name or path, why) · **fields** (id, kind, labels, who made it and when). **sent back** and **handoff** first, above the why; skills and `[run]` in the fields (`screens/02` §6). The parts that are the agent's only (LEAVE, rest of file, MORE, a context's command) are not among them. **The agent's brief**: the text `vnoc task show <id>` prints, whole, for the panel's link. **A parent's bar**: on each row of a unit or a part, how many leaves under it are in each state, in the bar's order. **The legend**: the nine marks and the five roles with their words, on the tree's answer. `brief::parts` stays for `show`; the panel's `parts` goes |
| `shared/tasks.ts`, `crates/vnoc/tests/golden/task-panel*.json`, `task-tree.json` | the types, and the goldens made again (`VNOC_BLESS=1`) and read before they are committed |
| `webview/src/task/look/*` | **the shared parts of `screens/02` §4**, one component each: the state mark, the role mark, a node's name (the kind's icon and colour the canvas uses, then the name; the full address in the tooltip; a long address cut in the middle, `screens/02` §9), the bar, a chip (with the one count the core gives today, `↩ n`; the others come with their steps), the task row. The task card comes with the Overview (B2). `sidebar/tasks/look.ts` and `TaskRowView.tsx` move here. **Words in the window's font; only addresses, commands and ids in the editor's.** Every colour a theme variable |
| `webview/src/task/panel/*`, `TaskPanel.tsx` | the Brief tab drawn from the sections with those parts: a section's name small and dim, its rows as rows, not as text blocks. The head as `screens/02` §6 says. The plan's edit, the title's and the whys' edits (TK24a) stay where they work now. **As the agent reads it**: one link at the panel's foot |
| `extension/src/taskActions.ts`, `tasks.ts` | `vnoc-task:/<id>/brief.txt`: the agent's brief in a read-only editor tab, on the `vnoc-task:` file system of TK24a; opened again, it is what the core says now |
| `webview/src/sidebar/tasks/*` | the tree's rows, *Under it* and *Your turn* use the one task row; a parent's row has its bar; `?` in the head of TASKS opens the legend |
| `extension/src/test/suite/tasks.test.ts`, `tasksedit.test.ts` | the suites read the sections where they read the parts' lines |

Tests: `serve.rs`, on the Miniblog plans: the panel of `1.1.2 + save_like` has touches `creates save_like` (a function, in
`blog/store/likes.py`, planned) and `reads Like` (a class, *planned 1.1.1*); waits for `1.0.1 + likes.py` (*creates its file*) and `1.1.1 + Like` (*reads `Like`*), as `vnoc task show` has them; waited for by
`1.2.1 + like_post` (*reads `save_like`*); no section has LEAVE or MORE; its agent's brief is `vnoc task show`'s text byte for byte; a
part's bar adds up to its `done/all`; the legend has nine marks and five roles. The window suite: the same task's panel shows those rows,
and nothing in it but addresses, commands and ids is in the editor's font; a send-back's line still shows; `?` opens the legend; *As the
agent reads it* shows the brief. `pnpm -r test` for the parts.

At the end, `tools/tasks-try`, its line in the report, and a screenshot of three panels (a leaf, a parent, a proposed unit) and of the
legend: the review puts them beside `screens/02` §6.

Commit: `tasks TK38: one look for a task; the panel drawn from its parts`.

### TK38a The name comes first; the legend's word for `adds`

Two fixes found in TK38's review. **A narrow row** (the sidebar at about 210 px: `1 Add ...`, `3 |`, `1.1.2 + ( needs 1.0...` in TK38's
screenshots) gives up space in this order: the bar first, then the right side is cut; the name or title is never cut below 12 characters
([`../screens/02`](../screens/02-the-screens-plan.md) §4, the task row). A wide row draws everything, as TK38 does. **The legend**
(`serve::legend`) says of `⊕ adds` what [`../model/01`](../model/01-task-and-touch.md) §3 says: it puts something more into a node and
takes nothing away.

| Files | What |
|---|---|
| `webview/src/task/look/TaskRow.tsx`, `Bar.tsx` | the order in which a row gives up space; drawn by the row's own width, so the tree, *Under it* and *Your turn* follow one rule |
| `tasks/serve.rs`, `crates/vnoc/tests/golden/task-tree.json` | the legend's word for `adds`; the golden made again and read |
| `extension/src/test/suite/tasks.test.ts` | the test below |

Tests: the window suite, with the sidebar at 210 px: every row of Miniblog's tree shows at least the first 12 characters of its name or
title (`Add likes`, `save_like`, `Rename Post.body to text` cut after 12), read from the page as drawn; widened to 400 px, the parents'
bars are drawn. The legend's `adds` row says *takes nothing away*.

At the end, `tools/tasks-try`, its line in the report, and two screenshots of the TASKS tree on it, at 210 px and at 400 px.

Commit: `tasks TK38a: a row's name comes first; the legend's word for adds`.

### TK38b The panel as blocks

The user's by-hand pass of increments 4 and 5 found the Brief hard to read: the parts run together. **The panel is drawn as layout A of
[`../screens/mockups/panel-layouts.html`](../screens/mockups/panel-layouts.html)** ([`../screens/02`](../screens/02-the-screens-plan.md)
§6): each part a block with its name, its count, space and a thin line; the words on the left in the dock, one column on the page.

**First, what increment 5 owed** (its *as built* table), one commit: the dock's ✕ closes only the dock's panel, the page's only the page's,
and the task stays selected (`screens/02` §3); the core says a due date's line whole, *after <task> (<date>)* included; at the top the
page's head shows the project's name as a title, with no `←` and no path (`screens/02` §5, *the focus*). Tests: the window suites, for each.
Commit: `tasks: each panel closes on its own; a due date's words are the core's; the page's head at the top`.

**Then, editing rules**, one commit: `vnoc task edit <id> --rules-file <file>` writes the task's own `rules.md` whole, by you (an agent's is refused, as every edit but `--node`: [`../agents/02`](../agents/02-commands.md) §1), with the note `edited the rules`; an empty file removes it. On screen, **✎ Edit rules** on the Rules block opens `vnoc-task:/<id>/rules.md` in an editor tab, saved through it, as TK24a's plan tab is; `allows.rules` says where. Tests: the command writes the file and its note; an agent's is refused; the window suite edits Add likes' rules in the tab and the panel of `1.1.2` shows the new line with *Add likes* as its source. Commit: `tasks: your rules edited, on screen and with edit --rules-file`.

| Files | What |
|---|---|
| `webview/src/task/panel/*`, `webview/src/task/look/*` | the blocks of layout A, from TK38's sections: a block's head (name and count) and its rows; a plan of more than 8 lines shows them and **Show all**; a rule's source is a link (a task: select it; a node: reveal it on the canvas, as a touch's click will in piece C: until then, the node's file opens); a rule of several lines shows its first, the rest on a click. In the dock two columns (the words, the rest), on the page one |
| `tasks/serve.rs` | a rule's source as data: the task's id, or the node's address (TK38 gives its words only); a plan's line count |
| `extension/src/test/suite/tasks.test.ts`, `taskspage.test.ts` | the blocks read as the page draws them |

Tests: the window suites: the panel of `1.1.2 save_like` has the blocks *Why, Plan, Touches 2, Waits for 2, Waited for by 2, Rules 3,
Documents 1, Fields* in that order; a click on the rule's source *Add likes* selects Add likes; a plan of 12 lines shows 8 and **Show all**.

At the end, `tools/tasks-try --big`, its line in the report, and screenshots of the same three panels as the mockup (`save_like` in the
dock and on the page, `1.1 Store likes`, `3 Rename Post.body to text` on the page): the review puts each beside the mockup.

Commit: `tasks TK38b: the panel as blocks`.

### Increment 4, as built: what the steps settled

What the text above leaves open, settled while the fix and TK38 were built (a look, a word, a size, or a reading of two lines that did not say the same). A line the by-hand pass may change. No row is a rule of the model.

| Where | What was settled |
|---|---|
| the fix of commit 1 | `Kept::told` is set by the first answer only while it is empty (`told_first`), and moved by `moved()`: the poll's look and a write's own notice. A request (`tree`, `panel`, `turn`) no longer sets it. This ends the *a read hides a move from the page* row of increment 3: a window suite may wait on a request to the core again. Tests: `serve.rs` (three, on `Kept`) and `lifecycle.rs` `a_look_at_the_core_by_another_asker_does_not_take_a_change_from_the_page` (poll 1.5 s: the store moves, another asker looks, the poll still tells the page once; then nothing). It fails with the old line |
| where the sections are made | a new file `tasks/sections.rs` (the step's table said `serve.rs`; `serve.rs` already held the rows, the buttons and the keeping). `serve::Draw` and `brief::{shown_word, glyph_of, short_name, whereabouts}` became visible to it. `brief::parts` is unchanged and `show` and its goldens do not change |
| what left the panel | `parts`, `words` and the old `touches` (role, node, why) are gone: `sections` replaces them. `brief` stays (`plan.md` is read from it for the plan's editor tab) |
| why and plan | `screens/02` §6 draws WHY (one line) and PLAN apart, and 05 TK38 says *plan (`plan.md`, as `words` is now)*. `words` was the plan **or**, for a leaf with none, its why: kept as it was it would draw the why twice. Settled: `why` is the leaf's write's why (a ripple: its own); `plan` is `plan.md` only, none when there is none. The page says *No plan yet.* where the plan may be edited |
| touches | each: role and its mark, the node (`NodeRef`: address, name, kind), its file (none for a file or folder), why, its place, and for a leaf's ripple the same under the write (`depth` 1, with its tie). Order: the task's own writes, the ripple's nodes, then what it reads. The kind is the code's for a node that is there, the ghost's `node-kind` for one that is planned, else the touch's own or the one its address says. Place: `here`, `planned`, `planned 1.1.1`, `nowhere`; a node the task creates itself says only `planned`. `edit` (the pencil on the why) is the core's `allows.why`, on the task's own rows only: a ripple's node is edited in the ripple's own task. A click on a touch does **not** select the node on the canvas (screens/02 §6 says it does): that is piece C (tasks on the code), which has the request |
| waits for, waited for by | one row for each task, a task row (the one row) with the reason in place of its right word. A reason is `{words, node, more}`: *reads* `Like`; `more` is how many other reasons there are between the two tasks (*+1*). The words are the core's. Settled where the docs only give examples (*creates its file*, *reads `Like`*): a need on a node the waiting task has a touch on says that touch's verb (*reads*, *changes*, *adds to*, *creates*, *removes*); on the file or folder its write is in, *creates its file* (it waits for the one that makes it) and, from the other side, *writes in its file*; an order on one node *goes after it on* / *goes after this on*; a removal *uses* / *removes*; a typed need its own line, or *needed by hand*; an `after` ripple *the leaf its ripple hangs on* / *its ripple, after it*. **Waited for by** lists the tasks whose need on this one is not met (a done task has none). Miniblog's `1.1.2` is waited for by `1.2.1` (*reads* `save_like`) **and** by `1.1.3` (*goes after this on* `likes.py`), as `show` has them |
| sent back, handoff, renamed | first, above the why. The brief's `since_planned` lines (its RENAMED part) are the section *Changed since planned*, beside them: the step's list does not name them and dropping them would hide what the parts showed |
| rules, documents, fields | rules: one row for each line of a rule, uncut (the cut at 40 lines is the agent's), the tag of where it is from on the first line: *the project*, a task's title, or the node a note is on (an address). A ripple's rules are rows with the node. Documents: path or page, one line of why, where it is from; a name no document has is a row too, in the warning colour. Fields: the id (with its copy button, not a menu), the unit's kind, its `[labels]`, *made by who, when* (from its `made` record), skills and `with` (agent · model). The *labels* of screens/02 §6 are the unit's `[labels]`: nothing else is stored |
| the agent's brief | `agent_brief` on the panel: `brief::print` with no colour. The test holds it equal to `vnoc task show <id>` byte for byte. The tab is `vnoc-task:/<id>/brief.txt`, read-only (`FilePermission.Readonly`; a write is refused); opening it again fires a change first, so an open tab shows what the core says now. The link is *As the agent reads it ↗* at the foot of the Brief tab |
| a parent's bar | `bar` on a unit's or a part's row: the leaves under it by state, in the order *done · doing · review · needs you · ready · waiting · proposed · draft*, none for a count of nothing, never the dropped; the counts add up to `done/all` (tested on every row). The page draws one segment for each state as wide as its count (a bar is the same length for every parent), not one block for each leaf; coloured as the state mark, the quiet states dim |
| the chip | `↩ n` is `chips` on the row; the right word of a held task is now just who has it (`claude-A`), where increment 1 said `claude-A ↩1`. A row in a panel's *Under it* or *Waits for* has no `↩` chip: the core reads the logs of the open task only. The other chips of the family come with their steps |
| a leaf's name | `node` on a leaf's row when it has no title of its own: the page draws the kind's icon and colour with the name (the canvas's `KINDS`), the full address in the tooltip, and a name longer than 34 characters cut in the middle (`task/look/cut.ts`, tested on `blog/…/likes.py::save_like`). A title is cut at its end with CSS, whole in the tooltip |
| the legend | the words are written in `serve::legend` (the docs give the marks and ask for words: *a plan nobody has approved yet*, *its needs are met: an agent may take it*, *waits for another task to finish*, *an agent has it*, *waits for your answer*, *finished, and waits for your review*, *finished and passed*, *a rough idea: it has no write of its own yet*, *taken out of the plan*; and for the roles *makes a node that is not in the code yet*, *changes a node that is there*, *puts something more into a node that is there, and takes nothing away* (TK38a: it first said *adds to a node that other leaves add to too*, which `model/01` §3 does not say), *removes a node*, *only reads a node, to know what it is*). It is on every tree answer, also with no store. `?` is in the head of TASKS and opens a card over the section; the page's `?` (screens/02 §4 says *of TASKS and of the page*) comes with the page (piece B1) |
| Your turn | a row is the one task row, with its second line, how long it waited on its right, and the core's button. Its mark is coloured by a `state` word the core gives (`proposed` for a plan, `review`, `needs you`), as any row's: a plan waiting for you is a dim `◇` now, where it was amber |
| the panel's size and head | 290 px high (was 260): the head is two lines, **number, role, node or title, state** and under it *where it is in the plan · who has it* (`holder`: `claude-A has it`, `nobody has it` for an open leaf, nothing for a part or a finished task) with `▶`. The Brief tab has two columns as `design/02` §4 does: left what a person reads first (sent back, handoff, why, plan with *✎ Edit plan*), right the rest in the order of screens/02 §6 and, for a parent, *Under it* with bars and *Dropped*. The Log tab has no count, as in increment 1. **Not built:** the Review tab (TK8, TK26), the `⋯` menu in the head, *from connected tasks* (after the core), a due date (B1) |
| fonts | words are in the window's font; the editor's font is for a node's name, a file path, a document's path, the check, an id and the address a rule is on (`Mono`, `NodeName`). The window suite has the panel read it from the page as drawn: `taskDrawn.mono` is the text of every element whose computed font is the editor's, and the suite asserts each is one of the core's addresses, names, paths, checks or ids, and none of its words |
| the window suite | `taskDrawn` has `sections` and `mono` in place of `words`, `parts` and `touches`; `tasksDrawn` has `legend` (null while closed) and, on each row, `node`, `bar` and `chips`. New keys: `tasksClick("legend")` (the `?`), `tasksClick("brief")` (*As the agent reads it*). The *n*-th touch of `why:<n>:<text>` is the n-th the core says may be edited. New tests: touches and reasons on `1.1.2`; the fonts; `?`; the brief's tab, read-only, and again after a change |
| a narrow row (TK38a) | the docs give the order *bar, then the right side, a name never below 12 characters* and the test at 210 px; they do not say what else gives when that is not enough. At 207 px a leaf three levels down (`6 + indent + chevron + mark + number + role` before the name) has room for about 7 characters with everything drawn, and for 12 only after the parts below go. Settled, by the row's own width (container queries on the row, `@container/row`; the page decides nothing else): **under 300 px** no bar; **under 240 px** *no right side at all* (no `done/all`, no chips, no word: the right side is everything after the name), a node's **icon** goes (its colour stays), a leaf's **empty chevron column** goes (its mark then stands left of its parent's mark), a depth is 6 px and no longer 14 (a spacer in the row, so that the width decides it), a parent's chevron column is 12 px, and the `+` and `⋯` of a hovered row **float over** the row's end instead of taking room. Between 240 and 300 px the right word shrinks to nothing before the name does (shrink 1000 against 1). The minimum of a name is the name itself when it has 12 characters or fewer, else **13** characters of its own font (the twelfth and the ellipsis; `ch`, the editor's font for a node): `look/room.ts`. Classes are whole strings (Tailwind finds a class by reading it in the source: one put together from two strings was never made and cost an hour) |
| the window suite (TK38a) | the host's commands that move the sidebar's edge (`workbench.action.increaseViewWidth` and the others) **do nothing in the suite's window**: `window.state.focused` is false there, and the tree stayed 282 px after every one (logged). The page takes `tasksClick("width:<px>")` and holds the TASKS section at that width (`width:` alone lets it go), as it takes the other presses. `tasksDrawn` has `width` (the tree's width) and, on each row, `shown` (`name`: the characters of the name on screen, measured against the row's edge with an ellipsis's room taken off when it is cut; `bar`: drawn; `right`: its text on screen), read from the page as laid out (`task/shown.ts`). The new test failed with TK38's row (`1 draws no bar at 195 px`). The tree at 210 px is 207 px by a real drag of the sash (`tools/media`); its 195 in the suite is the section held at 210 with its scrollbar |
| seen, not changed | (the first, a leaf's name cut hard at 210 px by its right word, TK38a fixed.) The legend's card is as high as the TASKS section and scrolls. *Your turn* at 210 px: its button (`Look`, 88 px) is after the name and does not give way, so `Rename Post.body to text` shows 11 characters and the ellipsis; a depth beyond three levels at 210 px scrolls sideways. `rustfmt` shows differences in files outside this step (`crates/vnoc/examples/tasks_checks.rs`): not touched |
| the blocks (TK38b) | layout A: a block is its name (small, dim, capitals), its count (the core's `counts`: touches, waits for, waited for by, under it, dropped, rules, documents; none for why, plan, check, fields), space and a thin line (`--panel-line`). In the dock the words (sent back, handoff, changed since, why, plan) on the left **without lines between them** (the mockup draws none) and the other blocks on the right; on the page one column, the words first. Order of the right side, as the mockup has it: widest ripples, touches, under it, dropped, waits for, waited for by, check, rules, documents, fields (`screens/02` §6's ASCII has *waits for* above *under it*; they are never both on a task). A touch's why is on a line of its own under the node, its place a chip at the right; a block's task rows are flush with the block (`flush` on the task row: no column for a chevron, room for a reason up to 55 % of the row). Fields are rows: id (copy), kind, each label, made by, with, skills |
| a plan of more than 8 lines | the core gives `plan_lines` and, for a longer plan, `plan_head` (its first 8 lines of the file); the page draws the head and **Show all 12 lines** / **Show less** (store `planAll`). The cut is by the lines of the file, so a code fence or a list may be cut in the middle; Show all has the rest |
| rules | **a rule is a line of a task's `rules.md`** (each with where it is from: `screens/02` §6 says *one line per rule*), and **a note on the code is one rule of as many lines as its body**: its first line, and `▸ +n` draws the rest. A rule is `{lines, from, source}`; `source` is `{task, id}` or `{node, address, file}`, so the page parses no address. The tag at the right is a link: a task selects it (also for *the project*, whose id is the top task's, and *this task*), a node opens its file (`openAt`, until the canvas can reveal a node; a folder has none, and the opened folder is where the path is read from). *Rules 3* counts rules. The agent's brief keeps its own grouping (a rules.md is one rule there) |
| **✎ Edit rules** | at the head of the Rules block, right (`screens/02` §6's ASCII puts ✎ at a block's head; the mockup has no button for rules, and keeps ✎ Edit plan under the plan). The block is drawn when the task has rules **or** the core allows the edit (`allows.rules`; a task with none says *No rules yet.*), as the Plan block is. The tab is `vnoc-task:/<id>/rules.md`, markdown, with the task's own `rules.md` (`own_rules` on the panel); a rule of a task above is edited on that task |
| `edit --rules-file` | writes the task's own `rules.md` whole, by you, with the note `edited the rules`; `-` is standard input. **An empty file takes the file away**: the store's write has a `remove` step (also in `journal.json`, `op: "remove"`; a file that is not there is no error). An agent's is refused (*the rules are yours*, naming the command); a ripple's too (it has its leaf's). **`agents/02` §1 and the code disagree**: the doc says nothing of `edit` but `--node` is the agent's, and `edit.rs` refuses an agent's `--due` and now `--rules-file` only; an agent's `edit <id> --title x` on `tools/tasks-try`'s Miniblog was done (`changed: 7.1.9`, exit 0). Left as it is: not a rule of the model, and the docs' line is the one to settle |
| the suites | keys `showall`, `rulesource:<n>`, `rulemore:<n>`, `editrules`; `taskDrawn` has `blocks` (name and count of each block as laid out), `planShown` (lines drawn, whether **Show all** is there) and `controls` has `rules`; `tasksPageDrawn` has `panelBlocks` and `back` (the `←`), and its `crumbs` start with the project's name. `cargo test -p vnoc --test task` does not hold the List and the panel's goldens (`lifecycle` does: `VNOC_BLESS=1 cargo test -p vnoc --test lifecycle -- golden`) |
| not drawn of the mockup | *not run yet* after the check (the check's last result is TK7); `kind step: taken together` in the fields (only the unit's own word is stored); the **widest ripple's nodes** under a unit's ripple (the core gives their count and the why, not the nodes); *same file, after it* is *goes after this on likes.py* (the core's words) |
| a hovered row's buttons (TK38c) | **TaskRow's `row-actions` is a column in the row's flow** (`actions.ts`: `countActions` × 18 px, set as `--keep`), `invisible` until the row is hovered or has the focus, after the right side: the bar, `done/all`, the chips and the word stand where they stood. Exactly the buttons the row can show: `⌖` (a parent, where the page can be focused), `+` (`allows.add`), `⋯` (`allows.moves`): a leaf keeps one, a unit with all three, three, none if it has none. At under 240 px (`@max-[240px]/row`) the column is not kept: the span is out of the flow, `hidden`, and shows over the row's end on hover as before. **The window suite cannot move a pointer**: the key `hover:<id>` holds a row as hovered (`actions.held`, `data-held`; `hover:` lets it go), and `tasksDrawn` has, for each row, `shown.boxes`: where its bar, count, chips and word stand across the row (px from its left edge) and the column kept for the buttons, with whether they show (the row hovered, focused or held, not a computed `visibility`: see the Order's row of increment 8). Tested at 460 px: the same boxes hovered and not, the buttons' box meeting none, a unit keeping 54 px and a leaf 18; at 210 px the buttons float and the name keeps its 12 characters. **Not measured: a unit's three buttons between 240 and about 260 px**, where the name's minimum (12 characters) and the column (54 px) are both kept and the right end of the row is clipped by the tree |
| the pages and the editor's defaults (TK38e) | the cause is as the row says: VS Code writes the webview defaults inside `@layer vscode-default`, Cursor (the docs say `1.1.3` on VS Code `1.147`; the app's `Info.plist` says `3.34.14` and its `product.json` has `vscodeVersion` `1.147.0`) writes the same text outside any layer, and an unlayered rule beats every layered one, Tailwind's utilities too. **What differs on our pages**, found by the computed styles of the page's own elements (a probe of a `code` with and without utilities, inputs with and without `outline-none`, a markdown link, `kbd`, `blockquote`, `pre`, the body) in the sidebar and on the Tasks page, once with VS Code's own text and once with Cursor's text in its place: **(1)** `body` padding `0 20px` (every page inset 20 px on both sides: the sidebar's rows and the page's views were 40 px narrower); **(2)** a `code` with utilities (`TasksPage`'s hint, `DocPanel`): padding `1px 3px`, the editor's font and a grey background beat `px-2 py-1`, `font-mono` and `bg-muted`; **(3)** `input:focus` and the others: `outline: 1px solid` beats `outline-none` (the search box drew a ring on focus); **(4)** a markdown `a code`: the link colour and no underline, where VS Code gives the preformat colour and an underline. **What does not differ on our pages** and is not reset: scrollbars (the same text in both, and nothing of ours styles them), `kbd`, a bare `a`, `blockquote`, `pre code` (no page draws them without a rule of `.markdown`). **The rule** is four lines at the top level of `webview/src/style.css`: `html body { padding: 0 }` and, for (2) to (4), `revert-layer`, which hands the property back to the layers (so the element's own utility decides, as in VS Code) and is written only for `code[class]` and for an input with an `outline…` class (a bare one keeps the editor's own, as in VS Code); (4) is a value, not a revert, as Cursor has no layer to go back to. VS Code's computed styles are the same before and after (no property of any probed element differs); Cursor's text in VS Code's window has the body at 0 and the page at x 0. One difference is left: a `code` that has a class and no colour utility is the foreground colour (204) in Cursor and the preformat colour (208) in VS Code. **How it was seen:** Cursor `3.34.14` **refuses a debugger** (`Release builds don't allow debugger switches`), so Playwright and the DevTools port cannot drive it, and the terminal has no screen-recording permission for another app's window (`screencapture` gave the wallpaper). The pictures and the styles are therefore VS Code `1.146.0` whose `_defaultStyles` is replaced by the text of Cursor's `index.html` (`tools/media` helpers, a scratch script). **Real Cursor was not looked at by this step**: open the Tasks page in it once |
| the panel's waits, grouped (TK38d) | **the answer:** `sections.waits_for` and `sections.waited_for_by` are `{ tree, flat }` (they were a list); `flat` is the list as it was, in the order of the needs, and `counts.waits_for` · `counts.waited_for_by` are its length (70 for `4.0.1 + gen`), so the number at the block's name does not change with the switch. A `tree` item is `{ kind: "row", row, reason }` or `{ kind: "group", row, count, words, items }`: **the group's own row** is its task's, `count` the listed tasks in it at any depth, `words` the core's (`10 wait for this`, `waits for 3 of it`), `items` one level down made the same way. **Order:** rows first, then groups, each in the plan's order (`depth_first`); so Miniblog's `1.1.2` has `1.1.3, 1.2.1` in the tree (the plan's order, as the step's text lists them) and `1.2.1, 1.1.3` in `flat` (the needs' order, as before). **The rule's edges the text does not say:** a related task that is above the selected one, or under it, is its own row (the group would be the selected task or one above it); a task that is the key of a group and is itself one of the listed tasks stands for the group and counts in it, and is not a child of it; a group of one at any level is the task's own row, not its group (so `5 → 5.0 → 5.0.1…5.0.5` on `--big` is two groups and then rows, and a group holding one task is never drawn). **The page:** the block's head has *tree · flat* (`waits-mode:tree`, `waits-mode:flat`), a group's row is the task row with a chevron and its words where a reason stands, folded at first; which groups are open is the panel's own and is forgotten with the task, not kept. A click on the row selects it, on the chevron opens it. Rows of the tree keep the chevron's column (`gutter` on `TaskRow`) so that a row stands where a group's line does. **Kept for the workspace:** *tree · flat* is **not** in the Tasks page's kept state (`TasksPageState`): the panel is also the dock's, and the page writes its whole state on any change, so a choice made in the dock would be written over by a page that had not heard of it. It is its own request, `taskPanelState {set?}`, the extension's `workspaceState` under `vnoc.taskPanel.v1`; each surface reads it when it starts and writes it when the switch is pressed (a surface already open does not hear the other's change until it is reopened). Window suite keys (dock `tasksClick`, page `tasksPageClick`): `waitsmode:tree|flat`, `waitsopen:<number>`; the blocks read back (`blocks[].waits`, `panelBlocks[].waits`) have the mode and each line's number, depth, whether it is a group, open, and its words. **Tests:** the core's (`lifecycle.rs`: `--big`'s plan, the numbers above, `5` → `5.0` → `5.0.1…5.0.5`, Miniblog's `1.1.2` by the two orders) and a window suite test on the page |

## Increment 5, written out: the page (TK33a, TK33b, TK33; piece B1)

The Tasks page, with one view, the List: the frame, the focus, search, the panel on its right; and the due date (D53), from the file to
the List's column. What it must look like is [`../screens/02`](../screens/02-the-screens-plan.md) §5 (the frame), §5.2 (the List), §9
(the empty and problem states, a big plan, the keyboard), and the playground's [`../design/07`](../design/07-tasks-page.md) §1, §2.
Three steps, each one commit. The choices still open are rows of [`01`](01-order.md) §6, on TK33.

### TK33a The due date

| Files | What |
|---|---|
| `tasks/task.rs`, `storage/02` §2 | `due = "YYYY-MM-DD"` read and written back; a value that is not a day is a problem of the file. **The fenced example of `storage/02` §2 that shows it is added in this commit** (TK1's tests read those examples) |
| `tasks/plan_file.rs`, `agents/02` §4 | `due` on any task of a plan file; refused when it is not a day |
| `tasks/edit.rs`, `cli/task/plan.rs`, `cli/args.rs` | `edit <id> --due <date>` and `--due none`, by you; an agent's is refused as every edit but `--node` is (`agents/02` §1). The note `edit` writes: `due was none, now 2026-12-20` |
| `tasks/compute.rs` | `due_of(task)`: the nearest `due` at or above it (a ripple: its leaf's), with the task it comes from; `late` and `due soon` (7 days) against **today, given as an argument** (the machine's local day in the product, a fixed day in tests); *due after <parent> (<date>)* for a child whose own date is after its parent's |
| `tasks/brief.rs` | the head's line `due 2026-12-20, from Add likes`, and `· late` or `· due soon` (`agents/02` §3), only when there is a date |

Tests (unit, on plans as tables; and `--test task`): a date read and printed back byte for byte; `2026-13-01` refused in a file and in a
plan file; `edit --due` writes it and its note, `--due none` removes it; an agent's `edit --due` refused; a leaf under a unit due
2026-12-20 has that date *from* the unit; a leaf with its own later date has the quiet mark; with today 2026-12-21 an open leaf is late and
a done one is not; with today 2026-12-15 it is due soon. `show` of a task with no date is unchanged (its goldens do not move); one golden
with a date.

Commit: `tasks TK33a: a task may have a due date`.

### TK33b The core answers the List

| Files | What |
|---|---|
| `tasks/serve.rs`, `protocol.rs`, `server/tasks.rs` | `vnoc/tasksList { focus?, search?, group, sort?, show }`: the rows of the List, ready to draw (P1: [`../screens/01`](../screens/01-first-screens.md) §6: sorting, grouping and searching are the core's). **The focus**: only what is under that task, and the path from the top to it (the crumbs). **The rows**: every level, as a tree (`show: all`) or the leaves alone (`show: leaves`); each is TK38's row with more columns: **size** (a parent: its leaves, the distinct nodes they write and their files; a leaf: its node's folder) · **due** (the rule of `screens/02` §4: on the task that carries it, and below it only when late or its own) · **kind and labels** (stored on units: on their rows) · **changed** (the newest log record under it, as a time). **Group by**: the plan · state · the node's file · who has it · kind · a label · due (*late · this week · later · none*); each group a head with its count. **Sort** by a column, inside each parent, or over all when flat. **Search**: title, number, id, node name, label; the rows found and their parents. Kept as the tree is (`Kept`), under the stamp and the day |
| `shared/tasks.ts`, a golden `task-list-view.json` | the types, checked against the golden |

Tests (`lifecycle.rs`, the real Python driver, Miniblog's plans): the List at the top has every task of the three units, in the plan's
order; focused on `1` (likes) it has only likes' tasks and the crumbs `Miniblog › 1 Add likes`; `show: leaves` has the 10 leaves and no
part; grouped by the node's file, `blog/store/likes.py` holds `save_like`, `count_likes` and `1.0.1`, the leaf that creates it; search `like` keeps `1.1.2` and its parents
and not `2.2 build_feed`; sorted by number descending inside each parent; a unit's size counts its distinct nodes once; a unit with
`due` 2026-12-20 shows its date and its leaves do not, until today is past it. **A plan of 1 000 tasks** (made by the test with `add`):
one answer in under 200 ms **[measure]**, and asking again with nothing moved reads no task file. **Measured** (TK33b, macOS arm64, a release build): a plan of 1 122 tasks, the first answer in 182 ms; `compute` of 1 000 tasks 53 ms.

Commit: `tasks TK33b: the core answers the List: focus, size, due, group, sort, search`.

### TK33 The Tasks page

| Files | What |
|---|---|
| `extension/src/surfaces.ts`, `extension.ts`, `package.json` | **V-NOC Tasks**, an editor tab beside the canvas and the docs (its own webview panel, kept across a reload as theirs are). Opened by `⊞` on the title of TASKS, by `V-NOC: Open Tasks`, and by the status bar's item, which opens it with *Your turn* open over the List (`screens/02` §3). One page at a time |
| `extension/src/tasks.ts`, `relay.ts` | the page asks `vnoc/tasksList` and asks again on `tasksChanged`; **the one selection** (`screens/02` §3) is held in the host: a click on the page selects the task in TASKS and in the dock, and the other way; when the dock's panel and the page's are both open, both show it, and each closes on its own ✕ |
| `webview/src/taskspage/*` (a new page) | **the frame** (`screens/02` §5): the bar of views, with the List alone on it · `[←]`, the crumbs, `Backspace` one level up · search (`/`) · *Your turn n*, a list that drops over the view from the head: TK38's rows, longest waiting first, each with *Look*; a click selects the task, opens its panel and closes the list · `?` the legend (TK38's) · `+` (TK24a's add: a child of the selected task, or a unit under the top) · the panel (TK38's component) on the right, closed until a task is selected; under the view below a width. **The List** (§5.2): TK38's rows as a table: number · task · state · who has it or what it waits for · size · due · kind and labels · changed; a column's head sorts; *group* and *show* menus; a column can be hidden; rows drawn only when on screen. `⌖` on a parent's row, a double-click or `Enter` focuses there. **Kept for the workspace**: the focus, the sort, the group, the hidden columns, what is folded (`screens/02` §5). **The states of §9**: no plan (two lines and the line to copy), no store (one line), `n tasks could not be read` above the rows. Every word the core's |
| `tools/tasks-try/` | `--big`: beside Miniblog's three plans, a made-up plan of about 200 tasks (units of new code under `blog/gen/`, parts and leaves, made with `add`, some with a `due`), the same every time; without `--big`, as now |
| `extension/src/test/suite/taskspage.test.ts` | a window suite `taskspage` (`VNOC_SUITE=tasks` runs it after the others), on `tools/tasks-try`'s Miniblog |

Tests: the window suite: `V-NOC: Open Tasks` opens the page on the List at the top; focus `1`, then `Backspace`: back at the top;
search `like`: the rows the core gave; group by file; a click on `1.1.2` selects it in TASKS and opens the page's panel; a `plan` run in a
terminal appears without a click; closing and opening the page comes back to the same focus and group; the page on a folder with no store
says so in one line; `tasks:try --big` run twice gives the same tasks (but ids and times), about 200 of them. `pnpm -r test` for the page's parts.

At the end, `tools/tasks-try`, its line in the report, and screenshots (`tools/media`): the List at the top, focused on likes, grouped
by file, with a task selected and its panel; and the window narrow, the panel under the List. The review puts them beside `screens/02`
§5.2 and `design/07` §2.

Commit: `tasks TK33: the Tasks page: the frame, the focus and the List`.

### Increment 5, as built: what the steps settled

Written from TK33's report and the diff (`ba12fc6`, `99eed2e`, `fb44991`). A line the by-hand pass may change.

| Where | What was settled |
|---|---|
| the machine's local day | `tasks/day.rs`: `today()` is the local day, through `localtime_r` on Unix (a new dependency, `libc`, for Unix only) and the system's call on Windows; every computing below takes the day as an argument |
| `compute`'s speed | for a plan of a thousand tasks: a parent's leaves are found in one pass over the leaves (was every leaf for every parent), and a need is found by a map (was a search of the whole list). The same answers; `compute` of 1 000 tasks from 190 ms to 53 ms |
| the List's columns | when the page is narrow, the last columns go by themselves, in the order *changed, kind, due, size, who*; number, task and state stay |
| the status bar and *Show Your Turn* | the status bar's item opens the page with *Your turn* open; the command *Show Your Turn* still shows the TASKS section on *Your turn* |
| ✕ on the two panels | each closes on its own, as `screens/02` §3 says (TK38b, commit 1): a ✕ closes the panel of its own surface and the task stays selected in TASKS and on the other panel. The host tells the pages `taskSelected` with where the click was (`from: "page"`), and says it again for the task that is selected already when the click was not on the page, so the dock's panel that its ✕ closed opens again; the page's panel opens on a click on the page. A different task opens both |
| a due date's words | the core says the line whole: `ListDue.text` (`30 Dec · after Add likes (20 Dec)`) and `title` (`due 2026-12-20, from Add likes`); the page only chooses the colour of the mark (TK38b, commit 1) |
| the head at the top | built (TK38b, commit 1): at the top the page's head is the project's name as a title, with no `←` and no path; focused, `← Miniblog › 1 Add likes`, the name being the way back. The core says the name (`project`): the top task's title when the plan has one, else the folder the project is in. The example line of `screens/02` §5 (`Miniblog · 7 units · 231 leaves`) is not drawn: the units' count is not in the List's answer; the List's own line (`10 leaves · 1 doing …`) stays where it was |
| not built | `code ▾` (it is piece C's) |
| also made right in TK33b | the help line of the positionals of `task add`, `edit` and eight other task commands (a test of `args.rs` had failed since TK24a); a lifecycle test that read the panel's keys from before TK38 |
| `tools/tasks-try --big` | about 225 tasks: four made-up units of new code beside Miniblog's three plans, two of them with a `due`; the same tasks every run (but ids and times). `tools/tasks-try/shots.mjs` takes the screenshots again |

## Increment 6, written out: the Overview (TK33c, TK33d; piece B2)

The page's first view: where the project, or the task in focus, stands, on one screen. What it must look like is
[`../screens/02`](../screens/02-the-screens-plan.md) §5.1 (its parts and their rules) and §4 (the task card). Two steps, each one commit.
The choices still open are rows of [`01`](01-order.md) §6, on TK33c.

### TK33c The core answers the Overview

| Files | What |
|---|---|
| `tasks/overview.rs` (new), `server/tasks.rs`, `protocol.rs` | `vnoc/tasksOverview { focus? }`, the parts of `screens/02` §5.1 for what is under the focus, ready to draw, each with its words and counts: **the head** (the focus's title, or the project's name at the top; its size; one bar and the counts by state, as the List's head has them) · **your turn** (the first rows of *Your turn* under the focus, longest waiting first, and how many in all) · **late · due soon** (the tasks under the focus that are late, then those due within 7 days, each with its line of TK33a) · **the work** (one card for each task directly under the focus: mark, title, state, bar, who has it, size; those in work first, then the proposed; drafts as one line, *n drafts, not planned yet*, whose click switches to the List grouped by state, until piece D's Backlog) · **next up** (the ready leaves under the focus, the one most others wait for first, `computed.waited_for_by`, then the plan's order; each with how many wait for it) · **stuck** (the leaves that wait, each with what it waits for, longest waiting first; a leaf with a question comes with TK8, a unit nobody has with TK7) · **busy nodes** (the nodes with the most open tasks under the focus, any role, with the count) · **lately** (the newest records of the logs under the focus, from everyone: time, who, what) · **documents** (the focused task's and those above it, `model/07` §4.4, each with its why). A part with nothing is empty, and the page says so in its words. Kept as the List is, under the stamp and the day |
| `shared/tasks.ts`, a golden `task-overview.json` | the types, checked against the golden |

Tests (`lifecycle.rs`, the real Python driver, Miniblog's plans as the tests make them, the day fixed): at the top, *your turn* has what
waits for you and the head's counts equal the List's; *next up* has the ready leaves and each says how many wait for it; **busy nodes**
has `rank_posts` (likes 1.2.2 changes it, the rename's ripple changes it), two tasks, and `Post` (the rename changes it, follows 2.2 and
likes 1.1.1 read it), three; focused on `1` it has only likes' parts; a unit with `due` six days ahead is in *due soon*, and in *late* the
day after it; *lately* has the records of the plans, newest first. **A plan of 1 000 tasks**: one answer in under 200 ms **[measure]**. **Measured** (TK33c, macOS arm64, a release build, the machine busy: load average 8 to 9): a plan of 1 122 tasks, the first answer 218, 231 and 268 ms in three runs, another focus 117 to 135 ms, the same ask again under 1 ms. The List's own first answer in the same runs was 257, 254 and 295 ms (it was 182 ms when TK33b was measured, on a quiet machine): **the Overview costs about what the List does, 0.85 of it**, and 200 ms is not held while the machine is busy (the test's release budget fails for both; the debug budget of 5 s holds). The time is the store's: 1 122 task files and 1 122 logs read, and `compute`.

Commit: `tasks TK33c: the core answers the Overview`.

### TK33d The Overview

| Files | What |
|---|---|
| `webview/src/taskspage/overview/*` | the view of `screens/02` §5.1: the head, then two columns, *your turn*, *late · due soon*, *the work*, *lately* on the left, *next up*, *stuck*, *busy nodes*, *documents* on the right; one column when narrow. Every row is TK38's task row; the work's are **task cards** (`screens/02` §4: the row on two lines, the bar for a parent), built here in `webview/src/task/look/`. A click selects; a double-click or `⌖` on a card focuses there; a busy node's click opens its file (the canvas reveals it from piece C); a document opens |
| `webview/src/taskspage/TasksPage.tsx` | the views bar: **Overview** first, then List; `1`, `2` switch. The view is kept for the workspace (`screens/02` §5); the first time, the Overview |
| `extension/src/test/suite/taskspage.test.ts` | the Overview read as the page draws it |

Tests: the window suite, on `tools/tasks-try --big`: the page opens on the Overview; *your turn* has 3; focusing a card of *the work*
shows that unit's Overview; `2` switches to the List with the same focus; a `plan` run in a terminal appears in *your turn* without a click.

At the end, `tools/tasks-try --big`, its line in the report, and screenshots: the Overview at the top, focused on likes, and narrow; the
review puts them beside `screens/02` §5.1.

Commit: `tasks TK33d: the Overview`.

### TK33e The Overview's boxes

The user's by-hand pass of increment 6: the parts run together. **Each part is a box with a visible edge; a long part scrolls inside its
box** ([`../screens/02`](../screens/02-the-screens-plan.md) §5.1, *its look*).

| Files | What |
|---|---|
| `tasks/overview.rs`, the golden `task-overview*.json` | every row of a part, not the first few and a count of the rest; the head's count stays. **Stuck** is what will not move unless someone acts (`screens/02` §5.1, the user): a leaf waiting for a proposed, draft or dropped task, each row with what would move it; not a leaf waiting for one that can move |
| `webview/src/taskspage/overview/*`, `TasksPage.tsx` | each part a box: an edge, its head (name, count), its rows; at most about eight rows high, scrolling inside past that; the two columns side by side, one when narrow; the page's head line and the Overview's title drawn once |
| `extension/src/test/suite/taskspage.test.ts` | the boxes read as the page draws them |

Tests: `lifecycle.rs`: on Miniblog's plans, a leaf of follows that reads `Post`, which a still proposed rename leaf changes, is not stuck (no need between units before TK14); on a plan the test writes (two units; a leaf of the approved one reads a node a leaf of the other creates, `from` that unit), the reader is stuck while the other is proposed, with *needs your yes on <plan>*, and not once it is approved; its giver dropped, it is stuck with *needs <task>, which was dropped*; `--big`'s chain of waiting leaves is not stuck. The window suite, on `tools/tasks-try --big`: *lately*'s box has all its rows, is no higher than eight rows, and scrolls; the page
itself does not scroll at the top of the Overview in a window of 1 400 × 900; the project's name is drawn once.

At the end, `tools/tasks-try --big`, its line in the report, and screenshots: the Overview at the top, with a long box scrolled half way,
and narrow.

Commit: `tasks TK33e: the Overview's parts as boxes, each scrolling by itself; stuck is what will not move`.

### Increment 6, as built: what the steps settled

Written from TK33c's, TK33d's and TK33e's reports and the diff (`076e292d`, `0201f47b`, TK33e's commit). A line the by-hand pass may change. No row is a rule of the model. The first block is where the text above and the fixtures or the other docs did not agree.

| Where | What was settled |
|---|---|
| **the text and the fixtures disagree** | (1) the Tests above say *at the top, your turn has the three plans* and *after `approve` of likes*: `plan_miniblog` (lifecycle.rs) plans likes **by you**, so it is approved, and `tasks_planned` adds a review and a question: *your turn* has 4 there (2 on `plan_miniblog` alone). The three plans nobody approved are `tools/tasks-try`'s Miniblog (3 in *your turn*, seen on its screenshot). The tests approve `follows` and `rename` instead. (2) *`Post` … two tasks each*: it has **three** open tasks, `1.1.1` (likes.toml:58 reads it), `2.2` and `3.1`; `rank_posts` has two. (3) *lately has the `made` and `approved` records*: a plan by you has no `approved` record (it is made approved), so the test looks for `proposed` and `planned` first and for `approved` after it approves `follows` |
| the request | `vnoc/tasksOverview { focus? }` (`tasks/overview.rs`; `list.rs` shares `gather` and `time_words`, `serve.rs` the one row of *Your turn*, `turn_row`). Kept under the stamp **and the minute** (the text says the day): how long a row has waited is words that move, and a minute's end includes a day's. The page asks again once a minute while the Overview shows. `focus_gone`, `problems`, `legend`, `plan_hint` are the List's; `shared/tasks.ts` has them once as `TasksFrame`, which the page's head is drawn from, whichever view shows |
| *under the focus* | the focus itself and everything under it, the dropped none; at the top every task of the plan (a release above units too). The focus itself is in *your turn* (a proposed unit in focus still waits for you) and in *late · due soon*, which the text does not say |
| the head | the focus's title, at the top the project's name; `size`: `n units · m leaves` when what is under is units, else `m leaves · n nodes · k files`; `counts`: the bar's words (`1 doing · 1 review`), and the bar is the List's (a test holds them equal). A draft is a leaf in the counts, as the core counts it |
| no cuts (TK33e) | every part has **every row**: `count` is how many there are, as the box's head says, and the rows are all of them. No `more`, no `+ 4 more`, the page does no sum. The text of TK33c asked for no number; the user's by-hand pass asked for none to be cut |
| late · due soon | a task is in it when it **carries the date itself** (`due_of`'s `from` is the task) and is open: a unit due 20 Dec is one row, its leaves are not (they would be every leaf of it). Late first by date, then soon. **Not drawn when there is none** (`screens/02` §5.1); `build/05` says every part says so when empty: the screens' line is followed, and the part has no `empty` |
| the work | a card is the List's row (`ListRow`: mark, title, state, bar, who, size, date). Order: needs you, review, doing, ready, waiting, **proposed**, then done; the text says *in work first, then the proposed* and says nothing of ready, waiting and done, which stand with the work, done last. Drafts are the one line. The card draws the row, with its bar whatever its width (the row rule that drops the bar under 300 px is the rows'), and under it the state's word, its size and its date across its whole width; a right word that only repeats the state (`proposed`, `draft`) is left off for the name's room. `⌖` and a double-click focus a parent |
| next up | ready leaves, by `waited_for_by` descending, then the plan's order; each with `n wait for it` (empty for 0) |
| stuck (TK33e) | a leaf in the state *waiting* with an **unmet need on a task that is proposed, a draft, dropped or deleted** (`will_not_move`, `overview.rs`): what will not move unless someone acts. A leaf that waits for a task that can move is not stuck; a leaf that waits for a node nothing creates and names no `from` (*unresolved*) is waiting and not stuck, it has no task to wait for. A leaf behind a stuck leaf (it waits for one that waits for a proposed task) is **not** listed: the one it waits for can move once someone acts, and the box lists where the act is; the text does not say whether the chain counts. With several such needs, the first in the plan's order. The words are the core's: `needs your yes on Follow users` (a proposed task: the **unit** to approve, not its leaf), `needs a plan for think about paging` (a draft), `needs 1.3 gone, which was dropped` (number and title; a deleted task has neither left: `needs 145t, which was deleted`); `waits` is the task the words name, and the words select it (one selection, one rule for a click on a row: the row selects the leaf); `why` is the reason in the panel's words (`reads Post +1`), the words' tooltip. **How long** has no stored time: it is since the later of the leaf's `made` and its unit's approval; longest first, a leaf with neither last. Miniblog's plans have nothing stuck: every leaf that waits waits for one that can move (no need between units before TK14), and `--big`'s chain of waiting leaves is not stuck either |
| busy nodes | the open leaves' touches, **any role**, a ripple's nodes counted for its leaf (one task is not two), counted once for a task; a touch the ripple marks `skip` is none. **A node is busy from two tasks**; the text asks for *the most*, and every node of a thousand tasks has one. By count, then address; the file is what a click opens (a folder has none) |
| lately | the newest records of the logs under the focus, one verb each: `made` of a unit by a plan *proposed* (of any other task made by a plan: none, it is its unit's), by `add` *added*; `state`: *approved* (of a unit; the record is written on every task under it, the others are none), *planned* (a draft given subtasks), *took*, *finished*, *passed*, *dropped*; `ask` *asked about*, `answer`, `sent back`, `handoff`, `reopen`, `note` *noted on*. `claim`, `finish`, `passed`, `seen`, `touch`, `read` are traces of those and no line. Times are to the second: of two in one, the one written later in its log is newer |
| documents | the focus's `plan.md` first (a line of it as its why; at **any level**, the text says a unit), then the `[[doc]]` of the focus, then of each task above it; at the top, the project's task's own (*the top shows all of them*, `model/07` §4.4, read as its own: it names no other). Each has `from`: *this task*, *the project*, or the title. A click: the plan opens in its tab; a file with `openAt` (**an `.html` opens as the editor opens it, not as a page**: no request opens a document as a page); a page outside the project with the new request `openUrl` (`http` and `https` only) |
| the page | the bar has **Overview**, **List**; `1`, `2`; the view is kept for the workspace (`view`), the first time the Overview, and what was kept before it is read as that. A click selects (and opens the page's panel); a double-click or `⌖` focuses; *your turn* rows keep their *Look*. **Search is the List's**: typing in it on the Overview goes to the List, with the focus. *n drafts, not planned yet* goes to the List grouped by state. At one column below 760 px of the view's own width (a container query, not the window's). The page's `?`, `+`, *Your turn* and crumbs are the frame's |
| the window suite | `tasksPageDrawn` has `view` and `overview`, read back from the page as drawn (`data-overview`, `data-row`, `data-count`, `data-empty`, `data-more`): each part's count, the words of each row, `empty`, `more`, the order of the parts, the columns. New keys: `view:<overview|list>`, `drafts`. The suite makes its own plans (likes by you, follows by an agent): its *your turn* has **1**, and a plan of `rename` run in a terminal makes it 2 without a click; a date three days ahead draws *late · due soon* |
| the boxes (TK33e) | each part is a box: an edge, its head (name, count, a few words of what it is) and its rows, which scroll inside it; **eight rows is 11 rem** (a task row is 22 px), and *the work* 15 rem (a card is three lines); *your turn* does not give way, and the other boxes give way when the column is short (a floor of 4.5 rem, the head and a row). The two columns side by side, each as high as the page, one column below 760 px of the view's width, and then the page scrolls. Every box has its count in its head, *lately*'s too (it had none). The text says *about eight rows* and rows are not alike: a **box is capped in height, not in rows** |
| the name once (TK33e) | the project's name, or the focus's, is drawn by the page's head line (the bar of crumbs, search, *Your turn*), and the Overview's own head draws none: it is the size, the bar and the counts. `screens/02` §5.1 says the page's head and the Overview's title *are one line*; they are two lines here (the head line holds search, `?` and `+`, which do not fit a narrow page beside the bar). The suite reads the title from the page's head line (`data-title`), so a focused Overview's title is the crumb's `1 Add likes` |
| the window suite (TK33e) | `tasksPageDrawn`'s `overview` has, for each part, `box` (the whole box's height, its rows' area, the rows' height, how far it is scrolled, a row's height), and `scroll` (the Overview's own box and its content), `titles` (how many places draw the name). Two commands for the suite: `height:<px>` holds the page to a height, as `width:` does, and `boxscroll:<part>:<px>` scrolls a box by itself. The suite does not size its window, so *the page does not scroll in 1 400 × 900* is tested on the page held to 1 400 × 800; **in a real window of 1 400 × 900 the page is 652 px high** (measured with `tools/tasks-try/shots-boxes.mjs`: 652 px of page, 652 px of content) |
| TK33e: the text and the fixtures disagree | (1) *a leaf of follows that reads `Post`, which a still proposed rename leaf changes, is not stuck*: with `follows` approved that leaf is **ready**, not waiting (it has no need on `Post`: no need between units before TK14); the test says that. (2) *its giver dropped*: the giver is the dropped unit or its leaf, whichever need comes first, and the words name that task. (3) a line of the old test, *next up + stuck + the others = the leaves*, held because stuck was every waiting leaf; it is now *waiting* (the bar's) in place of *stuck*. (4) *lately* is long on `--big`'s Miniblog (8 lines) only because the plans have been made; the window suite makes its own lines (`send-back` of a proposed unit is a line each time; a draft added by hand is none: a plan made it, and *lately* has no line for a task made by a plan that is not a unit) |
| a `?` on each box (TK33f) | the eight texts are `ABOUT` in `tasks/overview.rs` and each part carries `about` (a part is `Part<T>`, `DuePart` or `WorkPart`; also empty, also with no store: a test holds the table to `build/05`'s words and the goldens say so: they have eight lines more each). **The words are the document's with its markup taken off**: `*Look*`, `` `⌖` `` and `` `.html` `` are *Look*, ⌖ and .html (a card shows words, not Markdown). The `?` is a button in the head, at its right end (`data-part=box-help`, *What this box shows*); the three typed hints are gone, and the suite reads each head for anything beside its name, count and `?` (`hints`: none). **The card floats**: it stands under the head, over what is below, and is not clipped by the box: a box with nothing in it (*nothing is stuck*) is one row high, and a card inside it would be cut. One card at a time (`help` in the page's store, closed by a new view or focus), closed by `Esc` or a pointer down outside it. Keys: `help:<part>` (the names the page's boxes carry: `your-turn`, `due`, `work`, `next-up`, `stuck`, `busy`, `lately`, `documents`; it clicks the `?`, so a second press closes) and `esc` (the page hears a real Escape). `OverviewDrawn` has `helpOpen`, `hints`, and for each part `about` (the card as drawn) and `help` |
| not built | *Copy as Text* (after the core, `screens/02` §9); *stuck*'s question and unit nobody has (TK8, TK7); the chips of the family; a busy node's *reveal on the canvas* (piece C: its file opens) |

## Increment 7, written out: tasks on the code (TK9, TK25a, TK25, TK25b; piece C)

A plan is shown on the code it is about, so you meet it while browsing ([`../screens/02`](../screens/02-the-screens-plan.md) §7, §8).
Two prompts: **TK9, TK25a and TK25** (ghosts and marks, and the lens), then **TK25b** (from a node to its tasks), each reviewed. The
choices still open are rows of [`01`](01-order.md) §6, on TK25a and TK25b.

### TK9 Ghosts in find and tree

As [`03`](03-phase-1-files-and-commands.md) TK9 says, files, tests and commit.

### TK25a The core answers the code's marks

| Files | What |
|---|---|
| `tasks/ghosts.rs`, `tasks/serve.rs`, `server/tasks.rs`, `protocol.rs` | **`vnoc/tasksOnCode { under? }`**, ready to draw (P1): **the ghosts** (TK9's entries) placed under their parents in the structure's own tree, after the real children, in the plan's order, each with its kind, name, the words of its state (`planned · 1.1.2`), who has it, its why, and its parent's address (a ghost file or folder with its ghosts under it); **the marks on real nodes**: for each node with open tasks (every role, a read too, a ripple's node; `screens/02` §7), `▣ n` and each task's row (role, number, state, the first line of its why), writes before reads, and on a folder or file the count of ghosts in it (`+2 planned`); a node a leaf removes or changes says so (`−`, `✎`, `⊕` with the number). **`vnoc/taskNodes { id }`**: the nodes a task lights on the canvas (the lens: `screens/02` §7): the nodes it writes, and its ripples' nodes, for a parent everything under it; not what it only reads. Kept under the stamp and the index's revision. A ghost is never counted in a folder's `n files` |
| `shared/tasks.ts`, goldens `task-on-code.json`, `task-nodes.json` | the types, checked against the goldens |

Tests (`lifecycle.rs`, Miniblog's plans): the ghosts of likes are under `blog/models`, `blog/store`, `blog/api`, and `blog/store/likes.py` is a
ghost file with `save_like` and `count_likes` under it; `rank_posts` has `▣ 2` (likes 1.2.2, the rename's ripple) and `Post` its marks;
`blog/store` says `+1 planned` (the file); a dropped leaf's ghost is gone; once `blog/models/like.py` is written in the test, `Like` is a
real node with a mark and no ghost; `taskNodes` of `1.1 Store likes` has its leaves' nodes.

Commit: `tasks TK25a: the core answers the code's marks: ghosts placed, counts on real nodes, a task's nodes`.

### TK25 Ghosts and marks on screen

| Files | What |
|---|---|
| `webview/src/sidebar/*` (the structure tree) | a ghost is a dim italic row in its place, its state at the right; a ghost file or folder with its ghosts under it; `▣ n` on a real node's row; `−` struck through, `✎`, `⊕` with the number; a folder's `+2 planned` beside its count. **Show Planned Nodes** in the structure's `⋯`, on by default: off, the code and nothing else |
| `webview/src/canvas/*`, `webview/src/node-card/*` | a ghost is a dashed card in its place (its second line: state, number, who; its why under it); a ghost file or folder a dashed box; `▣ n` in a real card's foot, opened to one line for each task; **the lens**: a selected task lights its nodes (`vnoc/taskNodes`) and dims the rest; a leaf's node is ringed and brought into view, a parent's nodes are fitted. `↗` on a ghost is dim, *not written yet* |
| `extension/src/test/suite/tasks.test.ts` | the code's marks read as the page draws them |

Tests: the window suite, on `tools/tasks-try`: `blog/store/likes.py` is a ghost row with two ghost rows under it; `rank_posts`'s row has
`▣ 2`; Show Planned Nodes off: no ghost row and no mark; selecting `1.1.2 save_like` rings its ghost card on the canvas and dims the rest;
selecting `1.1 Store likes` fits its three nodes; clicking `▣ 2` opens its two lines.

At the end, `tools/tasks-try`, its line in the report, and screenshots: the structure tree with ghosts unfolded; the canvas at `blog/store`
with the ghost file; the lens on `1.1 Store likes`. The review puts them beside `screens/02` §7.

Commit: `tasks TK25: ghosts and marks in the structure and on the canvas; the lens`.

### TK25b From a node to its tasks

| Files | What |
|---|---|
| `tasks/serve.rs`, `server/tasks.rs` | `vnoc/tasks` and `vnoc/tasksList` take `node?`: only the open tasks that touch it (any role, a read too, a node of a ripple; a file or folder counts everything in it, a class its methods: `screens/02` §8), each with its parents, and each row saying how it touches (`✎ 2.2` · `· reads B.2` · `↳ ripple of 3.1`); the tasks that write first, then those that read, then ripples |
| `webview/src/sidebar/tasks/*` | the filter of TASKS: *All · On the selected node · Your turn*; it says what it filters by and one click clears it (`On blog/feed.py::rank_posts ✕`); it follows the selection while on; a node with none says *nothing planned here* |
| `webview/src/taskspage/*` | `code ▾` on the page: *All · Under the canvas's focus · On the selected node* |
| `extension/src/*`, the node menus | `▣ n` selects the node and sets the filter; **Tasks on This Node** and **New Task Here…** in a node's menu (card, row, editor); New Task Here asks first: *an idea about this node* (a draft under the top task, `about` the node) or *a leaf on it* (TK24a's add, the part asked, the node filled in) |

Tests: the window suite: *On the selected node* at `blog/store` lists `1.0.1`, `1.1.2`, `1.1.3` (writes), then `1.2.1` (it
reads `save_like`), then the rename's ripple through `search_posts`; at `rank_posts`, `1.2.2 ✎` and `↳ ripple of 3.1`; a click on `▣ 2` sets the filter; ✕ clears it; *New Task
Here…* on `blog/feed.py::build_feed`: *an idea* adds a draft about it under the top task, in `build_feed`'s `▣`; *a leaf* asks the part and adds a leaf on it.

At the end, `tools/tasks-try`, its line in the report, and screenshots of the filter on a folder and on a node.

Commit: `tasks TK25b: from a node to its tasks`.

### Increment 7 (first part), as built: what the steps settled

Written from the report of TK9, TK25a and TK25 and the diff (`cbb574f4`, `22abfcd1`, and TK25's commit). A line the by-hand pass may change. No row is a rule of the model; the first block is where the text and the fixtures or the other docs did not agree, or were silent.

| Where | What was settled |
|---|---|
| **the text and the fixtures disagree** | (1) TK9's test says `vnoc find "count a post's likes"` finds `count_likes` by its why: the fixture's why (`likes.toml`, `count`) is *how many likes a post has, zero when it has none*; the test asks `how many likes a post has`. (2) TK25a's test says `blog/store` says `+1 planned` and `screens/02` §7 says *the count of ghosts in it*: read as the ghosts that stand **directly under code**, counted in every real node above them: `blog/store` +1 (its file), `blog` +3, `tests` +1; the two functions under the ghost file are the file's own. (3) `screens/02` §7 says a ripple's nodes have *no mark of their own until the leaf is selected* and that `▣ n` counts *a ripple that has the node*: both held: the ripple counts in `▣ n` and its line says `↳ 3.1`, and `✎ ⊕ −` on the node come from a leaf's own writes only. (4) `build/03` TK9 asks `similar.rs` to go through search: it did not (below) |
| TK9: the **[check]** | answered in `build/03` TK9: no mark in the entry types, none needed; the ghosts are a corpus of their own and come after the code's rows (`nodes_total` and `docs_total` are the two added) |
| TK9: `similar.rs` | **not moved to search.** Search ranks by tiers (a name that starts with, holds, …), and TK5's rule is the **exact** name; going through search would make *the same name* a fuzzy thing and change which plans are accepted. Its two lookups (`Code::nodes_named`, the ghost tree) stay; its comment says so |
| TK9: the why and the plan | the leaf's **why** is the ghost's doc (a `DocEntry` with no title and no file). The leaf's `plan.md` is **not** a second doc (`model/02` §4, last row): *ranked under the three above* cannot be said to the crate without changing it. A doc row of a ghost is printed `planned · 1.1.3  on <address>` with no file line; its JSON row has no `path` |
| TK9: `find` | ghosts after the code in `nodes` and in `docs`, each group with its own limit; `--no-planned`; `--format id` and `path` leave them out (nothing to paste into `show`). JSON: a ghost's row has `planned: true`, `task` (the leaf's id), `number`, `words`, `who`, `why`; the code's rows have none of these keys, so `find.json` did not move |
| TK9: `tree` | `--planned` grafts the ghosts into the tree after the real children, `--planned-only` shows only them under their real folders (the folders are context rows); a ghost may be the start (`tree blog/store/likes.py --planned`). A ghost row is `┄ name  planned · 1.1.3`, with `· claude-A` when the leaf is held; **a ghost is never in a row's counts** (`ghosts` in `TreeOptions`). `--kind` and `--where` apply to the ghosts too |
| ghost entries | `ghosts::entries`: a ghost's words are `planned · 1.1.3`, or for an implied one `created by 1.1.1` (`created by the first of 1.1.2, 1.1.3` when several write into it and nothing creates it: the core adds the leaf at `plan`, so it is seen in unit tests only). *Who has it* is the **creating leaf's own claim**: a unit held by an agent says nothing on its ghosts until TK7 puts a claim on leaves. Order: a tree order, siblings by the first leaf that creates or writes into them |
| TK25a: what `▣ n` counts | one function for the marks and the Overview's busy nodes (`leaf_touches`, `is_open`): the open leaves' own touches and their ripples', a ripple's `skip` none, **each task once** on a node, in the best way it has it (writes, then reads, then *about*, then ripple). A draft's *about* touch counts. A node of the code only: a ghost has its own words, never a mark. The rows' `why` is the touch's first line |
| TK25a: `vnoc/taskNodes` | a leaf: its own writes then its ripples' nodes (a ripple's touches of any role), mode `ring` with the node to ring; a parent: everything under it, mode `fit`; what a task only reads or is *about* is not lit; a dropped leaf lights none. A node the plan and the code both lack is none |
| TK25a: placing | `vnoc/tasksOnCode` has every ghost in tree order with its `parent` (`/` is the opened folder, also when a folder of the repository was opened). `under` is a tree id: the node and what is in it; the pages ask for the whole. Found in TK25 and added to the commit's golden: `path` (from the opened folder) and `qualname`, which the page needs to make the node |
| TK25: the host lays the ghosts in | the ghosts are put into **the structure the host holds** (`Core.compose`, `Tasks.compose`, `shared/ghosts.ts`), after the code's rows: the session's tree, the sidebar's and the canvas's are one tree, so a ghost can be selected, opened, focused and revealed as a node is, and the pages draw it from its row. A ghost node has `planned: true` (`TreeNode`, never sent by the core): it owns no calls, so no call tree is asked of the core for it. The host asks the core again when the store or the code moves and makes the structure again **only when a ghost stands elsewhere** (`indexChanged` to the pages); what was open inside a ghost is forgotten when it goes, as for any node |
| TK25: Show Planned Nodes | the structure's `⋯`, checked while on (`toggled` on the context key `vnoc.plannedShown`), kept for the workspace, on until switched off. Off: the host lays no ghost in and answers `tasksOnCode` with none, so a page draws none and no mark; **the lens stays for the code's nodes** (a ghost it lights is not lit while hidden) |
| TK25: the rows | a ghost row is italic and dim, its words at the right (`planned · 1.1.2`; the name is cut first in a narrow sidebar), no buttons, no menu; `▣ 2` and `✎ 1.2.2` after the name, a struck-through name for a node a leaf removes, `+1 planned` after a folder's or file's name; the tooltip says the tasks, a ghost's says the leaf, the why and *not written yet*. A click on a ghost selects it **and the leaf that makes it** as the selected task; a double click opens or closes it |
| TK25: the cards | a ghost's card is dashed, a file or a folder's also faint (*a dashed box*); its second line is the words, its why stands in the foot; `↗` is dim, *Go to Code: not written yet*. `▣ n` is a chip in the foot of a card of the code; opened it **makes the card taller** by one line each (`taskRows` in the layout, as the site list does; not a popover, the card is clipped), each line `✎ 1.2.2 · waiting — why`, a read `· 1.1.1 · …`, a ripple `↳ 3.1 · …`, and a click on a line selects its task. A card a leaf removes is dim with its name struck through |
| TK25: the lens | the selected task's nodes are outlined, the one to look at ringed, every other card dim (`lens-dim`, 0.3); a task that lights nothing dims nothing. A leaf: the session's reveal on its node (which opens what is above it and selects it); a parent: what is above its nodes is opened and the camera fits them |
| the window suite | a **fifth window**, `taskscode` (`suite/taskscode.test.ts`), not more tests of `tasks.test.ts`: that suite's own tests drop `count_likes` and the rename on the way, and these need Miniblog's three plans whole. Notes added: `onCodeDrawn` (surface `sidebar`: the ghost rows with their depth and words, the nodes that show a mark; surface `canvas`: the same for the cards, the lines of an opened mark, the lens as it dimmed and ringed). The session ignores an intent before the host has a tree, and the host reads it when a page asks: the suite waits for the page's rows before it opens a node |
| not built | `▣ n` as a click in the **structure** row (TK25b); *small marks joined to the leaf's node, or one chip `+9 · 6 ✓`* for a ripple's nodes before the leaf is selected (`screens/02` §7); edges for reads; *only its nodes*; `on <branch>` and `experiment` states (TK13, TK15); the leaf's `plan.md` as a ghost's doc; a ghost's *focus* is the session's (not tried by hand) |

### Increment 7 (second part), as built: what TK25b settled

Written from the report of TK25b and the diff (the commit `tasks TK25b: from a node to its tasks`). A line the by-hand pass may change. No row is a rule of the model; the first block is where the text disagreed with itself or was silent.

| Where | What was settled |
|---|---|
| **the text disagrees or is silent** | (1) `screens/02` §7 says `▣ 2` on a card *opens* to a line for each task; §8 and TK25b say a click on it *sets the filter*; TK25's test says it opens its two lines, TK25b's that it sets the filter. **Both, on a card**: the click opens the lines and selects the node and sets the filter; on a **structure row** the chip is a button that selects and sets the filter. (2) TK25b's test lists `1.0.1`, `1.1.2`, `1.1.3`, `1.2.1`, the ripple at `blog/store`: `1.2.2` is there too, as a read (it reads `count_likes`, a ghost in `blog/store`), by the rule *any role, a read too*. (3) `screens/02` §8 says a file counts everything in it and a class its methods, and says nothing of a touch on a node **above** the selected one (a task that changes the whole file `feed.py`, with `rank_posts` selected): **not listed**, as `▣ n` does not count it; `model/03` §3's weak mark is the other way (a touch counts above its own node), which is what makes a folder count what is in it. (4) A **ghost is a node** of the filter: `blog/store` lists `1.2.1`, which reads `save_like`, a function nobody wrote yet; `▣ n` is for nodes of the code only (TK25a), so the filter's count and `▣`'s agree for a node of the code and differ for a folder with ghosts in it. (5) `screens/02` §8's `· reads B.2` and `↳ ripple of C.1` are read as **task numbers**, not nodes: `· reads 1.2.1`, `↳ ripple of 3.1`; for an idea the doc has no form: `· about 1.4`. (6) An idea (`New Task Here…`) is a draft under the top task, and the whole tree has **no row** for a draft that is in no unit (TASKS shows units; piece D is the Backlog): so the answer *about a node* is the one place that row is, as a top row, and `▣` counts it. (7) `code ▾` is on the page's head, but only the List follows it; the Overview has no node ask. Choosing a code while the Overview shows goes to the List, as typing in the search does. (8) *Under the canvas's focus* is the same ask with the focus node: the words say `On blog`, not *under*. (9) *Nothing selected* while the filter is on: the section says *Select a node to see its tasks*, the page *no node selected*; a selected call, a tour context and the root are none. (10) `▣ n` and the filter count a task once in its **best** way; a leaf with its own touch and a ripple touch on one node is the leaf's row only |
| the core | `vnoc/tasks` and `vnoc/tasksList` take `node` (a tree id; `/` and empty are no filter, a text that is no address is refused); the answer has `on: { node, words: "On blog/store", count, none: "nothing planned here" }` and each touching row `touch: { how, mark, words, node }`; neither key is in an answer with no node, so no golden moved (two are new: `task-tree-on-node.json`, `task-list-on-node.json`). `tasks/onnode.rs` is the one place that says which tasks touch a node (`touching`) and the way each is shown first (`ranked`); `ghosts::leaf_touch_sources` is `leaf_touches` that also says which ripple. **Order**: at every level, siblings sort by the best way anything under them touches the node (writes · reads · ideas · ripples), then the plan's order, with the parents above; in the List with no column asked for, the same; a column asked for is the user's. A ripple that is a leaf's best way is **its own row under its leaf**, whose number is `3.1↳`. A done or a dropped task is none |
| the idea | `vnoc/tasksDo` `add` takes `about` (a node) and, with an empty `id`, puts the draft under the task above the units (the plan's one that is in no unit); a plan with none refuses with a reason. `AddSpec.about` is the plan file's own `about`; `vnoc task add` has no flag for it (not asked) |
| the host and the pages | the filter is *All · On node · Your turn* (the tab's words are `On node` with the title *On the selected node*: the longer one did not fit a 240 px sidebar); it follows `selectedNode(session)` (`task/codeNode.ts`: the active context's selection, no call, no tour, no root), says what it filters by with a ✕, and has all its parents unfolded. A touching row has its words on a **second line** (a right side goes under 240 px). The page keeps `code` for the workspace and asks again when the selection or the focus moves; its rows draw the words after the name. **Tasks on This Node** and **New Task Here…** are in a node's menu on a card, a row and the editor (`7_tasks`); *New Task Here…* asks *an idea about this node* or *a leaf on it*: a leaf asks the part (only a part that takes a child), what it does to the node, and for `creates` the node, starting from this one |
| TK25c: a structure row's buttons keep their room | `sidebar/Row.tsx`: the buttons (`ActionStrip`: `⌖ ↗ +`, 22 px each) are **a column in the row's flow**, `invisible` until the row is hovered or selected, after everything on the right (`▣ n`, `✎ 1.2.2`, `+2 planned`, the tours chip, the cursor): `room.ts` says how many a row can show (`cardButtons`: **a folder two, a file or a definition three, the opened folder none**) and the column is exactly that wide. Under 240 px of the row's own width (`@max-[240px]/row`, the row is a container) the column is not kept and the buttons float over its end, as TASKS's do. **A ghost row has no buttons** (TK25's row above: *no buttons, no menu*), so nothing ever covered its `planned · 1.1.3`: the text's reason for TK25c (*a ghost's words under the pointer cannot be read*) holds for `▣ 2` and for a node's name and not for a ghost, and the test says so (a ghost keeps no column, its words do not move). **What is seen at the default width:** the sidebar opens at about 238 px, under 240, so a hovered `rank_posts` still has its `▣ 2 ✎ 1.2.2` under the buttons until the sidebar is wider (`tk25c-3-narrow-…png` and `tk25c-2-structure-rank_posts-hovered.png`, the second at about 370 px: the buttons stand beside the marks) |
| TK25c: the test | **not in the main window's suite**: its folder has no plan, so no ghost and no `▣`; it is in the `taskscode` window (Miniblog), where those rows are. The main window's `session` and `sidebar` suites run unchanged and pass. The suite cannot move a pointer or the sidebar's edge: `tasksClick("structure:width:<px>")` holds the list at a width and `("structure:hover:<id>")` a row as hovered (`""` lets go), and while either is held the page posts `structureShown` (each drawn row's name as it shows and where each part stands across it, with the column kept for the buttons and whether they show). Tested at 460 px: `rank_posts`'s `▣ 2` and the column (66 px) do not meet, the same boxes hovered and not; a ghost has no column; at 210 px the buttons float to the row's end. **At 210 px a name keeps its 12 characters only where nothing follows it**: the fixture's names are 11 characters or fewer, so every row with nothing after its name keeps all of it; a ghost's words are laid out before its name and leave it 1 character (`count_likes` is `c`), as TK25 settled (*the name is cut first*), and TK25c does not change that. `skeleton`, run with the other two, fails in this checkout for want of a Bend driver (`drivers/bend/target` does not exist: its structure has the folder `bend`), not for this step |
| not built | the page's Overview following `code ▾`; a way to give `about` to `vnoc task add`; *Task History* (piece G); touches on a node above the selected one |

## Increment 8, written out: planning (TK34a, TK34b, TK34; piece D)

Two views of the page for planning, judged before any agent runs: **the Order**, what comes after what
([`../screens/02`](../screens/02-the-screens-plan.md) §5.4), and **the Backlog**, ideas in the order you want them (§5.5). Three steps,
one prompt. The choices still open are rows of [`01`](01-order.md) §6, on TK34b.

### TK34a The core answers the Order

| Files | What |
|---|---|
| `tasks/order.rs` (new), `server/tasks.rs`, `protocol.rs` | `vnoc/tasksOrder { focus? }`, ready to draw: **a lane** for each task one level under the focus, its leaves in the order they can be done; **a column** for each leaf: 0 *now* (ready or in work), then one more for each need it waits on, the longest way (a leaf's column is one more than the highest of what it needs); **the arrows**: each need, from the giver to the waiting leaf, with its reason in a few words (*reads `save_like`, which 1.1.2 creates*), and whether it was given by hand (`need`) or computed; **the longest chain** under the focus, its leaves, and its length in the head (*the longest chain: 4 leaves*); on each leaf, how many wait for it (as *next up* counts); a lane's commit points and its due date (D53). Kept as the List is |
| `shared/tasks.ts`, golden `task-order.json` | the types, checked against the golden |

Tests (`lifecycle.rs`, Miniblog's plans, as `vnoc task show` gives their needs): likes' lane has `1.0.1` and `1.1.1` in column 0, `1.1.2`
in 1, `1.1.3` and `1.2.1` in 2, `1.2.2` in 3; the arrow `1.1.2 → 1.2.1` says *reads `save_like`*; the longest chain under likes is 4 leaves
and ends at `1.2.2`; follows' and the rename's leaves wait on nothing and are all in column 0; a need given by `vnoc task need` is marked
so. **A plan of 1 000 tasks**: one answer in under 200 ms **[measure]**. **Measured** (TK34a, macOS arm64, a release build, the machine busy: load average 7): a plan of 1 122 tasks, the first answer 179, 353 and 179 ms in three runs, the same ask again 40 to 46 ms (the answer is kept; the time is cloning its arrows: about 11 000 for this plan). The 353 was the one run the machine was most loaded in: **the Order costs about what the List does** (169 to 180 ms in the same runs), and 200 ms is held on a quiet machine and not on a busy one, as for the Overview. The Backlog (TK34b) in the same runs: 120 to 124 ms.

Commit: `tasks TK34a: the core answers the Order: lanes, columns, needs, the longest chain`.

### TK34b The core answers the Backlog

| Files | What |
|---|---|
| `tasks/backlog.rs` (new), `server/tasks.rs`, `protocol.rs` | `vnoc/tasksBacklog { focus? }`, ready to draw, one ranked list for each top task (`screens/02` §5.5): **above the line** the units in work and every plan that waits for your yes, a planned idea too (the line is *planned or not*); **below the line** the ideas (draft units directly under a top task), in their order among their siblings, each with its kind, *not planned* or its size, the nodes it is about (`~`), and **Plan it ▶**'s line (*Plan task <id> as tasks: run `vnoc guide task`, then `vnoc task show <id>`*); **dropped**, with its why. The words and the line to copy are the core's |
| `shared/tasks.ts`, golden `task-backlog.json` | the types, checked against the golden |

Tests (`lifecycle.rs`): on Miniblog with three ideas added under the top task by `add` (*Comments can be edited*, *Tags on a post* about
`blog/models/tag.py`, *Move the store to SQLite* about `blog/store`): they are below the line in that order, each *not planned*; `move`
of the third before the first ranks it first; the three proposed plans are above the line; an idea split by a plan written under it is above the line, proposed, and no longer among the ideas; an idea dropped is under
*dropped* with its why; a draft part inside a unit is never an idea.

Commit: `tasks TK34b: the core answers the Backlog: the line, ideas ranked, Plan it`.

### TK34 The Order and the Backlog on the page

| Files | What |
|---|---|
| `webview/src/taskspage/order/*` | the Order (`screens/02` §5.4): lanes and columns, *now · then · after that* and on; arrows short inside a lane and drawn in full between lanes; the longest chain drawn stronger, its length in the head; *n wait for it* on a leaf; a need by hand dashed; a commit point a mark on its lane; a due date at its lane's end; a click on a leaf selects it, on an arrow selects both ends and says its reason |
| `webview/src/taskspage/backlog/*` | the Backlog (§5.5): the sections, the line, the ideas ranked by drag (`move`, by you), **Plan it ▶** copying its line, **+ Add an idea…** (`add`, a draft under the top task), the drafts' line of the Overview now going here |
| `webview/src/taskspage/TasksPage.tsx` | the views bar: Overview · List · Order · Backlog; `1` – `4` |
| `extension/src/test/suite/taskspage.test.ts` | the two views read as the page draws them |

Tests: the window suite, on `tools/tasks-try`: the Order at likes has four columns and the longest chain *4 leaves*; a click on the arrow
into `1.2.1` names `save_like`; the Backlog with three ideas: dragging the third to the top ranks it first, and the List grouped by the
plan shows the same order; *Plan it ▶* puts its line on the clipboard; *+ Add an idea…* adds a draft below the line.

At the end, `tools/tasks-try --big`, its line in the report, and screenshots: the Order at the top and focused on likes, the Backlog with
three ideas, one dragged. The review puts them beside `screens/02` §5.4, §5.5.

Commit: `tasks TK34: the Order and the Backlog`.

### TK34c The Order: cards over arrows, a chain in front

The user's by-hand note on increment 8 ([`01`](01-order.md) §6, TK34c). The first commit of the next prompt.

| Files | What |
|---|---|
| `tasks/order.rs`, `server/tasks.rs` | the Order's answer, asked with a selected leaf or arrow, gives **its chain**: every leaf it waits for, and what those wait for; every leaf that waits for it, and so on; and the arrows between them. For an arrow: the chain before its start and after its end. Computed here, as the longest chain is |
| `webview/src/taskspage/order/*` | the arrows' layer is drawn **under** the cards, and a card is opaque; with a selection, the chain's cards and arrows are drawn strong and above the rest, and the rest dim; a click on empty space, or on the selected leaf again, clears it |

Tests: the core: likes' chain of `1.1.2 save_like` is `1.0.1`, `1.1.1` before it and `1.1.3`, `1.2.1`, `1.2.2` after it (as the needs of
`vnoc task show` give them), and no leaf of follows or the rename; the chain of the arrow into `1.2.1` is the same less what comes only
through `1.1.3`. The window suite: a click on `1.1.2` rings its chain and dims follows' leaves; a click on empty space clears it; a card's
box is above every arrow (the page reports the layers' order). Screenshots: the Order of `tools/tasks-try --big` with one leaf of a
busy part selected, beside the user's screenshot of 2026-12-16.

Commit: `tasks TK34c: the Order: cards over arrows; a selected leaf's chain in front`.

### TK38c A hovered row's buttons keep their room

The user's by-hand note on the TASKS tree ([`01`](01-order.md) §6, TK38c). A commit of the next prompt, after TK34c.

| Files | What |
|---|---|
| `webview/src/task/look/TaskRow.tsx` | a row given `actions` (`⌖`, `+`, `⋯`: the ones the core's `allows` gives it) keeps **a column at its end for exactly the buttons it can show**, in the row's flow and empty until hover or focus; the buttons stand in it. The right side (bar, `done/all`, chips, word) is laid out before that column, so hovering covers none of it and moves nothing. A row with one button reserves one (a leaf: `⋯`), a unit with all three reserves three. Under 240 px (`@max-[240px]/row`) the column is not kept and the buttons float over the row's end, as TK38a settled |

Tests: the window suite, TASKS held wider than 300 px (the suite's `width:` press): a hovered unit's `proposed`, its `done/all` and its bar are all drawn, and the buttons' box does not meet any of them; the same row not hovered has the same boxes (nothing moved); a leaf shows `⋯` only; at 210 px the buttons float and the row's name keeps its 12 characters (TK38a's test stays). Screenshot: TASKS at about 460 px with `2 Follow users` hovered, beside the user's picture of 2026-12-16.

Commit: `tasks TK38c: a hovered row's buttons keep their room`.

### TK33f A `?` on each box of the Overview

The user's by-hand note on the Overview ([`01`](01-order.md) §6, TK33f). A commit of the next prompt, after TK38c.

| Files | What |
|---|---|
| `tasks/overview.rs`, the goldens `task-overview*.json` | every part carries **`about`**: the words below, whole, written once in the core (a table `ABOUT`, one line for each part). An empty part keeps them: the `?` explains a box with nothing in it too |
| `shared/tasks.ts` | `about: string` on each of the eight parts' types, checked against the goldens |
| `webview/src/taskspage/overview/Part.tsx`, `OverviewView.tsx` | a `?` button in each box's head (`data-part=box-help`, labelled *What this box shows*): a click opens a card over the box with `about`; one card at a time; `Esc` or a click outside closes it. **The three typed hints are taken out** (`hint=` of *Next up*, *Stuck*, *Busy nodes*): no word of a box is the page's |
| `webview/src/taskspage/overview/drawn.ts` | each part's `about` and whether its card is open, read back from the page |

The words (`about`; *what you are looking at* is the focus, or the project at the top):

| Part | Words |
|---|---|
| Your turn | Everything that waits for a person: plans to approve, questions to answer, leaves to review. The one that has waited longest is first. *Look* selects it; the other buttons act on it. |
| Late · due soon | Tasks that are late, then those due within 7 days, each with its date. Not drawn when there are none. A click selects the task. |
| The work | One card for each task directly under what you are looking at: those in work first, then the proposed. A click selects it; `⌖` or a double-click goes in. Drafts are one line below. |
| Next up | The leaves that can start now. The one most other leaves wait for is first, then the plan's order. |
| Stuck | The leaves that will not move unless someone acts: they wait for a plan nobody approved, for a draft that needs a plan, or for a task that was dropped or deleted. The one that has waited longest is first. A click goes to the task that would move it. |
| Busy nodes | The nodes with the most open tasks on them, whatever the tasks do to them. Where two tasks meet is where a plan goes wrong. A click opens the node's file. |
| Lately | The newest lines of the logs of everything under what you are looking at, from everyone, newest first. |
| Documents | The documents of the task you are looking at and of the tasks above it, each with what it is. A click opens it; an `.html` opens as a page. |

Tests: the core: each of the eight parts has the words above, at the top and focused (a table in `overview.rs`'s tests), and the goldens say so. The window suite, on `tools/tasks-try`: a press `help:<part>` opens that box's card with the core's `about` and no other card; `help:<other part>` closes the first; `Esc` closes; the page's `?` (the legend) is unchanged; no head draws a hint of its own. Screenshots: the Overview at the top with the *Stuck* card open (Miniblog: *nothing is stuck* under it), and focused on likes with *Next up* open.

Commit: `tasks TK33f: a ? on each box of the Overview`.

### TK25c A hovered Structure row's buttons keep their room

The user's look at the structure tree ([`01`](01-order.md) §6, TK25c): TK38c's rule, on the structure's rows.

| Files | What |
|---|---|
| `webview/src/sidebar/Row.tsx` (the row's hover buttons: `⌖`, `↗`, `+`, each only where the row has it) | the row keeps **a column at its end for exactly the buttons it can show**, in its flow, empty until hover or the selection; the right side (a ghost's words, `▣ n`, `✎ 1.2.2`, `+2 planned`, a count) stands before it and does not move. Under 240 px the column is not kept and the buttons float, as TASKS's do (TK38a, TK38c) |

Tests: the main window's suite (the structure's): the sidebar held wider than 300 px, a hovered ghost row's words and a hovered `rank_posts`'s `▣ 2` are drawn, and the buttons' box meets neither; the same row not hovered has the same boxes; at 210 px the buttons float and a name keeps its 12 characters. Screenshot: the structure tree with `blog/store` unfolded, `count_likes` (a ghost) hovered.

Commit: `structure TK25c: a hovered row's buttons keep their room`.

### TK35a The core answers the Board

The Board **read only** ([`01`](01-order.md) §6, TK35a): [`../screens/02`](../screens/02-the-screens-plan.md) §5.3, every column and card, no drag.

| Files | What |
|---|---|
| `tasks/board.rs` (new), `protocol.rs`, `server/tasks.rs` | `vnoc/tasksBoard { focus?, show? }`, ready to draw: **the columns** *Todo · Doing · Needs you · Review · Done*, each with its count; **a card for each task one level under the focus** (`show: cards`), or **for each leaf under the focus, in rows by the focus's children** (`show: leaves`); a card is the List's row (mark, number, title, bar, who has it, size, date) in the column of its state, a parent's the state it rolls up to (the outline's roll-up); in *Todo* the ready cards first and the waiting ones after them, each waiting one with what it waits for (the row's right word); **the proposed line**: each proposed unit under the focus as one line, with the core's *Approve* button (the one *Your turn* has); a draft and a dropped task are on no column; **`meets`** on each leaf card: the other cards under the focus that write a node it writes, a leaf's writes and its ripples' nodes (a card that is a parent: through its leaves), so that a hover lights them. *Needs you* and *Review* say they are yours (`yours: true`). The words of the columns and of an empty one are the core's. Kept as the Order is, under the stamp and the day |
| `shared/tasks.ts`, a golden `task-board.json` | the types |
| `tools/tasks-try/run.mjs` | **`--worked`**: after the plans, the likes unit approved and a few states written by hand, as the tests' `the_work_by_hand` writes them (a leaf in review with its finish, one doing with a claim, one with a question, one done), so the Board has something in every column before the verbs exist. Said in its line: *a few states written by hand* |

Tests (`lifecycle.rs`, Miniblog's plans and `the_work_by_hand`): at the top, *Add likes* is one card in the column its leaves roll up to, *Follow users* and the rename are the proposed line with *Approve*; focused on likes, `show: leaves`: each leaf is in the column of the state the List says for it (the leaf in review in *Review*), the ready leaves on top of *Todo* and the waiting ones after them with `needs …`; at the top with `leaves`, after `approve` of the rename, `meets` of `1.2.2 rank_posts` has `3.1` (its ripple changes `rank_posts`: a card's nodes are its leaf's writes and its ripples' nodes), and before it the rename is the proposed line and meets nothing; a draft is on no column. **A plan of 1 000 tasks**: one answer in under 200 ms **[measure]**. **Measured** (TK35a, macOS arm64, a release build, load average 7: the machine busy, as for the Order): a plan of 1 122 tasks, the first answer **152, 157 and 188 ms** with `cards` (10 cards, 7 960 bytes) and **149, 150 and 179 ms** with `leaves` (1 001 cards, 640 997 bytes) in three runs; the same ask again 0.4 – 0.6 ms with `cards` and 21 – 26 ms with `leaves` (the answer is kept; the time is cloning its 641 KB). **The Board costs about what the List and the Order do** (169 to 180 ms for the List in the same plan), and 200 ms is held on a machine that is not busy.

Commit: `tasks TK35a: the core answers the Board`.

### TK35 The Board, read only

| Files | What |
|---|---|
| `webview/src/taskspage/board/*` | the Board (`screens/02` §5.3): five columns side by side, each with its head and count; *Needs you* and *Review* tinted (the theme's warning colour, faint); the cards are the task cards (`task/look/TaskCard.tsx`); a waiting card dim with what it waits for; the proposed lines under the columns, each with its *Approve* (the host's button, as *Your turn*'s); a click selects, a double-click or `⌖` on a parent focuses; **hovering a leaf's card lights its `meets`**; `cards · leaves` in the view's head, kept for the workspace. **No drag**: a card does not move |
| `webview/src/taskspage/TasksPage.tsx` | the views bar: Overview · List · Board · Order · Backlog (`screens/02` §5's order); `1` – `5` |
| `extension/src/test/suite/taskspage.test.ts` | the Board read as the page draws it |

Tests: the window suite, on its own plans with a few states written by hand: the Board at the top has the unit's card in its rolled-up column and the proposed line with *Approve*; *Approve* on it moves the unit from the line to a column without a click more; focused on likes with `leaves`, each leaf in its column; hovering a leaf lights the cards that meet it; the view and `show` are kept after closing and opening the page. Screenshots on `tools/tasks-try --big --worked`: the Board at the top, focused on likes with `leaves`, a card hovered, beside `screens/02` §5.3's picture.

Commit: `tasks TK35: the Board, read only`.

### TK34d The Order folds; fewer arrows

The user's by-hand note on the Order ([`01`](01-order.md) §6, TK34d). Its look is [`../screens/mockups/order-folding.html`](../screens/mockups/order-folding.html).

| Files | What |
|---|---|
| `tasks/order.rs`, `protocol.rs`, `server/tasks.rs` | `vnoc/tasksOrder` takes **`open`**: the lanes the page has open (task ids). Without it the core opens the lanes of **6 leaves or fewer**, at every level, and folds the rest, and says which it opened (`open` in the answer), so the page keeps that. A **folded lane** has no leaves in the answer: it has `band` (for each column where it has leaves, how many) and `summary`, the core's words: `55 leaves`, ` · 1 ready now` when one is, ` · waits on 4 Search the blog (5)` for what it waits on outside itself, named at its own level (as `compute::waits_on` names it), with `+n` for more. An **open lane whose task has parts** has those parts as lanes under it (`depth` 1, and so on), each folded or open by the same rule; a lane of leaves only is as today. **The arrows:** between two leaves of open lanes, as today, **but only when no other way through the needs gives the same order** (the transitive reduction of what is drawn; the needs themselves, the columns, the longest chain, `waited_for` and a selected chain are computed as before, over every need); **where either end is in a folded lane, one arrow for that pair** (`from` and `to` a leaf or a lane, `count` the needs it stands for, `by_hand` when any is, its words the first need's with `+n`). The head's counts are of everything, folded or not |
| `shared/tasks.ts`, goldens | the types; `task-order.json` moves (likes' arrows `1.0.1 → 1.1.3` and `1.1.1 → 1.1.3` are implied and go: five arrows, not seven); read before it is blessed |
| `webview/src/taskspage/order/*`, the page's kept state | a lane's row has ▸ ▾; a folded lane draws its band over its columns, one cell for each column with its count, and its summary under its name; an arrow to or from a band meets the band; the page asks again with `open` when a lane opens or folds, and keeps `open` for the workspace with the focus. **A selected chain** (TK34c): a band lights when a leaf of its lane is on the chain. `open all · fold all` in the Order's head |

Tests: the core, on Miniblog with `--big`'s plan: at the top with no `open`, lanes 1 – 3 are open and 4 – 7 folded; 4's band is `1` in *now*, `5` in each column from *then* to *after that +9*; 5's starts in *then*; the arrows `4 → 5`, `4 → 6`, `4 → 7` say `5 needs`; with `open: [4]` its parts are lanes, `4.0` open (6 leaves) and `4.1` – `4.5` folded (10 each), and the arrows into 5 – 7 start at `4.0.1`; with `4.1` open, `4.1.3` has one arrow in, from `4.1.2`, while its WAITS FOR in the panel still names both; Miniblog's likes has five arrows, and its columns and its longest chain (4 leaves) are as before. **A plan of 1 000 tasks**: the first answer at the top, with what is folded not sent, is smaller and faster than TK34a's **[measure]** (the size of the answer and its time, both). **Measured** (TK34d, macOS arm64, a release build, load average 4, the plan of 1 122 tasks of TK34a's test: 10 units of 10 parts, so every unit is folded): the first answer **12 022 bytes in 93.1, 93.6 and 94.5 ms** (three runs), the same ask again 0.6 ms; TK34a's answer for the same plan, run on its code before this step in the same way: **1 683 291 bytes in 160 ms**, again 37 ms. 140 times smaller, 1.7 times faster; the time that is left is the needs and the columns, which are made over every need as before (an answer of 231 leaves, `--big`'s top: 8 arrows, 10 cards). The window suite: the top of the suite's plan of 200 tasks draws the folded units as bands, no card of theirs; opening one draws its parts; the open lanes are kept after closing and opening the page. Screenshots beside the mockup's three frames.

Commit: `tasks TK34d: the Order folds; an arrow only where no other way gives the order`.

### TK38d WAITS FOR and WAITED FOR BY, grouped by where they are

The user's by-hand note on the panel ([`01`](01-order.md) §6, TK38d).

| Files | What |
|---|---|
| `tasks/sections.rs`, `tasks/serve.rs` | the panel's `waits_for` and `waited_for_by` are **groups**, made by the core: for the selected task `T` and each related task `R` (the ones listed now: unmet needs, as today), the group is the task on `R`'s path one level below the deepest task that is above both (with no task above both, `R`'s top). When that task is `R` itself (a sibling of `T`, or of one of its parents at that level), `R` is a row of its own. A group of one is its task's row, as today. A group has the task's row (mark, number, title, bar), its count and the core's words (`10 wait for this` · `waits for 3 of it`), and **its children made the same way, one level down**, to the rows. Order: rows first, then groups, each in the plan's order. The flat list stays in the answer too (`flat`), for the switch |
| `shared/tasks.ts`, the panel goldens | the types; the goldens of a leaf of Miniblog do not move in their rows (every group there is of one task) |
| `webview/src/task/panel/Relations.tsx`, the page's kept state | a group is a task row with a chevron and its count, **folded at first**; opening it draws its children; nothing under a folded group is drawn. *tree · flat* in the block's head, kept for the workspace (one choice for both blocks), *tree* first. A click on a group's row selects that task, as a row does |

Tests: the core, on Miniblog with `tools/tasks-try --big`'s plan beside it (the test plans it as `run.mjs`'s `bigPlan` does): `4.0.1 + gen`'s WAITED FOR BY is the rows `4.0.2` … `4.0.6` and the groups `4.1` … `4.5` (10 each), `5`, `6`, `7` (5 each), 13 in all, whose counts add up to the flat list's 70; `5` opens to one group, `5.0`, which opens to `5.0.1` … `5.0.5` (only what waits is in a group); Miniblog's `1.1.2 save_like` has the same rows as before (`1.1.3`, `1.2.1`). The window suite, on its own plan of 200 tasks: the panel of the leaf that makes the new folder draws its siblings and one group for each other part and unit, not every leaf; opening a unit's group draws its children; *flat* draws them all and is kept after closing and opening the page.

Commit: `tasks TK38d: the panel's waits, grouped by where they are`.

### TK38e The pages take no padding from the editor

Found in Cursor ([`01`](01-order.md) §6, TK38e).

| Files | What |
|---|---|
| `webview/src/style.css` | one rule outside any `@layer`, more specific than `body` (`html body`): `padding: 0`, and whatever else of the editor's webview defaults differs between VS Code and Cursor on the pages (compared side by side: the sidebar, the canvas, the Tasks page; link colour, `code`, scrollbars), reset in it |
| `webview/src/style.test.ts` (or the nearest test of the build) | the rule is in `style.css`, outside every `@layer`, and sets `padding: 0` on the body |

Tests: the unit test above; screenshots of the sidebar and the Tasks page in Cursor before and after, and in VS Code after (nothing moved there). The window suite runs VS Code, where the defaults are in a layer: it cannot see this bug, and it must stay green.

Commit: `webview: the pages take no padding from the editor (Cursor)`.

### Increment 8, as built: what the steps settled

Written from the report of TK34a, TK34b and TK34 and the diff (`5c09c3f5`, `c630e267`, and TK34's commit). A line the by-hand pass may change. No row is a rule of the model; the first block is where the text and the fixtures or the other docs did not agree, or were silent.

| Where | What was settled |
|---|---|
| **the text and the fixtures disagree** | (1) TK34b's test says *the three proposed plans are above the line*: `plan_miniblog` (lifecycle.rs) plans likes **by you**, so it is approved and in work; the test plans all three by an agent (`backlog_project`), as `tools/tasks-try` does. (2) TK34a's test says *likes' lane has `1.0.1` and `1.1.1` in column 0 …*: those are the leaves of the **unit**; its lanes are its parts, three (`1.0` new folders and files, `1.1` Store likes, `1.2` Show them), and the arrow `1.1.2 → 1.2.1` goes between two lanes. (3) **TK34's test says the List grouped by the plan shows the same order of the ideas: it cannot.** The List has no row for an idea (a draft under the top task is no unit: `list.rs` is made from `Draw::tops`, and TK25b's as-built row 6 says the tree has none either); the order is tested through the core's Backlog (the page draws what the core ranks, and the test reads both). Not changed: giving the List rows for ideas is a change to the List, the tree and the Overview that nobody asked for. (4) The mockup of `screens/02` §5.5 has an *Approve…* on a proposed row and `? 0` on an in-work row: neither is built; the click selects the row and the panel has *Approve*, and a question count comes with TK8 |
| the Order: lanes | at the top, the units (an idea is no lane, with or without the mark `unit`); focused on a task above units, the units under it; focused on a unit or a part, the tasks under it, **except** that when all of them are leaves there is **one lane, the focus itself** (ten lanes of one leaf say nothing). A leaf has no lane: *nothing to put in order here*. The lane's row is the List's row (bar, counts), its date is the List's rule (its own, or late), its commit points are under its name |
| the Order: columns | one more than the highest column of the leaves it **still waits for**: an unmet need whose holder has not started (the rule *next up* counts by). A leaf in hand, in review or done is in column 0, a met need is an arrow (dim, `met`) and puts nothing after its giver. The columns are **of what is under the focus**: a need on a leaf outside it is no arrow and no column, it is on the leaf that waits as `outside` (`2 Follow users`, its reason). A leaf that waits only because a node is *unresolved* has no giver: column 0. A need on a task with subtasks is one arrow from each leaf under it. A loop that is read (the plan refuses them when they are made) is cut where it closes. Words: *now · then · after that · after that +1 …* (the text has three) |
| the Order: arrows and the chain | one arrow for each pair of leaves, saying every kind of need between them in the one that says most (by hand, then what is read, then an order inside a unit, then a removal). Its words: `reads `save_like`, which 1.1.2 creates` and the whole sentence with the holder's number; `goes after 1.1.2: both write `likes.py``; `by hand: <why>`. **The longest chain** is the longest way over the unmet needs: the first leaf of the last column, walked back by the first leaf that holds it up in the plan's order. With no leaf waiting for another there is no chain: *nothing waits for anything*, not `1 leaf`. `waited_for` is *next up*'s count (a test holds them equal). A commit point is after the **last of its task's leaves in the lane's order**; with `commit = true` its message is the task's title (the brief says *unit: title*; the settings that would choose are TK12's) |
| the Order: the page | a click on an arrow **rings both ends and says its sentence**; the one selection stays what it was (it holds one task, and the panel opening would move the arrows). A click on a leaf selects it. Arrows are drawn after the cards are laid out, measured from the page, and again when it is resized; the page tells the suite once more when it has drawn them. **On `--big`'s plan the arrows are a hairball**: the leaves of a part all write one new file, each *goes after* every one before it (about 11 000 arrows), and the plan's longest chain is 12 leaves. Drawing only what is not implied by two others would be a change of the view, not done |
| the Backlog: what is a list | one list for each task above units that is a **root**; focused on a task above units, that task's (a release has its own); below the units, none (*a unit has no ideas under it*). A plan whose roots are units has one list of them and no place for an idea. A top task is told by its **stored** state (a project of ideas alone adds up to *draft*, and is where they go). A row is a task directly under the top task; **an idea is a draft there, with the mark `unit` or without it** (`model/07` §4.6 draws drafts that are units) |
| the Backlog: sections | IN WORK (approved, not finished) · PROPOSED (a plan that waits for your yes: **a planned idea is here, and in IN WORK once approved**, tested) · NEXT · DROPPED (folded, each with the why of the record that dropped it, else *no why was given*) · **DONE (folded; the text has no place for a finished unit: it is last)**. A section with no row is not sent, except NEXT, which carries *+ Add an idea…* and the line (`line_above`). Rows are in their order among their siblings, so a move is `move`'s and the rank is the place among the ideas. `plan_it` is the core's line: `Plan task <id> as tasks: run `vnoc guide task`, then `vnoc task show <id>``. A section's note is the core's: `2 units · 7 leaves`, `a plan: your yes`, `drag to rank` |
| the Backlog: the page | rank by drag (`taskMove`, before or after the row, never under) and a drop is the same `move` a click of the suite sends (`moveidea:<id>:before:<target>`); *Plan it ▶* puts the line on the clipboard (`copyText`) and the button shows it was copied; **+ Add an idea…** is the host's `taskAddIdea`: one line in the input box, a draft under the top task, by you. The Overview's line *n drafts, not planned yet* counts the ideas above the units (it counted none there) and says where its click goes (`to`: `backlog` for ideas, `list` for a unit's draft parts) |
| the window suite | `tasksPageDrawn` has `order` and `backlog` read back from the page (columns, lanes, each leaf's column and ring, each arrow's dash and weight, the arrow that was clicked; sections, rows, ranks, the line, what was copied). New keys: `view:order`, `view:backlog`, `arrow:<from>:<to>`, `plan:<id>`, `idea:<top>`, `moveidea:<id>:<before|after>:<target>`; keys `3`, `4`. **The suite builds the extension and not the webview: `pnpm build` at the root first** (a suite run on an old webview times out on the new views, and says nothing else). Once in four runs *a plan of two hundred tasks is drawn only for what is on screen* timed out waiting for other rows after a scroll, and passed on the next run; not touched by this step |
| the Order: cards over arrows, a chain in front (TK34c) | `vnoc/tasksOrder` takes `leaf` or `arrow {from, to}` (not both: refused with the reason) and answers `selection {of, leaves, arrows}` beside the answer it always gave; no key in an answer with no pick, so no golden moved (`task-order-chain.json` is new, from the leaf `1.1.2`). **The chain is walked over the needs the columns are made from** (a need not met, whose holder has not started: the longest chain's and *next up*'s), so a giver that is done, or a holder in hand, is no step of it. A leaf: it, everything it waits for and what those wait for, everything that waits for it and so on; the arrows crossed on the way; not an arrow between a leaf before it and one after it (it is implied). An arrow: its two ends, what is before its start, what is after its end, the arrow itself. **On Miniblog** the chain of `1.1.2` is `1.0.1`, `1.1.1`, `1.1.2`, `1.1.3`, `1.2.1`, `1.2.2`; the arrow into `1.2.1` gives `1.0.1`, `1.1.1`, `1.1.2`, `1.2.1`: `1.2.2` waits for `count_likes` (`1.1.3`) alone, so it is *only through 1.1.3* with it. An answer is kept under the pick too (the ask's `key`) |
| the Order: what the click does | the page asks again on each pick (`leaf` or `arrow` in `askOrderOf`) and draws the chain **only while the answer says it is the chain of what is picked now** (`chainOf`): between a click and its answer the arrow is ringed and its words said from the answer before. **The one selection stays what it was, as for an arrow**: a click on a leaf selects it (the panel opens) and brings its chain; **the same leaf again, or empty space, or a lane's row, puts the chain back and leaves the selection as it is** (the text says *clears it* and does not say which). A new view or focus clears it. The suite's keys: `chain:<leaf>` (a click on a leaf), `chain:` (empty space) |
| the Order: the layers | bottom to top: **every arrow (1) · the cards (2) · the chain's arrows (3) · the chain's cards (4)**: a card is opaque (its paint is the card colour over the page's, whatever the theme's card colour is) and above every arrow; the chain's arrows are over the dim cards and under their own. A dim card dims **what is in it, not its paint** (it would show the arrows under it), the other arrows are at 0.2, the longest chain's too: *the rest dim*. **The page reports the layers it set** (`layers`, and `z` on each card), not the computed `z-index`: the window of a suite is not in front, runs no frames, and the 0.01 ms transition the reduced-motion rule of `style.css` leaves on everything had not moved a computed `z-index` (it said 2 for a card set to 4: a run of the suite, shown by the inline `style` and the computed value read together). On `--big` a leaf of `4 Search the blog` (`4.1.1`) brings the two leaves before it and those that wait for it; the hairball of the rest is dim under the cards (`tk34-1-order-top.png` and `notes-1-order-top-leaf-selected.png`); in likes, with `1.1.2` picked, all six leaves are in the chain and nothing is dim |
| the Order folds (TK34d): the ask | `vnoc/tasksOrder` takes **`open`, `folded` and `all`**, not `open` alone: `open` is the lanes the page **opened by hand**, `folded` the lanes it **folded by hand**, `all` (`open` or `fold`) is *open all* · *fold all*; a lane in neither list is as the core first draws it (6 leaves or fewer: open). *Why more than the text:* the text's `open` (the lanes the page has open; with none, the core opens the lanes of 6 leaves or fewer) cannot say a lane that is open by the core's rule and that the page folded, nor give *4.0* its first state when *4* is opened with `open: [4]` (the test of TK34d): one list has two states for three. The answer has `open` (every lane that is open, the core's choices too) and each lane has `open`; the page keeps only what it changed (`order[focus] = {all, open, folded}` in the kept state, for each focus, `""` the project) and sends it again after a restart. A lane the page folds is a lane the page lists in `folded`, whatever it first was; `open all` and `fold all` let go of the lists |
| the Order folds: which lane shows its parts | **an open lane shows its parts as lanes only when it has more than 6 leaves**; one of 6 or fewer draws its cards in its own row, whatever its parts are (the mockup's frame 1: *1 Add likes*, with its parts *1.0*, *1.1*, *1.2*, is one row of six cards). The text says *an open lane whose task has parts has those parts as lanes under it* and so is wrong for Miniblog's units, which the same text says are open at the top. A lane with parts and leaves of its own draws those in its row. A part with no leaf to show is no lane. `depth` (0 under the focus, 1 for its parts) and `open` are on each lane, parts right after the lane they are parts of |
| the Order folds: the arrows | **a need that another way gives is not drawn, whatever its ends are**: between two cards, and into or out of a band. The text says the reduction is *of what is drawn* between two cards of open lanes and says nothing of a band; the mockup's second frame draws `4.0.3 → 4.2` and not `4.0.1 → 4.2` though every leaf of *4.2* needs the folder `4.0.1` itself, so the reduction is over every need (all the leaves in view, met or not) and then the pairs that are left are drawn or joined into one arrow for the pair of ends. **`count` is the needs that are left** (`5 needs` is shown only when it is more than one: the mockup puts no word on `4.0.3 → 4.2`). The words of an arrow of many needs are the first one's (the leaf that waits first in the plan's order) with `+n`, its sentence begins with that leaf's number. A need of the longest chain is never implied (it stays drawn: a need through a leaf in hand may be the only one the columns use). A loop that is read is drawn as it is. Two folded ends that are the same lane: no arrow. **The selection**: `selection.arrows` are the drawn arrows that have a need on the chain, `selection.lanes` the lanes at every level that have a leaf on it (a folded lane lights as a whole; a lane that holds the part that has one does too); a click on an arrow with a band for an end asks `arrow {from, to}` with the lane's task id, and its chain is that of every need it stands for |
| the Order folds: the words of a folded lane | `55 leaves` · ` · 1 ready now` (the leaves in the lane that are *ready*, not those in hand) · ` · waits on <what>`: **named as its arrow meets it**, a card by its number (`4.0.3`), a folded lane by its number and title (`4 Search the blog`), as the mockup's second frame says (`waits on 4.0.1 (5)`) and not at the lane's own level whatever is open, as the text of TK34d says (the two agree at the top, where *4* is folded). `(n)` is how many leaves of the lane wait for it, shown when more than one; ` +k` when it waits on k other things; what it waits on is the needs that are left after the reduction, not met, of leaves that have not started. A lane's commit points are not drawn when it is folded. The head: `7 lanes · 231 leaves · 4 folded` (lanes under the focus, every leaf, every lane folded at any level), and `folded` as a number |
| the Order folds: the page | a lane's `▸ ▾` opens or folds it; the band is over the columns from its first to its last, a cell for each with its count (the cell in *now* in blue), opaque as a card is, so the arrows pass under it; an arrow into a band ends at its start, one out of it starts just under its first cell; `open all · fold all` are in the head. A selected chain dims the lane names that are not on it. The suite's keys: `lane:<id>` (a click on the chevron), `lanes:open`, `lanes:fold`. The folds are kept for the workspace: `order` in the kept state |
| the Order folds: not built, or the mockup's words that nothing says | the clause ` · 70 wait for 4.0.1` of lane *4*'s line in the mockup's first frame (`screens/mockups/order-folding.html` line 111): no rule says it (the lanes *5* – *7* and the parts have none, though their leaves are waited for too), so it is not built; the leaf that is waited for most is the card in the open lane. The column lines between the cells of a folded lane (the mockup has none either). A lane's own width: its summary wraps in the lane's head column at the width of the window used for the screenshots (2 300 px), as it would in the mockup if its column were narrower |
| not built | the Order's own `?` and its ring on a leaf the panel selects · the Order at a focus above units as one lane of units' leaves (lanes are its units) · a section's fold kept for the workspace · *Approve…* on a PROPOSED row |

### The Board, read only, as built: what TK35a and TK35 settled

Written from the report of TK35a and TK35 and the diff (`3cdefa8f`, `2bdfbfa6`). A line the by-hand pass may change. No row is a rule of the model; the first block is where the text and the fixtures or the other docs did not agree, or were silent.

| Where | What was settled |
|---|---|
| **the text disagrees or is silent** | (1) TK35a says the proposed line has *the core's Approve button (the one Your turn has)*: **Your turn's button is Look** (increment 2's as built); *Approve* is the panel's (`serve::buttons`). The line carries that one and **only** it (not Approve without… · Send back · Delete · Drop): there when the verb works, none when it does not. Its label is *Approve*; `screens/02` §5.3's picture says *Approve…*. (2) *a proposed unit under the focus*: read as **a proposed task at the cards' level**, so that a focus on a unit with a proposed part has the part as a line (its *Approve* is then the core's refusal, none). (3) `show: leaves` *in rows by the focus's children*: a lane for each child that is a parent, headed by its row; the leaves that stand directly under the focus (a focus that is a part) are **one lane with no head**, and a lane with no card is not sent. `show: cards` is one lane with no head. (4) *meets*: the text says `meets` is on each **leaf** card and that a parent's is through its leaves: the core gives it on every card, and the page lights for any card that has some. **Two cards meet where they have one node in common, exactly** (a node's address; a folder and a file in it do not meet), a card's nodes being its leaf's writes (not the touches a leaf found) and the touches of its ripples of any role (a touch a ripple marks `skip` is none), a parent's those of every leaf under it that is not dropped (**a done leaf's too**). A card in the proposed line is not on the Board and meets nothing. (5) *a waiting card with what it waits for (the row's right word)*: a leaf's is the row's (`needs 1.1.2`); **a parent's row has none**, so a parent that rolls up to *waiting* says what its leaves wait for outside it (`waits_on`, as the Order's folded lane does): `needs 3`, `+n` for more, and none when it waits for nothing outside itself. (6) A unit with one ready leaf and others waiting **rolls up to *waiting*** (the outline's order puts it before *ready*), so it is dim, after the ready cards (`4 Search the blog` in `--big`'s *Todo*: one ready leaf, 55 waiting). (7) `changed` on a card's row is none: the Board reads the logs of the tasks that have a claim only, and a date from some of the logs would be wrong; the Board draws no such date. (8) The words of an empty column and of an empty Board are the core's: *nothing waits to be started · nothing is being worked on · nothing waits for you* (the words of *Your turn*) *· nothing to review · nothing is done yet*; *nothing here to put on the board*. (9) **Miniblog's three plans have nothing for *Needs you***: no leaf of theirs is a question or a thing to do by hand, so the test of the columns puts no card there; `tools/tasks-try --worked` adds one (below). (10) The keys: **`3` is the Board, the Order is `4` and the Backlog `5`** (`screens/02` §5's order); the two places of the window suite that pressed `key:3` for the Order press `key:4`. (11) The window suite's rename is not task `3`: the plan of two hundred tasks, made by an earlier test, has the numbers 3 to 6 and the rename is `7`; the test finds it by its title. Not built: `rows: file` (`screens/02` §5.3: the leaves of one file in one row), which TK35 does not list |
| the core | `vnoc/tasksBoard { focus?, show? }` (`cards` · `leaves`; another word is refused with the two) answers `columns` (key, title, `count`, `yours`, `empty`), `lanes` (`head`: the lane's row or none; `cells`: one for each column, in the columns' order, each with its `cards`), `proposed` (a row, `words`: `proposed by claude-A · 3 leaves`, from the record that made the task, and `buttons`), `head` (`title`, `size`: `3 units · 10 leaves`, `show`) and the frame every view has. A card is the List's row (`gather` and `row_at`) with `column`, `waiting` and `meets` (`id`, `number`, the shared `nodes`). A column is `column_of` the state: ready and waiting in *Todo*; a draft, a proposed and a dropped task in none. In *Todo* the ready cards come first, then the waiting ones, the plan's order inside each. Kept as the Order is, under the stamp and the day (`Kept::board`). **Measured:** TK35a's row above. Goldens `task-board.json` (the top, with the work by hand) and `task-board-leaves.json` (likes, with `leaves`) are new; `shared/tasks.ts` has the types and `shared/tasks.test.ts` checks them against the goldens |
| `tools/tasks-try --worked` | the plans as before (likes by an agent), then **a question under *Store likes*** (a plan file's `type = "no-code"` leaf, `1.1.4`: *May a user like their own post?*), then likes approved by you (`approve`), then by hand, as `the_work_by_hand` writes them: `1.0.1` **done**, `1.1.1` in **review** with its finish, `1.1.2` **doing** with a claim. So *Todo*, *Doing*, *Needs you*, *Review* and *Done* each have a card in `--worked`'s likes, and at the top *Add likes* rolls up to *Needs you*. Said in the line it prints: *a few states written by hand*. The rename is approved by `shots-board.mjs` only (two cards meet only then); `tools/tasks-try` leaves it proposed |
| the page | `taskspage/board/BoardView.tsx`: a grid of five columns (heads with title, count, `yours`, and the column's `empty` words when it has no card), a lane for each lane of the answer with its row as a head (`⌖` on a parent), the cells *Needs you* and *Review* tinted (`color-mix` of the theme's warning colour, 9 %), the cards the task card with **`dim` when `waiting`** (its name; the words of what it waits for stay as plain as any right word) and **a ring when lit** (`lit`: the id is in the `meets` of the hovered card, which the page finds in the core's answer; a stronger ring on the hovered card); the proposed lines under the columns, each a button that selects, its words and the core's button, sent as the panel's are (`doButton`): the card is in a column when the page is told the store moved, without another click. `cards · leaves` in the head (`board` in the kept state, `setBoardShow`); the hover is the page's `hovered` (a pointer, or the suite's `hover:<id>`). **No drag:** no element of the Board is `draggable` (the page says how many, `draggable`: 0, and the test holds it). **Wide enough:** the grid is at least 760 px wide and scrolls; with the panel open (the page is 1 500 px in the screenshots) a card's name is cut (`count_li`: *the name first* is TASKS's rule for rows, and the card keeps its row's) |
| the window suite | `tasksPageDrawn` has `board` (the columns with their `tinted`, each lane's head and cells with the cards' `dim`, `right`, `lit`, `meets`, `selected`, the proposed lines with whether *Approve* is drawn, `hovered`, `lit`, `draggable`). New keys: `view:board`, `boardshow:<cards|leaves>`, `hover:<id>` (`hover:` lets go), `approve:<id>` (a click on the line's real button). The test runs on the suite's own plans with states written by hand (the files, then the store's `rev` moved as a writer moves it: the core looks at `rev`, and a file written by hand does not move it): the Board at the top equals the core's, each card in its column; the unit is a card in *Review*; the rename is a line with *Approve*; *Approve* moves it to *Todo*; focused on likes with `leaves` each leaf is in the core's column and the waiting `1.2.1` is dim and says `needs 1.1.2`; hovering `1.2.2` at the top lights the rename's leaf alone and `1.0.1` lights none; the view and `board` are kept after closing and opening the page. *a plan of two hundred tasks is drawn only for what is on screen* timed out once in the three runs of this step, as before, and passed on the next run; the Order's *four columns* test once found no arrow yet drawn (`[]`) and passed on the next run: neither is touched by this step |
| what the screenshots show | `tk35-1-board-top.png` (the top of `--big --worked`: five columns, *Needs you* tinted with *Add likes*, four dim cards in *Todo*, the rename ready, *Follow users* as a line with *Approve*), `tk35-2-board-likes-leaves.png` (likes with `leaves`, the three parts as rows), `tk35-3-board-top-leaves-hover-meets.png` (a real pointer on `1.2.2`, the rename's `3.1` ringed). **Where it differs from `screens/02` §5.3's picture:** the picture has no `yours` word (the tint is the mark); its cards are one line and the bar; ours are the task card on two lines; its line says `Approve…`; its card of a leaf has no `⌖`; its columns have no words when empty; it has no lanes; it puts the holder in the card's first line (`c-a`), the card says it in the right word of the row (`claude-A`) |

## Phase 5: beyond

| Step | What | The playground |
|---|---|---|
| **TK36** | **the two answers that were cut:** *one task for both* with *Split Again* (and with it *pull forward*, [`../model/02`](../model/02-ghosts-and-new-code.md) §5); *ask the agents*: two listening agents settling a flag between them | 01 §6.1 |
| **TK37** | **another machine:** `vnoc task push` and `pull` through `refs/vnoc/tasks`; the merge by lines; claims from another machine shown as such | [`../storage/01`](../storage/01-where-it-lives.md) §5 |
| | generated boards and saved views, after the List's *group by* has been used | 07 §4 |

## What is not scheduled

| Thing | What would bring it |
|---|---|
| parallel work inside one unit | a unit too big to split into two, twice |
| a touch that *may* change a node (the contingent scope of Claim Plane) | `read-while-changed` flags that are noise in TK20's numbers |
| a spec doc on a ghost | the first plan where a `why` is not enough to build from |
| hooks for a second agent | a user of that agent, and hooks in that agent |
| **what is learned goes up and across** (D43, [`../model/07`](../model/07-plans-and-tasks.md) §4.5), and what a change sets off elsewhere | after the core (CRUD and the screens). Designed with Fable and the user: a learned line (`unexpected`, `left out` of `finish`) belongs to a node, the leaf's write node or the one `finish --on <address>` names, never guessed from the words; every task that touches that node sees it, in any unit, with its source and state (*from likes 1.1.2 · passed*; *landed* from TK13); the newest five for a brief's nodes, then *n more* and the command; a part of its own in the panel, *from connected tasks*; delivered as an update by the hooks. The finish record's `on` is added with the code that reads it, as `storage/02` §4's examples require |
| **later, with hooks:** a plan approved by the session that wrote it. A known agent program's `approve` is *you, through <agent>* (D22): its tool asks you, unless its permissions are bypassed. Nothing stops it now | the hooks of TK19, or a plan approved by its own agent in real use |
| **later, with hooks:** an agent's `edit` refused for everything but `--node` ([`../agents/02`](../agents/02-commands.md) §1). Today only `--due` and `--rules-file` refuse an agent; its `--title`, `--why`, `--body-file`, kind and labels are written (seen 2026-12-14 on a copy of Miniblog: exit 0) | the hooks of TK19, or an agent that edits a plan it should not, in real use (the user, 2026-12-14) |
| the settings page: the kinds listed and edited there, and a button that writes the defaults ([`../model/00`](../model/00-one-rule.md) §7) | the first project that makes kinds of its own; until then `vnoc task kinds` and the file |
| **later, with hooks:** a document marked `always` written by you alone; an agent's is a proposal | a rule an agent wrote that should not have reached everything under its task |
| a unit mirrored to a GitHub issue; a tour made from a task | the playground's "later" (03 §4), unchanged |
| MCP | 21.08 §1's three conditions, unchanged |
| a drivers' rule for folders (a package needs `__init__.py`) | the first plan that gets it wrong |
| several rows of the List selected at once, for *drop* and *move* (`screens/02` §5.2): `drop` and `move` of a list of tasks in one write | a by-hand pass that misses it; until then a verb acts on one task, and a parent carries what is under it |
| *Copy as Text* on the Overview and the List (`screens/02` §9): what is on screen as plain text, for a message | after the core (the user, 2026-12-14), when a by-hand pass misses it |
| *only its nodes* on the canvas (`screens/02` §7): while a task is selected, what it does not touch is hidden, not dimmed | after the core (the user, 2026-12-14), when the lens's dimming is not enough on a big canvas |
| a ghost's leaf's `plan.md` as doc text in search, ranked under its why ([`../model/02`](../model/02-ghosts-and-new-code.md) §4) | TK9 did not build it: `vnoc-search` cannot be told *ranked under* without changing it. When a search for a planned node misses what its plan says |
| *Task History* in a node's menu (`screens/02` §8) | with the Timeline, piece G (the user, 2026-12-14): before work is done a node has no history |

Back: [`../README.md`](../README.md)
