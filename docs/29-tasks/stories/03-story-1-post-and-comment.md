# 29 · stories 03. Story 1: post and comment

```
story 1
├── 1. the start
├── 2. the events                    ten, each with what the core must say after it
├── 3. the talk                      counted, against the budget
└── 4. what it tests
```

A new project, two features that use parts of each other, two agents, and a plan that changes three times. Written **on paper**:
nothing was run. The column *after it* is what the model files say must be true; TK6a turns it into the text the runners must
print ([`01`](01-stories.md) §4).

## 1. The start

An empty repository with git and one commit. Two agents, P and C. Settings: `balanced`.

You write the plan of the whole: one task on top, above three units ([`../model/07`](../model/07-plans-and-tasks.md) §4.6). No
need is typed between the features ([`../model/03`](../model/03-needs-flags-experiments.md) §1).

```
 ▣ Miniblog                         the top · rules.md: "by layer: models/, store/, api/ · tests beside the code"
 ├ ◌ S  the folders and files       unit · a draft
 ├ ◌ add post                       unit · a draft
 └ ◌ add comment                    unit · a draft
```

## 2. The events

| # | Event | After it | Cases that hang here |
|---|---|---|---|
| **1** | you write the plan above | three units, all drafts. Nothing is ready; each shows **Split it ▶**. The top is never taken | 09 #5 |
| **2** | an agent takes S: `next` on a draft gives the job of splitting it. Creation leaves for `blog/`, `models/`, `store/`, `api/`, `tests/`, `models/base.py`, `api/app.py`, as one step with `commit` | *proposed* on that unit; in *Your turn* (`expand`: you). You approve: the step is ready | |
| **3** | S is worked as one step, closes, is passed, and lands | one finish, one check, one commit. The folders and files are real | F2 |
| **4** | C splits *add comment* **first**: `2.1 + Comment` (context `Post`, `from` *add post*) · `2.2 + save_comment` · `2.3 + add_comment` (context `get_post`, `from` *add post*), ripple `⊕ create_app` · `2.4 + text.py::clean_text` | accepted: a read of what a draft will create says which draft. 2.1 and 2.3 need the draft *add post*; 2.2 needs 2.1. `add comment · waits on add post · 3 wait · 1 ready` (2.4). Without the `from`: refused, naming *add post* as the draft that could | D8 |
| **5** | P splits *add post*: `1.1 + models/post.py::Post` · `1.2 + store/posts.py::save_post` · `1.3 + store/posts.py::get_post` · `1.4 + api/posts.py::create_post`, ripple `⊕ create_app` | 1.1 is alone in its new file and creates it; 1.2 and 1.3 share one, so the core appends a creation leaf for `store/posts.py` and P gives it a real why. **The needs move down**: 2.1 now needs 1.1, 2.3 needs 1.3. `1.1 + Post · 2.1 waits for this`. The two `adds` on `create_app` are parked by themselves | D1 D4 D5 |
| **6** | P finishes 1.1. C asks for 2.1 | 1.1 is in review on `add-post`. 2.1's brief: *"`Post` is finished on `add-post` @ c1: `git merge add-post`. You then land after add post."* C proposes to take it (`take-from-branch`: confirm); you confirm; C merges. 2.1 is ready, read from the code. `add comment · lands after add post` on both | B11 |
| **7** | P, before building it, renames the planned `get_post` to `find_post` (`edit 1.3 --node …`) | 2.3's read follows in the same write. 2.3 is not started: nothing is sent; its brief, when taken, says *since planned: `get_post` is now `find_post`* | D9 D2 D3 |
| **8** | you change the top: "a comment has an author". A unit `users` is added, a draft; `Comment` must read `User` | the open units get the quiet mark `parent-changed`. `users` is split one piece deep: `+ User`, and a draft for the rest. C changes 2.1 (`--replace`): the answer is the difference node by node, `= + Comment · context added: User`; you approve | E2 |
| **9** | P finishes 1.3 and its note says *unexpected: posts are never deleted, only hidden* | 1.4, the next leaf beside it, has `LEARNED 1.3: posts are never deleted, only hidden` in its brief. It stops at the unit: *add comment* is not told | |
| **10** | *add post* closes, is passed, and lands | C's unit gets **one thing, its merge leaf**: GIVES *2.3 is ready after it* · KEEP BOTH `create_app`, with both whys · WHEN *now* (C has not written `create_app`). C merges; nothing lost and nothing doubled; 2.3 is ready | B2 B3 |

## 3. The talk

Against the budget of [`01`](01-stories.md) §7: one message for each agent an event really touches, one item for each decision
that is yours.

| Event | To an agent | To you | Budget |
|---|---|---|---|
| 2, 4, 5: a split | 0 | 1: approve | 0 · 1 |
| 5: the appended creation leaf | 1 to P: give it a real why | 0 | 1 · 0 |
| 6: taking from their branch | 1 to C: the command, in the brief it asked for | 1: confirm | 1 · 1 |
| 7: a planned name changes | 0 (2.3 is not in hand; in hand it would be 1) | 0 | 0 · 0 |
| 8: the top changes | 0 that must be read; a quiet mark on each open unit | 1: approve the changed 2.1 | 0 · 1 |
| 9: something learned | 0: it is a line in the next brief | 0 | 0 · 0 |
| 10: the first feature lands | 1 to C: the merge leaf | 0 | 1 · 0 |

## 4. What it tests

| Rule | Event |
|---|---|
| a draft is shaped in place, and one level may stay a draft | 2, 4, 5, 8 |
| a need is only on what is used; it moves down when the giver is split; a parent says what it waits on | 4, 5 |
| a new file: one leaf alone creates it; two that share one get a creation leaf | 5 |
| a need across two branches is met by taking the code; the taker lands after the giver | 6 |
| who reads a planned node follows it | 7 |
| a change at the top is pushed down; what is learned goes up | 8, 9 |
| both, at the merge; one landing, one message; nothing lost, nothing doubled | 5, 10 |
| the rules of the top task reach both agents with nothing typed twice | all |

Next: story 2, *the names move* ([`02`](02-the-project.md) §3). It starts before event 10.
