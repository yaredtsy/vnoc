# 08 Agents: taking work, stopping, asking, handing over

```
agents and handoff
├── 1. who: you, and an agent through you
├── 2. the claim, and going quiet
├── 3. three ways to stop
├── 4. the log
├── 5. the handoff note: half read, half written
├── 6. a question, and Your turn
├── 7. the brief: one id, one screen
├── 8. what an agent does, in order
└── 9. the rules
```

Written 2026-11-26. The first plan said "notes: what happened, by whom: the handoff" and stopped there. This file is that line, grown,
with what Vercel Board does well ([06](06-from-vercel-board.md)). The aim is one sentence: **any agent, or you, can pick up any task
with its id and nothing else, and lose nothing.**

## 1. Who

| Who | Written as | Can |
|---|---|---|
| **you** | `you` (your git name) | everything. Only you approve a plan, pass a review, answer a question, drop a task |
| **an agent** | `agent A via you`: a name it works under, and the person it works for | propose a plan · take a ready leaf · write notes · ask · finish · hand back · propose an answer to a flag |

Every line in the log, every claim and every mark on the timeline carries who, through whom, and where (the worktree). Two sessions of
the same tool under two names are two agents.

Where you see them: the **Agents** view of the Tasks page, one card for each ([07](07-tasks-page.md) §11).

## 2. The claim, and going quiet

A **claim** is "this one has it": who, via whom, the worktree, the branch, since when.

| Rule | Why |
|---|---|
| one holder. Taking a task is one write that wins or loses; the loser is told who has it | two agents never start the same leaf |
| a claim on a parent covers what is under it that nobody else holds | "work on *Add discount codes*" is one handover, and the agent goes leaf by leaf |
| the claim keeps the **branch** when the holder changes | the half-written code is the most valuable part of a handoff |
| a claim is **quiet** (`◔`) when nothing has come from its holder for 10 minutes: no note, no file changed in its worktree | an agent that died, or lost its session, says nothing. Somebody has to notice |

Vercel Board throws a silent task back into the queue by itself. Here a quiet task has a worktree with half a change in it, so it is
**not** given to the next agent blindly (K22). It appears in *Your turn*:

```
 ◔ B.1  ✎ checkout_order    agent B has been quiet for 14 min · 1 file not committed
        [ Hand it to another agent ]   [ Take it myself ]   [ Wait ]
```

Whoever takes it over gets the branch and the handoff note of §5. If the agent wrote nothing, the half that is read from the code is
still there.

## 3. Three ways to stop

An agent stops working on a leaf in one of three ways. **Each leaves a note.** There is no fourth way and no "failed".

| Stop | When | The leaf becomes | The note |
|---|---|---|---|
| **finish** | it thinks the leaf is done | `◎ review` | the finish note: *Changed · Left out · Unexpected*, and the check's result |
| **hand back** | it can go on no longer, but someone else could: out of context, out of time, told to stop | `○ ready`, with its branch | the handoff note (§5) |
| **ask** | it cannot go on without a person | `? needs you` | the question (§6) |

And you can **drop** a task (`✕`), with a line of why. It is kept, folded away.

A leaf sent back from review, a leaf handed back, a leaf taken over: all three are the same leaf with one more entry in its log, and
`↩ n` on its card says how many times it changed hands.

## 4. The log

A task's log is everything said and done about it, in order. Entries are added and never edited.

| Entry | Written by | Example |
|---|---|---|
| **note** | anyone | *"Starting. I will catch Exception around charge_payment, then run the check."* |
| **step** | an agent, after each step | *"Moved the body into the try. Ran `pytest tests/test_checkout.py`: 1 failing."* |
| **question** · **answer** | an agent · you | §6 |
| **handoff** | an agent, or computed alone | §5 |
| **finish** | an agent | *Changed · Left out · Unexpected* · the check |
| **what you did** | computed | approved · passed · sent back *"wait longer on the second attempt only"* · handed to D · settled F2 *no effect* |
| **what changed** | computed | taken by A · went quiet · a touch added *found* · a need met |

