# 29 · loop 3.1. Verbs, and what a command prints

```
verbs and output
├── 1. ten verbs              what an agent can say
├── 2. what a command prints  short · ending with the next step
├── 3. when it is refused     every reason at once, each with its fix
└── 4. reading the plan as files
```

An agent uses a tool well when the tool has few commands that do not overlap, answers briefly, and says what to do next. Two
measured cases: Vercel cut an agent from seventeen tools to two and it got faster and more often right; Anthropic's rule for
tools is that a person should be able to say at once which one applies.

## 1. Ten verbs

| Verb | The agent says | Built |
|---|---|---|
| **`next`** · **`take <id>`** | give me work · I take this task: a parent is reserved, and one leaf of it is started | L1 |
| **`show <id>`** | the brief of a task (`--detail`, `--doc`, `--log`, `--json`) | has |
| **`outline [<id>]`** · **`path <id> --to …`** | the level under a task · the way to another task or node | has · L1 |
| **`note "<text>"`** | something worth keeping, on the started leaf. `--up` or `--to <task>` passes it on as a message | L1 · L3 |
| **`pass <note> --to <task>…`** · **`thread <message>`** | this concerns those tasks · where a message came from, whole ([`../2-change/1-messages.md`](../2-change/1-messages.md)) | L3 |
| **`move … --ask "<why>"`** · **`answer <request> yes`**, **`no --why`**, **`ask-user`** | I want a change that touches your work · the holder's answer ([`../2-change/1-messages.md`](../2-change/1-messages.md) §9) | L3 |
| **`ask "<question>" --option … --pick n --why "…"`** | I need a decision, and here is my pick | L5 |
| **`answer <it> <option> --why "…"`** | my answer: to a message (`kept`, `not-mine`), or to a question | L3 |
| **`plan`** · **`split <id>`** · **`add`** | tasks: a file · one level · one task | has · L2 · has |
| **`finish`** | done, with its note: what changed, what was left out, what was unexpected | L1 |
| **`hand-back --why …`** | I stop here: out of context, too big, waiting | L1 |

| Rule | Why |
|---|---|
| **a verb needs no id for the leaf that is started**: a command knows which agent runs it, and the store says what that agent holds and which leaf of it is started. With two started, it asks which ([`3-hooks.md`](3-hooks.md) §4). No place is part of it: not a folder, not a branch | `vnoc task note "…"` is the whole command, in a worktree of its own or in the one checkout everybody shares |
| **`finish` is what makes a leaf done.** Whoever worked it says so, with the three lines. The core does not look at the code to decide it | the code cannot say whose change a change was. Marks read from the code are a later tightening ([`../5-build/1-slices.md`](../5-build/1-slices.md), L9) |
| **one verb for every answer**: a new question is a name and its options, never a command | [`../../model/00`](../../model/00-one-rule.md) §6 |
| yours (approve, send back, pass, drop) are other commands, and an agent that tries one is asked by its own program first | [`../../agents/02`](../../agents/02-commands.md) §2 |

## 2. What a command prints

| Rule | Why |
|---|---|
| **short by default; `--detail` for more; `--json` for a program** | Anthropic's example of the same answer in two forms: 72 tokens and 206 |
| **long text is named, never printed**: one line, its size, its command | [`../1-context/1-the-brief.md`](../1-context/1-the-brief.md) §3 |
| **names an agent can use, not ones it must carry**: a task is `2.3` or `k8c2`, a node is its address. No long ids, no internal fields | resolving ids to names cut wrong answers in Anthropic's tests |
| **every answer ends with the next step**: after `finish`, *commit now, with this message*, or *not yet: the next commit point is 2*; after `next`, the brief itself | one call, not two: `next` returns the brief |
| **what the agent has not read comes first**: FOR YOU, before the answer to the command it ran | [`../../agents/01`](../../agents/01-reaching-the-agent.md) §2 |
| **a command that could go further says where**: after a `note` or an `edit`, *add comment needs this task: `vnoc task pass e7 --to 2`* | the hint is computed; the choice is the agent's |
| the same data prints as text, as JSON, and draws the screen | one function over the brief as data: no logic in a printer |

After `finish` on a leaf:

```
 finished 2.3 + add_comment (round 1) · check ✓ 4 passed
 not committed: the next commit point is add comment (after 2.4)
 next: vnoc task next            2.4 + clean_text is ready
```

On the leaf that closes a commit point, in place of *not committed*:

```
 commit now, with this whole message:

comments: add and clean them

A comment is cleaned once, when it is added.

Task: k8c2

 next: `vnoc task next`   3.1 + list_comments is ready
```

The message starts at the edge of the line, with nothing round it, and is copied whole: `Task: k8c2` is how the commit is found again
([`../../model/04`](../../model/04-drift-and-as-built.md) §6). A second commit that is due follows it: *then commit, with this whole message:*.

The check is the command someone wrote on the task; `finish` runs it, prints its end, and keeps the result with the note. **A
check that fails is shown, and does not block**: the leaf is finished, and you see `check ✗ 1 failed`. A task with no check has
no such line. A slow check (the whole suite) belongs on a parent, where it runs once, when the parent closes.

## 3. When it is refused

| Rule | Why |
|---|---|
| **every reason at once**, never the first one only | each retry is a turn |
| **each reason has its fix, as a command or a line to write** | "communicate specific and actionable improvements, rather than opaque error codes" |
| **a refusal changes nothing**: all of a plan is written, or none | the agent can send it again |
| **said, not refused, wherever the work can go on**: too many children, a file outside the task | a blocked agent spends turns going around ([`3-hooks.md`](3-hooks.md) §3) |

```
 not written: 2 reasons
   2.5  no write and no children, and it is not a draft's place: a leaf under a parent that is being worked needs one
        fix: add `changes = "<node>"`, or `no-code = true` if it is done by hand
   2.6  reads blog/models/user.py::User, which nothing creates
        fix: add `from = "<the task that will>"`: the drafts that could are add follows (k4d1)
```

## 4. Reading the plan as files

Vercel's pattern, and Claude Code's own: knowledge in files with clear names, and a shell. The store is in `.git`, so the plan
is read through commands, and they behave like a file tree:

| Like | Is |
|---|---|
| `ls` | `vnoc task outline <id>`: one level |
| `cat` | `vnoc task show <id>` |
| `grep` | `vnoc task list --find "<words>"`: titles and descriptions at every level (L2) |
| a file in the repository | `vnoc task export`: the tree as one file in the task's home folder, when you want it under git ([`../../model/07`](../../model/07-plans-and-tasks.md) §4.4) |

Next: [`2-writing-a-plan.md`](2-writing-a-plan.md)

Sources: [Writing tools for agents](https://www.anthropic.com/engineering/writing-tools-for-agents) · [We removed 80% of our agent's tools](https://vercel.com/blog/we-removed-80-percent-of-our-agents-tools)
