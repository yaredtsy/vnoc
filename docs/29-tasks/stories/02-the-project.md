# 29 · stories 02. The project: Miniblog

```
the project
├── 1. what it must be
├── 2. Miniblog                      what it is made of · the traps built into it
├── 3. twelve stories                each goes on where an earlier one ended · the cases each one has
├── 4. the limit                     size · a real project
└── 5. what is kept in the repository
```

## 1. What it must be

A good project is needed: one that tests the system to its limit, and gives stories enough for all the cases.

| It must | Why |
|---|---|
| **start from an empty repository** | a new project is where most of the hard cases are: every node is a guess ([`../model/02`](../model/02-ghosts-and-new-code.md) §8) |
| have parts that use **parts of each other** | "add comment" needs some of "add post", not all of it |
| have **one place every part writes into** | two branches that both register a route: *both, at the merge* |
| have something **used in many places** | a wide change, and its ripple |
| be **Python, with a small part in TypeScript** | functions and classes are nodes only where a driver is ([`../model/01`](../model/01-task-and-touch.md) §3). Python for the body: its tests need nothing installed. TypeScript for what only it has (below) |
| be **small**, with tests that run in a second and nothing to install | a real agent builds a part of it in one sitting; a story's check is real |
| **go on living** after it is built | changing what exists and adding a feature are the other two cases ([`../model/07`](../model/07-plans-and-tasks.md) §5) |

Miniblog is also **the fixture** of the phase 1 and 2 tests ([`../build/01`](../build/01-order.md) §4), **built**: the same project with its
code, for the cases that need code that exists. The stories still start it from an empty repository.

**No one project has every case in it.** What makes the cover complete is the lists: each case names its story and the event
it hangs on ([`01`](01-stories.md) §2), and a case with no story says so.

## 2. Miniblog

A small blog: users write posts, others comment, posts have tags, a feed shows them. No framework and no database: a route is a
function, the store is a dictionary, `pytest` is the only thing installed.

```
miniblog/
├── blog/
│   ├── models/         base.py::Model · user.py::User · post.py::Post · comment.py::Comment · tag.py::Tag
│   ├── store/          base.py::Store (what a store must do) · memory.py · one file per part: posts.py, comments.py…
│   ├── api/            app.py::create_app (registers every router) · one file per part
│   ├── feed.py         build_feed · rank_posts
│   └── text.py         clean_text
├── migrations/         0001_users.py · 0002_posts.py · …
├── web/                a small client, TypeScript: types.ts (interface Post) · api.ts · PostList.tsx · index.ts (re-exports all)
│   └── package.json · package-lock.json
├── tests/              one file per part · snapshots/feed.json
└── requirements.lock
```

**The traps built into it.** Each is there on purpose.

| Trap | What it sets off |
|---|---|
| `create_app` registers every part's router | two `adds` on one node · the merge leaf · *nothing lost* ([`../model/03`](../model/03-needs-flags-experiments.md) §4) |
| `Post` is read by comments, tags and the feed | needs across features · what a parent waits for · a need across two branches |
| `Model` in `models/base.py` | a context node · rules on `blog/models/` ([`../model/09`](../model/09-context-rules-skills.md)) |
| `Post.body` is used in about twelve functions | a wide ripple, when it is renamed |
| `migrations/` is numbered | two branches that both add `0005_…` (06 B5) |
| `requirements.lock`, `tests/snapshots/feed.json` | files every branch changes (06 B6) · a check that changes a file (06 C11) |
| `rank_posts` has two ways to be written | an experiment, kept or dropped |
| the layout is by layer (`models/`, `store/`, `api/`), and a planner may want it by part (`posts/`, `comments/`) | a ghost built in another place than planned (06 D2) |
| `Store` is a protocol with one store behind it | a second store: a new driver for a protocol (09 case 2) |
| `web/index.ts` re-exports every part of the client | a second place every part writes into, in another language: `adds`, with the tie `list` |
| `interface Post` in `web/types.ts`, read by every component | a node of the kind `class` that is not a class; a context node |
| `api.ts` has an overloaded `fetchPosts` (one node), a getter and a setter `PostQuery.word`, and a quoted name, `routes."/posts"` | a name defined twice (`PostQuery.word#2`); an address no Python name could have ([`../model/02`](../model/02-ghosts-and-new-code.md) §6) |
| `PostList.tsx` | a text that must be outlined as its file, for as built |
| `package-lock.json`, and `node_modules/` once installed | files every branch changes; a folder the scan skips (06 B6) |

## 3. Twelve stories

Each starts where an earlier one ended, so the project is grown by its stories. The cases are those of
[`../model/06`](../model/06-edge-cases.md) (a letter and a number), [`../model/08`](../model/08-done-and-wrong.md) §7 (`08 #`) and
[`../model/09`](../model/09-context-rules-skills.md) §7 (`09 #`).

