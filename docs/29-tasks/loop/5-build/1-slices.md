# 29 · loop 5.1. The build order

```
the build order
├── 1. three phases          the agent you already use · an agent for each job · better together
├── 2. the slices            L0 to L9, and the store's history: each ends with a real agent, and a number
├── 3. L0, done              nine checks, and what each found
├── 4. L1                    work one task from the store: its parts. Written out in 2-l1.md
└── 5. what this replaces    in the older files, and in the code
```

A slice is one thing an agent can do with the tool that it could not do before, built through every layer it needs: the core,
the command, the hook, a line of a skill. It ends with **the user watching a real agent do it**, through the plugin, and with
**the number** of [`../4-measure/2-report-and-benchmark.md`](../4-measure/2-report-and-benchmark.md) §3. The screens that exist
(the tree, the panel, *Your turn*, the Board) are the window; no new screen is built before L4.

The rules of [`../../build/01`](../../build/01-order.md) §2 hold for every step. Four more:

- **The plugin stays thin.** A hook is one `vnoc task hook <event>`; a skill is under a hundred lines.
- **One part at a time**, so that the benchmark can say what each part is worth.
- **What does not pay is taken out**, in the slice that measured it.
- **First what works, then what is better.** A rule that checks or refuses is added in L9, for a failure that was seen.
- **V-NOC's own work is done in it, from L2 on.** Each next slice is planned and worked as tasks in the store, through the
  plugin. What gets in the way there is the first thing fixed.

## 1. Three phases

```
 PHASE 1  the agent you already use    PHASE 2  an agent for each job       PHASE 3  better together
 any session does any job, and         named in the configuration,          meetings as questions,
 may read any task                     set by role, fresh for each job      and the rules that tighten

 L0 ─▶ L1 ─▶ L2 ─▶ L3 ─▶ L4            L5 ─▶ L6 ─▶ L7                       L8 ─▶ L9
 checks work  split  mes-   count      ask   agents  run                    meet-  tighten
        one   one    sages                   and                            ings
        task  level                          roles
```

| Phase | Is | Why this order |
|---|---|---|
| **1 the agent you already use** | everything the loop needs, with Claude Code as you use it today: you ask, and it plans, splits, works, passes on what changed, and reports. Any session does any job and may read any task. One session, or two in two worktrees or in one checkout | it is what you can use for your own work at once. It finds what the brief, the messages and the numbers get wrong before anything is built on them |
| **2 an agent for each job** | agents in the configuration, a role for each kind of job, a fresh agent for each job | it is where a computed brief pays most, and it changes how agents run, not the core: a name holds a task, `next` gives a job, nothing lives in a session |
| **3 better together** | what makes two sessions at once smoother; and the rules that check | two sessions already work from phase 1, each with its own task. This is the optimising, and it is only worth what the first two phases show to be missing |

## 2. The slices

**Phase 1: the agent you already use**

