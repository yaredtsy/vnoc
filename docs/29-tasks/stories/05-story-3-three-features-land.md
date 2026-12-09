# 29 · stories 05. Story 3: three features land

```
story 3
├── 1. the start
├── 2. the events                    six, each with what the core must say after it
├── 3. the talk                      counted, against the budget
├── 4. the findings                  six: what the model files do not say, or say twice
└── 5. what it tests
```

Three features on three branches. All three write into the same two places, two of them rewrite one function, two add a migration
with the same number, and all three change the lock file. They land one after another. Written **on paper**: nothing was run.
Where the model files say nothing, or two things, the event names a finding (§4). No finding is in the model files yet: each
waits for a yes.

## 1. The start

Story 1 ([`03`](03-story-1-post-and-comment.md)) at its end: *add post* has landed, and the Python leaves of *add comment* are
finished. Miniblog also has `web/` (`types.ts`, `api.ts`, `PostList.tsx`, `index.ts`, `package.json`, `package-lock.json`),
`migrations/` (`0001_users.py`, `0002_posts.py`) and `blog/feed.py::rank_posts`. No story makes them (G1). Three agents: C, T
and L. Settings: `balanced`. Each unit has `commit`.

```
 ▣ Miniblog
 ├ ◇ comments   unit · C     c.1 + migrations/0003_comments.py
 │                           c.2 + web/Comments.tsx                    ripple with: ⊕ web/index.ts
 │                           (its router: registered in story 1)
 ├ ◇ tags       unit · T     t.1 + migrations/0003_tags.py
 │                           t.2 + blog/api/tags.py::tags_router       ripple with: ⊕ create_app
 │                           t.3 ✎ blog/feed.py::rank_posts            "a post with a followed tag goes up"
 │                           t.4 + web/Tags.tsx                        ripple with: ⊕ web/index.ts
 └ ◇ likes      unit · L     l.1 + blog/api/likes.py::likes_router     ripple with: ⊕ create_app
                             l.2 ✎ blog/feed.py::rank_posts            "a post with more likes goes up"
                             l.3 + web/Likes.tsx                       ripple with: ⊕ web/index.ts
```

## 2. The events

| # | Event | After it | Cases · findings |
|---|---|---|---|
| **1** | the three plans are sent, and you approve them | computed between the units: `both-add` on `create_app` (T, L) and on `web/index.ts` (C, T, L): parked by themselves, nobody is asked. `both-change` on `rank_posts` (t.3, l.2): `confirm`. L's plan came second, so its answer names the meeting; L proposes *t.3 first*, with a why; you confirm. l.2 needs t.3. The two migrations are two addresses in a folder that exists: no meeting, nothing is said | B1 B2 B5 · **G2** |
| **2** | the three work. Each installs one package for its component, so each changes `web/package.json` and `web/package-lock.json`, which no touch names | at each `finish`, as built adds two found touches (`not-in-plan`: shown). A found touch flags like any other: `both-change` on each of the two files, for each pair of units. Six questions, each `confirm` | B6 · **G3** **G4** |
| **3** | T finishes t.3. L has l.1 and l.3 done and asks for l.2 | t.3 is finished on `tags` and not landed. The question `take-from-branch`: L proposes *wait*; you confirm. l.2 shows `waits for tags to land`; L has nothing ready | B11 |
| **4** | *comments* closes, is passed, and lands first | T and L each get **one thing, a merge leaf**. T's: KEEP BOTH `web/index.ts`, with both whys · WHEN *at the end* (T has written `index.ts`) · the lock file and `package.json` as nodes main changed. L's: the same, WHEN *at the end*. Nothing is said about `0003_comments.py` beside T's `0003_tags.py` | B3 · G2 |
| **5** | T works its merge leaf, and *tags* lands second | the merge: both lines are in `index.ts` (nothing lost, nothing doubled). Git stops on the lock file; the brief has no line for how a lock file is merged. The unit's check runs: if a test of Miniblog checks the migration numbers, it fails here, and T renames its file to `0004_tags.py`. If none does, two `0003` files land and nobody was told. L's open merge leaf gets one more WHY, *tags landed*, and its lines: GIVES *l.2 is ready after it: `rank_posts` as t.3 left it is on main* · KEEP BOTH `create_app` · `web/index.ts` | B5 B8 · **G5** |
| **6** | L works its merge leaf, then l.2, and *likes* lands third | the merge leaf names `rank_posts` as a node main changed, so finishing it answers `changed-under` on l.2 as *still right*: L is not asked a second time about the change it waited for. `create_app` has three routers and `index.ts` three lines, each once. `lands after` is gone from every row | B8 |

