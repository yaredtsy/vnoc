# 2.2 State, not history ▶

```
state, not history
├── two ways to remember      the conversation · a file
├── do                        clear the session in the middle, and the work goes on
├── three tools for long work compaction · notes outside the window · a helper
└── habits                    five of them
```

## Two ways to remember

| | **History** | **State** |
|---|---|---|
| is | the conversation: everything that was said and read | a short text that says what is true now |
| grows | with every turn | no: it is rewritten |
| lives | in the window of one session | in a file, or a store |
| a new session | has none of it | reads it, and is where the last one was |
| the next agent, or you tomorrow | must be told | reads it |

History is how the work was done. State is where the work is. **An agent that needs its history is tied to one session. An
agent that works from state can be stopped, cleared, replaced, or run next to another.**

A good state is small: the task, what is done, what is next, what to watch out for. In `try/2-state` it is `STATE.md`. In
V-NOC it is the task's brief on the way in, and the finish note on the way out; what was built is read from the code, so
nobody has to write that part down.

## Do

```bash
cd docs/41-agents-tutorial/try/2-state
sh ../reset.sh
claude
```

1. Type `go`. When it has edited `src/greet.py`, and before it writes the test, press Esc to interrupt it.
2. Type `/context` and note the size. Then type `/clear`. The conversation is gone.
3. Type `/context` again, then `go`.

*You should see:* after `/clear` the window is small again, and already holds the task. On `go`, Claude looks at
`src/greet.py`, finds `shout` there, writes the missing test and the note.

*Why:* `SessionStart` fires again after a `/clear` (its `source` is `clear`), so `load_state.py` put `STATE.md` back. The half
of the work that was done is in the code, where the new context can see it. Nothing else was needed.

**Now break it, to see the difference.** Run `sh ../reset.sh`, rename `.claude/settings.json` to `settings.off`, start
`claude`, type `add shout(name) to src/greet.py with a test`, interrupt it half way, `/clear`, and type `go`.

*You should see:* it asks what you want. With no state and no hook, a cleared session knows nothing. (Rename the file back.)

## Three tools for long work

When one task is longer than a window should be, there are three tools. They are not rivals; a long job uses all three.

| Tool | Is | Good for | Its risk |
|---|---|---|---|
| **compaction** | the conversation is replaced by a summary of itself, and work goes on. Claude Code does it by itself near the limit; `/compact` does it now | a long back-and-forth in one session | the summary drops something you needed. `/compact keep the API changes and the test commands` says what to keep. A `PreCompact` hook can say it every time |
| **notes outside the window** | the agent writes what matters to a file, and reads it back later: a to-do list, a `NOTES.md`, a handoff note | work with clear milestones, over many sessions | notes that are not kept true. So keep them short, and let the code say what the code can say |
| **a helper with its own window** | a subagent does a piece of the work in a clean window and returns a summary, "often 1,000 to 2,000 tokens" for work that read tens of thousands | reading a lot to learn a little: a search, a test run, a review | the summary loses detail, and the helper costs its own tokens ([next step](3-subagents.md)) |

## Habits

| # | Habit | Why |
|---|---|---|
| 1 | **`/clear` between tasks** | the last task's files and mistakes are noise for the next one, and you pay for them on every turn |
| 2 | **after two failed corrections, `/clear` and write a better prompt** | a window full of wrong attempts pulls the next attempt the same way |
| 3 | **write the state before you stop, not after you come back** | after, it is gone |
| 4 | **give Claude something it can run that says pass or fail** | then "done" is checked, not said. Ask for the command and its output, not the words "all tests pass" |
| 5 | **what must survive a compaction goes in a file or a hook** | never in the conversation alone |

Next: [3. Subagents](3-subagents.md)

Sources: [Effective context engineering for AI agents](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents) · [Best practices](https://code.claude.com/docs/en/best-practices) · [Hooks reference](https://code.claude.com/docs/en/hooks) (`SessionStart` and its `source`)