| Slice | An agent can | Built | You watch | The number |
|---|---|---|---|---|
| **L0 checks** | — | nothing in the product: nine checks by hand, on the real agent program (§3) | the tutorial's toy projects behave as written | a table: what holds |
| **L1 work one task** | be given a task with no words from you, work it, leave a note; make a task for what you ask when there is none; and a new session goes on from where a lost one stopped | the ground cleared (§4) · `take` · `next` · `note` · `finish` · `hand-back` · a task held by a session's name · the hooks of state in and state out · the skill `work` · PATH, BESIDE and the size in the brief · `path` | say only *go* on Miniblog's likes plan. Kill the session in the middle of a leaf; start a new one; say *go*. Ask for something that is in no plan. Then two sessions, in two worktrees | tasks finished in two sessions against one; what the plugin adds |
| **L2 split one level** | turn a draft into its next level; make twelve small leaves from one search | `split` · addresses piped into `add` · `next` on a draft gives the split as the job · the skills `split` and `explain` · `list --find` | take a feature of a project of yours from one title to leaves, level by level, approving each on screen. Ask for a page of one level | two to five children; a description on each; levels to a leaf |
| **L3 messages** | say what changed, or what it found; read the outline and pass it to the tasks it concerns; be shown a message when it takes a task, and answer once; ask another session for a change that touches its work | `note --up` and `--to` · `pass`, with the outline and its hints · a copy on each task named · `answer … kept` and `not-mine` · `thread` · FOR YOU and KEPT in the brief · the line at the next prompt of a session that holds the task · a message on finished work goes to *Your turn* · `edit --quiet`, and the hint after an edit · **a request**, a message that carries a change ([`../2-change/1-messages.md`](../2-change/1-messages.md) §9): `move … --ask`, and the holder's `yes` (with `--next`, the handoff's words, for a started leaf), `no --why` or `ask-user`; the change checked again at the `yes`; asked once more after a `no`; the second `no`, and a quiet holder's request, in *Your turn* with *Do it*, *Leave it* and *Ask*; your own change made at once, and the holder told | in your own work on V-NOC, and on Miniblog: the change of case 2; kill the session after the note; go on. A change of yours at the top. A second session that holds a task the change concerns. One session asks for a leaf the other has started: a `yes`, two times `no`, and the holder killed. Count who was asked | readings for a change, against the seven cases; tasks that needed it and were not passed it; wrong *not mine*; requests: how many were answered `yes`, `no`, or came to you |
| **L4 the ledger** | — (nothing asked of the agent) | `spend` records from the sources L0 found good · `report` · the Cost part of the panel · the status line · `tools/tasks-bench` as a tool of the repository | read the report of L3 itself, which was built in the tool. Does it say where the tokens went: planning, updating, working? | the ledger's cost against the runs' own totals |

**The store's history: a step of its own, after L1 and before L3** (decided by the user, 2026-12-23). It is not a slice: an agent can do nothing new
with it. It is what lets the words of a plan be changed without fear. My pick is right after L1, before L2: from L2 on, V-NOC's own plans
are written and rewritten in the store.

When a document is edited, the log says *edited spec.md*, and the old text is lost.

| | |
|---|---|
| **where** | a second git directory, `.git/vnoc/history`, whose work tree is `.git/vnoc/tasks`. The store does not move, and **its files stay the truth** |
| **the project does not see it** (tried by hand on macOS) | its status, log and branches do not show it; `git gc` and `git clean -fdx` leave it alone; a linked worktree reads the same history |
| **it is V-NOC's own** | it ignores the user's git settings and hooks. It leaves out the lock, the journal and the beats |
| **one commit after each write**, outside the store's lock | it names the task, what was done, and who did it. If it fails, the write still counts, and the next commit catches up. Measured: about 44 ms with 200 tasks |
| **a document's versions** | listed with who, when and why; two of them can be compared |
| **bringing one back is an ordinary edit** | with the old text and a `--why`. It makes a new version and keeps the one it replaces. The why is in the history and in the task's log |
| **the store is never reverted or reset** | that would also undo the notes, the claims and the finished tasks made since |

| Before it is written out | |
|---|---|
| `[check]` Windows | does it work, and how long does it take |
| `[check]` two sessions that write at once | two commits at the same moment, outside the lock |
| **open** | with no git (the store in `.vnoc/local/tasks/`), or no `git` program: is there a history? My pick: none, and nothing else changes |
| **open** | *Empty trash* deletes for good, and the text stays in the history. My pick: the answer of *Empty trash* says so, and a command of yours removes the whole history |
| **open** | a commit that catches up holds a write of somebody else: it must not say that its own writer did it. `sessions/` and `news/` are no words of a plan either: leave them out with the beats? My pick: yes |

After L4 the remaining screens are looked at once, with a real plan and its numbers behind them: what was opened is kept, what
never was is cut.

**Phase 2: an agent for each job**

