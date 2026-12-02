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
├── THE RULE: a task is split or worked · a parent is its children added up · what is set above holds below · it closes ··· model/00
├── a task, a touch with a role and a why ················ model/01
│   ├── adds: a write that takes nothing away
│   ├── removes: after what uses it · its own leaf, or clean-up in a ripple
│   └── the ripple: a leaf's side effects, as one task · with or after · check marks read from the code
├── ghosts: code that is planned ·························· model/02
│   ├── a file that is not there (implied)
│   ├── imports and the rest of the file
│   ├── ghosts in search; no node created twice
│   ├── a new codebase
│   ├── a new file or folder: a small task of its own, first, as a step · the core adds the ones left out
│   └── the ghost tree, built in memory
├── needs, computed · order inside a root ················· model/03 §1, §2
│   └── only what is used · what a parent waits for · taken from their branch
├── the plan file an agent writes, all or nothing ········· agents/02 §4
├── proposed → approve, or send back with a note ·········· model/05 §5
└── a whole top-down plan, held as tasks ·················· model/07
    ├── a draft: a rough sketch, turned into tasks in place when work starts, kept up to date
    ├── leaves that write no code: question · finding · by hand
    ├── the step: one check, one review, one prompt; a commit point by default
    └── the top: a feature, or for a new project one project task that holds the plan · the units are where the mark is

B. WORK
├── where it is kept: one folder, every worktree ·········· storage/01
├── the files: task.toml · plan.md · log.jsonl ············ storage/02
├── the claim; who an agent is ···························· storage/02 §6
├── the verbs: next · note · touch · ask · answer · finish · hand back ·· agents/02
├── the brief: one id, one screen ························· agents/02 §3
├── reaching the agent: inbox → hooks → wait → run ········ agents/01
├── the skill, made last and from failures ················ agents/04
├── when the agent goes around the command ················ agents/05
├── which agent, which model ······························ agents/03
├── context nodes: a read with a why, and the node's notes · model/09 §2
└── rules and skills: on the code to last, on the task for one job ·· model/09

C. WATCH
├── flags between roots ··································· model/03 §3
├── both, at the merge: the merge leaf · nothing lost ····· model/03 §4
│   └── the first one landed: now, at the end, or not now
├── work with no task: read from the code, adopted ········ agents/05 §4
├── the edge cases: 59, and which are open ················ model/06
├── experiments ··········································· model/03 §5
├── drift: the code moved under a task ···················· model/04 §1 – §3
├── planned and as built; review ·························· model/04 §4
├── commits: at commit points, not at every task ·········· model/04 §6
├── done, and then wrong: reopen · rounds · the closing review ·· model/08
├── who decides: the situations table, presets, levels ···· model/05
├── Your turn: one list ··································· screens/01 §4
└── the screens: tree · panel · ghosts · marks on nodes ··· screens/01
```

## Level 3: the order of work

```
phase 0   checks                TK0          no product code. Eight answers · stories 1 to 3 on paper
phase 1   files and commands    TK1 – TK11   one checkout. STOP: a real agent plans and works a feature from the command line
phase 2   two worktrees         TK12 – TK20  settings · flags · experiments · drift · as built · at the merge · beats · hooks
                                             STOP: two agents, two worktrees, you are told where they meet
phase 3   the screens           TK21 – TK28  tree · panel · Your turn · ghosts · review · answer
                                             STOP: the first build. You run a day of real work on it
phase 4   starting agents       TK29 – TK32  a worktree per root · run, with agent and model · wait · the Agents view
phase 5   the page, and beyond  TK33 – TK37  board · backlog · timeline · insights · the ref · joined leaves
```

How it is tested: stories, the same ones run four ways as more is built: on paper (now), by the model (TK6a), by the commands
(TK10a, TK19a), by real agents (TK11, TK20) ([`stories/`](stories/01-stories.md)).

Each step is in [`build/`](build/01-order.md). Phase 1 is written out step by step. Phases 2 to 5 are tables: their files and tests are
written when the phase before has been used, because it will change them (as 27 did after 26).

## Level 3, the other way: what each phase lets you do

| After | You can |
|---|---|
| phase 1 | tell your agent "plan this as tasks", read the plan in a terminal, approve it, and have the agent work it leaf by leaf, leaving notes and a finish note. One agent, one checkout |
| phase 2 | run a second agent in a second worktree on a second root, and be told on which node they meet; mark a root as an experiment; be told when a pull changed a node a task was about to change; see what an agent built beside what it planned |
| phase 3 | do all of that without a terminal: the tree in the sidebar, one task in the panel, planned code dashed on the canvas, one list of what waits for you |
| phase 4 | press `▶` and have V-NOC make the worktree and start the agent you picked, with the model you picked |
| phase 5 | see all the work on a board, rank what is next, look back over a day, share the plan with another machine |

## What hangs on no branch (cut from the first build)

*One task for both* and *Split Again* · agents settling a flag by talking · generated boards and saved views · the timeline and the
insights · the backlog's rank · Linear's eight (P1 – P8) · a lead agent · a root mirrored to a GitHub issue. Each is in the
playground and comes back in phase 5 or after, when the loop above is used every day ([`01-review.md`](01-review.md) §3).
