# 29 · stories 04. Story 2: the names move

```
story 2
├── 1. the start
├── 2. the events                    seven, each with what the core must say after it
├── 3. the talk                      counted, against the budget
├── 4. the findings                  nine: what the model files do not say, or say twice
└── 5. what it tests
```

What was planned is not what gets built: a class gets another name, a function another file, a leaf is too big, an order is wrong,
a leaf cannot be done, a unit is dropped, and a part of a plan is planned again. Written **on paper**: nothing was run. The column
*after it* is what the model files say must be true. Where they say nothing, or two things, the event names a finding (§4). F1
is decided and in the model files; each of the others waits for a yes.

It is the first build: a change above a task is the quiet mark, and `ask` goes to you
([`../model/07`](../model/07-plans-and-tasks.md) §4.5).

## 1. The start

Story 1 ([`03`](03-story-1-post-and-comment.md)) after its event 9, before *add post* lands. Three agents: P, C and U. Settings:
`balanced`.

```
 ▣ Miniblog                                        rules.md: "by layer · tests beside the code · nothing to install but pytest"
 ├ ✓ S  the folders and files                      landed
 ├ ◇ add post            unit · P · add-post
 │   ├ ✓ 1.0  new folders and files   step         finished
 │   ├ ◎ 1.1  + models/post.py::Post               finished · committed c1
 │   ├ ○ 1.2  + store/posts.py::save_post          ready
 │   ├ ◎ 1.3  + store/posts.py::find_post          finished · not committed
 │   └ ○ 1.4  + api/posts.py::create_post          ready · ripple with: ⊕ create_app
 ├ ◇ add comment         unit · C · add-comment (has c1)
 │   ├ ○ 2.1  + models/comment.py::Comment         waits for + User (3.1)
 │   ├ ○ 2.2  + store/comments.py::save_comment    waits for 2.1
 │   ├ ○ 2.3  + api/comments.py::add_comment       waits for find_post (1.3) · ripple with: ⊕ create_app
 │   └ ◐ 2.4  + text.py::clean_text                doing · C
 └ ◇ users               unit · nobody
     ├ ○ 3.1  + models/user.py::User               ready
     └ ◌ 3.2  the rest of users                    a draft
```

## 2. The events

