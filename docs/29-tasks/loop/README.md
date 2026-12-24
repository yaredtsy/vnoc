# 29 · loop. The agent loop: context, change, the agent's side, measuring

A plan for the part of tasks that an agent lives in. Written 2026-12-21 and 22, after FR1 to FR9, from the user's direction
and the research listed at the end. The user said yes to its order on 2026-12-22, and L0 is done:
L1 is next, written out in [`5-build/2-l1.md`](5-build/2-l1.md); each later slice is written out the same way before it is built. Where it and an older file of this folder differ,
[`../model/00`](../model/00-one-rule.md) still wins, and the list of what this plan replaces is in
[`5-build/1-slices.md`](5-build/1-slices.md) §5.

## The promise

**An agent starts any task from a small, exact context that the store computes; a change is said once and reaches only the
tasks it concerns, each when someone next takes it; and when a task closes, you can read what it was given and what it cost.**

## The one idea

> **A task is exactly what its brief shows: its words, and the messages it kept.**

| So | Is |
|---|---|
| **context** | the brief: computed from the store, with a size and a source for every line |
| **change** | a message: a note that was passed on. Appended to the tasks someone named, never an edit of them. Each task answers it once, and it stops where it does not concern |
| **cost** | the size of the brief, which the core knows, and what the agent spent after reading it, which is measured. Reported, never limited |

Nothing here adds a kind of task, a rule by depth, or a task made by the core. Nothing here checks or refuses: first what
works, then what is better. The core stays small; how agents run and work together (one level at a time, an agent for each
job) is a choice on top of it.

## The tree

```
loop
├── 1-context/              WHAT AN AGENT IS GIVEN
│   ├── 1-the-brief.md          state in: seven parts, its size by part, a source for each line
│   ├── 2-the-graph.md          the plan as a graph: the path between two tasks · what travels on an edge
│   └── 3-zoom-and-pages.md     four levels, one at a time · a page for people at every level
├── 2-change/               WHEN SOMETHING CHANGES
│   ├── 1-messages.md           a note passed on · to the tasks someone names · a copy for each · one answer · where it came from · a request
│   └── 2-cases.md              seven cases on Miniblog, each counted
├── 3-agent/                THE AGENT'S SIDE
│   ├── 1-verbs-and-output.md   ten verbs · what a command prints
│   ├── 2-writing-a-plan.md     one level at a time · as far as needed · two short forms
│   ├── 3-hooks.md              the plugin: six hooks, each one command · who is this: a session's name, no place
│   ├── 4-skills.md             three skills · what goes in a hook and what in a skill
│   └── 5-agents-and-roles.md   later: agents in the configuration · planner, writer, reviewer · one job, one fresh agent
├── 4-measure/              WHAT IT COST, AND DID IT HELP
│   ├── 1-the-ledger.md         context given · spend by phase · where each number comes from
│   ├── 2-report-and-benchmark.md   the report of a task · the benchmark of the tool
│   ├── 3-the-first-runs.md     a real agent on Miniblog: what held, what was missing, how it is watched
│   └── 4-the-trial.md          Haiku, Sonnet and Opus, with the tool and without: what it gave, what it did not, what comes before a release
└── 5-build/                THE ORDER
    ├── 1-slices.md             three phases, L0 to L9, each slice ending with a real agent and a number
    └── 2-l1.md                 L1, written out: fifteen commits, the ground first
```

## What you said, and where it is

