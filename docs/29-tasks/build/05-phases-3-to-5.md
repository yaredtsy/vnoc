# 29 · build 05. Phases 3 to 5

```
phases 3 to 5
├── after stop 2: the plan passed down, and reviewed by an agent
├── phase 3: the screens          TK21 – TK28    STOP 3: the first build
├── phase 4: starting agents      TK29 – TK32
├── phase 5: the page, and beyond TK33 – TK37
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

On the same branch. The design is the playground's ([`../screens/01`](../screens/01-first-screens.md)); the rule is P1: the core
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
| **TK25** | **ghosts and marks:** dashed rows in the structure and dashed cards on the canvas, with their state and their why; `▣ n` on a real node; selecting a task lights its nodes on the canvas (the lens); `Show Planned Nodes` | 02 §5, 05 §3 |
| **TK26** | **review:** the Review tab; Pass, Send back, **Show the changes** (VS Code's diff of the leaf's nodes, the surprising ones first) | 02 §7 |
| **TK27** | **a flag, drift, and the settings:** the two leaves side by side with their whys and the answers; an agent's proposal with Confirm; the drift strip with Still right; Keep and Drop on an experiment; the settings page (the table, a preset picker, the levels as tabs); `[run]` as two dropdowns, and `▶` copying the line | 02 §6, [`../screens/01`](../screens/01-first-screens.md) §3 |
| **TK28** | **by hand** (yours), on a real project of yours and not on Miniblog, for a day: one feature planned by an agent, worked in a second worktree, reviewed on screen. What you could not do without a terminal is the list of fixes. Then the full suites, once | |

**Stop 3, the first build:** you ran a day of real work on it. The branch is ready for a pull request; `README` and `CHANGELOG`
get their lines; the release it goes into is decided then, not here.

## Phase 4: starting agents

| Step | What | Leans on |
|---|---|---|
| **TK29** | **`vnoc task start <unit>`:** a branch and a worktree for a unit, by the settings (`[tasks] place`: a worktree, a branch in this checkout, or nothing; `[tasks] worktrees`: where); `--here`; a landed unit's row offers the command that removes its worktree, to copy. V-NOC removes nothing | [`../agents/03`](../agents/03-agent-and-model.md) §3 |
| **TK30** | **`vnoc task run <id>`**, and `▶` doing it: the table of agents as data (TK0 check 5's cells; your own rows in the settings); in VS Code's terminal by default, without a window as a setting; the session's id kept; a run that ended with a leaf in hand writes the handoff's read half; **Stop…** on a running agent | the same; 27's way B |
| **TK31** | **`vnoc task wait`**, and the skill's listening loop; the answer to a question, a sent-back leaf and a met need reach an agent that listens. Built with 27's `tour wait`, whichever comes first: one loop, two prompts | [`../agents/01`](../agents/01-reaching-the-agent.md) §4; 27 §6 |
| **TK32** | **the Agents view:** one card for each agent (the claims, the beats, the log); the live line and the steps inside a leaf where the agent's output gives them (Linear's P1, P2); **Open** its worktree (P8); *handed, not taken yet* (P3) | the playground 07 §11, 10 |

After TK30, `▶` with *Plan it* on a title is the same act with another prompt and the planning model: it is added there if phase
5's backlog is not started yet.

## Phase 5: the page, and beyond

In the order they are likely to be wanted. Each is a small plan of its own when its turn comes.

| Step | What | The playground |
|---|---|---|
| **TK33** | **the Tasks page:** a tab; the frame, the focus, the board by state; the panel standing on its right; `hide done` (P6) | 07 §1 – §3 |
| **TK34** | **the backlog:** `idea` and `about` touches arrive; the line; rank by drag; *Plan it ▶*; a planned idea shows what it would meet. Then generated boards and saved views | 07 §4, §5 |
| **TK35** | **the timeline and the insights,** drawn from the logs that were written since TK1. The first place a cache of the logs may be wanted ([`../storage/01`](../storage/01-where-it-lives.md) §4) | 07 §6, §7 |
| **TK36** | **the two answers that were cut:** *one task for both* with *Split Again* (and with it *pull forward*, [`../model/02`](../model/02-ghosts-and-new-code.md) §5); *ask the agents*: two listening agents settling a flag between them | 01 §6.1 |
| **TK37** | **another machine:** `vnoc task push` and `pull` through `refs/vnoc/tasks`; the merge by lines; claims from another machine shown as such | [`../storage/01`](../storage/01-where-it-lives.md) §5 |

## What is not scheduled

| Thing | What would bring it |
|---|---|
| parallel work inside one unit | a unit too big to split into two, twice |
| a touch that *may* change a node (the contingent scope of Claim Plane) | `read-while-changed` flags that are noise in TK20's numbers |
| a spec doc on a ghost | the first plan where a `why` is not enough to build from |
| hooks for a second agent | a user of that agent, and hooks in that agent |
| a unit mirrored to a GitHub issue; a tour made from a task | the playground's "later" (03 §4), unchanged |
| MCP | 21.08 §1's three conditions, unchanged |
| a drivers' rule for folders (a package needs `__init__.py`) | the first plan that gets it wrong |

Back: [`../README.md`](../README.md)
