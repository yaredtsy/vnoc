# 29 · loop 2.1. A change is a message

```
a change is a message
├── 1. the problem            one change, and forty tasks that may or may not care
├── 2. a message              a note that was passed on: appended, never an edit
├── 3. where it goes          to the tasks someone names: directly, or level by level. A choice, not a rule of the core
├── 4. a copy for each        each task has its own: two paths never mix
├── 5. one answer             kept · not mine. Where it stops
├── 6. when it is read        when the task is next taken. Not before
├── 7. where it came from     one line in the brief; the whole chain by one command
├── 8. what is stored         so that a lost session loses nothing
└── 9. a request              a message that carries a change: yes · no · ask the user
```

## 1. The problem

Something changes: you add a sentence to *Miniblog*; an agent working under *add post* finds that a post's id must be a text,
not a number; a leaf meets a case the plan did not think of. About forty tasks are in the plan. What happens to them?

| Way | Cost | What goes wrong |
|---|---|---|
| rewrite every task and document it could touch, now | one large job for each change | most of the forty are not touched by it. All are read, and work in hand is disturbed for nothing |
| tell everyone, and let each decide | forty readings of one paragraph | forty conclusions that nobody compares |
| **say it once, where it happened. Pass it only to the tasks it concerns. Each reads it when someone next takes that task** | one line written; a reading for each task it was passed to | this file |

**Start with what works, then make it better.** The core does one small thing: it appends a message to the tasks someone
named, and keeps each task's answer. How the tasks are chosen is the agent's way of working, and can change without the core
changing.

