# 2.1 Why less is more

```
why less is more
├── the window          everything the model reads, sent again on every turn
├── a full window       works worse, and costs more
├── what fills it       seven things, and which are yours to cut
└── the one aim         the smallest set of words that is enough
```

## The window

The **context** is every word the model reads before it writes: the system instructions, the tools it has, your `CLAUDE.md`,
the whole conversation so far, and every file and every command's output it has seen.

Two facts decide everything else:

| Fact | So |
|---|---|
| **the whole conversation is sent again on every request** | a session that is 100,000 tokens long pays for 100,000 tokens on each new turn (less with caching, never nothing) |
| **the model has no other memory** | what is not in the window, or in a file it reads, does not exist for it |

## A full window works worse

Anthropic's name for it is **context rot**: as the window fills, the model gets worse at finding and using what is in it. They
describe context as "a finite resource with diminishing marginal returns", and an **attention budget**: every new token takes a
little attention from every other one. It is a slope, not a cliff. Current models have a window of a million tokens, so you
rarely run out. You get a worse agent long before you get a full one.

So the aim is not "fit it in". It is, in their words: **find the smallest possible set of high-signal tokens** that makes the
right result most likely.

## What fills it

| In the window | How big | Yours to cut? |
|---|---|---|
| Claude Code's own instructions and tools | fixed | no |
| `CLAUDE.md` and rule files | read **every session** | **yes. Keep it under 200 lines.** The test for each line: could Claude find this by reading the code, and would it look? Then leave it out |
| names and descriptions of every skill, plugin and MCP tool | every turn | yes: switch off what you do not use |
| what a hook says | each time it speaks | yes: you wrote the hook |
| the conversation | grows with every turn | yes: `/clear` between tasks ([next step](2-state-not-history.md)) |
| **files read and command output** | **the biggest part, by far** | yes: a helper with its own window ([step 3](3-subagents.md)); a hook that cuts a long output |
| the model's own thinking | billed as output | a little: `/effort` |

Type `/context` in any session: it shows what is using the window right now.

Two numbers from Claude Code's own cost page, to know the scale:

- about **$13 for a developer on an active day**, and under $30 for nine of ten; $150 to $250 in a month.
- a hook that cuts a 10,000-line test log to its error lines takes that tool's result "from tens of thousands of tokens to
  hundreds".

## Just in time

The second idea, after "small": **do not load what might be needed. Give the agent a way to fetch it.** A file path costs ten
tokens; the file costs ten thousand. Claude Code works this way itself: `CLAUDE.md` is loaded at the start, and everything else
is found with a search when it is needed.

A good task brief does both. What the worker surely needs is in it. What it might need is named, with the command that shows
it. V-NOC's brief is built on this: one screen, and a line `MORE` that says what to ask next.

## What this means for a task manager

| A task manager can | By |
|---|---|
| start every task from a small, exact context | a brief made from the store, put in front of the agent by a `SessionStart` hook |
| keep the plan out of the window | one line for every task above this one; the rest by a command |
| make the window disposable | everything worth keeping is written to the store before the session ends |

Next: [2. State, not history](2-state-not-history.md)

Sources: [Effective context engineering for AI agents](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents) · [Best practices](https://code.claude.com/docs/en/best-practices) · [Manage costs](https://code.claude.com/docs/en/costs)
