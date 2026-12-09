# 29 · agents 06. Context for one task, and the seams

```
context and seams
├── 1. the aim                       a clean start for every task · little first, more on demand · parts that can be swapped
├── 2. state, not history            what a task starts from, and what it leaves
├── 3. zoom                          four levels, each with a limit
├── 4. the path                      from one task to another, through the tree · the four cases of what it finds
├── 5. the finder                    a search in a context of its own · what the tree knows needs no model
├── 6. the ladder's step             one level, the lowest task above both, or the top
├── 7. the seams                     seven places where one part can be put in the place of another
├── 8. what to test, and how         flows as settings · stories and trials
└── 9. open
```

**A direction, not a build step.** Nothing here changes a decision of the README or a step of `build/`. Each part says what
the plan already has, what would be added, and the choices to test. A choice goes into a model file only after a story has
played it and you have said yes. The research behind each choice is in [`../research/02`](../research/02-methods.md) §5.

## 1. The aim

| Aim | Why |
|---|---|
| **every task starts from a clean context** and ends by leaving a few lines | an agent that carries the whole project reads worse and costs more. What is kept between tasks is state in the store, not the session |
| **little first, more on demand** | a title and one line for everything; the detail only of what the agent chooses to open |
| **one task learns of another through the tree** | *add comment* needs to know whether `Post` exists, is planned, or is nobody's. The tree has the answer; no search should be needed for it |
| **the parts can be swapped** | how context is given, which task is next, who settles a meeting, where it is all kept: each is one seam with one part behind it today. No plugin market: boundaries in the code, and settings |

## 2. State, not history

What an agent knows at the start of a task is put together from the store, each time. Nothing is carried in a session.

| A task starts from | It is | In the plan today |
|---|---|---|
| its own leaf: the write, its why, the plan, the check | the brief | [`02`](02-commands.md) §3 |
| the path above it: each parent's title and words, and the rules that add up | the brief's `under`, RULES | [`../model/09`](../model/09-context-rules-skills.md) §6 |
| what was learned beside it | LEARNED | [`../model/07`](../model/07-plans-and-tasks.md) §4.5 |
| the nodes it reads, each with a why and where the node is | CONTEXT | [`../model/09`](../model/09-context-rules-skills.md) §2 |

| A task leaves | It is | In the plan today |
|---|---|---|
| what changed, what was left out, what was unexpected | the finish note | [`02`](02-commands.md) §5 |
| the code, read as built | nobody types it | [`../model/04`](../model/04-drift-and-as-built.md) §4 |

| Would be added | Why |
|---|---|
| **`run` can start a new session for each step**, with the brief as its whole context (phase 4). A setting, measured before it is the default (§8) | it is what makes the first aim true. Against it: a context cut between two steps loses the decisions made on the way, and on work that is a sequence several agents did worse than one ([`../research/02`](../research/02-methods.md) §5). So a finish note must say what was decided, not only what changed |
| **what was tried and did not work is a line for the next reader**: a dropped leaf, a part of a plan that was planned again, a round that failed, each with its why, under LEARNED | a failed attempt is state too. Without it the next planner can make the same mistake |
| **what a search found is kept on the leaf** (§5) | a leaf handed over is not searched for again |

Not added: checking the words of a finish note against the work. It is counted first, at the first trial (TK11): how often is a
finish note wrong.

## 3. Zoom

Four levels. Each is one command and has a limit, so opening one more thing never fills the context.

| Level | Shows | Command | Limit |
|---|---|---|---|
| **0 the map** | every task as one line: number, title, state | `vnoc task outline [<id>] --depth n` | a line each; `--depth` |
| **1 the brief** | one task: all an agent needs to work it | `vnoc task show <id>` | one screen; rules 40 lines |
| **2 the detail** | its plan, its log, its rules in full | `show <id> --plan` · `--log` · `--rules` | asked for one at a time |
| **3 the code** | a node: its text, its notes | `vnoc show <node>` · `vnoc code <node>` | one node |

All four exist in the plan. What is added is the rule: **an agent is given level 1 for its own task and level 0 for the rest,
and opens anything else itself.** The brief's MORE line names the next command.

