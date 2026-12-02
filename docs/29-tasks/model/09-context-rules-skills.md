# 29 · model 09. What a task is told: context, rules, skills

```
context, rules, skills
├── 1. where this came from             a base task was proposed, and taken out
├── 2. blockers and context nodes       the two things there are · a read has a why · the node's notes come with it
├── 3. rules and skills live on the code   a note on a node, with a tag · they add up down the folders
├── 4. rules for one piece of work      on the task · they add up down the plan
├── 5. picked when planning             what the plan touches brings its rules · the planner may add
├── 6. what the brief shows
├── 7. nine cases, checked
├── 8. where it can go wrong
└── 9. what it adds, and what to decide
```

## 1. Where this came from

Earlier on 2026-12-01 you proposed a base task that others inherit from, and rules and skills that add up from parent to child. I
wrote both up. Then you saw two problems, and you are right on both:

| Your point | Why it holds |
|---|---|
| **a base task collides with a blocker and with a context node.** "These tasks are like that one" says again what `needs` and `reads` already say, in a third way | three ways to say one thing: two of them will disagree |
| **the base often has no task.** You add a new model to a project that has had its base class for a year. There is no task for that class to inherit from | a base task could only be inherited while it existed. The class exists; the task is long gone |
| **the same hole in rules on a parent.** A rule put on last spring's feature is not found by this autumn's feature: its parent is a different task | what must outlive a piece of work cannot hang on the piece of work |

So: **no base task, no `like`.** What a task needs from elsewhere is said in the two ways the model already has, and what must
last is kept on **the code**, which lasts.

## 2. Blockers and context nodes

| | Is | In the model | Says |
|---|---|---|---|
| **a blocker** | a task that must be done first | `needs` ([`03`](03-needs-flags-experiments.md) §1). Mostly computed: a task that reads or writes inside something another task creates waits for that task | *when* |
| **a context node** | a piece of code the agent must read to do the task | a `reads` touch ([`01`](01-task-and-touch.md) §3) | *what to know* |

That is all. A new model in a project that has its base class:

```
 1.2  + app/models/cart.py::Cart                   "the lines of a cart, and their total"
        · app/models/base.py::Model                context: "every model extends it; see how id and created are declared"
        · app/models/order.py::Order               context: "a model of the same shape, to follow"
```

The base class is a context node. If it did not exist yet, the task that creates it would be the blocker, by the ghost rule, with
nothing typed. Nothing is inherited from a task.

**A read has a why.** Until now a read's why was allowed and seldom written. From now it is **required**, one line: *why this
task needs to look at this node.*

| Rule | Why |
|---|---|
| a `reads` touch has a `why` | your words: "a tag with a description of why the node's context is needed". It tells the agent what to look for in the node, not only that it must open it. And it is what a *read while changed* flag shows, so you can settle it without opening anything |
| it is one line, and is not held to the three-word check of a write's why | "an example to follow" is a good reason |
| **the node's notes come with it.** A context node's V-NOC notes (the docs attached to it: why it is this way, its constraints, its traps) are put in the brief under the node: their titles and first lines, and the command that prints each | your words: "since it has a doc attached, the needed info can be taken from that when the agent reads the context". It is what V-NOC is for, used by the plan |
| the same for the node a task **writes**: its notes first, before the plan | changing a function without reading why it is the way it is: the oldest mistake |

## 3. Rules and skills live on the code

Where does a rule like *"every model has an id; no model imports `api/`"* belong, so that a task written next year finds it?
**On `app/models/`.** Tasks come and go; the folder is there as long as the rule is true.

**A rule is a note on a node, with the tag `rule`.** Nothing new is stored: it is a V-NOC doc (`.vnoc/nodes/…/*.md`, with
`tags: [rule]` in its header), on a folder, a file, a class or a function. It is committed, reviewed in a pull request, found by
`vnoc find tag:rule`, and it follows the node through a rename, as every note does.

```markdown
---
node: 5RT2…                    (app/models/)
tags: [rule]
skills: [pydantic-models]
---
# Models

Every model has an `id` and `created`. One model, one file. No model imports `api/`.
A new model needs a factory in `tests/factories.py`.
```

