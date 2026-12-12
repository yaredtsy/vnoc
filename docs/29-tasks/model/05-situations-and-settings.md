# 29 · model 05. Situations and settings: who decides

```
situations and settings
├── 1. the idea               one table, six answers
├── 2. the situations         fifteen families, the three presets · the names
├── 3. where it is set        built in → project → this clone → the tasks, from the top down
├── 4. the other settings     main · agents · times
├── 5. saying no              sent back, with a note
└── 6. what an answer is     one command
```

## 1. The idea

Should the agent decide a flag, or decide and wait for you? And how do you set all of it for your need?

There are many such moments: a flag, an unreviewed need, a quiet claim, an agent's plan, seven kinds of drift. So:

> **A situation is anything that may need someone to decide. Every situation has a name. One table says, for each name, one of six answers.**

| Answer | Who decides | Is the leaf held? | You see it |
|---|---|---|---|
| **`off`** | nobody. It is not computed | no | nowhere |
| **`show`** | nobody. A mark on the task and the node | no | where you look |
| **`agent`** | the agent that has the task. It must answer, with a line of why, before its next write on that leaf | only until the agent has answered | in the log; in *Your turn* under *decided by an agent*, until you have seen it. **Undo** reopens it |
| **`lead`** | the lead of the task: the nearest agent named above it, then the project's, and you where none is named ([`07`](07-plans-and-tasks.md) §4.5). A lead may pass it up to the lead above. Leads are built after stop 2 (TK20); until then this answer is read as `you` | yes, for the lead. The agent goes on with its next ready leaf | in the log; under *decided by an agent*, as above. **Undo** reopens it |
| **`confirm`** | the agent proposes, with a reason; **your click** makes it so | yes, for you. The agent goes on with its next ready leaf | *Your turn*, with the agent's pick chosen already. One click, or send back with a line |
| **`you`** | you | yes | *Your turn*. An agent may still leave a proposal: it is shown as a note under the choices |

It is a ladder: each step asks more of you and risks less. A preset is a column of answers; your need is which column, and which rows
you move.

When nobody has the leaf (it is `todo`), `agent` means: whoever takes it is told in the brief and must answer first. `confirm` and
`you` are in *Your turn* at once.

## 2. The situations

**Fifteen families.** Every situation has a name, and **a name follows its family** unless you give it a row of its own
([`00`](00-one-rule.md) §5, §6).

For the five families of a meeting there are two answers: for one that is **planned** (two units both intend it) and for one that
**happened** (the code or the words moved already).

| Family | Is | `hands-on` | **`balanced`** | `hands-off` |
|---|---|---|---|---|
| **two tasks meet on a node** ([`03`](03-needs-flags-experiments.md) §3, [`04`](04-drift-and-as-built.md) §3) | | planned · happened | planned · happened | planned · happened |
| `both-write` | two units write one node | you · confirm | **confirm · agent** | agent · agent |
| `both-add` | two units add to one node. `show` means: parked for the merge, by itself | confirm | **show** | show |
| `read-write` | one reads what another writes; or the words above a task changed | confirm · agent | **agent · show** | show · off |
| `both-create` | two create one address | you · you | **you · confirm** | confirm · agent |
| `remove-use` | one removes what another uses | you · you | **you · confirm** | you · agent |
| **the plan, and the work** | | | | |
| `plan-check` | asked when a plan is written or taken; whoever plans answers, with a why | confirm | **agent** | agent |
| `plan-change` | an agent changes what the plan says, or what proves it | you | **confirm** | show |
| `expand` | a draft is split into subtasks: who says yes ([`07`](07-plans-and-tasks.md) §4.1) | you | **you** | agent |
| `your-plan` | a plan or a split **you** write: approved as written (`off`), or proposed for your own yes (`you`). The first build has these two answers only ([`../build/05`](../build/05-phases-3-to-5.md), *After stop 2*: an agent that reviews a plan) | off | **off** | off |
| `off-plan` | the work is not what the plan says | confirm | **show** | show |
| `went-back` | finished work is not as it was | you | **agent** | agent |
| `proof` | a task closed without its proof | you | **show** | show |
| **branches, and waiting** | | | | |
| `branch` | a branch is not where it should be | you | **agent** | agent |
| `stuck` | a leaf waits on what nobody is doing | you | **you** | show |
| **only a person** | | | | |
| `yours` | nobody else can say | you | **you** | you |