| Slice | An agent can | Built | You watch | The number |
|---|---|---|---|---|
| **L5 ask, and go on** | ask you something, with its pick, and go on with other work | `ask` and `answer` for the agent's own questions · they reach it at its next prompt · *Your turn* shows them | answer a question from the screen while the agent works on another leaf | tasks finished on a wrong guess; minutes a question waited |
| **L6 agents and roles** | be one of several agents you named, each with its prompt, and be given the jobs of its role | the open question first: what `writer` covers · two checks by hand (an agent started by name; a helper's start hook) · `[tasks.agent.<id>]` · `planner`, `writer`, `reviewer` as lines on a task, the nearest above used · `next` names the job's role and agent · `vnoc agent install` writes each agent in the program's form · the name and icon on screen | in a session of yours: the planner splits a level, the writer works a leaf, each as a helper that starts from its brief | each job's largest context, against the long session of phase 1 |
| **L7 a run** | — (each agent lives for one job) | `vnoc task run`: a job from `next`, a fresh agent for it, its end, the next job · spend exact for each job · a message passed level by level, each level's planner deciding its step: a way of running, on the same core | `run` on a feature, from its title to done. You watch the tree, not a conversation; you answer what comes to *Your turn* | the same plan as one long session and as a run: tasks that pass every time; cost |

**Phase 3: better together**

| Slice | An agent can | Built | You watch | The number |
|---|---|---|---|---|
| **L8 meetings** | learn where it meets another session before they collide | a meeting becomes a question when both sides are in hand by two sessions · one message at a landing · phase 2 of [`../../build/04`](../../build/04-phase-2-two-worktrees.md), written again with no place in any state | two sessions on two features of Miniblog that meet on one function | conflicts that no meeting announced |
| **L9 tightening** | — | each a step of its own, and only for a failure that was counted: marks read from the code (done, landed) · a line when an edit is outside the task · `guard = "hold"` · *what is near* in the brief · folding kept messages into a description | the failure it answers, before and after | that failure's count |

## 3. L0, done

No product code. **Done 2026-12-22**, on Claude Code 2.1.325: the user's own runs of the tutorial's toy projects
([`../../../41-agents-tutorial/try`](../../../41-agents-tutorial/README.md)) for 1 and 2, and scripted runs on Haiku in a scratch
project for the rest.

| # | Check | Found | Feeds |
|---|---|---|---|
| 1 | text printed by a `SessionStart` hook is in the model's context | **holds**: at start, after a resume, after a compaction, after `/clear`. After a compaction the earlier text is gone and the new one is there. **`/clear` gives a new session id** | [`../3-agent/3-hooks.md`](../3-agent/3-hooks.md) §4 |
| 2 | a `Stop` hook that exits `2` keeps the turn going, once, and its line is read | **holds**: the note was written each time. **It also speaks when the agent stopped to ask you something**, before you can answer. So it is a reminder, off by default | the same, §3 |
| 3 | `additionalContext` from a `PostToolUse` hook reaches the model | **holds** | the same |
| 4 | all of it runs with no person: `claude -p`, and with `--plugin-dir` | **holds**. The benchmark ran: 3 of 3 in both arms, one trial each. The toy tasks are too easy to tell the arms apart | the benchmark |
| 5 | the status line is given `cost.total_cost_usd` and `context_window`, and how often | **holds**: about once for each answer of the model; from 0 again after `/clear` | [`../4-measure/1-the-ledger.md`](../4-measure/1-the-ledger.md) §3 |
| 6 | telemetry events carry tokens, cost, the session and `prompt.id`, and reach a local receiver | **holds**: the events' costs add up to the run's own total exactly. They also carry the account's email | the same |
| 7 | a skill with `` !`command` `` gets the command's output; how often a skill is opened when a hook's text names it | **holds**, once the skill is allowed. Named plainly 10 of 10 · not named 9 · *read the draft, then use the skill* 4 | [`../3-agent/4-skills.md`](../3-agent/4-skills.md) §3, §4 |
| 8 | a command the agent runs sees its session's id, the same id the hooks are given | **holds** | [`../3-agent/3-hooks.md`](../3-agent/3-hooks.md) §4 |
| 9 | a session killed in the middle of a tool | **no hook runs**: no `Stop`, no `SessionEnd`. The edit made before it is on disk. A new session gets its start text; the killed one can also be resumed, and knew where it was | the same; [`../2-change/2-cases.md`](../2-change/2-cases.md) §5 |

## 4. L1

Written out, commit by commit: [`2-l1.md`](2-l1.md).

**What is true after it:** an approved plan, the plugin, and the word *go* are enough for an agent to take the next leaf, do
it, and leave the state for the next reader. In a worktree of its own or in the one checkout: it makes no difference.

**The ground is cleared first**, in its own commits, because L1 is built on it:

| Cleared | Is | Where |
|---|---|---|
| **a task is held by a session's name, and no place is in any state** | the claim on the task is already in the store, and so is each session's name. What goes is the file in the worktree that says *who works here, and on what*: the task in hand is found from the claims of the session's name. A session that starts is told what other sessions hold, and `take` goes on with it. After `/clear` the name stays, by the program's process | `here.rs`, `store.rs`, `act.rs` · [`../../storage/02`](../../storage/02-the-files.md) §6, with the code |
| **the default kind `list` goes** | six default kinds. None of them exempts a parent from the number of children: `wide` is said, never refused | `kinds.rs` and its test · [`../../model/00`](../../model/00-one-rule.md) §7 |
| **a leaf is done when `finish` says so** | the lines that read *done* and *landed* from the code move to the later file | [`../../model/00`](../../model/00-one-rule.md) §8, [`01`](../../model/01-task-and-touch.md) §4, [`03`](../../model/03-needs-flags-experiments.md), [`04`](../../model/04-drift-and-as-built.md) §4 → [`10`](../../model/10-later.md) |

| Part | Is | Where, in the code as it stands |
|---|---|---|
| **taking** | `next` · `take <id>`: a claim on any task, covering what is under it; one claim on any path (S5). `next` returns the job and its brief; with a task still in hand it asks about that one first ([`../3-agent/3-hooks.md`](../3-agent/3-hooks.md) §3) | `act.rs`, `store.rs`, `cli/task/` · [`../../build/06`](../../build/06-the-one-rule-again.md) §5 (TK7) |
| **leaving** | `note` · `finish` (the three lines; the check, where one is written, is run, and a failing one is shown and does not block; the answer says what comes next) · `hand-back --why` (with its three lines) | `act.rs`, `log.rs`, `cli/task/` |
| **a request with no task** | you ask for something that is in no plan: the agent adds a task for it (a title, a description) and takes it, then works. Said by the skill `work` and by the line of a session that holds nothing; nothing forces it | `skills/work/SKILL.md`, `hook.rs` · `add` and `take` are the commands |
| **the brief** | PATH from the top · BESIDE · the end of the path on each read · the size by part · `show --size`, `--json` · the line for a task that was in hand when its session was lost | `brief.rs`, `sections.rs`, `told.rs` |
| **`path`** | from a task to a task or a node, by the lowest task above both | `compute.rs` (the tree is there); new `path.rs` |
| **`hook`** | `vnoc task hook session-start \| prompt \| edited \| stop \| pre-compact`: JSON in, the event's answer out. `edited` is the beat only; `stop` says nothing unless `[tasks.hooks] stop = "remind"`. The time since the last beat is shown on a task in hand | new `hook.rs`, `cli/task/hook.rs` |
| **the plugin** | `plugins/vnoc-tasks/`: the manifest, `hooks/hooks.json`, `skills/work/SKILL.md`. `vnoc agent install` installs it beside the two skills it installs today | new folder; `agents.rs` |
| **the benchmark** | `tools/tasks-bench`: Miniblog's likes plan, two arms, three trials, the graders of [`../4-measure/2-report-and-benchmark.md`](../4-measure/2-report-and-benchmark.md) §3; a stand-in agent for its own test | new, beside `tools/tasks-try` |

| Its proof | |
|---|---|
| by test | each hook command with the JSON of its event, and no agent: what it prints for a held leaf, for none, for a project with no plan, for a task held by another session; the same name and task after a `clear`; `stop` prints nothing by default, and with `remind` asks once for a task in a session; `next` with a task in hand asks about it; a brief's parts add up to its size; two sessions in one checkout each see their own task |
| by the benchmark | the likes plan: *plain* against *tool*; tasks done and never finished, with `stop` off and with `remind`; and the test of a second session after the first was killed |
| by hand | the user's watch of §2 |

Each part is one commit, with its files, its tests and its message, in [`2-l1.md`](2-l1.md). The picks still open are rows of
[`../../build/01`](../../build/01-order.md) §6.

## 5. What this replaces

These are brought in line each by the slice that builds it. Until then they stand.

| Older file | Says | Becomes | With |
|---|---|---|---|
| [`../../build/01`](../../build/01-order.md) §1, increments 9 and 10; TK7, TK8, TK10, TK19 | work, answer and review as steps of phase 1; hooks in phase 2 | TK7 is L1 · TK8 is L3 and L5 · TK10 is the three skills · TK19 is the hooks of L1 | L1 |
| [`../../storage/02`](../../storage/02-the-files.md) §6 | `here.toml` in the worktree says who works there and on what | the claim by a session's name, in the store; no file in a worktree | L1, with the code |
| [`../../model/00`](../../model/00-one-rule.md) §7 | seven default kinds | six: `list` goes | L1, with the code |
| [`../../model/00`](../../model/00-one-rule.md) §8 (C8) · [`01`](../../model/01-task-and-touch.md) §4 · [`03`](../../model/03-needs-flags-experiments.md) (landed) · [`04`](../../model/04-drift-and-as-built.md) §4 | *done*, *landed* and *as built* are read from the code | `finish` makes a leaf done; a parent counts finished leaves. Reading marks from the code is a later design | L1; [`../../model/10`](../../model/10-later.md) |
| [`../../agents/01`](../../agents/01-reaching-the-agent.md) | the inbox first, hooks later | hooks first: they are how the brief and what is new arrive | L1 |
| [`../../agents/04`](../../agents/04-the-skill.md) | one skill, `vnoc-task` | three short skills in a plugin; what must happen is in the brief | L1, L2 |
| [`../../agents/06`](../../agents/06-context-and-seams.md) | zoom, the path, the finder, as a direction | zoom and the path are L1; the finder waits for a measure | L1 |
| [`../../model/07`](../../model/07-plans-and-tasks.md) §4.5 | a change above a task is a quiet mark with a hash | a message: a note passed on, a copy for each task, one answer ([`../2-change/1-messages.md`](../2-change/1-messages.md)) | L3 |
| [`../../model/10`](../../model/10-later.md) §2, §3 | one reader passes a change down, and the tasks under it are held; what is learned goes up | both are messages, passed directly or level by level | L3 |
| [`../../storage/02`](../../storage/02-the-files.md), the log | its records | four more in L3: a message's copy and its answer, a request and its answer; one for spend, in L4 | with the code |
| [`../../model/10`](../../model/10-later.md) §7 | `[run]`: which program, which model | agents in the configuration, and roles ([`../3-agent/5-agents-and-roles.md`](../3-agent/5-agents-and-roles.md)) | L6 |
| [`../../model/00`](../../model/00-one-rule.md) §5 (C10) · [`../../build/04`](../../build/04-phase-2-two-worktrees.md) | a meeting is a question when both sides are in hand in two places | in hand by two sessions, wherever they work | L8 |
| [`../../README.md`](../../README.md), D6 | *the log is the history* | the log says who and why, git keeps the text | the store's history |
| [`../../model/07`](../../model/07-plans-and-tasks.md) §4.1 | what a task said before *is in its log* | true of a title and a description. A document's old text is in the store's history | the store's history |
| [`../../storage/02`](../../storage/02-the-files.md) | the store's own files | one more place: `.git/vnoc/history` | the store's history |

Next: [`2-l1.md`](2-l1.md) · Back: [`../README.md`](../README.md)
