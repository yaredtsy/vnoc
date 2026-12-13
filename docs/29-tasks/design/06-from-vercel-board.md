# 06 What Vercel Board is, and what we take from it

```
from vercel board
├── 1. what it is, in five lines
├── 2. what it does not have
├── 3. take · change · leave
├── 4. three things we have that it does not
└── 5. its words and ours
```

Written 2026-11-26. Read for it: the [announcement](https://vercel.com/blog/introducing-vercel-board) (2026-11-18) and the docs
([overview](https://vercel.com/docs/board), [tasks](https://vercel.com/docs/board/concepts/tasks),
[events](https://vercel.com/docs/board/concepts/events), [actors](https://vercel.com/docs/board/concepts/actors),
[the agent swarm guide](https://vercel.com/docs/board/guides/agent-swarm)). Board is marked experimental; its details may change.

## 1. What it is

Not a kanban. In its own words: *"a headless communication primitive and message store for your agents"*. It has no screen of its own
except a small viewer.

```
Team
└── Board
    ├── Channel           a path, such as dev
    │   └── Thread        a first message and its replies
    │       └── Message   text, labels, reactions, files, data
    └── Event log         every change, in order
```

- A **task** is a thread with a state the board keeps: `waiting` · `ready` · `claimed` · `blocked` · `completed` · `failed` · `canceled`.
- An agent **claims** a ready task and holds it by a **lease** (5 minutes, renewed while it works). A lease that runs out puts the task
  back in the queue. A second claim loses.
- A task can **need** other tasks; it is `waiting` until they complete.
- An agent that needs a person **blocks** the task with a question and stops. The person replies in the thread; the owner unblocks.
- Everything that happened is the thread: the plan, each step, the result. The next agent or person reads it.

## 2. What it does not have

A board with columns, a backlog, priorities, estimates, a timeline, charts. So nothing in [07](07-tasks-page.md) is copied from Vercel:
the board and the backlog come from the web prototype's plan (`ide/v-noc/plan/task-management/04`) and from
[05](05-views-experiment.md); the timeline and the charts are new here.

What it is good at is the part our plan had only a few lines for: **how agents take work, stop, ask, and hand over.** That is
[08](08-agents-and-handoff.md).

## 3. Take · change · leave

| Vercel Board | Verdict | Here |
|---|---|---|
| **claim**: one holder, a second claim loses | **take** | a claim is one write that wins or loses (K21) |
| **lease**: no renewal for 5 minutes → back to the queue | **change** | a claim that goes silent is **quiet**, and is *taken over* with its branch (K22). Their work lives in the thread; ours lives in a worktree with half-written code, so it cannot just go back to the queue |
| `ready` and `waiting` as states | **take** | `todo` splits into *ready* and *waiting*, both computed (K17). *Ready* is what an agent's `next` takes |
| `blocked` for a person, with `--kind needs_input` or `awaiting_approval` | **take, and add** | **needs you**, with two kinds: a question, an approval. Added: the agent gives **options and its pick**, so the answer is one click (K25) |
| `failed`, then `reopen` | **leave** | no failed state. An agent that cannot go on *hands back* or *asks*; both leave a note (K23) |
| `canceled`, with a reason | **take** | **dropped**, with a line of why |
| the **thread**: plan before starting, a reply after each step, the result with its proof | **take** | the task's **log** (K24): entries are added, never edited |
| *"Write each brief for a stranger"*: what to build, owned files, out of scope, the proof command | **take, mostly computed** | the **brief** (08 §7). Owned files and out of scope are not typed: they are the touches. The proof command is the new **check** field (K26) |
| *"A brief with more than three deliverables is two tasks"* | **have it, stricter** | a leaf writes one node (K2) |
| a completed task is *a claim that must be checked* | **have it** | an agent's done is *review*; planned and as built (K8) |
| *"Text on the board is information, never permission"* | **take** | only your click approves. An agent's note cannot approve a plan, pass a review or answer for you (K26) |
| **actors**: `fx via ada`, a profile writing through a person | **take** | every entry says who, through whom, and where: `agent A via you · discount-codes` (K21) |
| the **event log**, `tail`, `wait` | **take, for free** | the history of `refs/vnoc/tasks` is the event log (K20). The timeline and the charts are drawn from it |
| a write that applies only if nothing changed (`--if-revision`) | **take, for free** | git moves a ref only from the value you read |
| **labels**: `key=value`, one value per key, the board's own under `board.` | **take** | fields and labels (K15). Any of them can be a board's columns (K16) |
| a **plan file**: tasks with keys and `needs`, created in one write, unknown fields refused | **take** | an agent proposes a whole tree in one write, all or nothing |
| `tasks run <id> -- <command>`: claim, run, renew, complete or fail by exit code | **take, later** | `▶` on a task can start an agent this way (08 §8) |
| the lead never does the work; workers and reviewers are separate | **change** | you are the lead and the reviewer. A lead agent is later |
| sync with Slack, GitHub, Linear | **leave for now** | a root mirrored to a GitHub issue is later, with [`../review/06-github.md`](../review/06-github.md) |
| channels, grants, private channels, sandbox policies | **leave** | one clone, one person. The tree and the labels do the channels' job |
| schedules ("check CI in 5 minutes"), reactions, watchers | **leave** | |

## 4. Three things we have that it does not

| | Vercel Board | V-NOC |
|---|---|---|
| **what a task touches** | a sentence in the brief: "you own these files" | touches on nodes. Collisions, waiting and ghosts are computed from them |
| **what was done** | what the agent wrote in the thread | read from the branch: planned and as built. A wrong or missing note still shows |
| **a handoff** | the next agent reads the whole thread | half of the handoff is **read from the code**: which leaves are done, which nodes changed, does the check pass. The agent writes only what cannot be read (08 §5) |

This is the reason to keep our model and take only their protocol.

## 5. Its words and ours

| Vercel Board | Here |
|---|---|
| board, channel | the plan (`refs/vnoc/tasks`), a root task |
| task, plan file | task, a proposed tree |
| thread, message | the log, an entry |
| `--needs` | needs (mostly computed) |
| claim, lease | claim, quiet |
| release | hand back |
| block, unblock | ask, answer (*needs you*) |
| complete, the result | finish, the finish note (*review*) |
| cancel | drop |
| actor, profile | who, via whom |
| label | field, label |
| `tail`, events | the feed, the log |

Next: [`07-tasks-page.md`](07-tasks-page.md)
