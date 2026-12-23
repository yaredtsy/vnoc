# 29 · loop 3.3. The plugin: six hooks

```
hooks
├── 1. why hooks            what must happen cannot be left to a skill
├── 2. six hooks            each is one command of the core
├── 3. said, not blocked    a note is the agent's choice · a finish that was forgotten
├── 4. who is this          a session, its name, a task. No place
└── 5. each hook is measured
```

## 1. Why hooks

A skill is read when the model decides to read it. Vercel measured a skill that was never opened in 56% of runs; with an
instruction to use it, 79% passed; with the same knowledge always in the context, 100%. So:

> **What must reach the agent comes by a hook. A skill only says how to do it well.**

A hook is run by the agent's own program at a fixed moment, whether or not the model thinks of it
([`../../../41-agents-tutorial/1-hooks/1-what-a-hook-is.md`](../../../41-agents-tutorial/1-hooks/1-what-a-hook-is.md)). The
first target is Claude Code. Another agent program gets the same six through whatever it has; where it has nothing, the same
text is printed by the next `vnoc task` command it runs ([`../../agents/01`](../../agents/01-reaching-the-agent.md) §2).

## 2. Six hooks

Every hook of the plugin is one line: `vnoc task hook <event>`. The command reads the event's JSON on standard input and
answers as that event expects. **All logic is in the core**, where it is tested with JSON and no agent.

| Event | When | `vnoc task hook …` does | Answers with | Slice |
|---|---|---|---|---|
| **`SessionStart`** | a session starts, resumes, is cleared, or was just compacted | **state in**: the brief of the leaf this session started, not of the parent it may hold. A parent held and nothing started: one line, *nothing is started: `vnoc task next`*. Holding none: one line, *no task in hand: `vnoc task next`*, and the tasks other sessions hold (§4). In a project with no plan: nothing | text: it becomes context | L1 |
| **`UserPromptSubmit`** | you send a prompt | **what is new**: every change someone else made inside the part this session holds, one line for each kind, told once ([`../5-build/2-l1.md`](../5-build/2-l1.md), commit 8b); an answer, a *sent back*; from L3 a message or a request. Nothing new: nothing printed. An agent that works alone gets no prompt from you, so `next`, `take`, `finish` and `session-start` print the same lines first | text | L1 · L3 |
| **`PostToolUse`** on `Edit\|Write` | a file was edited | **a beat**: when this agent last moved. Nothing is said. (A line for an edit outside the task is a later tightening, L9) | nothing | L1 |
| **`Stop`** | the agent ends an answer | **nothing, by default.** With `[tasks.hooks] stop = "remind"` and a leaf started: a question, once for a leaf in a session (§3) | nothing; or exit `2`, with the question on standard error | L1 |
| **`PreCompact`** | before the conversation is summarized | says what the summary must keep: the ids of the started leaf and of the task held, and the notes of this session. The brief comes again after it, by `SessionStart` | text: instructions for the summary | L1 |
| **`SessionEnd`** | the session ends | **the ledger**: writes what the session spent on the task ([`../4-measure/1-the-ledger.md`](../4-measure/1-the-ledger.md) §3). One write: this event has 1.5 seconds | nothing | L4 |

```json
{
  "hooks": {
    "SessionStart":     [{ "hooks": [{ "type": "command", "command": "vnoc task hook session-start" }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "vnoc task hook prompt" }] }],
    "PostToolUse":      [{ "matcher": "Edit|Write", "hooks": [{ "type": "command", "command": "vnoc task hook edited" }] }],
    "Stop":             [{ "hooks": [{ "type": "command", "command": "vnoc task hook stop" }] }],
    "PreCompact":       [{ "hooks": [{ "type": "command", "command": "vnoc task hook pre-compact" }] }],
    "SessionEnd":       [{ "hooks": [{ "type": "command", "command": "vnoc task hook session-end" }] }]
  }
}
```

| Rule | Why |
|---|---|
| **a hook that has nothing to say prints nothing** | every word a hook says is in the context of every later turn. Most prompts get no line |
| **what a hook says is the brief's own text** | one function makes it. 10,000 characters is the most a hook may say before Claude Code replaces it by a file's path: a longer brief is given as its first parts and a line for each of the rest ([`../1-context/1-the-brief.md`](../1-context/1-the-brief.md) §3) |
| **a hook is fast**: it reads who this is and what that name holds first, and stops there when nothing concerns it | `PostToolUse` runs after every edit |
| **a hook never fails the agent**: on its own error it exits `1`, with one line on standard error | a broken store must not stop someone's work |
| the plugin is installed by `vnoc agent install` (the skills and the hooks together), or loaded for one session with `--plugin-dir` | [`../../../41-agents-tutorial/1-hooks/5-a-plugin.md`](../../../41-agents-tutorial/1-hooks/5-a-plugin.md) |

## 3. Said, not blocked

| | The hook | Why |
|---|---|---|
| **asked, by a setting** | `Stop` with a leaf started, when `stop = "remind"`. Off by default | below |
| **blocked, later, by a setting** | an edit outside the task: `[tasks] guard = "hold"` makes `PreToolUse` refuse it | a team that wants it. Not in the first build: nothing guards the agent now |
| **said** | everything else | a blocked agent spends its turns finding another way; a told one usually agrees. The user's rule of 2026-12-13: no guarding of the agent now |