```toml
[tasks.when]
both-write    = "you"          # a family: both of its names, planned and happened
changed-under = "agent"        # one name, over its family
```

**The names**, each with its family. A name is the word in a record and in a message; it is a row of the table only when you make it one.

| Name | Family | Is |
|---|---|---|
| `both-change` | `both-write` · planned | two units write one node |
| `changed-under` | `both-write` · happened | a node a leaf will write changed |
| `both-add` | `both-add` | two units add to one node. `show` means: parked for the merge, by itself ([`03`](03-needs-flags-experiments.md) §4) |
| `read-while-changed` | `read-write` · planned | one reads what the other writes |
| `read-changed` | `read-write` · happened | a node a leaf reads changed |
| `parent-changed` | `read-write` · happened | the words above a task changed after it was written. A quiet mark: plans are kept up to date all the time |
| `rules-changed` | `read-write` · happened | a rule a task is told changed (on a node, or on a task above it). For work in hand it is always read first; this row is for finished tasks: a mark ([`09`](09-context-rules-skills.md)) |
| `learned` | `read-write` · happened | a task beside this one, or under it, closed with something unexpected or left out ([`07`](07-plans-and-tasks.md) §4.5) |
| `both-create` | `both-create` · planned | two units create one address |
| `already-there` | `both-create` · happened | a node a leaf creates exists |
| `used-while-removed` | `remove-use` · planned | one removes what the other uses |
| `gone` | `remove-use` · happened | a touch's node is gone |
| `not-in-plan` | `off-plan` | the branch changed a node no touch names |
| `not-touched` | `off-plan` | a planned write did not happen |
| `left-the-plan` | `off-plan` | an agent adds a touch while working (`vnoc task touch`) |
| `rework` | `off-plan` | an agent goes back to a finished leaf of its own unit: a new round |
| `left-out` | `off-plan` | a finish note leaves something out: a leaf is proposed for it |
| `nothing-to-do` | `off-plan` | a leaf finished with nothing changed, and said why |
| `add-changed` | `off-plan` | a touch said `adds` and took something away. It becomes `changes`, and its flags follow their own rows |
| `ripple-outgrew` | `off-plan` | a ripple node with more changed lines than its leaf's write |
| `unreviewed-need` | `off-plan` | building on a leaf you have not passed: of the same branch, or taken from another unit's branch ([`03`](03-needs-flags-experiments.md) §1) |
| `uncommitted` | `off-plan` | work that is under no commit point, or that was not committed at one ([`00`](00-one-rule.md) §4) |
| `no-task-work` | `off-plan` | a worktree or branch of this clone has changed nodes and no task |
| `merge-doubled` | `off-plan` | a line both sides added is in the merged node twice ([`03`](03-needs-flags-experiments.md) §4) |
| `similar` | `plan-check` | a `creates` with the same name as something else ([`02`](02-ghosts-and-new-code.md) §5) |
| `wide-ripple` | `plan-check` | a `with` ripple of more than three nodes: it must say why it cannot be done in steps (`ok = { wide-ripple = "…" }`) |
| `untied` | `plan-check` | a ripple node that never names its leaf's node ([`01`](01-task-and-touch.md) §4) |
| `still-used` | `plan-check` | a `removes` on a node that something still names, and that this plan neither changes first nor has in its ripple ([`01`](01-task-and-touch.md) §3) |
| `ripple-grew` | `plan-check` | more nodes name the leaf's node now than the ripple lists |
| `replanned` | `plan-change` | an agent changes the **why** of a leaf of its own unit |
| `renamed` | `plan-change` | a planned node gets another name or place: proposed by the agent before it is built, or at `finish` when it was built that way (*the same?*). After a yes every task that reads the node follows ([`02`](02-ghosts-and-new-code.md) §1) |
| `passed-down` | `plan-change` | the words or rules of a task changed, and its lead (or you) proposes what changes in the tasks under it ([`07`](07-plans-and-tasks.md) §4.5). Under `confirm`: the lead proposes, you say yes once. After stop 2 |
| `objected` | `plan-change` | an agent says no, with a why, to a change that was passed down to its task. Decided by the lead or by you; never by the agent that objects. After stop 2 |
| `asked-up` | `plan-change` | an agent asks for something it cannot decide in its own unit (`ask`). In the first build it goes to you; after stop 2 it goes up the ladder of leads until one decides |
| `out-of-scope` | `plan-change` | a subtask writes outside its draft's scope |
| `test-changed` | `plan-change` | a test changed that the leaf's plan does not name |
| `notes-on-removed` | `plan-change` | a removed node had notes, or a rule note: move them, or let them go |
| `expand` | `expand` | a draft is split into subtasks: who says yes ([`07`](07-plans-and-tasks.md) §4.1) |
| `your-plan` | `your-plan` | a plan or a split you wrote ([`01`](01-task-and-touch.md) §2) |
| `rework-passed` | `went-back` | the same, on a leaf you had passed. It is in review again |
| `broke-earlier` | `went-back` | a finished leaf's check fails after a later leaf changed something |
| `built-on-sent-back` | `went-back` | a leaf was sent back, and later leaves of its branch were built on it meanwhile |
| `changed-after-pass` | `went-back` | a passed leaf's node changed again, **by something that is not a round of that leaf** (a hand, another unit) |
| `main-moved` | `branch` | a unit landed and changed a node an open unit writes: where its merge leaf goes: now, at the end, or not now. It is a line of the merge leaf, not a message of its own ([`03`](03-needs-flags-experiments.md) §4) |
| `behind-main` | `branch` | what a leaf needs is on main and its branch is older. At a landing it is a line of the merge leaf; alone, a message |
| `merge-needed` | `branch` | a merge leaf is ready and its unit has no agent |
| `off-branch` | `branch` | a worktree that holds a claim is on another branch than the claim's |
| `take-from-branch` | `branch` | a leaf takes code it needs from another unit's branch before that unit has landed ([`03`](03-needs-flags-experiments.md) §1). It has a built-in row of its own: `you` · **`confirm`** · `agent` |
| `needs-experiment` | `stuck` | a leaf reads an experiment's ghost |
| `creator-not-started` | `stuck` | a leaf waits for a unit nobody started |
| `giver-gone` | `stuck` | a unit took code from another unit's branch, and that unit was dropped or will not land ([`03`](03-needs-flags-experiments.md) §1) |
| `no-check` | `proof` | a leaf finished *not checked* |
| `check-failed` | `proof` | a leaf finished with a failing check |
| `merge-lost` | `yours` | a merge dropped lines the other side added |
| `quiet` | `yours` | a claim with no beat |
| `experiment-merged` | `yours` | an experiment's branch is in main |
| `store-edited` | `yours` | a task's file says something its log does not |

