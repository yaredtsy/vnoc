# 29 · agents 05. When an agent goes around the command

```
going around
├── 1. the ways around               eight, and what each looks like
├── 2. the answer in one sentence    the plan is the early warning; the code is the truth
├── 3. three layers                  the easy path · read, never told · the tool reminds or holds
├── 4. work with no task             noticed from the code · Adopt
├── 5. the store                     out of reach · a file that disagrees with its log
├── 6. the guard                     watch · remind · hold · git's own hook
└── 7. what this is not
```

Your point of 2026-12-01: an agent might bypass our CLI. It will. An agent is not bound by a skill; it follows it most of the time,
and less as its context fills. So nothing in tasks may **depend** on the agent doing the right thing. This file says what happens
when it does not.

## 1. The ways around

| # | The agent… | It looks like | Noticed by | Stopped or softened by |
|---|---|---|---|---|
| **a** | **works with no task at all**: it never runs `vnoc task`, it just edits | a worktree or a branch with changed nodes and no claim | §4: the code is read anyway | the rules block (one line, always loaded: [`04`](04-the-skill.md) §2) · the guard (§6) |
| **b** | takes a leaf, then **edits nodes outside its plan** | changed nodes with no touch | as built: *not in the plan*, written as found touches, flagged like any other | the hook before an edit ([`01`](01-reaching-the-agent.md) §3) · the guard |
| **c** | **stops in silence**: no finish, no hand-back | a `doing` leaf with no beat | *quiet*; and the read half of the handoff is written from the code | the hook at stop |
| **d** | **says things that are not so**: "the check passes", "I only added", "all callers updated" | nothing, if it were believed | it is not believed: the core runs the check, `adds` is checked against the text, a ripple's marks are read from the code | §3: read, never told |
| **e** | **runs your verbs**: approves its own plan, passes its own leaf | a `state` record by an agent | the record says `through <agent>` when the agent's program can be seen | the allow list (D22): its own tool asks you |
| **f** | **edits the store's files** instead of running a command | a `task.toml` that says something its log does not | §5: `store-edited` | the store is outside the working tree; a deny rule |
| **g** | **uses git on its own**: commits on another branch, rebases, merges main, deletes the branch | the worktree's branch is not the claim's; the claim's `base` is not under the branch any more | `off-branch`; the base is found again ([`../model/03`](../model/03-needs-flags-experiments.md) §4) | the brief says how to bring main in; nothing holds it |
| **h** | **does another leaf's work** while holding one: it sees 2.4 is easy and does it too | nodes of 2.4's touches changed during 2.3 | as built: *not in the plan* for 2.3; and 2.4, when taken, has `already-there` or a drift | the brief's LEAVE line |

## 2. The answer in one sentence

**The plan is the early warning; the code is the truth.** Where the plan was followed, you know about a collision before a line is
written. Where it was not, you know as soon as the code is read, which is later, and still before the merge.

So the system has two speeds, and the second never needs the agent's help:

| | From the plan | From the code |
|---|---|---|
| a collision between two roots | when the second plan is proposed | when the second branch changes the node |
| what a task changed | what it said it would | as built |
| work nobody planned | — | §4 |
| is the agent alive | its notes | its files, its process |

## 3. Three layers

| Layer | Is | Costs the agent |
|---|---|---|
| **1. the easy path** | the command gives more than it asks. `next` hands over the whole brief: the plan, the nodes, the check, who else is near, what changed since. An agent that skips it has to find all that by reading. Refusals say what would work | nothing |
| **2. read, never told** | whatever the code can say is taken from the code, and what the agent says about it is only a note | nothing: it cannot be got around, because it does not ask |
| **3. the tool reminds, or holds** | hooks in the agent's own program, and one in git (§6) | a line in front of the model, or a refused edit, by your setting |

What is read and never told, in one list:

