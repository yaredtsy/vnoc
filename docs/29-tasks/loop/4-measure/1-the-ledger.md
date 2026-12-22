# 29 · loop 4.1. The ledger

```
the ledger
├── 1. context given       what a task makes an agent read: computed by the core
├── 2. spend, by phase     planning · updating · working · reviewing: measured from the agent's program
├── 3. where a number comes from    four sources, and what each can say
└── 4. what is never guessed
```

Two different things are counted, and they must not be mixed. **What a task gives an agent to read** is a fact of the plan:
the core computes it, exactly, for every task, before anyone works. **What an agent spent** is a measurement taken from the
agent's own program, and exists only where that program reports it.

## 1. Context given

The size of a task's brief, by part ([`../1-context/1-the-brief.md`](../1-context/1-the-brief.md) §4). An estimate in tokens:
characters divided by four.

```
 vnoc task show k8c2 --size

 2.3 + add_comment          1,210 tokens (est.)
   path            60      3 levels
   task           100      kept messages 30 (1)
   context        240      2 reads · the notes of 1 node
   from above     620      conventions.md 540 (Miniblog) · feature 80 (kind)
   beside          60
   for you         10
   more            40
 if opened   skill vnoc-tasks:work  +700 · docs/api-style.md  +2,900 (named, not printed)
```

| Rule | Why |
|---|---|
| **it is a parent's too, added up**: for the leaves under it, the median, the largest, and the source that weighs most | *"under add comment a leaf is given 1,200 tokens; 540 of them are `conventions.md`"*: one document, marked `always` at the top, is paid for by every leaf of the project. This is how you see it |
| **`plan`'s answer has it** for the plan being written | the planner sees what its plan costs to read, before you do |
| **it is a number to read, and no more**: nothing is cut, refused or warned because of it | a report, not a guardrail |
| **kept messages are counted apart**, inside the task's part | a task that has gathered many is seen, and can be folded ([`../2-change/1-messages.md`](../2-change/1-messages.md) §5) |
| ***if opened* is listed apart**: a skill the brief names, a document it points at | they are not in the context until the agent opens them. Their size says what opening costs |
| what is outside the brief is not counted: the agent program's own instructions, your `CLAUDE.md`, other plugins | not ours to count. `/context` in the session shows the whole window |
| it is computed, so it needs no agent, no plugin and no setting | built first, in L1 |

## 2. Spend, by phase

What an agent spent on one task, split by what it was doing.

| Phase | From | To | Is |
|---|---|---|---|
| **planning** | a draft is taken | its split is sent | turning a draft into its next level |
| **updating** | a task is taken with a new message in FOR YOU | its answer, and the passing on | reading a change and deciding what it concerns: the cost of keeping the plan true ([`../2-change/1-messages.md`](../2-change/1-messages.md)) |
| **working** | a leaf is taken, or the check is answered | `finish`, or `hand-back` | the work itself. Each round of a reopened leaf is counted apart |
| **reviewing** | a review job is taken | pass, or send back | an agent as a reviewer, when that is built |
| **explaining** | `explain` is taken | the page is saved | a page for people |

**The verbs are the borders.** A session holds one task at a time; so what a session spends between two verbs belongs to one
task and one phase. No agent is asked to report anything, and no place is part of it.

It is kept as a record in the task's log, written when a phase ends:

```json
{"type":"spend","id":"e21","by":"vnoc","at":"2026-12-21T10:58:44Z","phase":"working","round":1,"who":"claude-A","model":"claude-sonnet-5-5","turns":14,"seconds":412,"cost_usd":0.62,"tokens":{"input":18400,"output":6100,"cache_read":212000,"cache_write":31000},"helpers":{"cost_usd":0.08},"source":"telemetry"}
```

| Rule | Why |
|---|---|
| **a parent's spend is its children's added up, and its own**: what was spent planning the parent itself, and answering the messages on it | line 3 of the rule. *What did add comment cost* has an answer at every level |
| helpers started by the agent (subagents) are counted to the same task, and shown apart | a task that was cheap for the main agent and dear in helpers should say so |
| spend with no task in hand is counted to nobody, and shown once for the project: *outside tasks* | it is real money, and it is the number that says how much work goes around the plan |
| a key that is not known is left out of the record, never written as `0` | §4 |

## 3. Where a number comes from

Four sources. Each exists today in Claude Code, and the first, third and fourth were checked on the real program in L0
([`../5-build/1-slices.md`](../5-build/1-slices.md) §3).

| Source | Gives | Needs | Good for |
|---|---|---|---|
| **a run with no person** (`claude -p --output-format json`) | for the whole run: `total_cost_usd`, `num_turns`, `duration_ms` | nothing: it is the run's own answer | the benchmark. Exact. **A run that resumes a session gives the total of the whole session, not of the run**: take the difference |
| **one job, one run** (later: [`../3-agent/5-agents-and-roles.md`](../3-agent/5-agents-and-roles.md) §4) | the same answer, and the run did one job of one task | `vnoc task run` | **every phase, exactly, with no other source.** When each job is a fresh agent, the ledger needs nothing else |
| **the status line** | on every refresh, for the session so far: `cost.total_cost_usd`, the durations, the model, how full the window is (`context_window.used_percentage`) | the status line set to `vnoc task statusline`; a person who has their own calls ours from it | cost by phase: the hook at each border reads the last value and takes the difference. No server. It refreshes about once for each answer of the model, and starts again from 0 after `/clear` |
| **telemetry** (OpenTelemetry events) | for every request to the model: `input_tokens`, `output_tokens`, `cache_read_tokens`, `cache_creation_tokens`, `cost_usd`, the model, the session, the prompt it belongs to (`prompt.id`), and whether a helper or a skill made it | telemetry switched on in the **user's** settings (a project's settings may not set where it is sent), and the core listening on this machine | tokens by kind; helpers apart; which skill was opened (`skill_activated`) |

| Rule | Why |
|---|---|
| `vnoc agent install` offers to switch each on, and says what it changes: the status line, four lines of environment in your user settings | they are your settings |
| the status line also **shows** the task: `2.3 add_comment · window 41% · $0.62` | the number is in front of you while the agent works |
| **from telemetry the core keeps only the numbers, the model, the session, the prompt and the skill's name** | the events also carry your account's email and ids: they are dropped when read, and never written |
| a skill's own name is in the events only with `OTEL_LOG_TOOL_DETAILS=1`; without it every skill is `custom_skill` | that setting may put more of a tool's input in the events: the core drops the rest |
| **the session's model is read here, with the spend**, from telemetry or the status line. It is not stored for a session | only the ledger needs it, and it can change in the middle of a session |
| a hook is not a source: no hook is told what was spent | checked in the documentation of 2026-12-21 |
| the conversation's own file is not a source | its form is not documented |
| another agent program has its own sources, or none | the record says which, or the task says *not measured* |

## 4. What is never guessed

| | |
|---|---|
| **a missing number is shown as missing** | *spend: not measured (no telemetry in this session)*. Never `0`, never an estimate from the brief's size |
| **context given is always there** | it does not depend on the agent |
| **an estimate says it is one** | every size of a brief ends in `est.` |
| **cost is the agent program's own figure** | a list price worked out on the client. On a subscription it is what the work would have cost, not what you paid |

Next: [`2-report-and-benchmark.md`](2-report-and-benchmark.md)

Sources: [Monitoring usage](https://code.claude.com/docs/en/monitoring-usage) · [Customize your status line](https://code.claude.com/docs/en/statusline) · [Run Claude Code programmatically](https://code.claude.com/docs/en/headless)