## 3. The talk

Against the budget of [`01`](01-stories.md) §7.

| Event | To an agent | To you | Budget |
|---|---|---|---|
| 1: three plans, one meeting | 1 to L: in the answer of its own `plan` | 3 approvals · 1: confirm *t.3 first* | 1 · 4 |
| 2: the lock file | 0 | **6**: one for each pair of units, on each of two files | 0 · 0 |
| 3: the code is on their branch | 1 to L: in the brief it asked for | 1: confirm | 1 · 1 |
| 4: the first lands | 1 to T, 1 to L: the merge leaf | 1: the review | 2 · 1 |
| 5: the second lands | 1 to L: one more line on its merge leaf | 1: the review | 1 · 1 |
| 6: the third lands | 0 | 1: the review | 0 · 1 |

Event 2 is over the budget: six items for you, for a file nobody plans and nobody can settle (G3).

## 4. The findings

The last column is a suggestion, not a decision.

| # | Event | Finding | Where | Suggestion |
|---|---|---|---|---|
| **G1** | start | **Story 3 starts from story 1, and needs `web/`, `migrations/` and `feed.py`, which no story makes.** | [`02`](02-the-project.md) §3 | story 3 names them in its start, as here; or story 1's S makes them |
| **G2** | 1, 4, 5 | **Two units that add a numbered file with one number: the core says nothing at any moment.** It is B5, open. Git merges it cleanly, so only a test of the project can catch it. And it is not written whether a new file in a folder that exists is an implied `adds` on the folder, as a new function is on its file ([`../model/01`](../model/01-task-and-touch.md) §3) | `model/06` B5 · `model/01` §3 | B5 as suggested there (`[tasks] sequence`). Without it: say in `model/01` §3 that a new file is no `adds` on its folder, so that the silence is on purpose |
| **G3** | 2 | **Lock files give six questions to you.** It is B6, open, and Q5 already picks it for the first build. This story is the reason | `model/06` B6 · README Q5 | B6 into the first build (TK12), before TK14 |
| **G4** | 2 | **Is a meeting of two found touches *planned* or *happened*?** Both changes are already in the code of their branches. The table of [`../model/00`](../model/00-one-rule.md) §5 calls a meeting planned when it is another unit's touch, and happened when the code moved where you are. A found touch is both | `model/00` §5 · `model/05` §2 | planned: the code has not moved where the other unit works. One line in `model/00` §5 |
| **G5** | 5 | **A file renamed by the leaf that created it, after its finish and before it lands, has no path.** `edit --node` is for a node not built yet. As built shows `0003_tags.py` removed and `0004_tags.py` created; the leaf's own node is `gone` | `model/02` §1 · `model/08` §4 | a new round of the leaf asks *the same?* at its finish, as the first round does |
| **G6** | 5 | **The merge leaf's brief has no line for a file that cannot be merged by keeping both**: a lock file, a snapshot. KEEP BOTH is for parked `adds` | `model/03` §4 | with B6: such a file is listed under its own line, *make it again*, with no check of lost lines |

## 5. What it tests

| Rule | Event |
|---|---|
| two `adds` on one node are parked by themselves; three units, two places | 1 |
| two rewrites of one function are a question; its answer is a need | 1 |
| a need across two branches: *wait* | 3 |
| one landing, one message: the merge leaf, *at the end* for a node already written | 4 |
| three units on one node: each landing adds to the open merge leaf | 5 |
| nothing lost, nothing doubled | 5, 6 |
| finishing the merge leaf answers the drift on the nodes it names | 6 |
| what the first build does **not** say: numbered files, lock files | 1, 2, 5 |

Back: [`02-the-project.md`](02-the-project.md)