| # | Event | After it | Cases · findings |
|---|---|---|---|
| **1** | U takes *users*: `next` gives 3.1. U builds the class as `Author`, in the planned file, and finishes | as built: `User` is *planned, not created*; `Author` is *created, not planned*, of the same kind. The answer of `finish` asks *the same?* U says yes (`edit 3.1 --node …::Author`): a proposal (`renamed`, a `plan-change`: confirm), in *Your turn* with U's pick chosen. `Author` is read by 2.1 in another unit, so the lowest task above both is Miniblog; it names no lead, so it is yours. You confirm: 3.1's address changes, and 2.1's read of it follows in the same write. 2.1 is not in hand: nothing is sent; its brief, when taken, says *since planned: `User` is now `Author`*. Had you said no: 3.1 is sent back, and U gives the class the planned name. Had U said *not the same*: 3.1 is `not-touched`, `Author` is a found touch, and 2.1 still waits for `User` | D2 · F1 **F2** |
| **2** | P takes 1.4 and finds it is three pieces of work: checking the post, saving it, the route. `hand-back --why too-big` | 1.4 is a draft again, with the handoff as its words; it is never ready. `next` gives P the job of splitting it. P splits: `1.4.1 + api/posts.py::check_post` · `1.4.2 + api/posts.py::create_post` (context `save_post`, 1.2). Two leaves share a new file, so the core adds a creation leaf for `api/posts.py`. The split is *proposed* (`expand`: you); you approve. 1.4.2 waits for 1.4.1's file and for 1.2 | 08 #5 · E9 · **F3** **F4** |
| **3** | P takes 1.2 (`next` gives first what others wait for) and builds `save_post` in a new file, `store/memory.py`, not in `store/posts.py` | as built: the planned address is not created, the same name is created in another file. *the same?* P's yes is a proposal; only 1.4.2, inside *add post*, reads the node, so it is decided at *add post*, which names no lead: you confirm. 1.2's address changes; 1.4.2's context follows (not started: nothing sent). `store/memory.py` is a new file that one leaf creates with its own write. The creation leaf of `store/posts.py` stays right: `find_post` is in it | D2 |
| **4** | U goes on: `next` gives the draft 3.2 as a job. U splits it: `3.2.1 + api/users.py::signup` · `3.2.2 + store/users.py::save_user`. You approve. U takes 3.2.1 and finds that `signup` must call `save_user` | U says so: `touch reads store/users.py::save_user --why "signup stores the new user"` (`left-the-plan`: shown). The need on 3.2.2 is computed; `finish` of 3.2.1 is refused until it is met. U hands 3.2.1 back and `next` gives 3.2.2 | 08 #6 · **F5** **F6** |
| **5** | U finishes 3.2.2 and takes 3.2.1 again. Its plan says *hash the password with bcrypt*; the rules of Miniblog say *nothing to install*. U has written half of `signup`. It asks: `ask "signup needs a password hash, and bcrypt is not installed" --option "hashlib, from the standard library" --option "drop signup" --pick 1 --why "…"` | the question is in *Your turn*; 3.2.1 *needs you*; U has nothing ready. You answer 2, and drop the leaf: `drop 3.2.1 "no passwords in the first version"`. The drop says who waited (nobody) and what stays: *1 node changed on `users` is still there: `api/users.py::signup`* | 08 #7 · E4 · **F7** |
| **6** | you decide users are out: *a comment has its author's name, as text*. You change the words of Miniblog, and `drop` the unit *users* | everything under *users* is dropped. The drop says who waits: *2.1 (add comment) reads what 3.1 creates (`Author`)*, and what stays on the branch `users`: `Author`, `save_user`, half of `signup`. Nothing is reverted; the branch and the worktree are yours. The ghosts of *users* are gone from the tree and from search. 2.1's read is `gone` (`remove-use`, happened: confirm), and nobody holds 2.1, so it is in *Your turn* at once. There is no *still right* for `gone`: you take the read off 2.1 (`edit`) and answer `replanned`. 2.1 is ready. *add post* and *add comment* get the quiet mark `parent-changed`: P and C see one line each at their next command | D3 · E4 · **F8** |
| **7** | C finishes 2.4 and reads the code before 2.2. A store of its own for comments is the wrong way: `Store` already keeps any model. C plans the part nobody started again: `plan --under 2 --replace`, with `save_comment` gone and `add_comment` saving through `Store` | the answer is the difference node by node: `− + save_comment (was 2.2, not started)` · `= + add_comment · the why changed · context added: Store` · `2.4 done: kept` · `2.1: kept`. It is a change to an approved plan (`plan-change`: confirm); you confirm. The ripple of `add_comment` is the same touch, so its side of the parked flag on `create_app` is as it was (the other side is F3) | E5 · **F9** |

## 3. The talk

Against the budget of [`01`](01-stories.md) §7.

| Event | To an agent | To you | Budget |
|---|---|---|---|
| 1, 3: built under another name, in another file | 1: the question, in the answer of its own `finish` | 1: confirm the name | 1 · 1 |
| 2: too big | 0: its own acts | 1: approve the split | 0 · 1 |
| 4: a split, then the order | 0: the refusal is the answer of its own command | 1: approve the split | 0 · 1 |
| 5: it cannot be done | 0 | **2**: the question, then the drop | 0 · 1 |
| 6: a unit is dropped | 2 quiet lines, to P and C | 1: the `gone` read of 2.1 | 0 · 1 |
| 7: a part planned again | 0 | 1: confirm | 0 · 1 |

Event 5 is over the budget: one decision of yours takes two acts (F7).

## 4. The findings

Each is a place where the model files say nothing, or say two things. The last column is a suggestion, not a decision.