| # | Story | Starts from | What happens | Cases |
|---|---|---|---|---|
| **1** | **post and comment** ([`03`](03-story-1-post-and-comment.md)) | an empty repository | a project task with drafts · the folders and files · two features split and worked by two agents · the plan changed three times · the first lands | B11 · D1 D4 D5 D8 D9 · 09 #5 |
| **2** | **the names move** ([`04`](04-story-2-the-names-move.md)) | 1, before the landing | a class built under another name · a file built in another place · the leaf that creates a ghost is dropped · the order was wrong · it cannot be done · a branch of the plan was wrong | D2 D3 E4 E5 · 08 #5 #6 #7 |
| **3** | **three features land** ([`05`](05-story-3-three-features-land.md)) | 1 | comments, tags and likes on three branches, each with its part of the client in `web/`: all register a route and add a line to `web/index.ts`, two add a migration with one number, all change the lock file · two rewrite one function · they land one after another | B1 B2 B3 B5 B6 B8 |
| **4** | **a wide change** | 3 | `Post.body` becomes `Post.content`: a ripple of twelve, `with` and then in steps · a caller lands on main meanwhile · another branch uses what is renamed · the ripple is half done and its agent is gone · a function is removed while something still uses it | A1 – A8 · B7 B10 · C12 |
| **5** | **going back** | 3 | an earlier leaf was wrong · a later leaf breaks an earlier one · nothing to do · left out · a test changed to pass · a leaf undone · a flaky check · you send back what you passed, after others built on it | 08 #1 – #4 #10 – #14 · E3 E7 |
| **6** | **other hands** | 3 | you edit by hand · a pull · a formatter over everything · an agent with no task · an agent outside its plan · two agents in one worktree · the worktree switched or moved · an agent edits the store · an agent approves its own plan · an agent stops in silence | C1 – C11 · D6 · E8 E10 · F3 |
| **7** | **an experiment** | 3 | `rank_posts` tried another way on its own branch · a real feature reads its ghost · it is merged while still an experiment · kept · and the same story with it dropped | D7 · [`../model/03`](../model/03-needs-flags-experiments.md) §5 |
| **8** | **people, and time** | 3 | a plan approved a week late · a leaf's plan changed under its agent · a question never answered · a leaf too big for one sitting · the same plan sent twice · a bug in another branch's leaf · a bug in what has landed · a rule changed above three agents at work · an agent asks for a change above its unit | E1 E2 E6 E9 E11 E12 E13 · 08 #8 #9 |
| **9** | **git** | 3 | a squash merge · a rebase · a landed feature reverted · a branch deleted while open · no git at all · a submodule · a write killed half way · the folder deleted | F1 F2 F4 – F7 · B4 B9 |
| **10** | **rules** | 3, "a year later" | a new model, with the old tasks long gone · a second store · one function changed · a feature across five folders · a folder renamed · an agent with no task · a rule changed while work is in hand · a rule kept from a task onto a node · a folder with rule notes removed | 09 #1 – #4 #6 – #9 · C13 |
| **11** | **the size** | 3 | §4 | the talk, at size |
| **12** | **a real project** | V-NOC itself | §4 | what no list has |

All 61 cases of `06`, all 14 of `08` and all 9 of `09` are in one story. When a story is written, each of its cases gets the
story's number in its own list, so the lists stay the place to look.

| Rule | Why |
|---|---|
| a story is written when the step that can run it is near, not before | twelve stories written at once would be changed by the first three |
| **stories 1 to 3 are run on paper first**, before TK1 | they touch the shape of a task and of a need: what cannot change later |
| a story that passes on paper is still run by the model, then by the commands | paper finds what is missing; a runner finds what is wrong |

## 4. The limit

Two stories are not about cases.

| | Is | Asks |
|---|---|---|
| **11 the size** | Miniblog made big by a generator: 3 features at once on 3 branches, 150 tasks and more, 40 drafts, a change to the project task with all of it open | how much talk does one change at the top make? · is `next` still right and fast? · can you read *Your turn*? |
| **12 a real project** | V-NOC itself: phase 3 of this folder planned and worked as tasks, by real agents, for some days | everything a made-up project cannot: two languages in one plan (a leaf is a function in `extension/` and `webview/`, a file in `crates/`) · a plan that really changes · your own patience |

Story 12 is the stop of phase 3 ([`../build/01`](../build/01-order.md) §1: "you run a day of real work on it"), given a name.

## 5. What is kept in the repository

| Kept | Where |
|---|---|
| a story run on paper | this folder |
| a story for the runners: the events, the plan files it sends, the text it must print | `crates/vnoc/tests/stories/` |
| **Miniblog built, as the fixture** | `crates/vnoc/tests/fixtures/miniblog/` (TK3a). A story that starts from an empty repository does not use it: the scripted agent writes small functions into a temp folder for each run, and a real agent writes the real thing, in a trial's own repository |
| what Miniblog is: §2 of this file | given to a real agent as the request |

Next: [`03-story-1-post-and-comment.md`](03-story-1-post-and-comment.md)
