# 3.4 How Vercel does it

```
how Vercel does it
├── fewer tools              seventeen became two, and everything got better
├── files and a shell        put the knowledge in files; let the agent look
├── always-on beats on-call  a small index in every turn beat a skill the agent must open
└── what to take
```

Vercel builds agents for its own use and publishes what it measured. Three of their posts are worth knowing, because each one
is an experiment with numbers, and each one ended with *less*.

## Fewer tools

Their agent **d0** answers questions about the company's data, in Slack, by writing SQL.

| | Before | After |
|---|---|---|
| tools | **17**, each for one job: load the catalog, search the schema, plan the analysis, check the syntax, … | **2**: run a shell command, run SQL |
| the knowledge | given by the tools, with careful prompts | a folder of files the agent reads with `grep`, `cat`, `ls` |

On their five test questions:

| | Before | After |
|---|---|---|
| answered correctly | 4 of 5 | **5 of 5** |
| time | 274.8 s | **77.4 s** |
| tokens | about 102,000 | **about 61,000** |
| steps | about 12 | **about 7** |

Their reading: they had built tools because they did not trust the model to reason, and every tool was a decision made *for*
the model. Their advice: start with the model, a file system and a goal, and add something only when it is proven necessary.

**Their own warning:** it worked "because our semantic layer was already good documentation". With unclear names and missing
descriptions the same change gives faster wrong answers. And the test is five questions: it shows a direction, not a law.

## Files and a shell

The pattern behind it, from a second post: **put what the agent must know into files, in folders with clear names, and give it
a shell.** The agent explores with `ls` and `find`, then reads with `grep` and `cat`, and only what it chose to read enters its
context.

Why it works: models already know these commands well; a search by name is exact; the context is loaded when needed; and you
can read afterwards exactly where it looked. They report one agent going from about $1.00 to about $0.25 a run this way.

It is the *just in time* of [2.1](../2-context/1-why-less-is-more.md), as a design rule.

## Always-on beats on-call

The third experiment asks: how do you teach an agent something it was not trained on? Here: the new APIs of Next.js 16. Each
run was scored by whether the project builds, passes the linter and passes its tests.

| What the agent was given | Passed |
|---|---|
| nothing | 53% |
| a **skill** with the documentation | **53%**: no better |
| the skill, and an instruction to use it | 79% |
| a small **index of the documentation in `AGENTS.md`**, in the context on every turn | **100%** |

Why the skill did nothing: **in 56% of runs the agent never opened it.** A skill is something the agent must decide to load,
and it often does not. The instruction to use it helped, but the exact words mattered a lot: "you MUST use the skill" made the
agent ignore the project; "explore the project first, then use the skill" did better.

The index that won is not the documentation. It is **8 KB** (cut down from 40) of paths into a folder of documentation files,
with one line of advice: prefer what you retrieve over what you remember. Always present, tiny, and pointing at files.

Their reading: an always-on index has no moment where the agent must decide to look. (Their test is on one kind of task with
one setup; skills are still right for a job you start on purpose, like a migration.)

## What to take

| Vercel found | For a task manager of agents |
|---|---|
| fewer, general tools beat many special ones | few verbs. An agent should not have to choose between ten commands that almost do the same |
| the knowledge must already be well written | the plan's quality is the product: a title and a clear line on every task, at every level |
| files and a shell | let the agent read the plan as it reads code: a tree it can walk, one level at a time |
| what must be used, must not be optional | the task's brief comes by a **hook** at the start, not by a skill the agent may open |
| a small index, always there, pointing at the detail | the brief: one screen, and the command for more |
| they measured, with a baseline, and it changed their mind | [part 4](../4-measuring/1-the-words.md) |

Next: [part 4, measuring](../4-measuring/1-the-words.md)

Sources: [We removed 80% of our agent's tools](https://vercel.com/blog/we-removed-80-percent-of-our-agents-tools) · [How to build agents with filesystems and bash](https://vercel.com/blog/how-to-build-agents-with-filesystems-and-bash) · [AGENTS.md outperforms skills in our agent evals](https://vercel.com/blog/agents-md-outperforms-skills-in-our-agent-evals)