| You said | In this plan |
|---|---|
| general first, then slowly divide; graph logic, the shortest path | the brief opens with the path from the top, one line a level. The way between two tasks is up to the lowest task above both, then down: computed, never searched ([`1-context/2`](1-context/2-the-graph.md)) |
| a change is a message, appended like a conversation; not an edit, and not a number | a message is a note that was passed on. Each task has its own log; a message is a line added to it ([`2-change/1`](2-change/1-messages.md) §2) |
| in the first build the agent reads the outline and sees who needs the update; a task another session holds is notified | a message goes to the tasks someone names. A free task may also be edited; a task in hand by another session is only passed a message, and its holder gets a line at its next prompt (§3) |
| level by level (the parent decides where it goes, never to a sibling) is a choice: it changes how agents run and work together, and the core is the same | two ways to choose, one core: a copy on each task named, and its answer. A need (*add comment needs add post*) is a hint in both (§3) |
| messages are copied; shared at the parent, branched after it | each task a message reaches has its own copy and its own conversation under it; a copy points at what it was passed from (§4) |
| if it does not concern a task, dismiss it; do not go over everything | one answer: *kept* or *not mine*. *Not mine* stops it: nothing under that task is asked (§5) |
| how to see where a change began, and get all of it | one line in the brief; `vnoc task thread` prints the chain back to the origin (§7) |
| it must be stored, in case the session is lost | every step is a line in a task's log. A copy with no answer is shown to whoever next takes that task (§8; [`2-change/2`](2-change/2-cases.md) §5) |
| a leaf may propose a change, or find an edge case | the same message, passed up ([`2-change/2`](2-change/2-cases.md) §4) |
| no worktree in any state | a task is held by a session's name. No folder, worktree or branch is part of who holds what ([`3-agent/3`](3-agent/3-hooks.md) §4) |
| no automatic done: the code cannot say whose change it was | `finish` makes a leaf done. Marks read from the code are a later tightening ([`3-agent/1`](3-agent/1-verbs-and-output.md) §1; L9) |
| no kind `list`, no array form | both gone. The same small change in many places is a parent with a leaf for each ([`3-agent/2`](3-agent/2-writing-a-plan.md) §3) |
| no token budget: a report or a stat only | the size of a brief is counted by part and by source, and nothing is cut or refused because of it ([`1-context/1`](1-context/1-the-brief.md) §3) |
| for any task: how much context, and a report: tokens for planning, updating, finishing | the ledger: the brief's size from the core; spend by phase (planning · updating · working) from the agent's program; one report, added up to every parent ([`4-measure/1`](4-measure/1-the-ledger.md)) |
| the first version is the Claude Code you already use: you ask, it does everything; one session, or two in two worktrees. You use it for your own work at that stage. First what works, then optimise | three phases: the agent you already use · an agent for each job · better together. From L2 on, V-NOC's own slices are planned and worked in the tool ([`5-build/1`](5-build/1-slices.md)) |
| later: agents in the configuration (id, name, icon, prompt, description) and roles (planner, reviewer, writer), set on a task, the nearest used; each does one job with a clear context | [`3-agent/5`](3-agent/5-agents-and-roles.md): a role is a line on a task; a job is one task and one role; a fresh agent for each job |
| hooks and a plugin, tested with a real agent, built in steps | six hooks, each `vnoc task hook <event>`; every slice ends with you watching an agent ([`3-agent/3`](3-agent/3-hooks.md)) |
| a task can have an HTML page, animated, so a person learns as the plan unfolds | a page at any level, drawn by an agent on request ([`1-context/3`](1-context/3-zoom-and-pages.md)) |
| git keeps the history, V-NOC keeps the messages | of the project's code: git answers *what changed*; the claims, the log and the messages answer *who holds it, who must know, and did they answer*. A commit names its task ([`5-build/2`](5-build/2-l1.md), commit 8d). Of the plan itself V-NOC keeps both: a document's old text is kept beside it, with no git (commit 11) |
| an easy way for an agent to add many tasks | `split` for one level; a search piped into `add` ([`3-agent/2`](3-agent/2-writing-a-plan.md) §3) |
| skills | three, short. What must happen is a hook; how to do it well is a skill ([`3-agent/4`](3-agent/4-skills.md)) |

## Still open

Each has my pick. None is made. The order, the answer to a message, the edit of a free task, the search piped into `add`,
the check at `finish` and the reminder on stop are decided, and are in the files. Nothing here is needed by L1.

| # | Question | My pick | Needed by |
|---|---|---|---|
| 1 | An edit of a task's words: who sends it on | **the editor.** The answer of `edit` says where it could go; `--quiet` says nowhere. The core sends nothing alone | L3 |
| 2 | A message that reaches a finished task | **it goes to you**, in *Your turn*: reopen for a round, or *not mine* | L3 |
| 3 | Where spend is measured from, in phase 1 | **the status line for cost by phase; telemetry events for tokens by kind.** Both switched on by `vnoc agent install`; *not measured* where neither is on. In phase 2 a run of one job gives it exactly | L4 |
| 4 | A page for people at a level | **on request** (`vnoc task explain <id>`), or by a kind; never by default | L2 |
| 5 | What the role `writer` covers: the code of a leaf, or documents too | asked again when roles are built | L6 |

## Research this plan rests on

| Source | What it gave |
|---|---|
| rustc's red-green algorithm; Salsa | nothing is looked at until it is needed; what is not concerned stops everything built on it: [`2-change/1`](2-change/1-messages.md) §1 |
| Anthropic, *Effective harnesses for long-running agents* | state between sessions is files with a fixed shape; a routine at the start of every session; one piece at a time |
| Anthropic, *Harness design for long-running apps* | a clean start with a handoff against a summary in place; a planner, a builder and a judge as separate agents; "every component in a harness encodes an assumption about what the model can't do": so each hook is measured, and removed when it stops paying |
| Anthropic, *Writing tools for agents* | few verbs; short answers by default; errors that say the next step |
| ADaPT (as-needed decomposition) | split only when the worker cannot do it; plans of 3 to 5 steps; a detailed plan made early cascades its mistakes |
| RAPTOR · GraphRAG | a tree of summaries answers questions at the right level; the task tree is one, written by the planner |
| Aider's repository map | choose context by ranking a graph |
| Vercel's two experiments · Linear's agent sessions | [`../../41-agents-tutorial/3-orchestration`](../../41-agents-tutorial/3-orchestration/4-how-vercel-does-it.md) |
| Claude Code's documentation of hooks, skills, the status line and monitoring (read 2026-12-20 and 21) | [`3-agent/3`](3-agent/3-hooks.md), [`3-agent/4`](3-agent/4-skills.md), [`4-measure/1`](4-measure/1-the-ledger.md) |

Links: [red-green](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation.html) · [Salsa](https://salsa-rs.github.io/salsa/reference/algorithm.html) · [effective harnesses](https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents) · [harness design](https://www.anthropic.com/engineering/harness-design-long-running-apps) · [writing tools for agents](https://www.anthropic.com/engineering/writing-tools-for-agents) · [ADaPT](https://arxiv.org/abs/2311.05772) · [RAPTOR](https://arxiv.org/abs/2401.18059) · [GraphRAG](https://arxiv.org/abs/2404.16130) · [Aider's repo map](https://aider.chat/docs/repomap.html) · [skills](https://code.claude.com/docs/en/skills) · [monitoring](https://code.claude.com/docs/en/monitoring-usage) · [status line](https://code.claude.com/docs/en/statusline)
