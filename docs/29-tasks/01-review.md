# 29.01 Review of the playground plan

```
review
├── 1. what holds
├── 2. eight cracks, and what each needs
├── 3. what is cut from the first build
└── 4. every difference from the playground, in one table
```

Read for it: all eleven files of `vnoc_playground/tasks/` (not the three HTML mockups: their briefs, 04 and 09, were read instead).

## 1. What holds

The idea is right, and it is yours alone: no tool I could find plans against code that is not written yet
([`research/01`](research/01-other-tools.md) §E). These are kept as they are:

| Playground | Why it holds |
|---|---|
| **K1** one model, a task, one parent | a tree stays a tree |
| **K3** a touch has a role | it is what makes everything else computed |
| **K4, K5** ghosts, and needs computed from them | nobody types a blocker |
| **K6, K7** flags from two touches; an answer is kept | conflict at planning time. Claude Code's own agent teams say only "break the work so each teammate owns different files" |
| **K8** planned and as built | the part no message board can do: read what happened from the code |
| **K9** a task is a folder | |
| **K11** an agent proposes, you approve | |
| **K21, K23, K24** the claim; three ways to stop; the handoff note half read from the code | the best part of the second pass |
| **K25, K26** a question has options and a pick; text is never permission | |
| "stored and computed" (01 §8) | a stored copy of a computed thing is wrong after the next edit |

## 2. Eight cracks

Places where the plan would break in real use, in the order they would be met.

| # | Crack | Why it is real | What this folder does |
|---|---|---|---|
| **1** | **The plan is much bigger than the first thing that could be used.** 29 decisions, five views, ten states, two more mockups asked for before any code | it is `plan_vs/` again (`docs/README`: "the risk is never shipping"). And the mockups cannot answer the real questions: does an agent declare its touches honestly, and are the flags worth reading | one loop first (D2); commands and a trial with real agents before any screen (D26) |
| **2** | **"A leaf writes one node" breaks on changes that only work together.** Change a function's arguments and its twelve callers: thirteen leaves, and the check fails after each of the first twelve. A function and its test: two leaves, the first one red | the plan's answers ("a node can be big", "touch the folder") make the flag cover everything in the folder, which is the noise K2 was meant to stop | the leaf keeps its one write; its side effects are **a ripple**: one task of its own kind, a list of nodes with check marks (D8, D28: your idea of 2026-12-01); a check runs where it is written (D9) |
| **3** | **As built is assumed, not designed.** 01 §7: "the core already knows which nodes differ between that branch and where it started." It does not: `futureplan/01-graph-diff` is "idea only, not scheduled" | review, *found* touches, the read half of the handoff note and the insights all stand on it | it is a step of its own, small, from pieces that exist (D25, TK17); TK0 measures it first |
| **4** | **The ref is the most expensive place to start.** Every write is several git processes (a blob, a tree, a commit, the ref); an agent writes a note after every step. Nothing in it can be opened as a file, watched as a file, or fixed by hand. On Windows a process costs the most | and the three things it gives on one machine (every worktree sees it, one write wins, a history) are given by a shared folder, a lock and a log | D3: a plain folder now, the ref as the way to another machine later |
| **5** | **Code changes outside the plan and nothing notices.** A pull, an edit by hand, another root that lands: the node a waiting leaf will change is no longer the node its plan read. The playground checks the plan against its *own* branch (K8) and never against the rest of the world | your point of 2026-12-01. A leaf planned on Monday and taken on Thursday is planned against Monday's code | drift (D16, [`model/04`](model/04-drift-and-as-built.md)) |
| **6** | **Quiet by the clock gives false alarms.** "No note and no file changed for 10 minutes": an agent that runs a slow test suite, or thinks, is quiet | a list that cries wolf is not read | a beat from every command and from hooks; the files are the fallback (D24) |
| **7** | **"Only your click" has nothing behind it.** The agent and you run the same `vnoc`. Nothing stops `vnoc task approve` from an agent | K26 is the plan's main safety rule | your verbs are outside the allow list, so the agent's own tool asks you (D22). Said plainly: a guard rail, not a wall. Whoever can write the files can write anything |
| **8** | **"Landed when that commit is in main" fails on a squash merge,** and "met when landed" forgets that your branch may be older than main | most teams squash; the commit never reaches main | a need is met when the node **exists where you work** (the ghost rule, used once more). Landed is "the nodes it wrote are on main, as it left them", read from the code ([`model/03`](model/03-needs-flags-experiments.md) §1) |

Smaller things, fixed where they are met:

| Thing | Fix |
|---|---|
| who creates the worktree and the branch is never said | by hand in phases 1 – 3 (the claim records where the agent is); `vnoc task start` in phase 4 |
| "agent A" has no source: who names it, how does a command know who runs it | a file in the worktree's own git folder ([`storage/02`](storage/02-the-files.md) §6) |
| a touch names a node by its address only; a rename loses it | a touch keeps the node's ID when it has one, as a tour's stop does (tours D6) |
| only Python, Bend and (since 0.5.0) TypeScript and JavaScript have drivers | in any other language a node is a file or a folder. Said in [`model/01`](model/01-task-and-touch.md) §3 |
| ten states for a first build | the same ten words; `idea` arrives with the backlog |
| settings are spread over C3, C5, B4 and "the core insists for an agent's plan" | one table (D17) |

## 3. What is cut from the first build

Nothing is thrown away: each comes back when the loop is used.

| Cut | Comes back | Why it can wait |
|---|---|---|
| the Tasks page: board, backlog (07 §3 – §5) | phase 5 | with two or three roots, the sidebar tree and *Your turn* show everything. A board is for fifteen |
| generated boards, saved views (K16) | phase 5 | |
| timeline, insights (07 §6, §7) | phase 5 | they are drawn from the log, and the log is written from phase 1 on. Nothing is lost by drawing later |
| the Agents view (07 §11) | phase 4 | it needs beats and `run` to be worth a page |
| *one task for both*, *Split Again* (01 §6.1) | phase 5 | the heaviest single thing in the model: joined plans, carried needs, two closed rows. *This one first* covers the case until then |
| *ask the agents*; two agents agreeing on a flag (B4) | phase 5 | it needs two listening agents. Until then one agent **proposes** an answer and the table says whether that is enough ([`model/05`](model/05-situations-and-settings.md)) |
| mockups 4 and 5 (03 §2) | not built | their questions (do I see a collision in time; can I verify without reading everything) are answered by the trials TK11 and TK20 with real agents, which a clock cannot fake |
| Linear's P1 – P8 (10) | P1 (the live line) and P5 (rules) in phase 4; the rest phase 5 | |
| other machines | phase 5 | D3 |

## 4. Every difference from the playground

| Playground | Here | Decision |
|---|---|---|
| K2: a leaf writes exactly one node; the core refuses an agent's plan otherwise | **kept, strict.** What else must change hangs on the leaf as a ripple: a task that holds a list of nodes, taken `with` its leaf or `after` it | D8, D28 (yours, 2026-12-01) |
| K10: the plan lives in `refs/vnoc/tasks` | in a folder in git's common folder; the ref later, to send it | D3 (yours, 2026-12-01) |
| K20: the history of the ref is the log of what happened | each task's `log.jsonl` is; the core writes a line for every change | D6 |
| K22: quiet after 10 minutes without a note or a changed file | quiet is no beat; one row of the settings table says after how long and who is told | D24 |
| K26: a child without a check uses its parent's | the parent's check runs when the last leaf under it finishes | D9 |
| K27: flags are between roots; leaves of one root on one node are a sequence | the same, and the sequence is a computed need | D13 |
| 01 §9: a task is one markdown file with fields on top | `task.toml` and `plan.md` | D4 |
| 01 §9: a log entry is one small file each | one `log.jsonl` per task, lines only added, under the lock | D4 |
| 01 §5: a need on another branch is met when *landed* (the commit is in main) | when the node exists where you work | crack 8 |
| 01 §7: "the core already knows which nodes differ" | a step (TK17) | D25 |
| B4: you, and the two agents by agreeing, settle a flag | the table: five answers, per kind of flag | D17 |
| 03 §1: a mockup before a line of code; five mockups | three mockups were made; commands and trials next | D26 |
| 03 §4: seven build steps | five phases, TK0 – TK36 | [`build/01`](build/01-order.md) |
| K3: four roles | five: `adds`, a write that takes nothing away. Two roots that both add to one node do not wait for each other: *both, at the merge* | D29 |
| K7: five answers, all given at planning time | one more, *both, at the merge*, and the merge leaf it leaves for whoever lands second | D29 |
| not in the playground | the `why` required on a write · implied ghost files · rest of file · ghosts in search and the duplicate check · experiments · drift · presets · `sent-back` · agent and model on a task · hooks | D7, D10, D11, D14, D15, D16, D18, D19, D21, D20 |

Next: [`model/01-task-and-touch.md`](model/01-task-and-touch.md)
