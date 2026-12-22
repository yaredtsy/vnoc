# 1.1 What a hook is

```
a hook
├── an event      something happens in the agent's loop
├── a program     Claude Code runs yours, and gives it the event as JSON
└── an answer     your program's exit code and what it prints decide what happens next
```

## The problem a hook solves

An agent reads what is in its context and decides for itself. A rule you write in a prompt, a skill or `CLAUDE.md` is something
it *may* follow. It forgets more as a session grows.

**A hook is not read by the model. It is run by Claude Code itself, every time, at a fixed moment.** If something must happen
whether or not the model thinks of it, it is a hook. Claude Code's own advice says the same: when the model ignores a line of
`CLAUDE.md`, writing IMPORTANT in front of it does not help; move the rule into a hook.

## The loop, and where hooks sit

```
 you start a session ───────────────────────────────▶ SessionStart
 you type a prompt ─────────────────────────────────▶ UserPromptSubmit
 │
 │   Claude wants to use a tool (read, edit, shell) ─▶ PreToolUse      before: you may refuse it
 │   the tool ran ──────────────────────────────────▶ PostToolUse     after: you may comment on it
 │   … again and again …
 │
 Claude has nothing more to do ─────────────────────▶ Stop            you may send it back to work
 the context is about to be summarized ─────────────▶ PreCompact
 you leave ─────────────────────────────────────────▶ SessionEnd
```

There are more than thirty events ([step 4](4-all-the-events.md)). These seven are the loop.

## What a hook can do

| It can | How | Example |
|---|---|---|
| **see** | it gets the event as JSON on standard input: the session, the folder, the tool and its input | write every shell command to a log |
| **tell** | what it prints is put in front of Claude (on some events), or it returns a field `additionalContext` | at the start: "this is the task you hold" |
| **stop** | it exits with code `2`, or returns a decision `deny` or `block`, with a reason | refuse an edit outside the task; refuse to stop without a note |

That is all. Everything in part 1 is these three, on different events.

## A hook is a program

```
            JSON on stdin                          exit code + stdout / stderr
 Claude Code ─────────────▶  your program  ─────────────────────────────────▶ Claude Code
 {"hook_event_name": "PreToolUse",                 0   fine, go on
  "tool_name": "Edit",                             2   stop this; stderr says why
  "tool_input": {"file_path": "…"},                other: an error of the hook; the agent goes on
  "session_id": "…", "cwd": "…"}
```

Any language. The examples here are Python, 15 to 30 lines each.

Besides a program (`"type": "command"`), a handler can be a web request (`http`), a call to a tool of an MCP server
(`mcp_tool`), a one-turn question to a small model (`prompt`), or a helper agent that checks something (`agent`, experimental).
Learn `command` first: the others are the same idea with another way of answering.

## Where hooks are written down

| File | Holds for |
|---|---|
| `~/.claude/settings.json` | every project of yours |
| `.claude/settings.json` | this project; it can be committed, so the team gets it |
| `.claude/settings.local.json` | this project, only you |
| a plugin's `hooks/hooks.json` | wherever the plugin is switched on ([step 5](5-a-plugin.md)) |
| the header of a skill or of a subagent | while that skill or subagent runs |

Next: [2. Your first hook](2-your-first-hook.md)

Sources: [Hooks reference](https://code.claude.com/docs/en/hooks) · [Automate actions with hooks](https://code.claude.com/docs/en/hooks-guide) · [Best practices](https://code.claude.com/docs/en/best-practices)