| Rule | Why |
|---|---|
| **a task gets the rules of every node it writes, and of every folder and file above that node, the top first** | "they add up from parent to child": the same idea, down the **folders** and not down the plan. `app/` → `app/models/` → `cart.py` |
| **a rule may name skills**: `skills: [pydantic-models]` in its header. Whoever writes under that node is told to use them | your point: the skill must be linked to something that is still there. Attached to the node, it is found by every later task, with no parent to look for |
| for a node a task only **reads**, it gets that node's notes (§2), not the rules of its folders | rules are for writing there. A reader needs what the thing is, not how to build one |
| a leaf's **ripple** nodes: their rules are listed by title only, each with its command | a ripple of twelve callers in six folders must not put six rule sets in front of one change |
| which tag means "rule" is a setting: `[tasks] rule-tag = "rule"` | V-NOC gives no tag a meaning by itself (21: `tags.toml`); the project may already call them `convention` |
| rules for the whole project are rule notes on the project's root | `.vnoc/root/` (21.10), which is planned and is now needed |
| **they work without tasks too.** `vnoc show <node>` prints a node's notes already, rules among them; an agent that never heard of tasks and follows the first skill ("read the notes before you change code") still meets them | a rule that only a task can deliver is lost the day someone works without one ([`../agents/05`](../agents/05-going-around.md)) |

| What is in the repository travels with the code | |
|---|---|
| a rule note changed on the main branch reaches an agent's worktree when main is brought in, like the code it is about | honest, and right: a rule about `Model` as it is on main is not yet true of a branch that does not have that `Model` |
| in a worktree, the brief is made from the notes **there** | one checkout, one truth |

## 4. Rules for one piece of work

Some rules are about **this job**, not about the code: *"in this refactor, no public name changes" · "stage files by path" ·
"do not touch the payment provider's sandbox"*. They end when the job ends, so they do belong on the task.

| Rule | Why |
|---|---|
| any task may have a `rules.md` in its folder; a project task and a root usually do | [`07`](07-plans-and-tasks.md) §4.3, §4.6 |
| **they add up down the plan**: a task's brief has the project task's, then each parent's, then its own | the same adding-up, on the other tree. An agent given one leaf gets all of it |
| a child adds; it cannot switch off what is above it. Two that disagree are both printed, the nearer last | a rule a child can silence is not a rule |
| they live in the store, so every worktree has the same ones at once, and they are gone with the plan | right for rules about a job |
| **a rule that turns out to be about the code is moved to the code**: at the closing review of a root, each of its task rules is offered with **Keep on a node…** | "every model has an id" was written on the task that made the first model, because `app/models/` did not exist yet. Now it does |

So there are two places, and the question that picks between them is one: **is it still true when this work is finished?** Yes:
on the node. No: on the task.

## 5. Picked when planning

Your third way: skills and rules chosen, or added, when the plan is made.

| | |
|---|---|
| **what comes by itself** | when a plan is written, `plan`'s answer lists, for every leaf, the rules and skills its nodes bring (§3). The planner reads them before it plans the details, and you see them on the proposal |
| **what the planner adds** | `skills = ["db-migrations"]` on a task: a skill named for this task and everything under it. An agent may put it in its plan file; you may add or remove it before you approve |
| **what is suggested** | for a leaf that creates a node in a folder with no rule note, when a sibling folder has one: *"`app/models/` has rules; `app/schemas/` has none"*. Said once, in the answer |
| a skill is **named**, never copied | the agent's own program loads it. V-NOC checks that it is installed for the agent this task is meant for, and says so when it is not. For an agent with no skills: `vnoc task show <id> --skill <name>` prints its text |

## 6. What the brief shows

```
 1.2  + Cart                                id k8c2 · ready
 under  Minicart › the cart
 RULES       app/                      tests beside the code · one folder per part          a note on app/
             app/models/               every model has an id and created · one model, one file · no model imports api/
                                       a new model needs a factory in tests/factories.py    a note on app/models/
             this work: Minicart       stage files by path                                  the project task
             this work: the cart       the cart never talks to payments directly            the task above
 SKILLS      pydantic-models           from the rules of app/models/
 PLAN        The lines of a cart, and their total.
 WRITE       + app/models/cart.py::Cart
 CONTEXT     · app/models/base.py::Model      every model extends it; see how id and created are declared
                 notes: "Why id is a string" · "created is set by the store, not the model"     vnoc show app/models/base.py::Model
             · app/models/order.py::Order     a model of the same shape, to follow
 CHECK       pytest tests/models
```

| Rule | Why |
|---|---|
| every line says where it is from: which node's note, or which task | "why am I told this" has an answer, and you know where to change it |
| the code's rules first (the top folder first), then the work's (the project first) | the general before the particular, twice |
| a limit: 40 lines of rules in all; past it each source is one line with its length and its command | every line of a brief is paid for in every session. Rules that fill the brief hide the task |
| READ is called CONTEXT, and each node has its why, then its notes | §2 |
| `vnoc task show <id> --rules` prints all of it in full; `vnoc show <node> --rules` prints the rules that reach a node, for a person or an agent with no task | |

## 7. Nine cases, checked

You asked for this to be held against several cases before it is trusted.

