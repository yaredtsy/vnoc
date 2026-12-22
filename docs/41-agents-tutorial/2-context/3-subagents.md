# 2.3 Subagents ▶

```
subagents
├── what one is          another Claude, with a clean window, that returns a few lines
├── do                   ask the plugin's reviewer to look at a change
├── the file             a header and a prompt
└── when, and when not
```

## What one is

A **subagent** is a second Claude that the first one starts for one job. It has **its own window**, empty at the start. It does
the job, reads whatever it needs, and gives back **only its final answer**. Everything it read stays in its window and is
thrown away.

```
 the main session                                a subagent
 ┌──────────────────────────────┐   the job      ┌──────────────────────────────┐
 │ your conversation            │ ─────────────▶ │ a clean window               │
 │                              │                │ reads 14 files, 30,000 tokens │
 │ + 5 lines                    │ ◀───────────── │ answers in 5 lines           │
 └──────────────────────────────┘   the answer   └──────────────────────────────┘
```

| It starts with | It does not have |
|---|---|
| its own instructions (the file below) | your conversation |
| the job, as the main session wrote it | what the main session read |
| the project's `CLAUDE.md`, and the folder it is in | any memory of earlier subagents |

So **the job description is everything.** A subagent told "check the tests" knows nothing about which tests, or why.

## Do

```bash
cd docs/41-agents-tutorial/try/3-plugin/project
sh ../../reset.sh
claude --plugin-dir ../state-keeper
```

Type `go` and let it finish the task. Then type:

`Use the reviewer subagent to review the change.`

*You should see:* a line that the subagent started, then at most five lines back: does the change do what the task says, was
anything else changed, one risk.

*Why:* `agents/reviewer.md` in the plugin defines it. It has only the tools `Read`, `Grep` and `Glob`, so it cannot edit: a
reviewer that cannot change the code can only tell you about it. It runs on a small, cheap model, because reading one small
change needs no more.

Now type `/context`. The review cost the main window a few lines, whatever the reviewer read.

## The file

A subagent is one Markdown file: a header, then its instructions.

```markdown
---
name: reviewer
description: Reviews the change made for the task in STATE.md. Use after the task's check passes and before the handoff note is written.
tools: Read, Grep, Glob
model: haiku
---

You review one small change. Read STATE.md for the task, then the files it lists.

Answer in at most five lines: …
```

| Field | Says |
|---|---|
| `name`, `description` | the two that are required. **The description is how Claude decides to use it**: write when to use it, not what it is |
| `tools` | the tools it may use. Leave it out and it has all of them |
| `model` | `haiku`, `sonnet`, `opus`, or `inherit`. A simple job on a small model costs a fraction |
| `maxTurns`, `permissionMode`, `skills`, `hooks`, `isolation: worktree`, … | more control, when you need it |

| Where the file is | Who has it |
|---|---|
| `.claude/agents/` in a project | that project |
| `~/.claude/agents/` | all your projects |
| `agents/` in a plugin | whoever switches the plugin on |

You call one by asking for it ("use the reviewer subagent"), or Claude starts one itself when a description fits. Claude Code
has some built in: `Explore` (searches a codebase, read-only), `Plan`, `general-purpose`.

## When, and when not

| Use a subagent when | Do it in the main session when |
|---|---|
| the job reads a lot and you need little of it: a search, a full test run, a log | you will go back and forth about it |
| you want a look that is not shaped by your conversation: a review | the next step needs everything the job read |
| the job needs fewer rights than you have: read only | it is a quick, small change |
| several jobs do not depend on each other, and can run at once ([part 3](../3-orchestration/1-the-patterns.md)) | each job needs the result of the one before |

| Cost | |
|---|---|
| every subagent spends its own tokens, on top of yours | it counts against the same limits |
| a fresh subagent must find its own way in the project | so it can be slower than doing the thing yourself |
| ten subagents that each return a page fill the main window | ask for short answers, in the subagent's own instructions |

A subagent can start subagents (three levels deep by default). Resist it: every level is another summary of a summary.

Next: [part 3, orchestration](../3-orchestration/1-the-patterns.md)

Sources: [Create custom subagents](https://code.claude.com/docs/en/sub-agents) · [Best practices](https://code.claude.com/docs/en/best-practices) · [Effective context engineering for AI agents](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents)
