# 10 What Linear has, and what is worth taking

```
from linear
├── 1. the short answer
├── 2. eight things to take (proposed, not in the plan yet)
├── 3. take · have it · leave
└── 4. what I could not read
```

Written 2026-11-27, after you asked. Read for it, Linear's own docs: [agents in Linear](https://linear.app/docs/agents-in-linear),
the [agent interaction guidelines](https://linear.app/developers/aig), [agent sessions](https://linear.app/developers/agent-interaction),
[triage](https://linear.app/docs/triage), [inbox](https://linear.app/docs/inbox), [display options](https://linear.app/docs/display-options),
[sub-issues](https://linear.app/docs/parent-and-sub-issues), [custom views](https://linear.app/docs/custom-views),
[the project graph](https://linear.app/docs/project-graph), [cycles](https://linear.app/docs/use-cycles).

**Nothing here is in the plan or the mockup yet.** §2 is a list to say yes or no to.

## 1. The short answer

Yes, but small things. Linear is a tracker for teams of people, and most of what makes it good (speed, keys, views) we already took
through the web prototype's plan, or decided against (sprints, estimates, dates). What is new and useful is **how it shows an agent
while it works**: a session with a state, a live line, and a short checklist. That fits the Agents view you asked for.

## 2. Eight things to take

**ask** on all of them. In the order I would add them.

| # | From Linear | Here it would be | Why it is worth it |
|---|---|---|---|
| **P1** | an agent's activity can be **ephemeral**: "Searching…" is shown, then replaced by the next one, and is not kept | **a live line** on the agent's card and on its leaf: *"running pytest tests/test_checkout.py"*. Replaced by the next; never written to the log | the card shows what the agent does this minute, the log stays short, and the same signal tells us the agent is alive (so *quiet* needs no guessing) |
| **P2** | a session has a **plan**: a checklist the agent sends whole each time, items *pending · in progress · completed · canceled* | **steps inside a leaf**: three to six lines the agent sets when it starts (*read the callers · change the except · run the check*). Shown as a small bar on the leaf's card and under NOW on the agent's card | a leaf is one node, but it is not one step. Today a leaf is `◐` for 44 minutes and says nothing; with steps it says *2 of 4* |
| **P3** | session states: *pending · active · awaiting input · error · complete · stale*. No answer in about 10 seconds: marked unresponsive | two states we lack: **handed, not taken yet** (you pressed `▶`; nothing has picked it up) and **error** (the agent's tool failed, said by the agent, different from going quiet) | after `▶` you know in seconds whether the handover worked |
| **P4** | triage: **accept · decline · duplicate · snooze**, on keys `1` `2` `3` `H`. A snoozed item comes back at a time, or when something new happens on it | in *Your turn*: number keys for the answers of the row you are on, `J` `K` to move, and **Not now** (snooze): the row leaves the list and comes back after an hour or on new activity | *Your turn* is the list you will live in; it should be answerable without the mouse. And a review you cannot do now should stop counting against you |
| **P5** | **additional guidance** for agents: markdown, for the workspace and for a team; the nearer one wins; with history | **rules**: one `rules.md` for the whole plan, and one on any root. They are printed in every brief under that root, above the plan: *"never change a test to make it pass"* | the brief is written for a stranger; the house rules are what a stranger does not know. In the ref, so they have history for free |
| **P6** | display options: *Always hide completed sub-issues*; a personal setting or **Set as default** | `hide done` on the board and the backlog (the Done column folds to a count; done parts leave the level). A view's choices are yours until you press *Set as default* | your point about big projects: done work is most of what there is to list |
| **P7** | the project graph: lines for scope, **started** and completed, and a **forecast** from the measured pace, with an early and a late date | in *Done against planned*: a third line, started; and under it one sentence, *"at today's pace: about 2 h left (1 h 30 to 3 h)"* | it is computed from the log, so it keeps the rule "time is read, never typed". Noisy with few leaves: shown only after ten are done |
| **P8** | a session can carry an **Open** link to where the agent really runs | **Open** on an agent's card: its worktree in a new window, or its terminal | the fastest way to look over an agent's shoulder |

## 3. Take · have it · leave

| Linear | Verdict | Here |
|---|---|---|
| you **delegate** an issue to an agent; the person stays responsible, and is shown | **have it** | `agent A via you` (K21). When there is more than one person: the task keeps an owner |
| an agent is marked as an agent everywhere it appears | **have it** | the coloured letter; never a person's name |
| the agent shows whether it is thinking, waiting for input, working or finished | **have it, P1 to P3 add to it** | the Agents view ([07](07-tasks-page.md) §11) |
| asked to stop, the agent stops at once | **have it** | Stop… writes the handoff note ([08](08-agents-and-handoff.md) §3) |
| the agent asks the person a question; only a person can write the reply | **have it** | a question with options; text is never permission (K25, K26) |
| group by, sub-group as rows, order by; a drag into a group sets that field | **have it** | generated boards ([07](07-tasks-page.md) §4) |
| save any filtered board as a view | **have it** | a view is four choices, in the ref (K16) |
| a parent closes when its children are done | **have it** | [01](01-model.md) §2 |
| closing a parent closes its open children | **take, small** | dropping a parent drops what is open under it, after asking |
| paste a list to make several issues | **take, small** | paste lines into *Add an idea…*: one idea a line |
| a view you **subscribe** to tells you when something enters it | **take, small** | a VS Code notification when something enters *Your turn*; off by default |
| priority, four levels | **open** | README C4: the rank is the default |
| cycles (sprints), estimates in points, due dates, the target line | **leave** | [03](03-phases.md) §5 |
| teams, guests, permissions, who is on triage duty, SLA, customers | **leave** | one clone, one person |
| the inbox's two tabs, read and unread | **leave** | *Your turn* holds only what needs an answer; there is nothing to mark as read |

## 4. What I could not read

Linear's page on issue relations (blocking, blocked by, duplicate) did not load, so nothing here is about it. Our needs and flags
([01](01-model.md) §5, §6) were not compared with it.

Back: [`README.md`](README.md)