| Never typed by an agent | Read from |
|---|---|
| which nodes a leaf changed | the branch (as built) |
| a ripple's check marks | the same |
| "I only added" | the node's text before and after |
| the check's result | the core runs it at `finish` |
| which leaves are done, half, not started (a handoff's first half) | the code and the log |
| a need is met | the node exists where the asker works |
| landed | the nodes on main |
| the agent is alive | beats, files, the process |
| the merge kept both sides | the node after the merge |

An agent can still lie in a note. A note is words for a person, marked with who said it, and nothing is computed from it.

## 4. Work with no task

The case that matters most: an agent (or you) changes code in a worktree, and no task says so. With nothing done about it, that
work is invisible to every flag, and the other agent finds out at the merge: exactly what tasks are for.

So the core reads it anyway (TK17b):

```
 TASKS
 ▸ ◐ Add discount codes                  1/7     ! 1
 ▸ ◐ Give the stock back on any pa…      1/3
 ⑂ refunds  (no task)                    6 nodes changed · meets 2.3 on checkout_order          Adopt…
```

| Rule | Why |
|---|---|
| for every worktree of the clone (git lists them) that has **no claim**, and is not the main checkout: the nodes its branch changed since it left main are computed, as as built does | the same code path: changed files, two outlines, a hash per node |
| those nodes are held against every open leaf's touches. A meeting is shown on the row and on the leaf (`meets ⑂ refunds`), and is the drift `changed-under` for that leaf when the branch lands | a branch with no plan still collides; now you are told before the merge |
| **Adopt…** makes a root from it: one leaf per changed node, `found = true`, state `review`, no `why` (review asks for them) | from then on it is a root like any other: flags, as built, landed |
| the **main checkout** is not listed: what you change there by hand is yours, and it is already held against the open leaves as drift | nobody wants a row for their own typing |
| a worktree that **holds** a claim is not listed either: its unplanned nodes are *not in the plan* on its leaf | one place for each thing |
| the situation is `no-task-work`: `show` by default (the row). In `hands-on` it is in *Your turn* | |
| it costs one `git diff --name-only` per worktree, lazily, recorded like any drift check | |

This is what makes going around **a** survivable: the agent that never heard of tasks still appears in the tree, with the node it
shares with someone.

## 5. The store

| Guard | How |
|---|---|
| **out of reach** | the store is in `.git/vnoc/`, not in the working tree. An agent's file tools work in the checkout; writing under `.git/` is outside what agents normally do, and `vnoc agent install` adds a deny rule for it where the agent's program has such rules **[check]** TK0 check 5: each agent's rule for writes under `.git/` |
| **a file that disagrees with its log** | every change the core makes to a `task.toml` writes a record in that task's log first. On load, a task whose stored state, claim or touches are not what its log leads to is the situation `store-edited`, always yours: *"k7f3 says `done`; its log says `review`. Changed outside V-NOC."* with **Keep the file** · **Go back to the log** |
| **nothing forged counts** | an "approved" written into a file by hand has no `state` record by you. It is shown as edited, not as approved |
| **a broken file breaks one task** | [`../storage/02`](../storage/02-the-files.md) §7 |

It is evidence, not a lock: whoever can write the files can write the log too. It catches the agent that "fixes" a state by
editing TOML, which is the real case.

## 6. The guard

One setting says how hard V-NOC pushes: `[tasks] guard`.

| `guard` | Before an edit (the agent's hook) | At a commit (git's hook) | For |
|---|---|---|---|
| **`watch`** | nothing | nothing | you trust the agents, or have none with hooks. Everything is still noticed (§2), only later |
| **`remind`** (default) | a line in front of the model: *"`app/orders.py` is not in your plan. Say so first: `vnoc task touch …`"*, or *"you hold no task: `vnoc task next`"* | a line printed; the commit goes through | most of the time |
| **`hold`** | the edit is refused, with the same line | **the commit is refused** when the staged files are outside the plan of the leaf in hand, or when a linked worktree commits with no task at all | a refactor you want kept to its plan; a team's rule |

| Rule | Why |
|---|---|
| **git's own hook is the one place that works for every agent.** `vnoc task guard install` puts a `pre-commit` line into the repository's hooks, which every worktree shares: `vnoc task hook pre-commit` | Claude Code has hooks; others may not. Every agent commits through git |
| it is installed only when you ask, it adds one marked line and keeps what is there, and it respects a project that keeps its hooks elsewhere (`core.hooksPath`, husky) by printing the line to add instead **[check]** TK19 | a tool that takes over your git hooks is not installed twice |
| a person is never held: a commit from the main checkout, or with no agent's program around it, passes | the guard is for agents. `git commit --no-verify` is always there, and is yours |
| `hold` at a commit compares **files**; at an edit it compares the file, and the node when the tool gives a line | coarse on purpose: it is a rail |
| the guard can be set for one root (`[when]` in its `task.toml`): `hold` for the risky refactor, `watch` for an experiment | [`../model/05`](../model/05-situations-and-settings.md) §3 |
| a hook that fails, fails open: nothing printed, nothing refused | a broken guard must not stop anyone's work |

## 7. What this is not

A security boundary. An agent with a shell can do anything you can. The aim is smaller and enough: **an agent that means well
and forgets is put back on the path; an agent that never knew the path is still seen; and nothing you rely on was ever only said.**

Next: [`../screens/01-first-screens.md`](../screens/01-first-screens.md)
