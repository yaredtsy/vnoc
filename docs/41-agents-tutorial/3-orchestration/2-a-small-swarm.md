# 3.2 A small swarm ▶

```
a small swarm
├── do                  three helpers, one file each, at the same time
├── handing out work    four things every job needs
├── how it goes wrong   and what was done about it
└── agent teams         what they add, and when to try them
```

## Do

`try/4-swarm` has three small files. Each has exactly one bug. A helper, `bug-finder`, reads one file and answers in three lines.

```bash
cd docs/41-agents-tutorial/try/4-swarm
claude
```

Type:

`Check a_prices.py, b_dates.py and c_names.py for bugs. Use one bug-finder subagent per file, all three at the same time. Then give me one table: file, line, bug, fix.`

*You should see:* three subagents start together, and one table at the end. The bugs:

| File | The bug |
|---|---|
| `a_prices.py` | the discount is given in percent and used as a fraction: `10` takes off ten times the total |
| `b_dates.py` | a leap year is not every fourth year: 1900 was not one |
| `c_names.py` | two spaces in a row give an empty word, and `word[0]` fails |

*Why this is the right shape here:* three files that have nothing to do with each other. Wide work. Each helper reads one file
in its own window, and the lead reads nine lines.

**Then compare.** Type `/clear`, then: `Check a_prices.py, b_dates.py and c_names.py for bugs. Do not use subagents.` Look at
`/context` after each way. On three tiny files the plain way is cheaper and just as good. That is the lesson: the swarm pays
when the files are many or large, and not before.

## Handing out work

A helper knows only what its job says. Anthropic found that a short job ("research the semiconductor shortage") made helpers do
the same work twice and leave gaps. Every job needs four things:

| A job needs | In the prompt above |
|---|---|
| **the objective** | find the one bug |
| **the form of the answer** | three lines; then one table |
| **which tools and sources** | the helper's file says: read only, this one file |
| **where the job ends** | one file each; "do not guess"; no style problems |

And the lead needs a sense of size. Anthropic gives theirs these numbers:

| The question is | Helpers | Tool calls each |
|---|---|---|
| one simple fact | 1 agent, no helpers | 3 to 10 |
| a direct comparison | 2 to 4 | 10 to 15 |
| complex research | more than 10 | |

## How it goes wrong

What Anthropic saw in their own system, before they fixed the prompts:

| It went wrong | What helps |
|---|---|
| fifty helpers for a simple question | a rule of size, like the table above |
| two helpers doing the same thing; a part nobody did | jobs with edges: what is yours, what is not |
| helpers that go on when they already have the answer | "stop when…" in the job |
| helpers that bury each other in updates | answers only at the end, and short |
| each summary loses a little, and the lead works from summaries | let a helper write its full result to a file, and return the path |
| one failure early, and everything after it is built on it | check at each step; be able to start again from the last good step, not from the beginning |

## Agent teams

A **team** is the next shape: several full Claude Code sessions, one of them the lead, with a shared list of tasks and messages
between the teammates. It is experimental and switched off; `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1` switches it on.

| | Helpers (subagents) | A team |
|---|---|---|
| talk | only to the one that started them | to each other |
| who coordinates | the lead | themselves, with a shared task list |
| best for | a job where only the result matters | work that needs discussion |
| tokens | lower | higher: every teammate is a whole session |

The documentation's own advice: 3 to 5 teammates, 5 or 6 tasks each, **each with its own files**, and start with reading work
(a review, research, hunting one bug with competing ideas). One team per session; a team cannot be resumed; none is started in
a run with no person.

Read this once, and come back to it after V-NOC's slice 5. A team's shared task list is a small version of what V-NOC is; the
interesting question is what a task list that knows the code adds to it.

Next: [3. How Linear does it](3-how-linear-does-it.md)

Sources: [How we built our multi-agent research system](https://www.anthropic.com/engineering/multi-agent-research-system) · [Agent teams](https://code.claude.com/docs/en/agent-teams) · [Create custom subagents](https://code.claude.com/docs/en/sub-agents)