**What a leaf surely needs is not left to zoom.** Its context nodes, each with its why and its path (§4), are in the brief from
the start: agents are poor at noticing what they miss, and looking things up while working is slower than having them. Zoom is
for the rest.

## 4. The path

*add comment* has the leaf `2.3 + add_comment`, and it must call `get_post`. The agent has to learn what is true of `get_post`
without reading the whole plan. The answer is **the path**: from its own leaf up to the lowest task above both, and down to the
task that gives the node. Each step is one line.

```
 vnoc task path 2.3 --to blog/store/posts.py::get_post

 2.3  + add_comment           you are here                        "save a comment on a post that exists"
  ↑   add comment             unit · C                            "a reader can comment on a post"
  ↑   Miniblog                the top                             rules: by layer · tests beside the code
  ↓   add post                unit · P · doing · 3 of 6           "a writer can publish a post"
  ↓   1.3  + get_post         todo · planned                      "one post by id; None when there is none"

 get_post  is planned: no code anywhere yet. 1.3 is ready; nobody has it. You wait for it (a read is the need).
           the next commit point there is 1 (after 1.4).
```

| Rule | Why |
|---|---|
| **the core computes it; no model is asked** | which task creates a node, where the node is and what state it is in are facts of the store and the index |
| **it carries what is needed and nothing more**: one line for each task on the way, and the facts of the node at its end | the path is the context one task needs of another |
| the lowest task above both is where a question about that node is decided (§6) | the same place answers *what is true* and *who decides* |
| a path may end at a task (`--to <id>`) or at a node (`--to <address>`) | "what is planned for comments" and "what is true of `get_post`" |

**The four cases of what the path finds**, and what the agent is told in each:

| The node is | The path ends at | The agent is told |
|---|---|---|
| **built**, where it works | the node, and the leaf that created it, if any | *here*: read it (`vnoc show`) |
| **built on another branch** | the leaf, finished there | the commit and the two choices, *take* or *wait* ([`../model/03`](../model/03-needs-flags-experiments.md) §1) |
| **planned** | the leaf that will create it; or the draft that will (`from`) | its why, its state, what it waits for. For a draft: what is expected of it is written down when you read from it |
| **nobody's**: no code and no task | the lowest task that could own it | *nothing plans it.* The drafts whose scope it could be in, by name. Else: `ask`, and it goes up (§6) |

The first three are in the plan as the right side of a CONTEXT line. The fourth is a refusal today (*a read of a node nothing
creates*); the path makes it an answer with a next step.

## 5. The finder

A search fills a context with what was read and thrown away. So the search can run in a context of its own: a **finder** is
given a question, searches, returns a short answer, and its context is dropped.

| Rule | Why |
|---|---|
| **what the tree knows is never the finder's job**: where a node is, who plans it, what a task waits for are §4, computed | a model that searches for a fact the store has costs tokens and can be wrong |
| **the finder is for what must be read**: how `Store` is used, which tests cover a function, what a service's pages say | reading is the part that fills a context |
| **its answer has a fixed shape**: the nodes that matter, each with its address and a line of why; a few lines of prose; what it did not find | an answer of addresses can be checked and opened; a page of prose cannot |
| **few and right before many**: the answer has a limit, and a node it is not sure of is left out and named under *not found* | a context filled with what does not matter hurt a worker more than a missing piece |
| **the question has a fixed shape too**: what is asked, the form of the answer, where not to look. It starts from the path | a finder with a loose question searches what was searched already |
| **a finder answers; it writes no code** | the decisions of the work stay with the one who does the work |
| **the answer is kept on the leaf**, as a note with the question it answers | the next agent on that leaf, or a reviewer, reads it and does not search again |
| **V-NOC calls no model** (D21). Before phase 4 the finder is the agent's own sub-agent, told by the skill to start from `vnoc task path`. From phase 4 it can be a role of its own, `[tasks.run.find]`, started as a worker is | no provider integration |

Whether a finder helps, and when, is a question for a trial: the same leaf worked with and without one, the tokens and the
result counted.

