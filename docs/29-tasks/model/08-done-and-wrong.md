# 29 · model 08. Done, and then wrong: going back

```
done, and wrong
├── 1. the question
├── 2. what "done" means                  three levels, at every size, and only the last is final
├── 3. reopen, change the plan, or a new task     one rule: what stayed the same
├── 4. going back to an earlier leaf      the common case · a round · said, or noticed
├── 5. when a task changes, everything around it is checked again
├── 6. the review at the end              a unit closes: it is passed, not only its leaves
├── 7. fourteen situations of this kind
└── 8. where it is built                    commands · records · settings · steps
```

## 1. The question

An agent finishes a task and it was wrong. Does it make a new task, or open the old one again? Should a task
be marked done only at the end of the unit? It happens often: the agent updates a node, goes on to a sibling task, something
breaks, and the first node must be changed again. If the plan was wrong, is the original task updated, or is a task appended?
And when an agent updates a task, that must be checked against the other tasks.

**In four lines:**

1. **"Done" is not one thing.** A leaf an agent finished is a claim. It is final only when the unit has landed. Until then,
   going back is normal and must be cheap.
2. **The same intent is the same task.** If the code was wrong, the leaf is opened again. If the plan was wrong, the leaf's plan
   is changed and the leaf is opened again. A new task is for **new** work, and for anything that has already landed.
3. **The plan is edited; the history is never.** The old why stays in the log beside the new one.
4. **Every change to a task is checked like a new plan**: against the other tasks, at once.

## 2. What "done" means

| Level | Mark | Who says it | Can it be undone? |
|---|---|---|---|
| **finished** | `◎ review` | the agent | **freely.** It is a claim: "I think this is done" |
| **passed** | `✓ done` | its last reviewer, for one leaf (§6) | yes, until it lands: the leaf is in review again, and you are told |
| **passed, from above** | `✓` on a step or on the unit | its last reviewer, once, when it closes (§6): a pass on a task passes everything under it. The same level as the row above, at another size ([`00`](00-one-rule.md) §3) | yes, until it lands |
| **landed** | `✓ landed` | read from main | **no.** It is history. What is wrong with it now is a new task (§3) |

Should a task be marked done only at the end of the unit? The leaf's *finished* comes at once, because the
next leaf needs it (a need is met by a finished leaf of the same branch, [`03`](03-needs-flags-experiments.md) §1). Its *final*
done comes with the unit. In between it may be opened again any number of times, and that is not a failure of the plan: it is
how the work goes.

## 3. Reopen, change the plan, or a new task

One question decides: **what stayed the same?**

| What turned out wrong | The intent (the why) | The node | Do | Why |
|---|---|---|---|---|
| **the code**: a bug, a case missed | the same | the same | **reopen the leaf**: a new *round* of the same task | it is the same piece of work, not finished after all. One task, one log, the whole story in one place |
| **the plan**: the approach in the why does not work | **changes** | the same | **change the leaf's plan, and reopen it.** The why is edited; the log keeps `was` and `now` | the task is still "what we do to this node". An appended "fix 2.1" would leave a plan that says one thing and a fix that says another |
| **the reach**: one more node must change because of this leaf | the same | **one more** | a node added to the leaf's **ripple** ([`01`](01-task-and-touch.md) §4) | a side effect found late is still a side effect |
| **new work**: something nobody planned, with a reason of its own | new | new | **a new leaf**, after the one in hand, *proposed* | it is new, so it is seen and approved as new |
| **it has landed** | any | any | **always a new task**, linked: `fixes = "<leaf>"` | a landed leaf is history. Opening it again would say it never landed |
| **the whole branch of the plan** was wrong | changes for several | several | the branch is planned again for what nobody started ([`07`](07-plans-and-tasks.md) §4.1); what was built is kept, or undone by new leaves | |

| Rule | Why |
|---|---|
| **never append a fix where a reopen is true** | a unit with `2.1`, `fix 2.1`, `fix the fix` has three tasks for one thing, and the review of each shows a third of it |
| **never reopen what has landed** | the other units built on it as it was |
| a reopened leaf keeps everything: its id, its log, its rounds, its notes | the next agent reads why round 1 was not enough |
| the `fixes` link is drawn both ways: the new task says what it fixes; the old leaf says *fixed later by …*; the node's task history shows both | "why is this function like this" has the whole chain |

## 4. Going back to an earlier leaf

