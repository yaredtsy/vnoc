# 29 · model 10. Later: designed, not in the model

```
later
├── 1. what this file is
├── 2. a change passed down by one reader     with its hold
├── 3. what is learned goes up
├── 4. the lead, and the ladder                who speaks for a task · a question goes up one lead at a time
├── 5. an agent as a stage of a review
├── 6. a branch that work lands on
└── 7. which program, which model: `[run]`    comes with the agent hooks
```

## 1. What this file is

Designs that are worked out and **not part of the model**. Nothing in [`00`](00-one-rule.md) to [`09`](09-context-rules-skills.md)
depends on them, no step of the build is scheduled for them, and each must pass the test of [`00`](00-one-rule.md) (no rule by
depth, no special type, no task made by the core) before it is brought in. They are kept here so that the model files hold only
what is built or about to be.

In the build, until one of these is brought in: a change above a task is the quiet mark `parent-changed`, and nothing waits ·
`ask` goes to you · a review's stages are `command` and `you` · `[lead]` is a table the files keep and nothing reads · `[run]` is not a key of a task · the answer
`lead` of the settings is read as `you`.

## 2. A change passed down by one reader

When the words or the documents of a task change and several agents work under it, each of them reading the change alone is
many readers and no agreement.

| Rule | Why |
|---|---|
| **a change is passed down by one reader, not read by everyone.** When the words or the rules of a task change and open tasks are under it, one job appears on that task: **pass it down**. It is done by the task's **lead** (below), or by you when it has none | six agents that each read the same paragraph reach six conclusions, and nobody checks that they fit. Which tasks a paragraph is about cannot be read from it by a program: someone must read it once, for all |
| **the answer of that job is one proposal**: for each open task under it, *still right*, with a why, or a change to that task's plan (a touch, a why, a new task, a drop). It is all written or none of it, and approved as one (the family `plan-change`) | one yes for the whole consequence of a change. The difference is shown node by node (§4.1) |
| **it goes down one level of leads at a time.** A task under it that has a lead of its own gets one line of the proposal, and that lead passes it down inside its own part | a big task is planned by its own planner; the top's lead does not rewrite leaves it never read |
| **only the tasks whose plan really changed are told**, each with the difference of its own leaf: the message a changed plan always gives ([`../agents/01`](../agents/01-reaching-the-agent.md) §2). The others lose their mark and hear nothing | one reader, then two precise messages |
| **while it is not passed down, the tasks under it are held at a break**: work in hand goes on · `finish` waits · `next` gives no new leaf under the changed task. Each says why: *"the plan of Miniblog changed and is being passed down"* (`[tasks] on-change = "hold"`, the default; `"go-on"` holds nothing) | an agent is not stopped in the middle of a step, and nothing is closed, committed or started on the old words |
| **an agent whose plan was changed may object, once**, with a why (`vnoc task object "<why>"`). It is a question like any other: it starts at the lead above that task and goes up the ladder below (the name `objected`) | agree, or say why not, and someone decides. Agents that answer each other back cost much and seldom end |

## 3. What is learned goes up

When a task returns, its result is put back beside the parent's plan, and what is left of that plan is looked at again
([`../research/02`](../research/02-methods.md)).

| Rule | Why |
|---|---|
| **when a task closes, what its finish notes call `unexpected` or `left out` is added up onto its parent** | a parent is its children added up; so are their notes. Nothing new is stored: it is read from the finish records under it |
| **the next task beside it is told**: its brief has `LEARNED  2.1: the store has no delete; codes are only ever disabled` | 2.2 was planned before 2.1 found that out |
| **the drafts beside it get the quiet mark `learned`**, and whoever splits one reads those lines first | the layer under a draft is painted with what the layer beside it showed |
| a finished task beside it is not reopened by it: its own check, run again, says whether it broke ([`08`](08-done-and-wrong.md) §4) | words do not undo work; a failing check does |
| it stops at the task that was taken: what is learned in one place reaches another only as a note you or an agent leaves (`vnoc task note --on <id>`) | two branches do not share a plan |
| **a change that a task needs above itself is asked for, not made**: `vnoc task ask "comments need an author: who makes User?" --option … --pick 1 --why "…"` (the name `asked-up`). In the first build it goes to you. The answer is a change at the level that owns it, and it is passed down as every change is | an agent owns the task it took and nothing above it. So a change only ever travels down; what travels up is a question, or what was learned |
| nothing is started again because of it. A task that is affected gets a change to its plan; a finished leaf is opened for a new round only when its own node must change ([`08`](08-done-and-wrong.md) §4) | work is kept wherever the change does not reach it |

## 4. The lead, and the ladder

**The lead.** A task may name an agent that speaks for it and for everything under it: `[lead]`, with `agent` and `model`, as
`[run]` names a worker ([`../agents/03`](../agents/03-agent-and-model.md) §1).

