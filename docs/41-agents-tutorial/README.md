# Agents, step by step

A tutorial for one reader: you, before the hooks and the plugin are built into V-NOC. Read it from the top down. Every level is
a few branches; open one, do its steps, come back.

**After it you can:** write a hook and say which event it belongs on · keep an agent's context small on purpose · choose between
one agent, subagents and a team · measure whether a change made the agent better.

```
agents tutorial
├── 1-hooks/                    HOW A PROGRAM OF YOURS RUNS INSIDE THE AGENT'S LOOP
│   ├── 1-what-a-hook-is.md         an event, a program, an answer
│   ├── 2-your-first-hook.md        ▶ do: log every event of a session
│   ├── 3-hooks-that-talk-back.md   ▶ do: give context · refuse an edit · keep it working
│   ├── 4-all-the-events.md         the six you need, then the full list · good habits
│   └── 5-a-plugin.md               ▶ do: the same hooks, packed to install
├── 2-context/                  WHAT THE AGENT READS, AND HOW TO KEEP IT SMALL
│   ├── 1-why-less-is-more.md       the window · why a full one works worse · what fills it
│   ├── 2-state-not-history.md      ▶ do: clear the session, and the work goes on
│   └── 3-subagents.md              ▶ do: a helper with its own window
├── 3-orchestration/            MORE THAN ONE AGENT
│   ├── 1-the-patterns.md           four shapes, what each costs, when to use it
│   ├── 2-a-small-swarm.md          ▶ do: three helpers at once · how to hand out work
│   ├── 3-how-linear-does-it.md     the agent as a teammate: sessions, activities, a delegate
│   └── 4-how-vercel-does-it.md     fewer tools, files and a shell, always-on context
├── 4-measuring/                DID IT GET BETTER?
│   ├── 1-the-words.md              task · trial · grader · outcome · pass rates
│   ├── 2-your-first-benchmark.md   ▶ do: 3 tasks, 2 arms, 3 trials, one table
│   └── 3-reading-the-results.md    noise · the usual mistakes · what to measure for V-NOC
└── try/                        THE SMALL PROJECTS THE ▶ STEPS USE
    ├── 1-log/          a hook that writes every event to a file
    ├── 2-state/        three hooks that keep one task in STATE.md
    ├── 3-plugin/       the same three as a plugin, and the toy project it works on
    ├── 4-swarm/        three files with one bug each, and a helper that finds it
    └── 5-bench/        the benchmark: bench.py, its tasks, a stand-in agent for a free dry run
```

## How to use it

| | |
|---|---|
| **order** | part 1 first, all of it. Then 2, 3, 4. Each part is about an hour |
| **a step** | five minutes of reading, then something to run. A step marked ▶ has a *Do*, a *You should see* and a *Why* |
| **what it costs** | a ▶ step starts Claude Code on a toy folder: a few cents each on an API key, or a little of a subscription. The benchmark is the only one that can cost dollars, and it has a free dry run first |
| **nothing here touches V-NOC** | every example runs inside `try/`. Start `claude` from the folder a step names, not from the repository |
| **you need** | Claude Code (checked with 2.1.325 on 2026-12-20) and `python3`. No `jq`: the hooks here are small Python files |

## What was run, and what was not

The hook scripts were tested by sending them the JSON an event sends; the plugin passes `claude plugin validate`; the benchmark
was run end to end with its stand-in agent. **No step was run with a real model while writing this**, so the first real run of
each is yours. Where a step says *you should see*, it describes what the documentation says will happen: if you see something
else, the documentation of that event (linked at the end of each file) is the judge, and it changes often.

## Where each idea lands in V-NOC

| Here | In V-NOC | Slice |
|---|---|---|
| `STATE.md`, loaded by a `SessionStart` hook | the brief of the task this worktree holds | 1 |
| the handoff note, asked for by a `Stop` hook | `finish` with its note, or `hand-back` | 1 |
| the guard on `Edit` and `Write` | "this node is not in your task": said, not refused, at first | 3 |
| a plugin whose hooks call three small scripts | a plugin whose hooks each call one `vnoc task hook <event>`; all logic in the core | 1 |
| a helper with its own window that returns five lines | a leaf taken in a clean session; a parent taken whole by one agent | later |
| Linear's delegate, and its session that says its own state | `assigned`, the claim, and state read from the code | 1, 4 |
| the benchmark's two arms | the same agent on the same plan, with and without the plugin | after 1 |

The slices are the order agreed for the real test with an agent: 1 work one task · 2 split one level · 3 stay in the plan ·
4 talk while working · 5 two agents.
