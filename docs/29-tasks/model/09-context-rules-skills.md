# 29 · model 09. What a task is told: context, rules, skills

```
context, rules, skills
├── 1. no task is inherited from        why there is no base task
├── 2. blockers and context nodes       the two things there are · a read has a why · the node's notes come with it
├── 3. rules and skills live on the code   a note on a node, with a tag · they add up down the folders
├── 4. rules for one piece of work      a document marked `always` · they add up down the plan
├── 5. picked when planning             what the plan touches brings its rules · the planner may add
├── 6. what the brief shows
├── 7. nine cases, checked
├── 8. where it can go wrong
└── 9. where it is built
```

## 1. No task is inherited from

It is tempting to have a base task that others inherit from: an interface, or a base model, whose plan and properties every task
made like it would share. It does not hold:

| Why not | |
|---|---|
| **a base task collides with a blocker and with a context node.** "These tasks are like that one" says again what `needs` and `reads` already say, in a third way | three ways to say one thing: two of them will disagree |
| **the base often has no task.** You add a new model to a project that has had its base class for a year. There is no task for that class to inherit from | a base task could only be inherited while it existed. The class exists; the task is long gone |
| **the same hole in rules on a parent.** A rule put on last spring's feature is not found by this autumn's feature: its parent is a different task | what must outlive a piece of work cannot hang on the piece of work |

So: what a task needs from elsewhere is said in the two ways the model has, and what must last is kept on **the code**, which
lasts.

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

**A read has a why.** It is **required**, one line: *why this
task needs to look at this node.*

| Rule | Why |
|---|---|
| a `reads` touch has a `why` | it tells the agent what to look for in the node, not only that it must open it. And it is what a *read while changed* flag shows, so you can settle it without opening anything |
| it is one line, and is not held to the three-word check of a write's why | "an example to follow" is a good reason |
| **the node's notes come with it.** A context node's V-NOC notes (the docs attached to it: why it is this way, its constraints, its traps) are put in the brief under the node: their titles and first lines, and the command that prints each | It is what V-NOC is for, used by the plan |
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
| **a rule may name skills**: `skills: [pydantic-models]` in its header. Whoever writes under that node is told to use them | a skill must be linked to something that is still there. Attached to the node, it is found by every later task, with no parent to look for |
| for a node a task only **reads**, it gets that node's notes (§2), not the rules of its folders | rules are for writing there. A reader needs what the thing is, not how to build one |
| which tag means "rule" is a setting: `[tasks] rule-tag = "rule"` | V-NOC gives no tag a meaning by itself (21: `tags.toml`); the project may already call them `convention` |
| **rules for the whole project are rule notes on the project's root**, `/` (`.vnoc/root/`, [`../../21-agent-cli/10-root-docs.md`](../../21-agent-cli/10-root-docs.md)). Until the root's docs are built (A17 of `docs/21`) they are a document marked `always` on the top task; moving them to the root is your act. The root's other docs (an overview, a plan for the whole project) are not printed in a brief: one line says they are there, and `vnoc show /` reads them | the root holds every node, so its rules reach every task of every plan; a rule on one plan's top task would not reach a second plan |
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
| **they are a document of the task, marked `always`** ([`07`](07-plans-and-tasks.md) §4.4): a file of any name, and a task may have several. A task with one file for everything marks that file | a plan can be its rules. Nothing is called a rule by its file's name |
| **they add up down the plan**: a task's brief has its own documents first, then the project task's, then each parent's down to it | the same adding-up, on the other tree. An agent given one leaf gets all of it |
| a child adds; it cannot switch off what is above it. Two that disagree are both printed, each with its source: the task's own first, and of those above, the nearer later | a rule a child can silence is not a rule |
| they live in the store, so every worktree has the same ones at once, and they are gone with the plan | right for rules about a job |
| **a rule that turns out to be about the code is moved to the code**: when a task with `review` closes, each `always` document under it is offered with **Keep on a node…** | "every model has an id" was written on the task that made the first model, because `app/models/` did not exist yet. Now it does |

So there are two places, and the question that picks between them is one: **is it still true when this work is finished?** Yes:
on the node. No: on the task.

## 5. Picked when planning

Skills and rules can also be chosen, or added, when the plan is made.

| | |
|---|---|
| **what comes by itself** | when a plan is written, `plan`'s answer lists, for every leaf, the rules and skills its nodes bring (§3). The planner reads them before it plans the details, and you see them on the proposal |
| **what the planner adds** | `skills = ["db-migrations"]` on a task: a skill named for this task and everything under it. A document to read is added the same way: a `[[doc]]` with its why. An agent may put it in its plan file; you may add or remove it before you approve |
| **what is suggested** | for a leaf that creates a node in a folder with no rule note, when a sibling folder has one: *"`app/models/` has rules; `app/schemas/` has none"*. Said once, in the answer |
| a skill is **named**, never copied | the agent's own program loads it. V-NOC checks that it is installed for the agent this task is meant for, and says so when it is not. For an agent with no skills: `vnoc task show <id> --skill <name>` prints its text |