**The lead.** A task may name an agent that speaks for it and for everything under it: `[lead]`, with `agent` and `model`, as
`[run]` names a worker ([`../agents/03`](../agents/03-agent-and-model.md) §1).

| A lead | |
|---|---|
| has three jobs | passes a change down · answers what the settings give to `lead` ([`05`](05-situations-and-settings.md) §1) · settles an objection, and a question asked up |
| holds no leaf, no branch and no claim | it plans and decides; it writes no code. Its jobs are listed by `vnoc task lead <id>` |
| is the nearest one above a task | set on the top, or on any task. Nearest wins ([`00`](00-one-rule.md) §7) |
| **there is always one above.** A task's lead is the nearest agent named above it; not every level names one. Above every top task is the project, and its lead is `[tasks.lead]` in the settings. Where nobody is named, it is you | a question always has somewhere to go, and the ladder always ends. Several top tasks need no task above them to hold them together: the project's lead is that, and it is who a question between two of them reaches. A small plan names nobody and works as it did |
| is never trusted more than an agent is: what it decided is on the list of things decided without you, and can be opened again | |

**The ladder.** A question goes up one lead at a time, until one decides. What comes down depends on the decision.

**The ladder.** A question goes up one lead at a time, until one decides. What comes down depends on the decision.

```
 q41  comments need an author: who makes User?                 asked by C on 2.1
      ↑ lead of add comment   passed up: "a new model is outside this feature"
      ↑ lead of Miniblog      decided:   a new task `users`

 a change:   Miniblog gets the task ─▶ add comment's plan changes ─▶ 2.1 reads User        step by step, to whoever it concerns
 a no:       lead of Miniblog ─▶ lead of add comment ─▶ C                                  only down the path it came up
```

| Rule | Why |
|---|---|
| **the asker never picks a lead.** `ask` goes to the nearest lead above the leaf | a leaf does not know whether its question is about its own task or about the project |
| **a question about one node starts at the lowest task that has every task touching that node under it**: a rename ([`02`](02-ghosts-and-new-code.md) §1) | a rename inside one feature does not leave it; one that another feature reads is decided above both |
| **a lead decides, or passes it up with a line of why**. It is never sent to several leads at once | decided at the lowest level that can, and by one reader at a time: a lead lower down may settle it, or stop it, before anyone above has spent anything on it |
| **a question is one thread**, kept with the question: each lead that passes it adds a line, and the next reads all of it | nothing a lead added is lost. Where the question is now is the thread's last line: no route is stored anywhere else |
| **a decision that changes the plan comes down step by step.** The lead that decides changes the plan at its own level. At the next level, whoever it concerns is told, or their plan is changed; then their children; and so on down (*pass it down*, above). It reaches every task it concerns, not only the path the question came up | a change concerns whoever it touches, not only who asked |
| a lead that agrees does not answer and then change: the change of plan is the answer, and the thread is named in it | one act |
| **a decision that changes nothing (a no) goes down only along the path the question came up**: each lead that passed it up, then the asker. Nobody else is told | nobody else was concerned |
| **an objection may come from any task the change reaches.** It is a question like any other: it starts at the lead above that task, and goes up from there | nobody can say beforehand where a change will be found wrong |
| you may decide any question at any step, and that ends its way up | the ladder is for your time, not against your say |

## 5. An agent as a stage of a review

A third stage beside `command` and `you` ([`00`](00-one-rule.md) §3): `by = "agent"`, with `agent` and `model`, named as a worker
is. Its job is `vnoc task review <id>`: the closing review you would get (the check, as built, each description), printed as a
brief. It ends with `pass <id> --why "…"` or `send-back <id> "<line>"`. It is never the agent that built the task (S12). Until it
is built, a stage `agent` in a file is read as `you`.

## 6. A branch that work lands on

`branch` on a task is, in the model, a line shown in the brief ([`00`](00-one-rule.md) §4). What it could become: the place work
under it lands. A big task on the branch `search` has parts worked at the same time, each on a branch of its own, landing on
`search`; `search` lands on main when the task closes. *Landed* for a task would then be read against the nearest `branch` above
it, and against `[tasks] main` where there is none. It needs no new rule, only the walk of [`00`](00-one-rule.md) §7. It is not
built, because nothing yet shows that the core must know it: the people and agents doing the merges already do.

## 7. Which program, which model: `[run]`

Who does a task is `assigned` ([`00`](00-one-rule.md) §2). Which program starts that agent, and with which model, is
`[run] agent` and `model`, designed in [`../agents/03`](../agents/03-agent-and-model.md): `▶` would copy the whole command
(`claude --model sonnet "Work on task k7f3: …"`), and `vnoc task run` would start it. It comes with the agent hooks: until then
nothing starts an agent, and `▶` copies only the line for it, with no program in front.