Two ideas are taken from how a compiler avoids rebuilding a whole program after one edit (rustc's *red-green*, Salsa):

- **on demand**: nothing is looked at until someone needs its result.
- **the early stop**: when a thing is looked at and is **not concerned**, nothing built on it is looked at.

What is not taken: a compiler compares numbers. Here a change is words, written by whoever made it, and where it goes is a
decision of whoever passes it.

## 2. A message

**A message is a note that was passed on.** Notes exist: every task has a log, a note is one line appended to it, and an edit
of a task's words already writes one.

| Rule | Why |
|---|---|
| **a message is appended, never an edit.** The task that receives it is not rewritten: the message is added to that task's own conversation, and its brief shows it | a change does not mean going over every document. A task is its description **and the messages it kept** |
| a note becomes a message when someone passes it: `vnoc task note "<text>" --up`, or `--to <task>`; or later, `vnoc task pass <note> --to <task>` | most notes are a task's own and go nowhere. Passing is a choice |
| an edit of a task's words writes its note, and its answer says where that could go. `edit --quiet` says it is for nobody: a typo | the editor decides. Nothing is sent by the core alone |
| ten changes are ten messages, each answered by itself | none can hide behind another |

## 3. Where it goes

**A message goes to the tasks someone names.** The core does not route it, and nothing refuses a target.

```
 ▣ Miniblog
 ├ ◇ add post
 │   └ the store
 │       └ 1.3 + get_post      the note: "a post's id is a text (a uuid), not a number"
 └ ◇ add comment               ◀── passed here: it needs add post
     ├ the model               ◀── passed on by whoever answered at add comment
     │   ├ 2.1 + Comment       ◀── passed on by whoever answered at the model
     │   └ 2.2 + save_comment  never asked
     └ the api                 never asked, and nothing under it
```

| Rule | Why |
|---|---|
| **whoever has the note chooses**: `vnoc task pass <note>` with no target prints the outline around the task, with the hints: who needs it, who meets it, who holds what | the agent reads the outline and sees who needs to know. The hints are computed; the choice is the agent's |
| **a need is a hint, and the best one.** *add comment needs add post*: the message is best passed to the task that has the dependency, and that task decides for what is under it | the leaves of *add comment* depend on *add comment*, not each on a leaf of *add post*. One decision there spares everything under it the question |
| **a task that another session holds is told**: its holder gets one line at its next prompt ([`../3-agent/3-hooks.md`](../3-agent/3-hooks.md)) | work in hand is not stopped, and not left unaware |
| **a task that nobody else holds may also be edited**, by an ordinary edit, decided as the settings say. A task in hand by another session is never edited by you: it is passed a message. A change of the plan that its holder must agree to is a request (§9) | two sessions never rewrite each other's task |
| a message never blocks. Whoever cannot go on hands the task back, or asks ([`../3-agent/1-verbs-and-output.md`](../3-agent/1-verbs-and-output.md)) | |

**Two ways to choose. The core is the same for both**: a copy on each task named, and its answer.

| Way | Is | When |
|---|---|---|
| **directly** | the agent that has the note reads the outline and names every task that needs it, at any level | the first build: the agent you already use, which may read any task |
| **level by level** | the note is passed one step: up to the parent, or down to a child. Each level asks the same two questions (does this matter above me? which of my children does it concern?), and never passes to a sibling. The way between two tasks is then up to the lowest task above both, then down ([`../1-context/2-the-graph.md`](../1-context/2-the-graph.md) §2) | when each level has its own planner ([`../3-agent/5-agents-and-roles.md`](../3-agent/5-agents-and-roles.md)); or whenever an agent prefers to decide one level at a time |

Level by level is a choice of how agents run and work together. Nothing in the core asks for it, and nothing blocks it.

## 4. A copy for each

| Rule | Why |
|---|---|
| **each task a message reaches has its own copy**, in its own log, and its own conversation under it: the answer, and any note said about it | what *the model* says about the change never mixes with what *the api* says |
| **shared above, branched below**: a copy points at what it was passed from. Two children passed the same copy of their parent both point at it | they can see they got the same thing; from there each goes its own way |
| a copy may carry **its own words**, for that task: `--say "<text>"`. With none it shows the words it was passed from | a leaf is better told *`post_id` is a text now* than *a post's id is a uuid* |
| a task gets one copy of one origin. Passing it there again writes nothing, and says so | no loop: a message never comes back to a task that has it |

## 5. One answer

A copy is **new** until its task has answered it. One verb, as for every answer
([`../../model/00`](../../model/00-one-rule.md) §6): `vnoc task answer <message> kept | not-mine --why "<line>"`.

| Answer | Means | What is under it |
|---|---|---|
| **kept** | it concerns this task. From now on it is part of the task: its brief shows it under TASK | the same question, one level down: `--to <child>…` passes it on, each child with its own copy. `--to none`: it stops here |
| **not mine** (with a line of why) | it does not change this task | **nothing under it is asked.** The message stops here |

| Rule | Why |
|---|---|
| ***not mine* is the early stop** | a message passed to three tasks, two of which say *not mine*: everything under those two is never asked |
| **keeping a message is not editing the plan.** The task's words stay; the message is beside them | no approval is needed to hear something. An edit of the task because of it is an ordinary edit, decided as the settings say |
| every answer has its line of why, and is shown to you | you can see what was waved through, and pass it again |
| a task with many kept messages can have them folded into its description by an ordinary edit. **Later**; until then the report shows what they weigh ([`../4-measure/1-the-ledger.md`](../4-measure/1-the-ledger.md) §1) | no cap is set on them |

## 6. When it is read

| The task that has a new copy is | Read |
|---|---|
| **taken**, or a task under it is (`next`, `take`) | **first**: the brief's FOR YOU lists the new copies on this task and on the tasks above it, the top first. The agent answers before it works |
| a **draft about to be split** | the same: a split is made knowing them |
| **in hand** when the copy arrives | not stopped. One line reaches its holder at its next prompt ([`../3-agent/3-hooks.md`](../3-agent/3-hooks.md)) |
| **finished** | nobody takes it again, so it goes to **you**, in *Your turn*: *a message reached finished work*. You reopen it for a round ([`../../model/08`](../../model/08-done-and-wrong.md) §4), or say *not mine* |
| a parent about to **close** | closing lists the new copies at it and under it. It does not close over them silently |
| on nobody's list | not at all. A branch nobody opens for a month reads its messages once, in a month |

**The path is read from the top.** A copy on *add comment* is answered before a copy on *the model*: what holds for more is
settled first.

## 7. Where it came from

The brief shows one line. One command gives everything.

```
 TASK        what a comment holds
             WRITE  + blog/models/comment.py::Comment
             KEPT   post_id is a text now · from 1.3 + get_post, by claude-A · vnoc task thread e5
```

```
 vnoc task thread e5

 began   1.3 + get_post (add post › the store)       claude-A · 21 Dec 10:31
         "a post's id is a text (a uuid), not a number: get_post takes a str"
   →     add comment      kept by claude-A            "Comment.post_id follows"
   →     the model        kept by claude-B
   →     2.1 + Comment    new                         "post_id is a text now"        ← you are here
 also    nowhere else: the api was not passed it (add comment: "the routes pass the id through")
```

| Rule | Why |
|---|---|
| every copy keeps **what it was passed from** and **where it began** | the chain is followed back by reading, never by searching |
| `thread` prints each step whole, and where else the message went | *who else knows* is one command |
| the origin's own task is one more command: `vnoc task show <id>` | the full picture of where a change started |

## 8. What is stored

Everything is a line appended to a task's log, written under the store's lock. The exact keys are written with the code, in
[`../../storage/02`](../../storage/02-the-files.md).

| Record | On | Says |
|---|---|---|
| a **note** (exists) | the task where it was said | who, when, the text |
| a **copy** | each task it was passed to | what it was passed from · where it began · who passed it · its own words, if any |
| an **answer** | the task that answered | which copy · kept, or not mine · the why |
| a **request**, and its **answer** (§9) | the task that would change | the change, as it was asked · who asks · the why · whether it is the second time — which request · yes, no, or ask the user · the why, or the words of the handoff. Your question about it, and each session's answer, are lines under it |

| When the session is lost | What is there |
|---|---|
| after the note, before any pass | the note, in its task's log. An edit's note that went nowhere and is not `--quiet` is listed in that task's brief as *not passed on* |
| after a pass, before the answer | the copy is **new** on its task: whoever next takes that task, or anything under it, is shown it first |
| in the middle of passing to five tasks | all five or none: one command is one write |

Nothing about a message lives in a session, and nothing about it depends on a place: a copy belongs to a task.

## 9. A request: a message that carries a change

A message says what changed, and is answered *kept* or *not mine*. **A request says what someone wants to change, and is answered
`yes` or `no`.** Nothing has changed yet when it is sent.

**It is only for a change that touches work another session holds**: the two moves that are refused until L3
([`../5-build/2-l1.md`](../5-build/2-l1.md), commit 4), one that takes a started leaf away, and one that would make two owners. Every other
change is made at once.

```
 claude-B   vnoc task move 2.1 --under 5 --ask "it belongs to the clean-up"
            asked claude-A, who is working on 2.1. Nothing has moved. Go on with your work

 claude-A   at its next prompt, or in the answer of its next command:
            claude-B asks: move 2.1 under 5 clean-up · "it belongs to the clean-up"
              vnoc task answer e9 yes --next "…"  ·  no --why "…"  ·  ask-user
```

| The holder answers | Then |
|---|---|
| **`yes`**, with `--next "…"` when a started leaf moves | **the change is checked again, and made.** What moves is let go by its holder in the same change: a started leaf is `todo` again, and a claim on what moves goes. **`--next` is the words of its handoff**, as in `hand-back`: whoever goes on with the leaf reads them first. Without it a `yes` on a started leaf is refused, and says so. If it is not possible any more (the leaf was finished, its new parent is gone), nothing is changed, the request is closed, and both are told why |
| **`no --why "…"`** | nothing changes. The asker is told, with the why. It may **ask once more**, with its answer to that why |
| a second **`no`** | it goes to you, in *Your turn*: the change, and both reasons |
| **`ask-user`** | it goes to you at once |

| Rule | Why |
|---|---|
| **nobody waits for an answer.** The asker goes on with other work, and the holder with its own; the answer reaches the asker as the request reached the holder | two sessions that wait for each other are two sessions that stopped |
| **a quiet holder is not asked**: the request goes to *Your turn* directly. So does one that is still open when its holder goes quiet ([`../3-agent/3-hooks.md`](../3-agent/3-hooks.md) §3) | a session that ended would never answer. Quiet is computed from the last beat, so nothing has to notice it |
| **you can always do it at once.** Your own change asks nobody: it is made, and the holder is told: *2.1, which you started, was moved under 5 by the user: stop work on it* | an agent does not refuse you |
| in *Your turn* a request has three buttons: **Do it**, **Leave it** and **Ask**. The first two settle it, and both sessions are told | it is settled there |
| **Ask**: your question goes to one session or to both, as the request did. Each answers with a line (`vnoc task answer <it> --text "…"`), shown with the request. **The request stays open until you choose *Do it* or *Leave it***, answered or not | you may need one fact more before you choose, and a session that ended must not keep you from choosing |
| two times, and no more. Your question and its answers do not count | a third exchange says what the first two did, and costs both sessions their context |
| the holder that is asked is the one that would lose something: who works on the leaf, or holds the task that moves. Whoever holds the part it moves *into* is told | nothing is taken from that one: its part has one more task |
| a held task's **words** are not changed by a request: that is a message, and its holder makes the edit | one way for each thing |

Next: [`2-cases.md`](2-cases.md)

Sources: [rustc: incremental compilation, the red-green algorithm](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation.html) · [Salsa: the red-green algorithm](https://salsa-rs.github.io/salsa/reference/algorithm.html)
