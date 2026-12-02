# 29 · stories 03. Story 1: post and comment

```
story 1
├── 1. the start
├── 2. the events                    ten, each with what the plan says and whether it holds
├── 3. the talk                      counted, against the budget
├── 4. six findings                  what is missing, and what would fill it
├── 5. what held
└── 6. what you decided              all six are settled
```

Run **on paper** on 2026-12-02, against the model files as they are. Nothing was built or executed: "the plan says" means I read
it in the file named, as it was that morning. You answered all six findings the same day: §6. The run below is left as
it was made.

## 1. The start

An empty repository with git and one commit. Two agents, P and C. Settings: `balanced`.

You write the plan of the whole as a project task with three drafts ([`../model/07`](../model/07-plans-and-tasks.md) §4.6):

```
 ▣ Miniblog                         type project · rules.md: "by layer: models/, store/, api/ · tests beside the code"
 ├ ◌ S  the folders and files       a draft
 ├ ◌ add post                       a draft
 └ ◌ add comment                    a draft · needs: add post   (typed by you)
```

## 2. The events

| # | Event | What the plan says happens | Holds? |
|---|---|---|---|
| **1** | you write the plan above | three units of work, all drafts; nothing is ready; each shows **Split it ▶** | **yes.** One small thing: a draft is "never ready and never waiting" (TK3), so the tree does not show that *add comment* comes after *add post*. Finding 2 |
| **2** | an agent takes S: `next` on a draft gives the job of splitting it. Creation leaves for `blog/`, `models/`, `store/`, `api/`, `tests/`, `models/base.py`, `api/app.py` | proposed on that branch; you approve (`expand = you`) | **yes** |
| **3** | S is worked as one step, passed, and lands | one commit; the folders and files are real | **yes** |
| **4** | P splits *add post*: `1.1 + models/post.py::Post` · `1.2 + store/posts.py::save_post` · `1.3 + store/posts.py::get_post` · `1.4 + api/posts.py::create_post`, with a ripple `⊕ create_app` | 1.1 is alone in its new file and creates it. 1.2 and 1.3 share a new file: the core appends a creation leaf for `store/posts.py`, with a made-up why that P must replace ([`../model/02`](../model/02-ghosts-and-new-code.md) §2). You approve | **yes** |
| **5a** | C splits *add comment* **before** event 4: `2.1 + Comment`, context `Post` · `2.3 + add_comment`, context `get_post` | `Post` is not in the code and no leaf creates it. A read must be "found now, or the touch is refused with what is near" ([`../model/01`](../model/01-task-and-touch.md) §3). Refused | **no. Finding 1.** The refusal cannot say the true reason: *add post* is a draft, and will create it |
| **5b** | C splits it **after** event 4: `2.1 + Comment` (context `Post`) · `2.2 + save_comment` · `2.3 + add_comment` (context `get_post`), ripple `⊕ create_app` · `2.4 + text.py::clean_text` | computed: 2.1 needs 1.1 · 2.3 needs 1.3 · 2.2 needs 2.1. The two `adds` on `create_app` are parked by themselves. *add comment* shows **waiting** | **half. Findings 2 and 3.** The parent says *waiting* and not for what, and hides that 2.4 is ready. And the typed need "add comment needs add post" still holds all four leaves, 2.4 too |
| **6** | P finishes 1.1 (`Post`). C asks for 2.1 | 1.1 is in review on the branch `add-post`. For C, on `add-comment`: "not met: the ghost is on a branch". It is met when *add post* has **landed** ([`../model/03`](../model/03-needs-flags-experiments.md) §1) | **no. Finding 4.** A need on one leaf has become a need on the whole of the other feature: 1.2, 1.3, 1.4, its review, your pass, the merge. C has one leaf to do and then waits |
| **7** | P, before building it, renames the planned `get_post` to `find_post` | `edit` changes a touch's why, not its address ([`../agents/02`](../agents/02-commands.md) §1). P splits again with `--replace`: `− get_post` · `+ find_post`. C's 2.3 now reads an address nothing creates: the drift `gone`, which under `balanced` is `confirm`: C proposes the new address, you click | **no. Finding 5.** A rename nobody argues about costs C a proposal and you a click. The fixes for it (06 D2, D3) are open, and D2 looks only at what was built |
| **8** | you change the top: "a comment has an author". A draft `users` is added; *add comment* needs it; `Comment` must read `User` | the direct subtasks get the quiet mark `parent-changed`. `users` is split only as far as needed: `+ User`, and a draft for the rest. C adds the read to 2.1 with `--replace`; the answer is the difference node by node; you approve | **yes.** The layers work here: a draft can be split one leaf deep and stay a draft for the rest. It needs finding 1's refusal to tell C to ask for it |
| **9** | *add post* lands. C's branch is behind | three things ask C for the same act, *merge main into add-comment*: `behind-main` (2.1's need is on main) · `main-moved` on `create_app` (now, at the end, or not now) · the merge leaf for the parked flag. After the merge a fourth: `changed-under` on `create_app`, to be answered *still right* | **no. Finding 6.** One act, four messages |
| **10** | C merges; both lines are in `create_app` | *nothing lost* passes; 2.1 and 2.3 are ready | **yes** |