| # | Event | Finding | Where | Suggestion |
|---|---|---|---|---|
| **F1** | 1, 3 | **The question *the same?* needs a name, a family, and a command an agent may run.** Decided, and in the model files: the name `renamed`, in the family `plan-change`. The agent proposes with `edit --node`; it is decided at the lowest task above every task that touches the node | `model/02` §1 · `model/05` §2 · `agents/02` §1 | — |
| **F2** | 1 | **A finished leaf that did not create its node leaves its readers waiting, and nothing says so on their side.** After a *no*, 3.1 is `not-touched`; 2.1 waits for a node no open leaf will write | `model/03` §1 | the reader's row says *waits for `User`, which 3.1 finished without*; the family `stuck` |
| **F3** | 2 | **A leaf that becomes a draft still has its write and its ripple.** A draft has no write (S2), and a ripple hangs on a leaf (S3). Nothing says where 1.4's `+ create_post` and its `⊕ create_app` go, or what happens to the parked flag on `create_app` meanwhile | `model/07` §4.1 · `model/08` §7 #5 · `model/00` §8 | the write becomes the draft's scope (`about`). The job of splitting shows the old write and ripple as EXPECTED, and the split must place each, as it must for a node others read |
| **F4** | 2 | **A creation leaf that is needed after the unit's step of new files is finished has two possible homes.** [`../model/02`](../model/02-ghosts-and-new-code.md) §2 says the step is *of a unit (or of the branch that needs them)* and does not say which when the unit's step is closed | `model/02` §2 | the branch that needs it: a step at place 0 under 1.4. A closed step is not opened again |
| **F5** | 4 | **`hand-back` has no reason for *it waits for something*.** Its five reasons are `out-of-context` · `out-of-time` · `stopped` · `taken-over` · `too-big`. Story 1 event 8 hands 2.1 back for the same cause | `agents/02` §5 | a sixth reason, `waiting`; its `--next` may be empty, because the brief says what it waits for |
| **F6** | 4 | **Two rules answer a wrong order.** [`../model/08`](../model/08-done-and-wrong.md) §7 #6 teaches `need`. [`../model/03`](../model/03-needs-flags-experiments.md) §1 says a need comes from a read and nobody types it. When the cause is code that is used, the read is right: it also gives the context | `model/08` §7 #6 | #6 says: a read, when the leaf uses the other's node; `need` only for what the code cannot say |
| **F7** | 5 | **An option that means *drop it* does not drop anything.** You answer, and then you drop: two acts for one decision | `model/08` §7 #7 | an option of a question may carry an act (`drop`), done when you pick it |
| **F8** | 6 | **What the holder of a dropped task is told is not written.** The messages of [`../agents/01`](../agents/01-reaching-the-agent.md) §1 have *sent back* and *stop*, not *dropped*. U held nothing here; with a leaf in hand it would go on working | `agents/01` §1 | a must-read, as `stop` is; its next write is refused |
| **F9** | 7 | **Planning a part again is described three ways.** [`../model/07`](../model/07-plans-and-tasks.md) §4.1 and TK5 have `plan --under <id> --replace`. [`../agents/02`](../agents/02-commands.md) §4 has only `--replace <unit>`, refused once anything is approved. [`../model/06`](../model/06-edge-cases.md) E5 calls it open and names a command `replan` that exists nowhere else | `agents/02` §4 · `model/06` E5 | `agents/02` §4 gets the row for `--under … --replace`; E5 is *in*, by it |

## 5. What it tests

| Rule | Event |
|---|---|
| who reads a planned node follows it, noticed at `finish`: another name, another file | 1, 3 |
| a leaf too big becomes a draft and is split in place | 2 |
| a new file: the core adds the creation leaf a split left out | 2 |
| a leaf in hand whose need is not met cannot be finished | 4 |
| a need comes from a read | 4 |
| a question with *drop it*; what `drop` says of the code that stays | 5, 6 |
| a dropped giver: who waits is said, and their touches are `gone` | 6 |
| a change at the top is a quiet mark in the first build | 6 |
| a part of an approved plan is planned again; what is done is kept; the difference node by node | 7 |

Next: story 3, *three features land* ([`05`](05-story-3-three-features-land.md)). It starts where story 1 ends.
