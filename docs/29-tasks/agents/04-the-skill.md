# 29 · agents 04. The skill: how it is made

```
the skill
├── 1. where words reach an agent        five places, and what each is good for
├── 2. what goes where
├── 3. the order of work                 the commands first, the skill last and from failures
├── 4. writing it                        ten rules
├── 5. SKILL.md, as a skeleton
├── 6. one skill or two
└── 7. the trial is how it is written
```

What is the best way to create the skill. This project has made two (`skills/vnoc`, 21.06; and
`skills/vnoc-tour`, 26.04, written over four rounds of trials). This file is what those two taught, applied to tasks.

This file is about the skill V-NOC ships, which teaches an agent to use tasks. **Your own rules and skills for your project** are
a different thing with a different home: the ones that must last are notes on the code, the ones for one job are on its task, and both reach the agent in the
brief ([`../model/09`](../model/09-context-rules-skills.md)).

## 1. Where words reach an agent

A skill is only one of five places, and not the strongest.

| Place | When the agent reads it | How well it is followed | Size |
|---|---|---|---|
| **the rules block** in `AGENTS.md` / `CLAUDE.md` (written by `vnoc agent install`) | always: it is in every session from the first turn | well at the start, less as the session grows | a few lines. Every line is paid for in every session |
| **the skill's description** | always, as one line among many. It decides whether the skill is opened at all | it is a trigger, not an instruction | one sentence and its trigger words |
| **the skill's body** (`SKILL.md`) | once, when the description matched | well just after it is read; it fades | 60 to 90 lines |
| **`vnoc guide task`** | when the agent asks | well: it asked | any |
| **what a command prints** | **at the moment it matters, every time** | **best of all.** It is the newest thing in front of the model, and it is about exactly what it is doing | a few lines each |

The last row is the lesson of the tours' trial: an agent 40 turns into a job does not remember rule 7 of a skill, and it does read
the line the last command printed. **So the command's output is the real instruction, and the skill is what gets the agent to run
the first command.**

## 2. What goes where

| A thing the agent must know | Goes |
|---|---|
| tasks exist in this project; do not change code without one; which skill | **the rules block**: two lines (below) |
| when to use tasks: the words a person says | the description |
| the loop, in order; the judgement calls (what is a leaf, what is a ripple, `with` or `after`, when to ask instead of guess) | the skill's body |
| every flag, every field of the plan file, every situation's name | `vnoc guide task`, and each command's `--help` |
| what to do **now** | the command's output: the brief's LEAVE and MORE lines, the inbox, the exact command in every refusal |
| anything the core can check | **nowhere in words.** It is a refusal with the reason. A rule that the tool enforces is deleted from the skill |

The two lines for the rules block (always loaded, so that an agent that never opens the skill still knows; this is the first
answer to going around, [`05`](05-going-around.md)):

```markdown
- This project plans work as V-NOC tasks. Before changing code, run `vnoc task next` (or `vnoc task list`); if there is no task
  for what you were asked, say so and offer to plan it. Use the `vnoc-task` skill.
- Never approve, pass or answer a task yourself, and never edit files under `.git/vnoc/`.
```

## 3. The order of work

| # | Step | Why in this order |
|---|---|---|
| 1 | **build the commands, with refusals that teach** (TK1 – TK9) | every rule moved into the tool is a rule the skill does not carry |
| 2 | **write the smallest skill that could work**: the description, the loop in six lines, one worked example | a long first draft hides which lines matter |
| 3 | **run it with real agents** on the fixture, and read what they did (TK11) | you do not know what an agent gets wrong until it does |
| 4 | **add a line only for a failure seen twice**, and first ask: can the tool refuse this instead? can the output say it at the right moment? | most failures are fixed better outside the skill |
| 5 | run again, the changed parts only. Stop at the numbers of TK11 | a skill is never finished; it is good enough when the numbers hold |
| 6 | keep the runs (`tools/agent-trial/runs/`) and run them again when the skill or a command changes | a line added in May breaks what worked in April |

## 4. Writing it

21.06 §7's six rules hold. With what the tours added:

1. **The description decides everything.** Third person; what it does and when; the words a person would really say: *plan this
   as tasks · break this down · what is next · take the next task · work on task k7f3 · hand this over · what is left*. Test it
   both ways: requests that must open it, and requests that must not (a plain "fix this typo").
2. **Only what the agent lacks.** It knows how to plan and how to code. It does not know that a leaf is one node, that a plan
   waits for a yes, or what a ripple is.
3. **Every rule has its reason, in half a line.** *"Say why in one line: it is what the other agent reads when you meet on a
   node."* A rule with a reason is followed in cases the rule did not foresee; a rule in capitals is followed until it is not.