## 3. The talk

Against the budget of [`01`](01-stories.md) §6: one message for each agent an event really touches, one item for each decision
that is yours.

| Event | To an agent | To you | Budget | |
|---|---|---|---|---|
| 2, 4, 5b: a split | 0 | 1: approve | 0 · 1 | ✓ |
| 4: the appended creation leaf | 1 to P: give it a real why | 0 | 1 · 0 | ✓ |
| 7: a planned name changes | 1 to C, and C must propose | **1** | 1 · **0** | ✗ |
| 8: the top changes | 0 that must be read; a quiet mark on each open feature | 1: approve the changed 2.1 | 0 · 1 | ✓ |
| 9: the first feature lands | **3, then 1 more** to C | 0 | **1** · 0 | ✗ |

Two events of five are over. Both are the ones that happen most in a new project: a name moves, and a feature lands while another
is open.

## 4. Six findings

| # | Finding | What would fill it | Where it goes |
|---|---|---|---|
| **1** | **A read of what a draft will create.** A feature cannot be split while what it uses is still a draft, and the refusal does not say so | the refusal names the draft: *"nothing creates `Post`. `add post` is a draft and may: split it first, as far as `Post`."* And the rule behind it, which is your layers: **what is underneath is painted first**. A typed need between two drafts orders their **splitting** as well as their work | [`../model/07`](../model/07-plans-and-tasks.md) §4.1 · TK5 |
| **2** | **What a parent waits for.** A parent shows *waiting*, not for what, and a ready leaf under it is hidden. A draft with a typed need shows nothing | the parent rule, used for needs: **a parent's needs are the needs under it that point outside it, added up.** `add comment · waits on add post › 1.1, 1.3 · 1 ready`. A draft shows its typed need the same way | [`../model/03`](../model/03-needs-flags-experiments.md) §1 · TK3 |
| **3** | **The rough need and the sharp ones.** "add comment needs add post" was right as a first layer. After the split the computed needs say which leaves, and the typed one still holds everything | when both sides are split, the split's answer and the proposal say: *"typed: all of add post. Computed: 1.1, 1.3."* One click drops the typed one. A typed need with no code behind it ("legal says yes") is not asked about | [`../model/03`](../model/03-needs-flags-experiments.md) §1 · TK5 |
| **4** | **A need across two branches is a need on the whole other feature.** In a new project nearly every feature reads another's new code, so the features run one after another | the rule's own sentence allows more than its table has: a need is met "when the nodes that leaf writes are in the code where the asker works". A third row: **take it from their branch.** The waiting leaf's brief says *"`Post` is finished on `add-post` @ c1: merge `add-post` to have it. You then land after add post."* The other way is to cut the shared part (`Post`) into a unit of its own that lands first. Story 3 tries both | [`../model/03`](../model/03-needs-flags-experiments.md) §1 · TK13 · **yours to call** |
| **5** | **A planned node has no name of its own.** Whoever reads a ghost holds its address, so when the address changes they are lost | a read of a ghost also keeps **the leaf that creates it** (written by the core, as `id` is for a real node). When that leaf's address changes, in the plan or in what was built, the readers' touches follow by themselves, and each holder is told in one line. It is one answer for 06 D2 (built under another name), D3 (the creator is dropped) and this case | [`../model/02`](../model/02-ghosts-and-new-code.md) §1 · [`../model/06`](../model/06-edge-cases.md) D2, D3 · TK1 (the field), TK5 |
| **6** | **One landing, four messages.** `behind-main`, `main-moved`, the merge leaf and then `changed-under` all ask for one merge | one thing for each landing and each open unit: **the merge leaf.** Its brief says what the merge gives (*2.1 and 2.3 are ready after it*) and where the two meet (*`create_app`: keep both*). The other three are lines in it, not messages of their own; finishing it answers the drift on the nodes it names | [`../model/03`](../model/03-needs-flags-experiments.md) §4 · [`../model/05`](../model/05-situations-and-settings.md) §2 · TK17a |