The case seen most. Agent A finished 2.1 (`✎ OrderRequest`), is working 2.4 (`✎ checkout_order`), and finds that 2.1 was not
right. It edits `OrderRequest` again.

The edit is not 2.4's, it is not unplanned (2.1 planned that node), and it is not an alarm:

```
 2.1  ✎ OrderRequest        ◐ doing · round 2       reopened by claude-A while on 2.4: "the code field must be optional,
                                                    checkout without a code failed"
 2.4  ✎ checkout_order      ◐ doing
```

| Rule | Why |
|---|---|
| **a change to a node that an earlier leaf of the same unit wrote belongs to that leaf**, as a new **round** of it. Not to the leaf in hand | the node has an owner in this unit already |
| **every reopen is in the leaf's log, whoever made it and however**: a `reopen` record with the round, the why, who, when, *said* or *noticed*, and which leaf was in hand. A changed why keeps `was` and `now`. Each round's `finish` has its own note and its own check result. The Log tab and `show --log` read: *round 1 finished 10:20 · reopened 11:05 by claude-A while on 2.4: "…" · round 2 finished 11:20* | nothing about going back is ever only a state |
| **said first** is the honest path: `vnoc task reopen 2.1 --why "…"`. The leaf is in hand again beside the one the agent holds; `finish` closes the round, with its own three lines and its check | one line of why is the whole cost |
| **noticed** is the net: when it was not said, as built sees the node of 2.1 change during 2.4 and makes the round itself, marked *reopened without words* | as *found* is the net under the plan |
| a round is what changed between the reopen and its finish, told by the hashes kept at each finish. **Its review shows only the nodes that round changed**; their lines are shown against the last commit point before it ([`04`](04-drift-and-as-built.md) §6) | you passed round 1; you look at the difference, not at everything again |
| the leaf's state: `doing` while the round is open, `review` when it is finished. If you had **passed** it, it is then in *Your turn*, marked *changed after you passed* | a pass is about what you saw |
| the count is on the row: `×2` | as `↩ 1` counts hands, `×` counts rounds |
| **if the why changed too**, the reopen says so: `--replan --why-now "…"`. That is a change to the plan, and §5 applies | |
| a leaf reopened three times says so on its card | the sign that the plan, not the agent, needs your words |

**And the leaves in between.** Reopening 2.1 changes a node that 2.2 and 2.3 may have read or been built on:

| The other leaf | What happens |
|---|---|
| not started, and reads or writes that node | nothing to do: its `seen` hash no longer matches, so it has the drift `changed-under` when it is taken, like any drift ([`04`](04-drift-and-as-built.md) §3) |
| finished, and reads or writes that node | **its check is run again** when the round is finished. If it fails: the situation `broke-earlier`, on that leaf, naming the round that did it |
| the leaf's own ripple | a `with` ripple is open again with its leaf. An `after` ripple that was finished is marked `~ its leaf changed`, and its list is held against the code again |

## 5. When a task changes, everything around it is checked again

An agent may update a task, and that must be checked against the other tasks.

**Every change to a task goes through the same checks as a new plan** (one function, `plan_file::check`, on the changed tasks
and whatever they meet). It does not matter who changes it or how: `touch`, `reopen --replan`, `edit`, a node added to a ripple,
`plan --under`.

| Checked | Result |
|---|---|
| the why, the tie, the address | refused, with the reasons, like a plan |
| **flags**: a changed touch is a new question | a flag settled on the old words is open again; a new node may meet another unit |
| **needs and order** | a loop is refused; a leaf that now reads a ghost waits for it |
| **the same thing twice** | a new `creates` is held against the code and the ghosts (`similar`) |
| **who built on the old plan** | the leaves that read or write the changed node are marked, as in §4 |
| **who is told** | the holder of every task it touches: at once (the inbox, the hook). You: by the table |

| Who may change what | By default (`balanced`) |
|---|---|
| an agent, a leaf **it holds**: add a touch or a ripple node (`left-the-plan`) | it says why; you see it and can undo |
| an agent, a finished leaf **of its own unit**: reopen (`rework`) | free; shown |
| an agent, a leaf of its own unit that **you passed** (`rework-passed`) | allowed; it is in review again, so you see it |
| an agent, the **why** of a leaf of its own unit (`replanned`) | it proposes; your click makes it so. A changed why is a changed plan |
| an agent, **a task of another unit** | never. It leaves a note on it, or asks (§7, row 8) |
| you | everything, always |

## 6. The review at the end

