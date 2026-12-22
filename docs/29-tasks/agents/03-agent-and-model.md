# 29 · agents 03. Which agent, which model

```
agent and model
├── 1. two fields
├── 2. what they do before V-NOC starts agents     the copied line
├── 3. run                                         start: a worktree · run: the agent · the table of agents
├── 4. what V-NOC never does
└── 5. later
```

> **Not in the model now.** This file is the design of `[run]`, kept for the agent hooks ([`../model/10`](../model/10-later.md) §7).
> Who does a task is `assigned` ([`../model/00`](../model/00-one-rule.md) §2); nothing here is built or read until the hooks come.

## 1. Two fields

Can the user pick the model for each task; it might need an integration with the provider.

**It needs none** (D21). V-NOC does not call a model. It starts, or helps you start, a program you already have (Claude Code, Codex,
others), and each of those takes the model as a word on its command line. So the model is **a text V-NOC passes on**.

```toml
# in a task.toml, usually a unit's
[run]
agent = "claude"          # which program: a name from the table of §3
model = "sonnet"          # any text that program accepts. V-NOC does not check it
```

| Rule | Why |
|---|---|
| **inherited downward**: a task without `[run]` uses its parent's, a unit without one uses the clone's (`<store>/settings.toml`), then the project's (`vnoc.toml`), then nothing | "this whole feature with the big model, this one leaf with the small one" is two lines |
| each key is inherited by itself | a leaf may say only `model = "haiku"` |
| nothing set: the agent's own default | the field is a wish, not a need |
| the model is free text; the screen offers what was used before in this store, and what `[tasks.agents.<name>] models = […]` lists | models change every month; a list in V-NOC would be wrong by the next release |
| an agent may set `[run]` in its plan file (`agent`, `model` on a task); it is shown on the proposal, and you approve it with the rest | "the planner thinks 2.2 is hard" is useful; it is still your yes |
| **one more pair, for planning**: `[tasks.run.plan] agent`, `model` in the settings | *Plan it ▶* on an idea (the Backlog, [`../screens/02`](../screens/02-the-screens-plan.md) §5.5) is a different job from working a leaf. Task Master has the same split: a main, a research and a fallback model ([`../research/01`](../research/01-other-tools.md) §C) |

**The same two fields name an agent that reviews** (built after stop 2; until then a stage `by = "agent"` is read as `you`). `[[reviewer]]` on a task lists the stages of its review, in order
([`../model/08`](../model/08-done-and-wrong.md) §6):

```toml
[[reviewer]]
by  = "command"
run = "ruff check && pytest -q"

[[reviewer]]
by    = "agent"          # which program and model, as in [run]
agent = "claude"
model = "opus"

[[reviewer]]
by = "you"
```

The list is inherited downward as `[run]` is, whole. `▶` on a task that waits for an agent's stage copies the line
`vnoc task review <id>`, with the agent and model when they are set.

**And a lead** (built after stop 2; until then the field is kept and the lead is you). `[lead]` on a task names the agent that speaks for it and for what is under it: it passes a change down, and
decides what the settings give to `lead` ([`../model/07`](../model/07-plans-and-tasks.md) §4.5):

```toml
[lead]
agent = "claude"
model = "opus"
```

It is inherited downward as `[run]` is. A lead holds no leaf and no worktree. `▶` on a task with a job for its lead copies the
line `vnoc task lead <id>`.

What it is not: a price, a token budget, an effort level. One more key (`effort`) can join `[run]` the day an agent takes one as a
flag; unknown keys are kept already.

## 2. What they do before V-NOC starts agents

In phases 1 to 3, `▶` on a task copies a line. With `[run]` set, the line is the whole command:

| `[run]` | `▶` copies |
|---|---|
| none | `Work on task k7f3: run "vnoc task next k2b0" first.` (a sentence, for an agent that is open already) |
| `agent = "claude"`, `model = "sonnet"` | `claude --model sonnet "Work on task k7f3: run 'vnoc task next k2b0' first."` |
| `agent = "codex"`, `model = "<a model>"` | `codex exec -m <a model> "Work on task k7f3: …"` |

And the brief's `WITH` line says it, so that an agent started by hand with another model can tell you: the `next` of a leaf whose
`[run] model` is not the session's model (read from telemetry or the status line, [`../loop/4-measure/1-the-ledger.md`](../loop/4-measure/1-the-ledger.md) §3, when one is on; it is stored nowhere) prints one
line, *"this leaf asks for `opus`; you are `sonnet`"*, and goes on.

