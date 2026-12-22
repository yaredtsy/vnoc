# 3.1 The patterns

```
the patterns
├── four shapes          one agent · a lead with helpers · a team · a pipeline you script
├── what each costs      in tokens, measured
├── which work fits      wide work, not deep work
└── the rule             start with one agent
```

"Orchestration" means: more than one agent, and something that decides who does what. A "swarm" is the same word with more
agents in it. There are four shapes worth knowing.

## Four shapes

```
 1 one agent            2 a lead with helpers        3 a team                    4 a pipeline you script

   ┌───────┐              ┌───────┐                    ┌───────┐                   your program
   │ agent │              │ lead  │                    │ lead  │                   ├─ run agent on task 1
   └───────┘              └─┬─┬─┬─┘                    └─┬─┬─┬─┘                   ├─ run agent on task 2
                            │ │ │   job ↓  answer ↑      │ │ │                     └─ check, then task 3
                          ┌─┘ │ └─┐                    ┌─┴─┴─┴─┐  a shared list
                          h   h   h                    t ↔ t ↔ t  of tasks, and
                                                                  messages
```

| | Who decides | The agents talk | In Claude Code |
|---|---|---|---|
| **1 one agent** | the agent | — | a normal session |
| **2 a lead with helpers** | the lead: it plans, hands out jobs, puts the answers together | only up and down: a job, an answer | subagents ([2.3](../2-context/3-subagents.md)) |
| **3 a team** | the lead assigns, or teammates take tasks themselves from a shared list | with each other, directly | *agent teams*: experimental, off by default |
| **4 a pipeline you script** | your program, in code | through files your program passes on | `claude -p "…"` once per step ([part 4](../4-measuring/2-your-first-benchmark.md) uses it) |

Shape 4 is the one most people forget. It has no model deciding the order, so it does the same thing every time. When you
already know the steps, write them down as a program.

## What each costs

Measured by the people who run them:

| Shape | Tokens | Source |
|---|---|---|
| a chat | 1× | |
| one agent | about **4×** a chat | Anthropic, on their research system |
| a lead with helpers | about **15×** a chat | the same |
| a team | about **7×** a single session, with teammates in plan mode; it grows with each teammate | Claude Code's cost page |

What they got for it: on research questions, a lead with helpers did **90.2% better** than the same lead alone, and how many
tokens were spent explained **80%** of the difference between good and bad runs. More agents worked there because more agents
read more, in separate windows.

So multi-agent is a way to **spend more tokens on a problem than fit in one window**. It pays when the problem is worth it and
can use them.

## Which work fits

| Fits | Does not fit |
|---|---|
| **wide** work: many directions that do not depend on each other. Research, a review of twelve files, a search in five places | **deep** work: each step needs the result of the one before |
| more to read than one window holds | work where every agent needs the same context |
| a task valuable enough for 15× | a small change |

Anthropic's own words on code: "most coding tasks involve fewer truly parallelizable tasks than research", and agents are not
yet good at coordinating with each other while they work. Two agents editing one file is the usual way it goes wrong.

This is why a plan that knows **which code each task touches** matters. Two tasks that touch different code are wide work: they
can run at once. Two that meet on one function are not. V-NOC computes that from the plan, before anyone starts.

## The rule

**Start with one agent. Add a helper when the main window fills with reading. Add a second worker when two pieces of the plan do
not meet. Write a pipeline when you know the steps.** A team is for work that needs discussion: try it last.

| You see | Then |
|---|---|
| the main session spends its window on searches and test output | helpers, for the reading |
| the plan has pieces that touch different code | one agent per piece, each in its own worktree |
| the same five steps, every time | a script that runs `claude -p` for each |
| agents waiting for each other, or redoing each other's work | fewer agents |

Next: [2. A small swarm](2-a-small-swarm.md)

Sources: [How we built our multi-agent research system](https://www.anthropic.com/engineering/multi-agent-research-system) · [Manage costs](https://code.claude.com/docs/en/costs) · [Agent teams](https://code.claude.com/docs/en/agent-teams)
