# 29 · loop 3.5. Agents and roles

```
agents and roles
├── 1. an agent, in configuration    an id, a name, an icon, a description, a prompt
├── 2. three roles                   planner · writer · reviewer: the jobs the loop already has
├── 3. the nearest one above         a role set on a task holds for everything under it
├── 4. one job, one fresh agent      the context of a job is its brief, and it ends with the job
└── 5. what must be true now         so that this is cheap to add
```

**Not the first build.** The first build is the agent you already use: any session does any job, and may read any task. This file is where that
goes next (phase 2 of [`../5-build/1-slices.md`](../5-build/1-slices.md)), written now so that nothing built before it is in
its way.

## 1. An agent, in configuration

An agent is a table of `.vnoc/vnoc.toml`, beside the kinds. Yours to write and to change; the core has none of its own.

```toml
[tasks.agent.planner]
name        = "Planner"
icon        = "git-branch"
description = "turns a draft into its next level; decides where a message goes"
prompt      = "You plan one level at a time. Two to five parts, each a title and a description…"
program     = "claude"            # which agent program starts it
model       = "claude-opus-5-5"

[tasks.agent.coder]
name        = "Coder"
icon        = "code"
description = "writes the one node of a leaf, and its test"
prompt      = "…"
program     = "claude"
model       = "claude-sonnet-5-5"
```

| Key | Is |
|---|---|
| the id (`planner`) | what a task and the log name. A session started as this agent is named from it (`planner-A`) ([`3-hooks.md`](3-hooks.md) §4) |
| `name` · `icon` · `description` | what you see on screen, and what another agent reads to know who this is |
| `prompt` | this agent's own instructions, a text or a file (`prompt-file`). It is given with every job, before the brief |
| `program` · `model` | how it is started ([`../../model/10`](../../model/10-later.md) §7). Not in what you described; added because a run needs them |

## 2. Three roles

A role is not a new thing. **It is one of the jobs the loop already gives out**, named so that an agent can be set for it.

| Role | Its jobs | Counted in the ledger as |
|---|---|---|
| **`planner`** | split a draft into its next level · answer a message on a parent, and pass it on · draw a page of a level | planning · updating · explaining |
| **`writer`** | work a leaf · answer a message on a leaf. *What `writer` covers, the code of a leaf or documents too, is settled when this is built* | working · updating |
| **`reviewer`** | review a task that says `review = true` | reviewing |

So **a job is one task and one role**, and `next` gives one job: *split add comment (planner)*, *work 2.3 (writer)*, *answer the
message on the api (planner)*. The roles are the phases of [`../4-measure/1-the-ledger.md`](../4-measure/1-the-ledger.md) §2:
what a role cost is already counted.

## 3. The nearest one above

```toml
[tasks]                     # the project
planner  = "planner"
writer   = "coder"
reviewer = "reviewer"
```

```toml
# the task "the migrations", or a kind
writer = "db-coder"
```

| Rule | Why |
|---|---|
| **a role is a line on a task, and it holds for everything under it**; the nearest one above a task is used | line 4 of the rule ([`../../model/00`](../../model/00-one-rule.md)): nothing new |
| a kind may set it, like any line of a task: every `migration` is written by `db-coder` | kinds are how a project names its ways |
| no line anywhere: the job goes to whoever asks for it | the first build, unchanged |
| `assigned` stays what it is: *this one task is done by this one*. A role says who does **a kind of job** under a task | one names a person or an agent for a task; the other names an agent for a job |

## 4. One job, one fresh agent

> **An agent is started for one job, is given that job's brief, and ends when the job ends.**

| What it gives | |
|---|---|
| **context does not pile up** | a planner that split one level never carries that into the next. Every job starts from the brief, which is small and computed |
| **the state is the store, wholly** | nothing is remembered between jobs, so nothing can be lost between them |
| **a message can go level by level** | each level's planner answers the copy on its task and passes it one step. A way of running, with the same core as passing it directly ([`../2-change/1-messages.md`](../2-change/1-messages.md) §3) |
| **spend is exact** | one run did one job of one task: the run's own total is that job's cost, with no other source ([`../4-measure/1-the-ledger.md`](../4-measure/1-the-ledger.md) §3) |
| **a model for each role** | planning on a larger model, leaves on a smaller one |

How it runs, on Claude Code:

| Way | Is |
|---|---|
| **`vnoc task run`** | a loop of the core: ask `next` for a job; start that agent with no person (`claude -p --agent <id>`, with the plugin); the hook at its start gives the brief; it ends at `finish`, at an answer, or at `hand-back`; the next job. You watch the tree, not a conversation |
| **inside a session you are in** | the session is the one that hands out: `next` names the job and its agent, the session starts that agent as a helper, and the helper's own start hook gives it the brief. The helper's words do not stay in the session |
| **`vnoc agent install`** | writes each agent of the configuration in the program's own form (for Claude Code, a file in `.claude/agents/`), so both ways find it |

A job that is too large for one fresh agent says so (`hand-back --why too-big`) and becomes a split: a planner's job. That is
the depth of the plan fitting the worker ([`2-writing-a-plan.md`](2-writing-a-plan.md) §2).

## 5. What must be true now

Three things in the first build, each already in this plan, make this an addition and not a rewrite:

| Now | So that later |
|---|---|
| a task is held by **a session's name**, never by a place ([`3-hooks.md`](3-hooks.md) §4) | the name is made from an agent's id |
| `next` gives **a job**: a task, and what to do with it (work · split · answer) | the job gets its role, and the role its agent |
| **nothing depends on what a session remembers**: every verb writes; the brief is computed | a fresh agent for each job loses nothing |

Next: [`../4-measure/1-the-ledger.md`](../4-measure/1-the-ledger.md)