## 3. Run

Phase 4. Two commands, because they are two acts.

### `vnoc task start <unit>`: a place to work

| Step | |
|---|---|
| 1 | a branch `task/<slug-of-the-title>` from the main branch (or `--from <branch>`; or `--here`: no new worktree, this checkout) |
| 2 | `git worktree add <where>/<repository>-<slug> task/<slug>`; `<where>` is `[tasks] worktrees` in the settings, default: beside the repository |
| 3 | prints the path. Nothing is started |

What it makes is `[tasks] place` ([`../model/03`](../model/03-needs-flags-experiments.md) §2): a worktree, a branch in this checkout, or nothing. With `"ask"` (the default) it asks first: creating a branch or a folder on your disk is yours to allow.
Removing a worktree is never done by V-NOC: a landed unit's row offers the command to copy.

### `vnoc task run <id>`: the agent

```
 1. the worktree of the task's unit       (start, if there is none)
 2. [run] of the task                     agent, model
 3. the agent's row in the table          how it is started with a prompt, with a model, with a session to continue
 4. start it in that worktree, with:      "Work on task <id>: run 'vnoc task next <unit>' first."
                                          and VNOC_AGENT=<its name> in its environment: an agent V-NOC starts never depends on the list of programs' variables
 5. keep its session's id in here.toml    from its output, or from the hook
 6. when it ends:                         a leaf still in hand → the core writes the handoff's read half, why: "the agent ended"
```

**The table of agents.** Data, in `agents.rs`'s way ("a new agent is a row and never a new mechanism"), with your own rows in the
settings. What was read on 2026-12-01 ([`../research/01`](../research/01-other-tools.md) §C); **each cell is `[check]` TK0 check 5**:

| Agent | With a prompt, no window | Model | Continue a session | Output to follow |
|---|---|---|---|---|
| `claude` | `claude -p "<prompt>"` | `--model <m>` | `--resume <session id>` | `--output-format stream-json`: one JSON event per line, the session's id in the first |
| `codex` | `codex exec "<prompt>"` | `-m <m>` | `codex exec resume <id>` | `--json`: JSON lines |
| `gemini` | `gemini -p "<prompt>"` | `-m <m>` | not found in what was read | `--output-format json` |
| your own | `[tasks.agents.<name>] command = ["myagent", "--prompt", "{prompt}", "--model", "{model}"]` | a placeholder | `resume = […]`, optional | none: V-NOC knows only that it runs and that it ended |

| Rule | Why |
|---|---|
| two ways to run: **in a terminal you can see** (VS Code's terminal, the agent's normal window, the command typed for you) and **without a window** (the `-p` form). The first is the default | you watch a new thing before you trust it. And an agent in its normal window asks you for permissions the normal way |
| **V-NOC adds no flag that skips an agent's permission questions.** What an unattended run may do is the agent's own settings, which you wrote (the allow rules of `vnoc agent install` cover `vnoc task`'s agent verbs) | such flags exist and other tools pass them. It is not V-NOC's to decide for you |
| what V-NOC knows about a running agent comes from the store (its notes and steps), the beat, and whether its process lives. It does not read the agent's screen | Claude Squad reads the terminal's text to guess the state, and its own code shows how brittle that is |
| the state *waiting for your permission* is known only where the agent's program tells a hook so (Claude Code's notification event **[check]**) | shown on the agent's card when known; not guessed otherwise |

## 4. What V-NOC never does

- call a model, hold a key, or count tokens or money. (The cost of a run that the agent's own output reports can be **shown** in the
  log later; it is the agent's number.)
- choose the model for you. `[run]` is typed, or proposed by an agent and approved.
- start an agent you did not ask for. A leaf that becomes ready starts nothing; you press `▶`, or the agent that holds the unit takes it.

## 5. Later

| Thing | When |
|---|---|
| a rule per kind: `[tasks.run.kind.bug] model = "…"` | when someone types the same model on every bug |
| *auto*: when a leaf is ready and its unit's agent has ended, run it again | after `run` is trusted. A setting, off by default |
| the live line and the steps inside a leaf (Linear's P1, P2) | with the Agents view, from `stream-json` |
| **Open**: the agent's worktree in a new window, or its terminal (P8) | with the Agents view |

Next: [`04-the-skill.md`](04-the-skill.md)