This is **closing** ([`00`](00-one-rule.md) §3) at the size of a unit: the same act a step has, and a leaf with its ripple.

Passing leaf by leaf is allowed and often not worth it: leaf 2.1 as it was after round 1 is not what lands. So a unit has a
**closing review**, and it is the one that counts.

| When every leaf of the unit is finished | |
|---|---|
| **the unit's check** runs (D9) | the whole thing, green |
| **as built for the whole unit** | each node once, as it is **now** against where the branch began: not five rounds, the net |
| **the story** | the leaves that were reopened, with each why; touches found; ripple nodes skipped; what was left out (§7, row 4) |
| **Pass** on the unit passes every leaf not passed yet | one act |

| Rule | Why |
|---|---|
| you may still pass, or send back, any leaf at any time | a risky leaf deserves a look when it is fresh |
| a setting says the smallest thing you are asked to pass: `[tasks] review = "unit"` (default) · `"step"` · `"leaf"` ([`00`](00-one-rule.md) §3) | with `unit`, finished leaves do not fill *Your turn* one by one; the unit arrives once |
| a **step** ([`07`](07-plans-and-tasks.md) §4.3) is the same thing one level down: passed as one | |
| **who reviews is a list of stages on the task: `[[reviewer]]`**, each with `by`: `"command"` · `"agent"` · `"you"`. The default is one stage, `you`. It holds for everything under the task; the nearest list wins, whole. `[tasks] review` says at which size a review comes, `[[reviewer]]` says who makes it | a spike needs no review, a risky unit needs yours, and the forty leaves between can be read by a command and a second agent |
| **the stages run in order, and a task is passed when the last one passes.** A stage that fails sends the task back to its worker with one line; the stages after it do not start. When the worker finishes again, the review starts again at the first stage | the cheap stage first: a command costs nothing, an agent costs tokens, you cost the most. You are asked only about what got through the others |
| **a command** (`by = "command"`, `run = "ruff check && pytest -q"`) is run by the core when the task closes, where the check runs. Exit 0 passes; anything else sends back, with the last lines it printed | a linter, the full suite, a security scan. It differs from the task's check in one thing: a failing check is shown to the reviewer, a failing stage sends the work back |
| **an agent** (`by = "agent"`, with `agent`, `model`; built after stop 2, and read as `you` until then) is named as a worker is. Its job is `vnoc task review <id>`: the closing review you would get (the check, as built, the story, each why), printed as a brief. It ends with `pass <id> --why "…"` or `send-back <id> "<line>"` | a review is a job that can be handed out, like a split. You are not asked |
| **the reviewer is never the builder**: `pass` by the agent that finished the task, or anything under it, is refused (rule S12) | a review by the one who wrote it is not a review |
| **no stage** (`reviewer = []`): a task is passed when it closes, with a `passed` record that says *no review* | a spike |
| **what always reaches you**, whatever the stages: a failing check, a task with no check and no command stage, a found touch, a changed test | "no review" must not mean "nobody saw the red check" |
| the review shows each stage and where it stands: `review  ✓ command · ◐ agent · ○ you` | you see why a finished task is not passed yet |
| what was passed without you is on the list of things decided without you. `send-back` works on any of it until it has landed | the same rule as an agent's answer ([`05`](05-situations-and-settings.md) §6) |
| **who sets it:** whoever writes the plan (`[[reviewer]]` in the plan file, shown on the proposal and approved with it), or you, at any time (`edit <id> --reviewer …`). An agent that changes it on an approved plan is a `plan-change` | the planner knows which parts are risky; the yes is still yours |

## 7. Fourteen situations of this kind

What happens after "done", or instead of it.