## 6. What the brief shows

```
 1.2  + Cart                                id k8c2 · ready
 under  Minicart › the cart
 RULES       /                         python 3.11 · no web framework                       a note on the root
             app/                      tests beside the code · one folder per part          a note on app/
             app/models/               every model has an id and created · one model, one file · no model imports api/
                                       a new model needs a factory in tests/factories.py    a note on app/models/
             this work: Minicart       stage files by path                                  the project task
             this work: the cart       the cart never talks to payments directly            the task above
 SKILLS      pydantic-models           from the rules of app/models/
 DOCS        docs/cart/totals.md       how a total is rounded                               the task above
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
| **the order**: the code's rules first (the root `/`, then each folder down to the file, the class, the node), then the work's (the task's own documents, then the top task's, then each task down to this one). The instruction of each kind that reaches the task is printed with them, with its source ([`00`](00-one-rule.md) §7) | the general before the particular, twice |
| a limit: 40 lines of rules in all; past it each source is one line with its length and its command | every line of a brief is paid for in every session. Rules that fill the brief hide the task |
| READ is called CONTEXT, and each node has its why, then its notes | §2 |
| DOCS are this task's own documents, those of the tasks above it that it points at by name, and those above it marked `always` ([`07`](07-plans-and-tasks.md) §4.4): the path or the address, and its why. The text is never printed | the agent opens what it needs; a brief that carries documents hides the task |
| `vnoc task show <id> --rules` prints all of it in full; `vnoc show <node> --rules` prints the rules that reach a node, for a person or an agent with no task | |

## 7. Nine cases, checked

Held against nine cases:

| # | Case | What the task gets, and from where | Holds? |
|---|---|---|---|
| **1** | **a new model**, a year after the base class was written | the rules of `app/models/` and `app/` (notes on the folders). The base class as a context node, with its notes. No old task is looked for | **yes.** This is the case that broke the base task |
| **2** | **a new driver for a protocol** | the rules on `drivers/`: what a driver must do, the conformance test, the skill for it. The protocol's definition as a context node | **yes** |
| **3** | **a change to one function** | the rules of its file and folders; the function's own notes ("why we parse twice") before the plan | **yes** |
| **4** | **a feature across five folders** | each leaf gets the rules of its own folders, and only those. The feature's own rules (on the feature's task) reach all of them | **yes**, and better than rules on a parent: the leaf in `api/` is not told the rules of `models/` |
| **5** | **a new project**: no folders yet | the project's rules are rule notes on the root `/` from the start. Rules for folders that do not exist yet are on the project task (§4); as the folders are created, *Keep on a node* moves each to where it belongs | **yes.** Until a folder's rule is moved it reaches only the tasks under that project task, which at that time is all of them |
| **6** | **a new feature on an old one**, as a new task | the old feature's rules that were kept on nodes are found. The ones left on its tasks are not | **yes, if they were kept.** That is why the closing review offers it. A rule left on a finished task is lost: the case you found |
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

## 9. Where it is built

| Addition | Step | Cost |
|---|---|---|
| a `reads` touch needs a why | TK1, TK3 | none: a check |
| `skills` on a task; documents marked `always`, adding up down the plan | TK1, TK3 (`tasks/told.rs`: what a task is told, each piece with its source); any file name: FR7 ([`../build/06`](../build/06-the-one-rule-again.md)) | small |
| **rule notes**: the notes tagged `rule` on a node and on everything above it; `skills:` and `check:` in a rule note's header; a context node's notes | TK4 (the brief), with what the core already reads (`userdata/doc_text.rs`, the tags of 21 C16) | small: a walk up the folders, over notes that are already loaded |
| `plan`'s answer: the rules and skills each leaf is given | TK5 | small |
| what a task is told is hashed when it is taken; a change is read first | TK7 | small |
| a rule note's `check` run at `finish` | TK7 | small |
| a skill's folder checked for the task's agent | TK10 | small |
| *Keep on a node…* at the closing review | TK26 (the screen); `vnoc task rule keep <task> <node>` before that, TK8 | medium: the attach flow, from a task |
| rule notes on the project's root | `.vnoc/root/`, step A17 of [`../../21-agent-cli/09-build-order.md`](../../21-agent-cli/09-build-order.md), on its own branch from `main`; read by TK4b, whenever A17 is merged into `tasks-plan` (no step waits for it) | small, in tasks: the root is the first stop of the walk up the folders |

Next: [`../storage/01-where-it-lives.md`](../storage/01-where-it-lives.md)