| Rule | Why |
|---|---|
| **floors:** `yours` cannot be set under `you`, and neither can a planned `remove-use`; `off-plan` and `plan-change` cannot be `off` | the first has no agent to ask; the second is the meeting that breaks code; the last two are the net under the whole plan |
| `agent` on a planned meeting means **the agent that meets it first** answers, and that closes it. The other unit's agent is told at its next command, and can reopen it once with a reason (then it is yours) | the first build has no two agents talking; this is the honest small form of B4 |
| for an **experiment** every family is `hands-off`, and its planned meetings are asleep whatever the table says ([`03`](03-needs-flags-experiments.md) §5) | |
| an answer that the table does not know (a newer V-NOC wrote `"vote"`) is read as `you` | the safe side |
| a family or a name that the table does not know is read as `yours` | the same |

## 3. Where it is set

One walk, from the built-in preset down to the task itself ([`00`](00-one-rule.md) §7). The nearer one wins, row by row.

| Level | File | For | Written by |
|---|---|---|---|
| **built in** | the preset `balanced` | everyone who never opens a setting | — |
| **the project** | `.vnoc/vnoc.toml`, `[tasks]` | the team: committed, reviewed like code | by hand, or `vnoc task config set --project …` |
| **this clone** | `<store>/settings.toml` ([`../storage/02`](../storage/02-the-files.md) §5) | you, on this machine, in every worktree at once | `vnoc task config set …`, and the settings screen |
| **a task**, any task | `[when]` in its `task.toml`: for it and everything under it | "this refactor is risky: ask me everything"; or one risky subtask of it | `vnoc task config set --task <id> …`, the task's menu |