| # | Case | What the task gets, and from where | Holds? |
|---|---|---|---|
| **1** | **a new model**, a year after the base class was written | the rules of `app/models/` and `app/` (notes on the folders). The base class as a context node, with its notes. No old task is looked for | **yes.** This is the case that broke the base task |
| **2** | **a new driver for a protocol** | the rules on `drivers/`: what a driver must do, the conformance test, the skill for it. The protocol's definition as a context node | **yes** |
| **3** | **a change to one function** | the rules of its file and folders; the function's own notes ("why we parse twice") before the plan | **yes** |
| **4** | **a feature across five folders** | each leaf gets the rules of its own folders, and only those. The feature's own rules (on its root) reach all of them | **yes**, and better than rules on a parent: the leaf in `api/` is not told the rules of `models/` |
| **5** | **a new project**: no folders yet, so no node to put a rule on | the rules are on the project task (§4) at first. As folders are created, *Keep on a node* moves each to where it belongs | **yes, in two steps.** Until a rule is moved it reaches only the tasks under that project task, which at that time is all of them |
| **6** | **a new feature on an old one**, with a new root | the old feature's rules that were kept on nodes are found. The ones left on its tasks are not | **yes, if they were kept.** That is why the closing review offers it. A rule left on a finished task is lost: the case you found |
| **7** | **a node is renamed or moved** | its rule notes follow it, by its ID, as every note does | **yes**: what V-NOC was built for |
| **8** | **an agent works with no task** | `vnoc show <node>` gives it the same rule notes; the hook before an edit can say *"`app/models/` has rules"* | **yes** for rules on nodes. Rules on tasks are not reached, by definition |
| **9** | **a rule changes while tasks are in hand** | a task rule: told at once, read first. A rule note: when main is brought into the branch, and then read first | **yes**, with the delay that the code itself has |

What does **not** hold, said plainly:

| Case | Why not | What is done |
|---|---|---|
| a rule about code that does not exist yet, for someone working outside that plan | there is no node to put it on, and they are not under the task | nothing. They are told when the node exists and the rule is kept on it |
| two notes that say opposite things | no program can settle prose | both are printed, the nearer last; an agent that sees it should ask |
| a rule that should be a test | "every model has an id" is forgotten by an agent and never by a test | the brief cannot fix it. A rule note may name its check: `check: pytest tests/models/test_shape.py`, and `finish` runs it for any leaf that writes under that node |

## 8. Where it can go wrong

| # | Risk | What helps |
|---|---|---|
| 1 | rules pile up until nobody reads them | the limit of §6; `plan`'s answer says *"a leaf here is given 84 lines of rules"* |
| 2 | a rule from far away surprises | every line carries its source |
| 3 | rules are written on tasks out of habit, and lost | the question of §4; *Keep on a node* at the closing review; `plan` saying which folders have none |
| 4 | a skill that is not installed for the agent | checked when the task is taken, said in the brief |
| 5 | a folder with no ID cannot carry a note | attaching a note gives it one, as today (`.vnoc-id`, 05-identity/04). Tasks add nothing here |
| 6 | notes that are not rules crowd the brief | only notes tagged as rules are RULES. Other notes show for the node a task writes and its context nodes, as titles |

## 9. What it adds, and what to decide

Less than the base task did, and nothing new in the store but one optional line.

| Addition | Step | Cost |
|---|---|---|
| a `reads` touch needs a why | TK1, TK3 | none: a check |
| `skills` on a task; `rules.md` on any task, adding up down the plan | TK1, TK3 (`tasks/told.rs`, no disk: what a task is told, each piece with its source) | small |
| **rule notes**: the notes tagged `rule` on a node and on everything above it; `skills:` and `check:` in a rule note's header; a context node's notes | TK4 (the brief), with what the core already reads (`userdata/doc_text.rs`, the tags of 21 C16) | small: a walk up the folders, over notes that are already loaded |
| `plan`'s answer: the rules and skills each leaf is given | TK5 | small |
| what a task is told is hashed when it is taken; a change is read first | TK7 | small |
| a rule note's `check` run at `finish` | TK7 | small |
| a skill's folder checked for the task's agent | TK10 | small |
| *Keep on a node…* at the closing review | TK26 (the screen); `vnoc task rule keep <task> <node>` before that, TK8 | medium: the attach flow, from a task |
| rule notes on the project's root | needs `.vnoc/root/` (21.10): its own small step, before TK4, or project-wide rules stay on the project task until then | open |

| # | Question | My pick |
|---|---|---|
| **A15** | Rules and skills that must last are notes on the code, tagged `rule`; rules for one job are on the task. Is that the split you want? | **Yes.** It is your "attach directly to nodes", with "added at planning" on top |
| **A16** | The tag: `rule`, with a setting to rename it? | **`rule`** |
| — | Must a read have a why? | **Yes**, one line, no minimum (D37) |

Next: [`../storage/01-where-it-lives.md`](../storage/01-where-it-lives.md)