4. **One default, not a menu.** *"Run `vnoc task next`"*, not three ways to find work.
5. **The loop as a loop**, numbered, six lines, the commands in it. It is what the agent comes back to.
6. **One worked example, real, short:** a plan file of five tasks with one ripple, and one leaf from `next` to `finish`. An agent
   copies the shape of an example more faithfully than it follows a description of the shape.
7. **Say what a refusal means:** *"A command that exits 2 tells you every reason and the command that works: fix and send again.
   Exit 3: something was said to you; read it first."* Then no single refusal needs explaining.
8. **Say what is the user's:** approve, pass, answer, keep, drop. With the reason: *"they are the user's decisions; a plan you
   approve yourself was never reviewed."*
9. **Do not assume the tool is there**, and say what to do without it (the first line and the last section, as the other two).
10. **Nothing that dates, nothing the tool says better.** No list of flags, no field names beyond the example, no situation names.
    Under 90 lines. If it grows, something in it belongs in `vnoc guide task`.

## 5. `SKILL.md`, as a skeleton

Not the text: the text is written in TK10 and changed by TK11. The parts, and about how long each is.

```markdown
---
name: vnoc-task
description: Plans work as V-NOC tasks on the code's own functions, classes and files, and works them one at a time. Use when
  the user asks to plan, break down or scope a change ("plan this as tasks", "break this down"); when given a task id or asked
  what is next ("work on task k7f3", "take the next task"); and when asked to hand work over or say what is left. Needs the
  vnoc command.
---
# V-NOC tasks                                          (3 lines: what a task is; the plan is proposed; the user says yes)

## When asked to plan                                  (about 30 lines)
  from the top, one layer at a time: branch by what the user can do after it; split what is near, leave the rest as drafts
  read the code first · every leaf writes one node, and says why in one line · search before you create
  a leaf is a file for new code, a function for a change · a read of what a draft will create says `from`
  the three marks: `unit` where the parts share the least code · `step` for one sitting · `commit` where the branch is green
  what else must change goes into the leaf's ripple: the three questions; prefer `after`; find it yourself: `vnoc grep <word> --names`
  say `adds` when you only add · write the plan file · `vnoc task plan --file` · fix what it refuses · then stop: it waits for a yes
  the example plan file

## When given a task                                   (about 20 lines)
  the loop: next → note what you will do → work → note what was done → … → finish, with what was unexpected and left out
  stay in the plan: `touch` first · a ripple node that needs nothing: `skip`, with why
  commit only when `finish` says so, with its message

## When you cannot go on                               (about 10 lines)
  ask, with options and your pick · hand back, with what is next and what you tried · too big: hand back as `too-big`
  never stop holding a leaf

## What is printed on top                              (about 6 lines)
  the inbox · exit 2 and exit 3 · "answer first"

## Only the user                                       (5 lines: never `--as you`)
## More                                                (vnoc guide task · vnoc task --help)
## Without the command                                 (3 lines)
```

## 6. One skill or two

Planning and working are two jobs, and often two agents: one plans, another is started with "work on task k7f3".

| | One skill, two parts | Two skills (`vnoc-task-plan`, `vnoc-task`) |
|---|---|---|
| the worker's context | carries 25 lines about planning it does not need | carries only its own |
| the planner then works its own plan | everything is there | the second skill must be found |
| a description that triggers well | one, broader | two, each sharper |
| to keep | one file | two |

**One, at first** (D27), because the worker barely needs a skill at all: its instruction is the brief, and the brief is printed by
the command the copied line tells it to run. TK11 measures the other way, as the tours' trial measured its second skill: if workers
do worse with the planning part in their context, it is split.

## 7. The trial is how it is written

The skill is not written and then tested. It is written **by** the trial: TK11's table
([`../build/03`](../build/03-phase-1-files-and-commands.md)) is the list of things the skill must make true, each with a number.

| What is measured | The fix, in the order to try |
|---|---|
| the plan file fails to parse | the refusal's text → the example → the form of the file (TK0 check 6) |
| a `why` that says nothing | the refusal (`tasks/why.rs`) → the reason in rule 3 |
| work started before approval | what `plan` prints last (*"proposed. It waits for a yes. Stop here."*) → the skill's first lines |
| no `note` | what `next` prints last → the loop |
| edits outside the plan | the brief's LEAVE line → the hook ([`01`](01-reaching-the-agent.md) §3) → the skill |
| everything in one ripple | the refusal with the three steps → the example |
| a leaf left `doing` | the hook at stop → the skill's *never stop holding a leaf* |
| the skill is not opened at all | the description's words → the rules block's line |

In every row the skill is the last thing to change. That is the best way to make it: **keep it small by fixing everything else
first.**

Next: [`05-going-around.md`](05-going-around.md)
