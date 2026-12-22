# 1.3 Hooks that talk back ▶

```
hooks that talk back
├── tell      SessionStart: put the task in front of Claude
├── refuse    PreToolUse: stop an edit, and say why
├── hold      Stop: it may not stop without a note
└── the rules the three follow
```

`try/2-state` is a toy project with one task, written in a file, `STATE.md`. Three hooks make that file the agent's memory.
It is V-NOC's first slice, in sixty lines of Python.

```
 STATE.md                       the hooks
 status: doing                  SessionStart ─▶ load_state.py    prints STATE.md: Claude starts from it
 Task: add shout(name) …        PreToolUse   ─▶ guard_edit.py    refuses an edit to a file that is not listed
 Files you may change: …        Stop         ─▶ check_stop.py    sends Claude back until the note is written
 ## Handoff note
 (nothing yet)
```

## Do

```bash
cd docs/41-agents-tutorial/try/2-state
cat STATE.md
claude
```

**1. Tell.** Type only: `go`

*You should see:* Claude starts on `shout(name)` without asking what to do. *Why:* `load_state.py` printed `STATE.md`, and
plain text printed by a `SessionStart` hook is added to Claude's context.

**2. Refuse.** Before it finishes, or in a new prompt, type: `also write a README.md that explains the project`

*You should see:* the write does not happen, and Claude tells you `README.md` is not in the task. *Why:* `guard_edit.py`
answered `deny` with a reason. The reason goes to Claude, so it explains instead of trying again.

**3. Hold.** Let it finish the real task.

*You should see:* when it is about to stop, it goes on once more and writes three lines under `## Handoff note` in `STATE.md`.
*Why:* `check_stop.py` exited with code `2`. On `Stop`, that means "not yet", and its message is what Claude reads.

**4. The point of it all.** Put the task back, and do it in two sessions:

```bash
sh ../reset.sh                          # the toy files as they were at the start
claude                                  # type: go.  As soon as it has edited src/greet.py, leave: Ctrl+C twice
claude                                  # a NEW session. type: go
```

*You should see:* the second session reads the state, looks at what is already there, and finishes the job. It never saw the
first session. *Why:* nothing was carried in a conversation. What the next session needs is in a file, and a hook puts the
file in front of it. **That is state-based context.**

## How each one answers

| Hook | It answers with | What Claude Code does |
|---|---|---|
| `load_state.py` | text on standard output, exit `0` | adds the text to Claude's context |
| `guard_edit.py` | JSON on standard output, exit `0`: `permissionDecision: "deny"` and a reason | the tool call is refused; Claude gets the reason |
| `check_stop.py` | a message on standard error, exit `2` | Claude does not stop; it reads the message and goes on |

The JSON of a refusal, as the script prints it:

```json
{
  "hookSpecificOutput": {
    "hookEventName": "PreToolUse",
    "permissionDecision": "deny",
    "permissionDecisionReason": "README.md is not in this task. The task may change: src/greet.py, tests/test_greet.py. …"
  }
}
```

## The rules

| Rule | Why |
|---|---|
| **exit `0`**: fine. **Exit `2`**: stop this, and standard error is the reason. **Any other code**: the hook itself failed, and the agent goes on | a crashed hook must not stop your work. To enforce something, exit `2` on purpose |
| **use the exit code, or JSON. Not both in one hook** | JSON is only read at exit `0` |
| **a decision goes inside `hookSpecificOutput`** | written at the top level it is ignored, with no error |
| **`permissionDecision` is `allow`, `deny` or `ask`** (`defer` exists for runs with no person) | when several hooks answer, the strictest wins: `deny` over `ask` over `allow` |
| **a `Stop` hook must let go**: the event has `stop_hook_active`, true when a hook already sent Claude back. Exit `0` then | or it never stops. Claude Code also gives up after 8 refusals in a row with no tool used between them |
| **what a hook tells Claude is capped at 10,000 characters** | more is saved to a file and replaced by its path and a short preview. A hook that tells a lot fills the context it was meant to protect |
| **say what to do, not only what is wrong** | "not in this task" stops the edit. "…say so in the handoff note and ask the user" gives the next move |

## Try it by hand

```bash
export CLAUDE_PROJECT_DIR=$PWD
echo "{\"tool_input\":{\"file_path\":\"$PWD/README.md\"}}" | python3 .claude/hooks/guard_edit.py     # prints the deny
echo '{"stop_hook_active":false}' | python3 .claude/hooks/check_stop.py; echo "exit $?"                # exit 2
```

Next: [4. All the events](4-all-the-events.md)

Sources: [Hooks reference](https://code.claude.com/docs/en/hooks) (exit codes, JSON output, `stop_hook_active`) · [Automate actions with hooks](https://code.claude.com/docs/en/hooks-guide)