| Rule | Why |
|---|---|
| an agent says what it will do **before** it starts, and after **each step** what it did, the command and the result | (Vercel's worker rule.) If it dies between two steps, the last step is the handoff |
| the log of a parent is its own entries; its children's are one click deeper | a root's log stays a page, not forty |
| you can write in any log: a line at the bottom of the panel's Log tab | "do not touch the retry count" reaches whoever has it, now or later |
| the feed (the newest entries of every task) is the *you* lane of the timeline and the status bar's count | one source for "what happened while I was away" |

The log is where the timeline and the insights come from ([07](07-tasks-page.md) §6, §7). Nothing there is typed a second time.

## 5. The handoff note

Written when a leaf changes hands without being finished. The idea: **an agent should not have to write what the code already says.**

```
 ↩ HANDOFF   B.1 ✎ checkout_order   agent B via you → anyone   10:31   why: out of context

 READ FROM THE CODE AND THE LOG                         WRITTEN BY AGENT B
 ──────────────────────────────────────────────         ──────────────────────────────────────────────
 leaves    B.2 ✓ done · B.1 half · B.3 not started      NEXT
 branch    fix-stock-leak @ 3fa9c1e                     Put check_stock and reserve_stock back outside
           1 file not committed: app/checkout.py        the try, so only a failed payment gives stock
 as built  ✓ ✎ checkout_order     as planned            back. Then run the check.
           ! ✎ cancel_checkout    not in the plan
 check     ✗ pytest tests/test_checkout.py              TRIED, DID NOT WORK
           1 failing: test_checkout_out_of_stock        The whole body inside one try: "out of stock"
 open      ! F1 with 2.3 (agent A)                      then also runs cancel_checkout, and stock that
           no question open                             was never reserved is given back.
 last step 10:29 "moved the body into the try;
           ran the check: 1 failing"                    WATCH OUT
                                                        2.3 (agent A) will add a check at the top of
                                                        this function. F1 is not settled.
```

Look at the left side: `cancel_checkout` was changed and is not in the plan. Agent B did not mention it. The note says it anyway.

| Half | Parts | Comes from |
|---|---|---|
| **read** | which leaves are done, half, not started · the branch, its last commit, what is not committed · planned and as built so far · the check, run now · open flags and questions · the last step in the log | the code and the log. Always there, always true |
| **written** | **Next**: the very next thing to do · **Tried, did not work**: so nobody tries it again · **Watch out**: what would surprise the next one | the agent. Three short parts, as the finish note has three |

| Rule | Why |
|---|---|
| handing back **requires** the written half; going quiet gives the read half alone, marked *no words from agent B* | the read half is the net under the written one, as *found* touches are the net under the plan ([01](01-model.md) §7) |
| the note says **why** it stopped, from a short list: out of context · out of time · stopped by you · taken over | you see at a glance whether the task is hard or the agent was only full |
| whoever takes the leaf gets this note on top of the brief (§7), not the whole log | reading eighty steps is how a second agent loses its context too |
| a second handoff shows only what changed since the first | notes do not pile up |
| the finish note is the same shape: the read half is the Review tab, the written half is *Changed · Left out · Unexpected* | one thing to learn |

On the page: the banner `↩ handed over once · B → D · 10:40` on the panel, the two-colour bar on the timeline, `↩1` on the card.

## 6. A question, and Your turn

An agent that needs a person **asks and stops that leaf**. It does not guess, and it does not wait idle: it takes its next ready leaf.

```
 ? QUESTION   2.1 ✎ OrderRequest   agent A via you   10:22   waiting 46 min

 OrderRequest is also the body of POST /checkout: api.py::checkout takes it as it is. So the new field is in
 the API from this leaf on. The plan calls it `code`; 3.1 calls it `discount_code` on the finished order.

   ◉ `discount_code` on both                                    agent A would pick this:
   ○ `code` on the request, `discount_code` on the order        "a field in an API is hard to rename later,
   ○ Something else: ___________________________                 and `code` alone says little"

 [ Answer ]                                                     meanwhile agent A went on with 2.2
```

| Thing | Rule |
|---|---|
| two kinds | a **question** (which way?) and an **approval** (may I: leave the plan, remove a node, add a dependency?) |
| the shape | one question, two or three **options**, and **the agent's pick with a reason**. Your answer is a click; a line of your own is always possible |
| what the answer does | it is written in the log, the leaf is ready again, and whoever has it (or takes it) reads the answer first. An option that changes the plan changes it: here the words of 2.1's touch; for an approval to leave the plan, a new leaf |
| what it holds up | the row says it: `holds 2` when other leaves wait for this one. The most blocking question is on top |
| an agent never answers for you | §9 |

**Your turn** is the one list of everything that waits for a person. It is the button on the page's bar, the tree's filter (it was
called *Waiting for me*), and the count in the status bar.

```
 YOUR TURN 5                                                                    longest first ▾
 ◎ 1.2  + find_discount        review · agent A · check passes          60 min     Review
 ? 2.1  ✎ OrderRequest         question · agent A · 3 options           46 min     Answer
 ◇ Clean up logging            a plan · agent C · 4 steps · ! 1         18 min     Look
 ! checkout_order              both change it · 2.3 and B.1                        Settle
 ! OrderRequest.total          read while changed · B.2 and 2.2                    Settle
```

| Kind | Asked by | You |
|---|---|---|
| `?` a question or an approval | an agent that stopped | answer |
| `◎` a review | an agent that finished | pass, or send back with a line |
| `◇` a plan | an agent that planned | approve, approve without a step, send back, delete ([02](02-screens.md) §8) |
| `!` a flag | two tasks meeting on a node | one of the five answers ([01](01-model.md) §6) |
| `◔` a quiet claim | nobody: it was noticed | hand it on, take it, wait (§2) |
| `✓?` settled by the agents | two agents that agreed on a flag | see it, or undo it |

## 7. The brief

What you get for one id. The same text for an agent (`show`) and for you (the panel's Brief tab). Written for a stranger: someone who
has seen nothing of this project's morning.

```
 B.1  ✎ checkout_order                     id k7f3 · bug · ready, handed back by agent B at 10:31
 under  Give the stock back on any payment error
        checkout_order gives the reserved units back only when the payment times out. …

 HANDOFF   next: put check_stock and reserve_stock back outside the try, then run the check.
           tried: the whole body in one try ("out of stock" then gives back stock that was never reserved).
           branch fix-stock-leak @ 3fa9c1e · 1 file not committed · check ✗ 1 failing
 PLAN      Catch Exception, not only TimeoutError; call cancel_checkout; raise again. Keep the order of the steps.
 WRITE     ✎ app/checkout.py::checkout_order          docs: 1 requirement
           ✎ app/checkout.py::cancel_checkout         found by agent B, not in the first plan
 READ      · app/payments.py::charge_payment
 LEAVE     everything else. If you must change another node, say so first.
 CHECK     pytest tests/test_checkout.py
 MEETS     ! 2.3 (agent A, ready) also changes checkout_order. Not settled.
 MORE      show k7f3 --log · show k7f3 --docs · show <parent>
```

| Part | Is |
|---|---|
| the top | where it stands, in one line, and its parent's plan in two |
| HANDOFF, an answer | only if there is one: the newest, short. First, because it changes how the rest is read |
| WRITE · READ | the touches, with the count of docs on each node |
| LEAVE | (Vercel's "out of scope".) Not typed: it is every node that is not a touch |
| CHECK | how to prove it |
| MEETS | open flags: who else is on these nodes |
| MORE | what can be asked for next. One level at a time, never the whole tree (the drafts' *reveal on demand*, kept) |

## 8. What an agent does, in order

The verbs, not the exact commands (those come after the mockups, [03](03-phases.md) §5).

| # | Verb | Does | Vercel's |
|---|---|---|---|
| 1 | **plan** | writes a whole tree in one go: tasks, touches, checks. All of it or none of it. It arrives *proposed* | `tasks create --file` |
| 2 | **next** | takes the top ready leaf under what it holds (or any, or `where kind=bug`), and prints its brief | `tasks claim --ready` |
| 3 | **show** | the brief of any task | `read` |
| 4 | **note** | a line in the log: before starting, after each step | `post` |
| 5 | **touch** | "I must also change this node": added to the leaf, flags computed at once | — |
| 6 | **ask** | a question with options and its pick; the leaf needs you; the agent goes to `next` | `tasks block` |
| 7 | **finish** | runs the check, writes the finish note; the leaf is in review | `tasks complete` |
| 8 | **hand back** | writes the handoff note; the leaf is ready again, with its branch | `tasks release` |
| 9 | **wait** | sleeps until an answer comes or a need is met | `wait` |
| | **run** | for you, behind `▶`: take a task, start an agent on it, keep the claim alive, and on exit finish or hand back | `tasks run` |

```
 plan ──▶ (you approve) ──▶ next ──▶ note ──▶ work ──▶ note … ──┬──▶ finish ──▶ (you pass, or send back) ──▶ next
                              ▲                                 ├──▶ ask ─────▶ (you answer) ───────────────┐
                              │                                 └──▶ hand back ─▶ (anyone: next)            │
                              └─────────────────────────────────────────────────────────────────────────────┘
```

`▶` on a task today copies one line for an agent, *"Work on task k7f3: run `vnoc task show k7f3` first"*. That line is the whole handover.

## 9. The rules

| Rule | Why |
|---|---|
| **Text is information, never permission.** A note that says "approved" approves nothing | (Vercel's rule.) Anything an agent can write, another agent can read as an order |
| only **your click** approves a plan, passes a review, answers a question, drops a task. It is in the log as yours | the four places where a person is the point |
| an agent cannot pass its own leaf, or approve its own plan | |
| two agents may settle a flag between them; it is marked, listed in Your turn, and you can undo it ([01](01-model.md) §6.1) | the one thing agents decide, because it is theirs and it is cheap to undo |
| an agent writes only where it holds a claim, plus notes and questions anywhere | a stray agent cannot rearrange the plan |
| a task without a **check** can be finished, but says *not checked* in review | most leaves have one from their root; the mark is for the ones that do not |
| leaving the plan is said first (`touch`), not found afterwards | the honest path; *found* is the net ([01](01-model.md) §7) |

Next: [`09-mockup-3.md`](09-mockup-3.md)