## 6. The ladder's step

A question goes up until someone decides ([`../model/07`](../model/07-plans-and-tasks.md) §4.5, built after stop 2). Where
it **starts**, and how far each step goes, is a choice:

| Step | The question goes to | Right when |
|---|---|---|
| **one level** | the nearest lead above the asker. It looks at its own children, decides or passes up | the asker cannot tell how far the question reaches |
| **the lowest task above both** | straight to the lowest task that has every task the question touches under it | the question is about a node: the path (§4) already names that task. It is the rule for a rename ([`../model/02`](../model/02-ghosts-and-new-code.md) §1) |
| **the top** | the project's lead, or you | a small plan; or a question about the whole |

One setting would choose: `[tasks.ladder] start = "nearest" | "common" | "top"`, with `common` used whenever the question
names a node. No study was found that compares them: it is ours to measure (§8). What a lead is shown at its level is the path and level 0 of its own children: it zooms like any agent.

## 7. The seams

Seven places where one part can be put in the place of another. Each has **one** part in the first build. A seam is a boundary
kept in the code and a row in the settings, not a second implementation.

| Seam | Its question | The first build | Could be | Kept by |
|---|---|---|---|---|
| **the store** | where are tasks and logs kept | plain files in the shared folder (D3, D5) | SQLite; a remote store | only `tasks/store.rs` and `place.rs` touch the disk. Everything else takes a `Plan` and gives a `Change`: all of it is written, or none. The model's story runner has no disk, which proves the boundary |
| **the brief** | in what form is context given | text; `--json`; `--prompt` | XML; a form of your own | `brief.rs` builds the brief as data; a printer is one function over it |
| **the parts of a brief** | what is always given | the parts of [`02`](02-commands.md) §3, in that order | a list in the settings: which parts, in which order; skills and documents every task gets | one table of parts |
| **zoom** | how does an agent look around | `outline` · `show` · `path` | the whole tree at once, for a model with room | commands that read; they share the data of the brief |
| **next** | which ready task first | the one most others wait for, then the plan's order | by a rank you give; the oldest; by size | one function, named in `[tasks] next` |
| **who decides** | how is a meeting settled | one answer for each row ([`../model/05`](../model/05-situations-and-settings.md)) | **a list of steps, tried in order**: the two agents, for two turns · then the lead · then you | the same shape a review has (`[[reviewer]]`): stages in order, the cheap one first |
| **the finder** | who searches | the agent's own sub-agent | a role with its own agent and model | §5 |

`who decides` as a list of steps is one idea used a second time. It is built with the ladder, after stop 2. A step of agents
talking has two turns at most: in what was read, more rounds of discussion lowered the result.

## 8. What to test, and how

Each choice above is a setting, so a flow is a few lines of settings, and two flows can be run on the same story.

| Question | Flows to compare | Counted |
|---|---|---|
| does a path replace a search | the brief with `path` · without | tokens before the first write; wrong names in the code |
| does a finder help | the agent's own search · a finder with a kept answer | tokens of the worker; leaves finished right |
| where should a question start | `nearest` · `common` · `top` | messages for each question; how many agents were asked for nothing |
| do two turns between agents help | agents first, then the lead · the lead at once | questions settled with nobody above them; turns spent |
| a new session for each step | one session for a unit · one for each step | tokens; what was lost between steps |

The stories of [`../stories/01`](../stories/01-stories.md) run them: the same events, the talk counted, under each flow. What
an agent does with the context is the loose part, and is seen only in a trial with real agents (TK11, TK20).

## 9. Open

| # | Question |
|---|---|
| 1 | `path` is new: a command, and a part of the brief for each context node. Into the first build (it is computed from what TK3 has), or after the first trial? |
| 2 | Where do rules, skills and documents go when a task is done: one *Keep* for all of them at the closing review, and the keys for what every task is always given? |
| 3 | The note that keeps a finder's answer: a kind of `note`, or a record of its own? |
| 4 | How much of this is the first build. My pick: `path` and the rule of §3; everything else after stop 2 or in phase 4 |

Back: [`../README.md`](../README.md)
