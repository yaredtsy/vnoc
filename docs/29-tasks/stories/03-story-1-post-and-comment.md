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
| **2** | an agent takes S: `next` on a draft gives the job of splitting it. A step `S.0` of creation leaves for `blog/`, `blog/models/`, `blog/store/`, `blog/api/`, `tests/`, `blog/models/base.py`, `blog/api/app.py`, with `commit`. Then `S.1 + base.py::Model` and `S.2 + app.py::create_app`. S has `commit` too | *proposed* on that unit; in *Your turn* (`expand`: you). You approve: the step is ready; S.1 and S.2 wait for it | |
| **3** | S is worked: the step, then S.1 and S.2. It closes, is passed, and lands | the step: one finish, one commit. S: one check, the second commit, one review. The folders, the files, `Model` and `create_app` are real on main | F2 |
| **4** | C splits *add comment* **first**: `2.1 + blog/models/comment.py::Comment` (context `Post`, `from` *add post*) · `2.2 + blog/store/comments.py::save_comment` (context `Comment`) · `2.3 + blog/api/comments.py::add_comment` (context `get_post`, `from` *add post*), ripple `⊕ create_app` · `2.4 + blog/text.py::clean_text` | accepted: a read of what a draft will create says which draft. 2.1 and 2.3 need the draft *add post*; 2.2 needs 2.1. You approve; then `add comment · waits on add post · 3 wait · 1 ready` (2.4). Without the `from`: refused, naming *add post* as the draft that could | D8 |
| **5** | P takes *add post*, a draft: the brief of the job has `EXPECTED  Post · 2.1 · get_post · 2.3`, each with its reader's why. P splits it: `1.1 + models/post.py::Post` · `1.2 + store/posts.py::save_post` · `1.3 + store/posts.py::get_post` · `1.4 + api/posts.py::create_post`, ripple `⊕ create_app`. *add post* has `commit` | 1.1 is alone in its new file and creates it; 1.2 and 1.3 share one, so the core adds the step `1.0` with the leaf `1.0.1 + store/posts.py`, a made-up why and no `commit`; no number moves. **The needs move down**: 2.1 now needs 1.1, 2.3 needs 1.3. `1.1 + Post · 2.1 waits for this`. The answer also says: *1.1 is needed by 2.1 (add comment) and is committed only with 1*. P gives the step real words and puts `commit` on 1.1. The two `adds` on `create_app` are parked by themselves | D1 D4 D5 |
| **6** | P works the step `1.0` (*not yet: the next commit point is 1.1*), then finishes 1.1: one commit, `c1`, with the new file and `Post`. C asks for 2.1 | 1.1 is in review on `add-post`. 2.1's brief: *"`Post` is finished on `add-post` @ c1: `git merge add-post`. You then land after add post."* The question `take-from-branch` has two options, *take* and *wait*. C proposes *take* (confirm); you confirm; C merges. 2.1 is ready, read from the code, and C takes it. `add comment · lands after add post` on both. Had you said *wait*: 2.1 shows `waits for add post to land`, and C goes on with 2.4. Had 1.1 no `commit`: the brief names the next commit point there, and 2.1 waits | B11 |
| **7** | P, before building it, proposes another name for the planned `get_post`: `find_post` (`edit 1.3 --node …`) | it is a proposal (`renamed`, a `plan-change`: confirm), in *Your turn* with P's pick chosen; P goes on. You confirm: 1.3's address changes, and 2.3's read follows in the same write. 2.3 is not started: nothing is sent; its brief, when taken, says *since planned: `get_post` is now `find_post`* | D9 D2 D3 |
| **8** | you change the top: "a comment has an author". You add a unit `users`, a draft, and split it one piece deep yourself: `+ User`, and a draft for the rest. `Comment` must read `User` | the open units get the quiet mark `parent-changed`. C, who holds 2.1, sees it as one line on top of its next command, and adds the read to it (`touch reads …::User`): the answer is the difference node by node, `= + Comment · context added: User`, and one line: *2.1 now waits for `+ User` (users); `finish` is refused until then*. It is a change to an approved plan (`plan-change`: confirm); you confirm. C hands 2.1 back (`--why waiting`: it waits for `+ User`) and takes 2.4 | E2 |
| **9** | P finishes 1.3 and its note says *unexpected: posts are never deleted, only hidden* | 1.4, the next leaf beside it, has `LEARNED 1.3: posts are never deleted, only hidden` in its brief. It stops at the unit: *add comment* is not told | |
| **10** | C finishes 2.4. P finishes 1.2 and 1.4. *add post* closes, is passed, and lands | C's unit gets **one thing, its merge leaf**: GIVES *2.3 is ready after it* · KEEP BOTH `create_app`, with both whys · WHEN *now* (C has not written `create_app`): it is C's next leaf. C merges; nothing lost and nothing doubled; 2.3 is ready. `lands after add post` is gone from both | B2 B3 |

## 3. The talk

Against the budget of [`01`](01-stories.md) §7: one message for each agent an event really touches, one item for each decision
that is yours.

| Event | To an agent | To you | Budget |
|---|---|---|---|
| 1: you write the plan | 0 | 0: it is your own act | 0 · 0 |
| 2, 4, 5: a split | 0 | 1: approve | 0 · 1 |
| 3, 10: a unit closes | 0 | 1: the review | 0 · 1 |
| 5: the added step, and the leaf another unit waits for | 1 to P: the answer of its own `plan`, both in it | 0 | 1 · 0 |
| 6: taking from their branch | 1 to C: the command, in the brief it asked for | 1: confirm | 1 · 1 |
| 7: a planned name changes | 0 (2.3 is not in hand; in hand it would be 1) | 1: confirm the name | 0 · 1 |
| 8: the top changes | 0 that must be read; a quiet mark on each open unit. The line about 2.1 is in the answer of C's own edit | 1: confirm the changed 2.1 | 0 · 1 |
| 9: something learned | 0: it is a line in the next brief | 0 | 0 · 0 |
| 10: the first feature lands | 1 to C: the merge leaf | 0 beyond the review | 1 · 0 |

## 4. What it tests

| Rule | Event |
|---|---|
| a draft is shaped in place, and one level may stay a draft | 2, 4, 5, 8 |
| a need is only on what is used; it moves down when the giver is split; a parent says what it waits on | 4, 5 |
| a new file: one leaf alone creates it; two that share one get a creation leaf, in a step at place 0 | 2, 5 |
| a need across two branches is met by taking the code, as a commit; the taker lands after the giver | 5, 6 |
| a leaf in hand whose need stops being met cannot be finished | 8 |
| who reads a planned node follows it | 7 |
| a change at the top is pushed down; what is learned goes up | 8, 9 |
| both, at the merge; one landing, one message; nothing lost, nothing doubled | 5, 10 |
| the rules of the top task reach both agents with nothing typed twice | all |

Next: story 2, *the names move* ([`04`](04-story-2-the-names-move.md)). It starts before event 10.
