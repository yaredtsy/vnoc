# 1.4 All the events

```
all the events
├── the six you need           and what each is best used for
├── the full list              by what they are about
├── what a hook is given       the fields of the JSON
└── good habits                eight of them
```

## The six you need

| Event | Fires | Can stop it? | Best used to |
|---|---|---|---|
| **`SessionStart`** | a session begins, resumes, is cleared, or was just compacted | no | **load the state**: the task in hand, the branch, what was left undone. What it prints is context |
| **`UserPromptSubmit`** | you sent a prompt, before Claude reads it | yes | **deliver what arrived meanwhile**: an answer, a "sent back". What it prints is context |
| **`PreToolUse`** | before a tool runs | yes | **guard**: refuse, ask you, or let it through |
| **`PostToolUse`** | after a tool ran | no, it ran. But it can tell Claude something | **check**: "this file is not in your task", run a formatter, note that the agent is alive |
| **`Stop`** | Claude has nothing more to do | yes: it goes on | **save the state**: no stopping without the note, or without the tests |
| **`PreCompact`** | before the conversation is summarized | yes | **protect what must survive**: what it prints becomes instructions for the summary |

`SessionStart` says why it fired in the field `source`: `startup`, `resume`, `clear`, `compact`, `fork`. A hook with the matcher
`"compact"` runs only after a compaction: the right moment to put the task back.

## The full list

More than thirty events, as documented on 2026-12-20. Claude Code adds events often: the reference is the judge.

| About | Events |
|---|---|
| **the session** | `SessionStart` · `SessionEnd` · `Setup` (runs with `--init`) · `InstructionsLoaded` (a `CLAUDE.md` or a rule file was read) · `ConfigChange` · `CwdChanged` · `DirectoryAdded` · `FileChanged` (a file you asked to watch) |
| **your prompt** | `UserPromptSubmit` · `UserPromptExpansion` (a typed command became a prompt) |
| **a tool** | `PreToolUse` · `PermissionRequest` (a call needs a yes) · `PermissionDenied` · `PostToolUse` · `PostToolUseFailure` · `PostToolBatch` (several tools at once, all done) · `PreSkillShellCommand` |
| **the end of a turn** | `Stop` · `StopFailure` (it ended on an API error) · `Interrupt` · `Notification` (Claude Code wants your attention) · `MessageDisplay` |
| **the context** | `PreCompact` · `PostCompact` |
| **other agents** | `SubagentStart` · `SubagentStop` · `TaskCreated` · `TaskCompleted` · `TeammateIdle` |
| **the rest** | `WorktreeCreate` · `WorktreeRemove` · `PreModelSwitch` · `PostModelSwitch` · `Elicitation` · `ElicitationResult` (an MCP server asks you something) |

What a matcher compares, by event:

| Events | The matcher is compared with |
|---|---|
| the tool events | the tool's name: `Bash`, `Edit`, `Write`, `Read`, … A tool of an MCP server is `mcp__<server>__<tool>`; all of one server: `mcp__memory__.*` |
| `SessionStart` · `SessionEnd` | why it fired: `startup`, `resume`, `clear`, `compact` · `clear`, `logout`, `prompt_input_exit`, … |
| `PreCompact` · `PostCompact` | `manual` or `auto` |
| `SubagentStart` · `SubagentStop` | the kind of subagent: `Explore`, `Plan`, `general-purpose`, or the name of yours |
| `Notification` | its kind: `permission_prompt`, `idle_prompt`, … |
| `UserPromptSubmit` · `Stop` · `TaskCreated` · `TaskCompleted` and a few more | nothing: a matcher there is ignored, silently |

## What a hook is given

On standard input, one JSON object.

| Always | Is |
|---|---|
| `hook_event_name` | which event |
| `session_id` | the session. The same after a resume |
| `transcript_path` | the file with the whole conversation, one JSON line per message |
| `cwd` | where Claude's shell is now. `$CLAUDE_PROJECT_DIR` is where the session started |
| `permission_mode` | `default`, `plan`, `acceptEdits`, `auto`, … (not on every event) |
| `agent_id`, `agent_type` | only when the hook runs inside a subagent |

| Event | And also |
|---|---|
| `SessionStart` | `source`, and often `model` |
| `UserPromptSubmit` | `prompt`: what you typed |
| `PreToolUse` · `PostToolUse` | `tool_name`, `tool_input` (for `Edit`: `file_path`, …; for `Bash`: `command`), `tool_use_id` |
| `Stop` · `SubagentStop` | `stop_hook_active`, `last_assistant_message` |

For the fields of the other events, read the reference: this tutorial was written from its first two thirds.

What a hook's own program can read from its environment: `CLAUDE_PROJECT_DIR` · `CLAUDE_PLUGIN_ROOT` and `CLAUDE_PLUGIN_DATA`
(in a plugin) · `CLAUDE_ENV_FILE` (on `SessionStart`: append `export NAME=value` lines to it, and every later shell command of
the session has them).

## Good habits

| # | Habit | Why |
|---|---|---|
| 1 | **A hook does one small thing, fast** | it runs inside the loop: a slow hook on `PreToolUse` slows every tool. The limit is 600 seconds; aim for under one |
| 2 | **Say little. Say what to do next** | every word a hook tells Claude is paid for on every later turn |
| 3 | **Warn before you block** | a blocked agent spends turns finding another way. Block what must never happen; say the rest |
| 4 | **Keep the logic in one program, not in the hook** | each hook calls one command with the event's name. You test that command by hand, with JSON |
| 5 | **Always let `Stop` go the second time** | `stop_hook_active` |
| 6 | **Never trust the input** | a file path or a command in `tool_input` is text an agent wrote. Quote it; never pass it to a shell unchecked |
| 7 | **A hook runs as you** | with your files and your keys. Read a hook before you install it, a plugin's above all |
| 8 | **Test with `echo '{…}' \| your-hook`, and watch with `claude --debug hooks`** | the two tools you have |

Hooks that match the same event run at the same time, so do not count on one finishing before another.

Next: [5. A plugin](5-a-plugin.md)

Sources: [Hooks reference](https://code.claude.com/docs/en/hooks) · [Automate actions with hooks](https://code.claude.com/docs/en/hooks-guide)
