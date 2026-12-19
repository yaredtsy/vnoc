# 29.00 The outline

The whole plan as one tree. Read it from the root. A change is made at the highest level it belongs to and pushed down; a step that
hangs on no branch is cut.

## Level 0: the promise

**A task says which nodes it will create, change and read. From that, V-NOC tells you where two agents meet, what waits for what, what
is planned but not written, and whether an agent did what it said.**

## Level 1: three loops

```
tasks
├── A. PLAN         a plan becomes tasks on nodes, and you say yes
├── B. WORK         an agent takes a leaf, works, and stops with words
└── C. WATCH        you are told what waits for you, and nothing else
```

## Level 2: what each loop needs

```
A. PLAN
├── THE RULE: a title and a description · split or worked · a parent is its children added up · what is set above holds below · it closes ··· model/00
│   ├── two to five children · a claim on any task · commit, review, branch · kinds
│   └── the rules that always hold
├── a task with its description, a touch with a role ······· model/01
│   ├── adds: a write that takes nothing away
│   ├── removes: after what uses it · a leaf, like any write
│   └── side effects are tasks: one leaf for each write, under a parent · done read from the code
├── ghosts: code that is planned ·························· model/02
│   ├── who reads a ghost follows it
│   ├── imports and the rest of the file
│   ├── ghosts in search; no node created twice
│   ├── a new codebase
│   ├── a new file or folder: made by the first task that writes into it, or by a task of its own
│   └── the ghost tree, built in memory
├── needs, computed · where a task is worked ·············· model/03 §1, §2
│   └── only what is used · what a parent waits for · taken from their branch
├── the plan file an agent writes, all or nothing ········· agents/02 §4
├── proposed → approve, or send back with a note ·········· model/05 §5
└── a whole top-down plan, held as tasks ·················· model/07
    ├── a draft: a rough sketch, turned into tasks in place when work starts, kept up to date
    ├── leaves that write no code: question · research · by hand
    ├── taking a parent: all of it, in one sitting; its brief is the prompt
    ├── documents: any files, any names; `always` reaches everything under
    ├── down and up: a change at the top is pushed down · what is learned goes up
    └── the top: a feature, or a project

B. WORK
├── where it is kept: one folder, every worktree ·········· storage/01
├── the files: task.toml · its documents · log.jsonl ······ storage/02
├── the claim; who an agent is ···························· storage/02 §6
├── the verbs: next · note · touch · ask · answer · finish · hand back ·· agents/02
├── the brief: one id, one screen ························· agents/02 §3
├── reaching the agent: inbox → hooks → wait → run ········ agents/01
├── the skill, made last and from failures ················ agents/04
├── when the agent goes around the command ················ agents/05
├── which program and model start an agent (later) ········ agents/03
├── context nodes: a read with a why, and the node's notes · model/09 §2
├── a direction: a clean start for each task · zoom · the path · the seams ·· agents/06
└── rules and skills: on the code to last, on the task for one job ·· model/09

C. WATCH
├── flags: two tasks meet · a question only in two places ·· model/03 §3
├── both, at the merge: nothing lost, nothing doubled ····· model/03 §4
│   └── one landing, one message
├── work with no task: read from the code, adopted ········ agents/05 §4
├── the edge cases: 61, and which are open ················ model/06
├── experiments ··········································· model/03 §5
├── drift: the code moved under a task ···················· model/04 §1 – §3
├── planned and as built; review ·························· model/04 §4
├── commits: where a task has the mark, not at every task ·· model/04 §6
├── done, and then wrong: reopen · rounds · the review at the end ·· model/08
├── who decides: one table, fifteen families, three presets ·· model/05
├── Your turn: one list ··································· screens/01 §4
└── the screens: tree · panel · ghosts · marks on nodes ··· screens/01
```

## Level 3: the order of work

```
phase 0   checks                TK0          no product code. Eight answers · stories 1 to 3 on paper
phase 1   files and commands    TK1 – TK11   one checkout. STOP: a real agent plans and works a feature from the command line
                                FR1 – FR8    before TK7: the built code is brought to the one rule (build/06)
phase 2   two worktrees         TK12 – TK20  settings · flags · experiments · drift · as built · at the merge · beats · hooks
                                             STOP: two agents, two worktrees, you are told where they meet
phase 3   the screens           TK21 – TK28  tree · panel · Your turn · edit · the look · the Tasks page · ghosts · order and backlog
                                             · board · review · answer (screens/02 §10)
                                             STOP: the first build. You run a day of real work on it
phase 4   starting agents       TK29 – TK32  a worktree when asked · run, with agent and model · wait · the Agents view
phase 5   beyond                TK36 – TK37  one task for both · the ref · generated boards and saved views
```

How it is tested: stories, written and generated, the same ones run four ways as more is built: on paper (phase 0), by the model
(TK6a), by the commands (TK10a, TK19a), by real agents (TK11, TK20) ([`stories/`](stories/01-stories.md)).

Each step is in [`build/`](build/01-order.md). Phase 1 is written out step by step. Phases 2 to 5 are tables: their files and tests are
written when the phase before has been used, because it will change them (as 27 did after 26).

## Level 3, the other way: what each phase lets you do

| After | You can |
|---|---|
| phase 1 | tell your agent "plan this as tasks", read the plan in a terminal, approve it, and have the agent work it leaf by leaf, leaving notes and a finish note. One agent, one checkout |
| phase 2 | run a second agent in a second worktree on another part of the plan, and be told on which node they meet; mark a task as an experiment; be told when a pull changed a node a task was about to change; see what an agent built beside what it planned |
| phase 3 | do all of that without a terminal: the tree in the sidebar, one task in the panel, the Tasks page (the project on one screen, the plan as a table, its order, the backlog, the board), planned code dashed on the canvas, one list of what waits for you |
| phase 4 | press `▶` and have V-NOC make the worktree and start the agent you picked, with the model you picked |
| phase 5 | share the plan with another machine; settle a flag with one task for both |

## What hangs on no branch (cut from the first build)

*One task for both* and *Split Again* · agents settling a flag by talking · generated boards and saved views · Linear's eight (P1 – P8) · a task mirrored to a GitHub issue. Each is in the
brainstorm and comes back in phase 5 or after, when the loop above is used every day.

**Designed, and not in the model:** a change passed down by one reader, with its hold · the ladder of leads · `object` · what is
learned goes up · an agent as a stage of a review · a branch that work lands on ([`model/10`](model/10-later.md)). In the build a
change above a task is a quiet mark, `ask` goes to you, and a review has the stages `command` and `you`.