```toml
# .vnoc/vnoc.toml                     the team's choice
[tasks]
preset = "balanced"                   # "hands-on" | "balanced" | "hands-off"
main   = "main"                       # the branch that "landed" means

[tasks.when]                          # single rows, over the preset
both-change    = "you"
read-changed   = "off"

[tasks.quiet]
after = "15m"
```

```toml
# <store>/settings.toml               mine, on this clone
[when]
not-in-plan = "confirm"

[run]                                 # agents/03
agent = "claude"
model = "sonnet"
```

`vnoc task config` prints the table that is in force, and for each row where it comes from:

```
 preset  balanced (built in)
 both-change          you        .vnoc/vnoc.toml
 read-while-changed   agent      preset
 not-in-plan          confirm    this clone
 quiet                you        preset · after 15m (.vnoc/vnoc.toml)
 …
 for k2b0 (Give the stock back…):  gone = you   (the unit)
```

| Rule | Why |
|---|---|
| a worktree reads `.vnoc/vnoc.toml` **of the main checkout** when it can find it, else its own | two branches with two `vnoc.toml` must not give one clone two sets of rules **[check]** TK0 check 1: finding the main checkout from a linked worktree |
| the settings are read at each decision, never copied into a task | changing a row changes what happens next, at once |
| a row changed from `agent` to `you` does not reopen what agents already decided; **Undo** on each does | a setting is about the future |
| on screen (phase 3): one page, the table of §2 with a preset picker on top and a dropdown in each row; a row that is not the preset's is marked; each level is a tab | the same thing `config` prints |

## 4. The other settings

| Key | Default | Is |
|---|---|---|
| `[tasks] main` | found ([`03`](03-needs-flags-experiments.md) §1) | the branch a leaf lands on |
| `[tasks.quiet] after` | `"10m"` | no beat for this long: quiet. `"off"` never |
| `[tasks.run] agent`, `model` | none | [`../agents/03`](../agents/03-agent-and-model.md) |
| `[tasks.agents.<name>]` | built in for the known agents | how each agent is started (phase 4) |
| `[tasks] bring-in` | `"merge"` | how the unit that lands late takes main in: `"merge"` (it merges and resolves) · `"rebase"` · `"ask"` (you are asked each time) ([`03`](03-needs-flags-experiments.md) §4). **Who** decides now, at the end or not now is the row `main-moved` |
| `[tasks] place` | `"ask"` | where a unit is worked: `"worktree"` · `"branch"` · `"here"` · `"ask"` · `"agent"` ([`03`](03-needs-flags-experiments.md) §2). On a task: `place` |
| `[tasks] guard` | `"remind"` | what is done about work outside the plan: `"watch"` · `"remind"` · `"hold"` ([`../agents/05`](../agents/05-going-around.md) §6) |
| `[[tasks.reviewer]]` | one stage: `by = "you"` | the stages of a review, in order, each `by = "command"` (with `run`) · `"agent"` (with `agent`, `model`; built after stop 2, read as `you` until then) · `"you"`. `reviewer = []`: no review. On a task it is `[[reviewer]]` ([`08`](08-done-and-wrong.md) §6) |
| `[tasks] on-change` | `"hold"` | after stop 2, with pass-down; the first build holds nothing. While a change above a task is not passed down: `"hold"` (work in hand goes on; `finish` waits; `next` gives nothing new under it) · `"go-on"` (nothing is held) ([`07`](07-plans-and-tasks.md) §4.5) |
| `[tasks.lead] agent`, `model` | none: you | after stop 2. The lead of the project: above every top task, and where a question between two of them goes. On a task it is `[lead]` |
| `[tasks] review` | `"unit"` | the smallest thing you are asked to pass: each `"unit"` when it closes · each `"step"` · each `"leaf"`. A unit's closing review always comes ([`00`](00-one-rule.md) §3) |
| `[tasks] recheck` | `"touching"` | when a leaf is finished, which finished leaves' checks run again: those that read or write what it changed, or whose node names it (`"touching"`), `"all"`, `"none"` |
| `[tasks] rule-tag` | `"rule"` | the tag that makes a note on a node a rule for whoever writes there ([`09`](09-context-rules-skills.md) §3) |
| `[tasks] commit-message` | `"{unit}: {title}"` | the message for a task that says `commit = true`. `{key}`, `{title}`, `{unit}`. **Where** commits are made is not a setting: it is the mark `commit` on a task ([`00`](00-one-rule.md) §4) |
| `[tasks] why-min-words` | `3` | the check of [`01`](01-task-and-touch.md) §3 |

