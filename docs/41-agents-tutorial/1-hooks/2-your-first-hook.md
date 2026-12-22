# 1.2 Your first hook ▶

```
your first hook
├── do            run a session in try/1-log and read the log it leaves
├── the file      how settings.json says "on this event, run this"
├── by hand       run a hook without Claude Code
└── when it does not work
```

The hook in `try/1-log` only **sees**: it writes one line for every event. It is the best first hook, because afterwards you
know what happens in a session, and in what order.

## Do

```bash
cd docs/41-agents-tutorial/try/1-log
claude
```

In the session type: `read hello.py and add a function goodbye(name) to it`. Let it finish, then leave (`/exit`, or Ctrl+C twice).

```bash
cat .claude/hook-log.txt
```

## You should see

Something like this (times, and the exact tools, will differ):

```
10:02:11  SessionStart             startup
10:02:30  UserPromptSubmit         read hello.py and add a function goodbye(name) to
10:02:33  PreToolUse        Read   /…/try/1-log/hello.py
10:02:33  PostToolUse       Read   /…/try/1-log/hello.py
10:02:38  PreToolUse        Edit   /…/try/1-log/hello.py
10:02:39  PostToolUse       Edit   /…/try/1-log/hello.py
10:02:42  Stop
10:03:01  SessionEnd
```

**Why:** this is the loop of [step 1](1-what-a-hook-is.md), written by your own program. Every tool has a *before* and an
*after*. `Stop` comes when Claude has nothing more to do, not when you leave: that is `SessionEnd`.

## The file

Open `.claude/settings.json`. One event looks like this:

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "",
        "hooks": [
          { "type": "command", "command": "python3 \"$CLAUDE_PROJECT_DIR\"/.claude/hooks/log_event.py" }
        ]
      }
    ]
  }
}
```

Three levels, always:

| Level | Is | Here |
|---|---|---|
| **the event** | when | `PreToolUse` |
| **a matcher group** | for which ones | `""`: every tool. `"Edit\|Write"`: only those two. A name, a list with `\|`, or a pattern |
| **a handler** | what runs | a program, by its command |

`$CLAUDE_PROJECT_DIR` is the folder the session started in. Use it, so the hook is found wherever Claude's shell is at that
moment. Events that are not about a tool (`SessionStart`, `Stop`) have other things to match on, or nothing
([step 4](4-all-the-events.md)).

Now open `.claude/hooks/log_event.py`. It reads the JSON, picks out three fields, and adds a line to a file. **It prints
nothing**, on purpose: on `SessionStart` and `UserPromptSubmit`, whatever a hook prints is shown to Claude.

## By hand

A hook is a program, so you can run it without Claude Code. This is how you test one:

```bash
export CLAUDE_PROJECT_DIR=$PWD
echo '{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls -la"}}' \
  | python3 .claude/hooks/log_event.py
tail -1 .claude/hook-log.txt
```

You should see one new line with `PreToolUse  Bash  ls -la`.

## Two small changes to make yourself

1. Change the `PreToolUse` matcher from `""` to `"Edit|Write"`. Run a session again. The log has no `Read` line before a tool,
   and still has one after (`PostToolUse` kept its `""`).
2. Add the event `PreCompact` with the same handler. Run a session, type `/compact`, and look for its line.

## When it does not work

| You see | Look at |
|---|---|
| no log file at all | `/hooks` in the session: does it list your hooks, and from which file? |
| the hook is listed and nothing is written | start with `claude --debug hooks`: every hook's command, exit code and output are printed |
| a JSON error at the start | `settings.json` allows no comments and no comma after the last item |
| the script is not found | the path: quote `"$CLAUDE_PROJECT_DIR"`, and for a script you run directly, `chmod +x` |
| it worked, then stopped after an edit of the settings | leave the session and start again |

Next: [3. Hooks that talk back](3-hooks-that-talk-back.md)

Sources: [Automate actions with hooks](https://code.claude.com/docs/en/hooks-guide) · [Hooks reference](https://code.claude.com/docs/en/hooks)