Findings 2 and 6 are the same two as in the check for doubles (the parent rule not used everywhere; one meeting under several
names). Findings 1, 3, 4 and 5 are new, and all four come from the same place: **two features of a new project, both still
being shaped.**

## 5. What held

| | |
|---|---|
| **a draft is shaped in place** | events 2, 4, 5b and 8: the same task gets its subtasks, and one level may stay a draft |
| **new folders and files** | event 4: one leaf alone creates its file; two that share one get a creation leaf |
| **both, at the merge** | events 5b, 9, 10: nobody waited for `create_app`, and the merge had an owner and a check |
| **a change at the top** | event 8: quiet marks, and one approval for the one leaf that really changed |
| **the project task** | the rules of the whole reached both agents with nothing typed twice |

## 6. What you decided

Yours, 2026-12-02: *for blocking, only the needed tasks are tracked: comment does not add post as a blocker; a subtask of comment
adds "create a post", something it will use. Meet them half way: branch from the post branch, or something. A computed picture
shows what comment waits for. If the node others depend on changes, it is registered, and all that depend on it are updated, or
they are updated when their task starts.*

| # | Finding | Now |
|---|---|---|
| 1 | a read of what a draft will create | **in.** The read says who will give it (`from`); the need moves down when the draft is split ([`../model/03`](../model/03-needs-flags-experiments.md) §1). Case D8 |
| 2 | what a parent waits for | **in.** A parent's needs are the needs under it that point outside it, added up ([`../model/03`](../model/03-needs-flags-experiments.md) §1) |
| 3 | the rough need and the sharp ones | **gone.** There is no rough need: a need is only on what is used. The start of this story would have no "add comment needs add post" |
| 4 | a need across two branches | **in.** Taken from their branch, or the unit starts from it; the taker lands after the giver ([`../model/03`](../model/03-needs-flags-experiments.md) §1). Case B11 |
| 5 | a planned node has no name of its own | **in.** Who reads a ghost follows it; updated at once when in hand, when it starts otherwise ([`../model/02`](../model/02-ghosts-and-new-code.md) §1). Cases D2, D3, D9 |
| 6 | one landing, four messages | **in.** One landing, one message: the merge leaf, with the other three as lines of its brief (D44, [`../model/03`](../model/03-needs-flags-experiments.md) §4) |

Run again with these, events 5a, 5b, 6, 7 and 9 hold: event 7 costs C one line and you nothing, and event 9 is one message. That is on paper; the runners will say.

Next: story 2, *the names move* ([`02`](02-the-project.md) §3). It starts before event 9.