| # | Situation | What happens |
|---|---|---|
| **1** | the agent goes back to a node of an earlier leaf of its unit | a **round** of the earlier leaf, said (`reopen`) or noticed (§4) |
| **2** | a later leaf **breaks** an earlier one without touching its node: 2.4 changes `checkout_order`, and 2.1's test fails | the checks of finished leaves that read or write what a leaf changed, or whose node names it, are run again at its `finish`. A failure is `broke-earlier`, on the leaf that broke, naming the one that did it. `[tasks] recheck = "touching"` (default) · `"all"` · `"none"` |
| **3** | **nothing to do**: the leaf's node already does what the plan asked | `vnoc task finish --nothing "<why>"`: done, marked *nothing to do*, with the line. The situation `nothing-to-do` shows it |
| **4** | **left out**: the agent did part, and says so in its finish note | `--left-out "<what>" --as-task`: a leaf is made after this one, *proposed*, with the same node and that line as its why. What is left out is in the tree, not in prose |
| **5** | **the leaf was two leaves, or too big for one sitting** | said before the work: the agent proposes a split: the leaf's plan is narrowed, and a sibling is proposed for the rest. Found during the work: `vnoc task hand-back --why too-big`: the leaf **becomes a draft again**, with the handoff as its words; its write and its ripple become its scope, and the split must place each of them ([`07`](07-plans-and-tasks.md) §4.1) |
| **6** | **the order was wrong**: 2.3 cannot be done before 2.5 | the agent adds a need: `vnoc task need 2.3 --on 2.5 --why "…"` on leaves of its own unit, checked for loops; `next` then gives 2.5. Moving tasks in the tree stays yours |
| **7** | **it cannot be done**: the library does not allow it | `ask`, with *drop it* among the options. A dropped leaf says who waited for it ([`06`](06-edge-cases.md) D3) |
| **8** | **the bug is in another unit's leaf** (still open, on its own branch) | it does not write it. `vnoc task note --on <that leaf> "…"` reaches its holder's inbox; if it blocks, `ask`. The other unit reopens its own leaf |
| **9** | **the bug is in landed code** | a new task: `fixes = "<leaf>"`. If the agent's own leaf cannot go on without the fix, the fix is a leaf of **its** unit with that link, so the two travel together |
| **10** | you **passed** a leaf and think again | `send-back` works on any leaf that has not landed: it is in `doing` or `todo` again, with your line, round +1 |
| **11** | the agent makes a check pass by **changing the test** | its own situation, `test-changed`: a test node changed that the leaf's plan and ripple do not name. `confirm` by default, and it cannot be switched off. The review opens on the test's diff |
| **12** | the agent **undoes** a finished leaf: the approach was dropped | when a finished leaf's nodes are again what they were at the base, it is marked *undone*; the agent says why (`reopen --undo`), and the leaf is dropped with that line |
| **13** | the check is **flaky**: fails, then passes | every run is kept in the log. A finish whose check failed and then passed with no change in between says *passed on the second run* |
| **14** | after three rounds **the why is no longer true** of the code | the closing review puts each leaf's why beside what its node became. *Keep* ([`07`](07-plans-and-tasks.md) §4.4) writes the note on the node from the final why, edited by you |

## 8. Where it is built

| Kind | Addition |
|---|---|
| **commands** (the agent's) | `reopen <leaf> --why "…"` (`--replan --why-now "…"`, `--undo`) · `finish --nothing "<why>"` · `finish … --left-out "…" --as-task` · `need` on leaves of its own unit · `note --on <id>` · `hand-back --why too-big` |
| **commands** (yours) | `send-back` on a passed leaf · `pass <unit>` · `add … --fixes <leaf>` |
| **in `task.toml`** | `fixes = "<id>"` · on a leaf, nothing else: a round is in the log |
| **records** in the log | `reopen`: `round` · `why` · `how`: `said` \| `noticed` \| `sent-back` · `while`: the leaf that was in hand · `replan`? (`was`, `now`). `finish` gets `round`. `recheck`: the leaf · the command · the result |
| **settings**: names | `rework` · `rework-passed` · `replanned` · `broke-earlier` · `test-changed` · `left-out` · `nothing-to-do`, each in its family ([`05`](05-situations-and-settings.md) §2) |
| **settings**: keys | `[tasks] review` · `[tasks] recheck` |
| **as built** | a change to a node an earlier leaf of the unit wrote is a round of that leaf ([`04`](04-drift-and-as-built.md) §4); the net of a whole unit |

| Step | What joins it |
|---|---|
| TK1 | `fixes`; the `reopen` and `recheck` records; `round` on `finish` |
| TK5 | one `check` for every change to a task, not only for `plan` (§5) |
| TK7 | `finish --nothing`, `--left-out --as-task`; an agent's `need` |
| TK8 | `reopen`, said; `send-back` on a passed leaf; `pass <unit>`; `[tasks] review` |
| TK12 | the seven names |
| TK17 | `reopen`, noticed; the round's own as built; the net of a unit; `recheck` and `broke-earlier`; `test-changed`; *undone* |
| TK26 | the closing review on screen |

Next: [`09-context-rules-skills.md`](09-context-rules-skills.md)