**A note is the agent's choice.** Nothing asks for one at the end of an answer. The skill `work` says when it is worth it: *when
you learn something the next session cannot see in the code*. A small change needs none; a thing found without changing a file
often does. A hook at the end could not save the case that matters: when a session is killed, no hook runs (L0).

**A `finish` that was forgotten** leaves a leaf started that is done. It harms nothing and changes nothing by itself. Three
things make it seen:

| | When | Says |
|---|---|---|
| **1. the next task** (always) | `next`, with a leaf still started | *2.3 add_comment is started. Is it done? yes: `vnoc task finish --changed "…"` · no: `vnoc task hand-back --why stopped --next "…"`, or go on with it.* `next` starts no other until one of them. It costs no extra step |
| **2. the screen, and the next session** (always) | nobody has moved the task for a while | *2.3 · started · quiet for 40 min*. Read from the last beat; nothing is taken back. Linear shows a silent session as `stale` in the same way. A claim that runs out by itself (Vercel's Board) is not taken: a second agent would start on half-written code |
| **3. a reminder** (`stop = "remind"`; default `"off"`) | the agent ends an answer with a leaf started, **once for a leaf in a session** | *2.3 is still started. If it is done, call finish. If you are still working, or waiting for the user, just stop.* A question, never a demand for a note |

The reminder's weak side: an agent that stops early to ask you something has used it up. The first one still catches it. L1
counts forgotten finishes with it on and off; if on is clearly better, it becomes the default.

## 4. Who is this

**A task is held by a session's name. No place is part of it**: not a folder, not a worktree, not a branch. Two sessions may
work in one checkout, or each in its own worktree; the store is the same and says the same.

| From | To |
|---|---|
| `session_id`, given to every hook; the same id is in the environment of every command the agent runs (`CLAUDE_CODE_SESSION_ID`) | the session |
| the session | **its name**: `--as` or `VNOC_AGENT` when given; else the first free one (`claude-A`, `claude-B`), kept in the store for that session |
| the name | **the task it holds**: the claim, which is in the store, on the task ([`../../storage/02`](../../storage/02-the-files.md) §6) |
| the task it holds | **the leaf it started**: the one under it that is `doing` ([`../../model/00`](../../model/00-one-rule.md) §4) |

| When | What happens |
|---|---|
| a session **resumes**, or was compacted | the same `session_id`, so the same name and the same task: the brief comes again |
| a session is **cleared** (`/clear`) | Claude Code gives it a **new** `session_id`, and does not say the old one. Both run in the same program process (`CLAUDE_PID`, in the environment of every hook and command), so the name is tied to that process too: `SessionEnd` with the reason `clear`, then `SessionStart` with the source `clear` from the same process, is the same name and the same task. The brief comes again: this is how a person starts a task with an empty context |
| a **new session**, after the last one ended or was lost (the usage limit, a restart) | a new name, holding nothing. It is told what other sessions hold, which leaf each started, and when it last moved: *2 add comment · claude-A · 2.3 is started · last moved 12 min ago: `vnoc task take k8c2 --over` goes on with it*. The leaf that was started stays started, and its brief says who did not finish it: *look at what is written before you write* |
| **two sessions at once** | two names, two tasks. Each sees its own; a claim stops both from taking one task; a message to a task the other holds reaches it at its next prompt |
| **what a lost session leaves** | everything a verb wrote: the claim, the notes, the messages. The code on disk, committed or not. **Not** what the agent thought since its last note: so a note is written when something is learned, never saved for the end |

No hook runs when a session is killed (seen in L0: no `Stop`, no `SessionEnd`), so nothing in this design is written at that moment. Whether a session that
holds a task is still alive is not decided by the core: it says when that session last moved, and whoever reads it decides.

## 5. Each hook is measured

Anthropic, on their own harness: "every component in a harness encodes an assumption about what the model can't do on its own,
and those assumptions are worth stress testing", because they go stale as models improve.

| So | |
|---|---|
| each hook has a switch: `[tasks.hooks] prompt = "off"` | the benchmark runs with one off, and the difference is that hook's worth ([`../4-measure/2-report-and-benchmark.md`](../4-measure/2-report-and-benchmark.md) §3) |
| a hook that stops paying is removed | the plugin gets smaller with better models, not larger |

The facts this file rests on were checked on the real program: [`../5-build/1-slices.md`](../5-build/1-slices.md) §3. The text of
`PreCompact` is the summary's instructions: what it asked for was kept in 4 of 5 runs. The brief comes again after a compaction, so nothing depends on it.

Next: [`4-skills.md`](4-skills.md)

Sources: [Hooks reference](https://code.claude.com/docs/en/hooks) · [AGENTS.md outperforms skills in our agent evals](https://vercel.com/blog/agents-md-outperforms-skills-in-our-agent-evals) · [Harness design for long-running apps](https://www.anthropic.com/engineering/harness-design-long-running-apps)