## 5. Saying no

How a rejection with a note works.

There are five places where you say no. **They are one record** (D19):

| You say no to | The task goes from → to | The agent must then |
|---|---|---|
| a proposed plan | `proposed` → `proposed`, marked *sent back* | send the plan again (`plan --replace <unit>`), or you delete it |
| a finished leaf (review) | `review` → `doing` (if its agent still has the unit) or `todo` | do it again |
| an answer an agent proposed (`confirm`) | the situation is open again | propose another, or ask |
| a thing an agent decided (`agent`, then your **Undo**) | the same | the same |
| a request to leave the plan (`left-the-plan` under `confirm`) | the touch is removed | stay in the plan, or ask |

The record, in the task's log:

```json
{"type":"sent-back","id":"e41","by":"you","at":"2026-12-01T10:44:00Z","on":"e38","text":"Wait longer on the second attempt only."}
```

| Rule | Why |
|---|---|
| **a line is required** | a no without words is the worst handoff |
| `on` names what was refused: a finish, a proposal, a plan | the agent reads the two together |
| it may carry **what to do instead**: for a flag, your own answer; for a question, another option. Then it is not only a no: the situation is settled your way | most of your rejections of a flag are "no: the other one first" |
| **the agent meets it three ways**, whichever comes first: on top of the next `vnoc task` command it runs in that worktree · pushed by a hook at its next turn (phase 2) · printed by `wait` | [`../agents/01`](../agents/01-reaching-the-agent.md) |
| **its next write on that task is refused until it has read it**: `vnoc task show <id>` is reading it | a tour's Stop (tours D10). An agent in the middle of a step cannot go on as if nothing was said |
| the brief of a task that was sent back starts with it: `SENT BACK by you 10:44 · "Wait longer on the second attempt only."` | the next agent may be another one |
| the count is on the card: `↩ 1` | how often a task came back is the first sign of a bad plan |

A plan sent back three times, or a leaf, is a situation of its own for you only: the card says `sent back 3 times`. Nothing more
is done by itself: it is the sign that the plan, not the agent, needs your words.

## 6. What an answer is

Every situation is a question the core asks, and every question is answered with one command ([`00`](00-one-rule.md) §6): what
is picked, and why.

```
vnoc task answer <q> <option> --why "…"
```

| The question | Its options |
|---|---|
| a meeting that is planned (`both-change`, `read-while-changed`, `both-create`, `used-while-removed`) | `first <task>` · `at-merge` (not for `used-while-removed`) · `no-effect` |
| a meeting that happened (`changed-under`, `read-changed`, `gone`, `already-there`, `parent-changed`) | `still-right` · `replanned` (after the touch, its why or the plan was edited). For `gone` and `already-there` there is no `still-right` |
| `main-moved`: where the merge leaf goes | `now` · `at-the-end` · `not-now` |
| `take-from-branch` | `take` · `wait` (until the giver has landed) |
| a `plan-check` (`similar`, `wide-ripple`, `untied`, `still-used`) | `ok`, with the why. In a plan file it is given with the plan: `ok = { similar = "<why>" }` |
| `left-the-plan` | `vnoc task touch <role> <node> --why "…"` is the answer |
| anything | `vnoc task ask …`: hand it to you, whatever the table says |

Under `agent` the answer takes effect, and `answer <q> --reopen "<why>"` opens it again (the button **Undo**). Under `confirm` it
is printed as *proposed, waits for a person*, the agent takes its next ready leaf, and your `answer <q>` with no option takes the
agent's pick. Under `you` it is kept as a note. The command is the same in all three, so the skill teaches one thing, and the table
can change without the skill changing.

Next: [`06-edge-cases.md`](06-edge-cases.md)
