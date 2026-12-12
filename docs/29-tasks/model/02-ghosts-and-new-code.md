# 29 · model 02. Ghosts and new code

```
ghosts and new code
├── 1. a ghost
├── 2. a new file or folder              a small task of its own · what waits for it · the ones the core adds
├── 3. imports, and the rest of the file who changes them
├── 4. ghosts in search                  by what text
├── 5. not creating a node twice         the check at plan time · reuse · the creator at the bottom
├── 6. a new codebase, and a project with no git
├── 7. the ghost tree                    built in memory from the plan, laid over the real one
└── 8. why new code is harder            and what keeps it simple
```

## 1. A ghost

A ghost is a node that a `creates` touch names, seen from where it does not exist. It has an address and
a kind, so it has a place. It becomes real by its address: when code appears there, they are the same node.

| State | Means |
|---|---|
| **planned** | no code anywhere this clone can see |
| **on a branch** | the code is in another worktree or branch |
| **here** | the code is in your checkout: a normal node, and the touch stays as "created by 1.1" |

One more word, new:

| | |
|---|---|
| **implied** | a ghost that no leaf creates yet, but that a planned node sits in: its file, its folder, its class. When more than one leaf needs it, the core gives it a leaf (§2) |

**Who reads a ghost follows it.** If the node others depend on is changed, the change is registered, and all that depend on it
are updated: at once, or when their task starts.

A ghost has no ID, so a touch that reads it needs more than its address, or it is lost when the address changes:

| Rule | Why |
|---|---|
| **a read or a change of a ghost keeps who gives it**: `from = "<task>"` on the touch. Written by the core when a leaf creates the node; typed when only a draft will ([`03`](03-needs-flags-experiments.md) §1) | it is to a ghost what `id` is to a real node |
| **another name or place is proposed by the agent, never just made**: the name `renamed`, in the family `plan-change` ([`05`](05-situations-and-settings.md) §2). *Said*: before building, the agent that holds the giver's unit proposes it (`vnoc task edit <leaf> --node <new address>`: run by an agent it is a proposal; or a new split). *Noticed*: at the giver's `finish`, a planned node that was not created beside a created one that was not planned, of the same kind, is asked about in the answer, *the same?*, and the agent's yes is the same proposal | another task may hold the old name. The first is the honest path; the second is the net under it, as everywhere ([`../agents/05`](../agents/05-going-around.md)). It is 06 D2, and not only for what was built |
| **who decides is the settings' row** (in `balanced`: the agent's pick, and your click). Where the row is `lead`: the lead of **the lowest task that has every task touching that node under it** ([`07`](07-plans-and-tasks.md) §4.5) | a rename that concerns one unit does not leave it; one that another unit reads is decided above both |
| **after a yes, every touch with that `from` gets the new address**, in the same write. After a no, the leaf is sent back with the line, and the code takes the planned name | nobody waits for a name that will never come |
| you rename a planned node yourself with the same command: it is your act, and the readers follow at once | |
| the giver is **dropped**: `drop` says who waits, and their touches are `gone` | 06 D3 |

When each one that depends on it learns of it:

| The dependent task is | What happens | To its agent |
|---|---|---|
| not started (a draft, `todo`) | its touch follows. Its brief, when it is taken, says *since planned: `get_post` is now `find_post`* | nothing now: **it is updated when it starts** |
| in hand (`doing`) | its touch follows | **one line, at once, read first** |
| finished, not landed | its touch follows; it is marked, and its check runs again ([`08`](08-done-and-wrong.md) §4) | nothing, unless the check fails |

Whoever decides has one item, with the agent's pick chosen already. That is the budget of
[`../stories/01`](../stories/01-stories.md) §7: one item for the one decision, one message for each agent it really touches.

## 2. A new file or folder

A leaf creates `app/discounts.py::Discount` and `app/discounts.py` does not exist: who creates the file? It is a task thing: a
folder or a file that must be created can be its own task, with a short line of why; every task that creates something under it
waits for it; and where tasks need a file or folder that nothing creates, one is appended.
There is no layout and no skeleton as things of their own, only tasks and ghosts:

```
 the plan                                              what follows from it, computed
 0    new folders and files                (a step)
 0.1  + app/discounts/                     folder      "discount codes: the type, where they are kept, the lookup"
 0.2  + app/discounts/store.py             file        "where codes are kept; the only file that knows the table"
 1.1  + app/discounts/store.py::Discount               needs 0.2      (it creates something inside a ghost: the ghost rule)
 1.2  + app/discounts/store.py::find_discount          needs 0.2
                                                       0.2 needs 0.1  (the same rule, one level up)
```

| Rule | Why |
|---|---|
| **a new folder or file is created by a leaf of its own**: `creates`, kind `folder` or `file`. Its **why is the description** of that folder or file: what it is for | one write on one node, like every leaf. Nothing new. And the description you asked for has a home: it is that leaf's why, which is what a ghost is found by and what its dashed card says (§4) |
| **everything planned inside it waits for it** | the ghost rule: a leaf that creates or writes inside a ghost needs the leaf that creates the ghost. The tree shows `needs 0.2` |
| **the core adds the ones the plan left out.** When a plan is written, for every new file or folder that **more than one** leaf needs and no leaf creates, `plan` appends a creation leaf, marked *added by V-NOC*, with a made-up line (*"holds Discount, find_discount"*) | the agent sees them in `plan`'s answer and gives each a real line; you see the mark on the proposal. A plan cannot forget a file |
| a new file or folder that **one** leaf needs gets no leaf: that leaf creates it with its own write, and its brief says *"`app/discounts.py` does not exist yet: create it"* | "add one function in one new file" stays one leaf, not two. This is the only case with no creation leaf |
| **they go first, together, as a step** ([`07`](07-plans-and-tasks.md) §4.3): the creation leaves of a unit (or of the branch that needs them) under one subtask marked as a step, *new folders and files*. The core puts the ones it adds there, and makes the step if there is none | taken as one. This is all that is left of "skeleton first": a step of creation leaves, at the front |
| **the step has place 0**: it is `0`, its leaves `0.1`, `0.2` (under a unit `1`: `1.0`, `1.0.1`) | a step the core puts in at the front moves no number: `1.1` is still `1.1` |
| **a creation leaf needed after the unit's step is finished** goes in a new step at place 0 **under the branch that needs it**: `2.1` split into `2.1.1` and `2.1.2`, which share the new file `blog/api/likes.py`, gets `2.1.0` with `2.1.0.1 + blog/api/likes.py` | a finished step is never opened again: its check, its review and its commit are done. Place 0 moves no other number |
| **the core never places a `commit`.** A step it makes has none: its files are committed at the next commit point after it, with whatever is not committed yet ([`04`](04-drift-and-as-built.md) §6). `plan`'s answer names it among the steps with no commit point; whoever plans may put one | where to commit is the planner's choice, and a made-up message would land in your history. The leaves of the same unit that wait for the file are on the same branch, so they need no commit to see it |
| **a leaf added later** to a new file that one leaf alone was creating: if that leaf is not started, the creation leaf is appended then, at place 0, and both wait for it. If it is started or the file is built, the new leaf comes after it | the same check runs on every change of a plan ([`08`](08-done-and-wrong.md) §5). One rule, whenever the second leaf arrives |
| **what a creation leaf writes:** the folder or the file itself, with what it needs to exist in this language (a package's `__init__.py`, a `mod.rs`), and its why as the comment at its top. Nothing that another leaf creates | the agent knows the language; V-NOC writes no file |
| **a folder:** git keeps no empty folder, so a folder's leaf is done when the folder is there with at least one file in it. Inside the step that happens with its files | read from the code, like every *done* |
| a leaf's *done* is its address being in the code | no one ticks it |
| two **units** that both create one new file: the flag *both create it*. The answers: one creates it and the other waits for it, or *both, at the merge* ([`03`](03-needs-flags-experiments.md) §4) | on two branches both would add the file, and git stops at the merge |
| two units that each create a node in a file that **exists**: *both add to it*, on the file. Mild: nobody waits | two functions added at the end of one file, on two branches, are the commonest small merge conflict there is |

**How it is shown.** A creation leaf is a row in the task tree like any leaf. Its node is in the code's tree, dashed, with its
line and who is waiting for it:

```
 TASKS (by purpose)                                STRUCTURE, Show Planned Nodes (by place)
 ▾ ◇ Add discount codes                            ▾ app
   ▾ ◇ 0  new folders and files      step            ▾ ┄ discounts/     discount codes: the type, where they…    0.1
       + app/discounts/                                  ┄ store.py     where codes are kept; the only file…     0.2
       + app/discounts/store.py                              ┄ ◆ Discount                                        1.1 · needs 0.2
   ▾ ◇ 1  Store and look up codes                            ┄ ƒ find_discount                                   1.2 · read by 2.2, 2.3
       + Discount            needs 0.2              ▸ checkout.py                                                ▣ 1
       + find_discount       needs 0.2
```

## 3. Imports, and the rest of the file

Who handles the import lines, and other changes to a file that are in no function?

`futureplan/01-graph-diff` has the word: **rest of file** is the code that is in no function or class: imports, constants, top-level
statements.

**The leaf that needs them changes them** (D11).

| Rule | Why |
|---|---|
| a write on a function or a class **includes** the rest of its file, as far as that node needs it: the import it now uses, a constant it reads | "add `find_discount` to checkout_order" and "import `find_discount`" are one act. Two leaves would be noise, and no agent would plan the second |
| rest of file is **not a node**: no touch names it, no flag is made for it | two leaves that each add an import line to one file do not meet. Git merges two added lines in most cases; when it does not, that is a merge conflict of one line, not a planning problem |
| as built shows it small and grey under the file: `rest of file · +2 lines` | you see it; it is not a surprise |
| it is **not** "not in the plan" when the leaf has a write in that file. It **is** when the leaf has none (a leaf on `checkout.py` that edits the imports of `orders.py`) | then something in `orders.py` was really changed that nobody planned |
| a change to the rest of a file that is work by itself is a touch on **the file**: `adds` for a new shared constant, `changes` for a changed setting or a reordered module | an `adds` on a file does not meet the functions inside it; a `changes` on the whole file meets every leaf in it, which is right ([`03`](03-needs-flags-experiments.md) §3) |
| an import in **another** file (a re-export in `__init__.py`, a route added to a table) is a write in that file: a node of the leaf's ripple, with the tie `list` ([`01`](01-task-and-touch.md) §4), or a leaf | it is another file's content |

## 4. Ghosts in search

Is a ghost found by the task's plan, or by the node's own description?

**By the node's own text first; the plan is weaker text** (D14).

| A ghost is found by | Tier | Example |
|---|---|---|
| its **name** and address | the six name tiers of search (20.02), as a real node | `find_dis` → `ƒ find_discount  planned · 1.2` |
| its **kind** | the filters of 20.01 (`kind:function`) | |
| its **why** | doc text: it is the ghost's description | "look up a code" → `find_discount` |
| its **spec**: a doc attached to the ghost: its doc is its spec | doc text | phase 3; a ghost has no ID to hang a doc on until then |
| the leaf's `plan.md` | doc text, ranked under the three above | a plan talks about many things; the `why` is about this node |

| Rule | Why |
|---|---|
| a ghost in a result is marked: `planned · 1.2 · agent A` or `on discount-codes` | nobody takes it for code |
| `vnoc find` shows ghosts by default, under the real nodes; `--no-planned` leaves them out. `vnoc tree [<path>]` shows them with `--planned`, and only them with `--planned-only`; a path gives the tree under it | an agent that searches before it creates is the whole point; a person browsing a tree wants the code |
| ghosts of dropped tasks and of experiments that were dropped are not listed | |
| a ghost of an **experiment** is listed and marked `experiment` | you can find it; you are told it may never exist |

## 5. Not creating a node twice

Three nets, the first one cheap and the last one certain.

| Net | When | What happens |
|---|---|---|
| **the skill** | before the agent plans | one rule: *"before a `+`, run `vnoc find <name>`. If it exists or is planned, read it instead."* |
| **`plan` answers** | when the plan file is written | for every `creates`, the core looks for the same **address** and the same **name**, in the code and among ghosts, and says what it found, in the command's answer |
| **a flag** | after | two units with a `creates` on one address: *both create it* ([`03`](03-needs-flags-experiments.md) §3) |

What `plan` says for a `creates`:

| It finds | It does |
|---|---|
| the same address, in the code | **refuses**: *"`app/discounts.py::find_discount` exists. Use `changes` or `reads`."* |
| the same address, a ghost of another unit | accepts, with the flag *both create it*, and says so: *"planned by 1.2 (Add discount codes, agent A). Read it instead: role `reads`, and you will wait for 1.2."* |
| the same address, a ghost of the same unit | **refuses**: one unit does not create a thing twice |
| the same **name** somewhere else (`app/pricing.py::find_discount`, real or planned) | accepts, and lists them under `similar`. The agent must answer each: `ok = { similar = "<why it is not the same>" }` on that task, or change its plan. An unanswered `similar` keeps the plan from being sent |

So for "create new, reuse, or allow": the agent has three ways out, and each leaves a line you can read on the proposal.

| Way | The plan then says | Effect |
|---|---|---|
| **reuse** | `reads app/discounts.py::find_discount` | a need on the leaf that creates it, computed |
| **create anyway** | `creates …` and `ok = { similar = "this one is for gift cards, a different table" }` | the line is shown on the proposal, under the ghost |
| **create the same thing** (it cannot wait) | `creates` on the same address | the flag *both create it*; the table says who decides ([`05`](05-situations-and-settings.md)) |

**The creator is at the bottom.** Leaf 2.3 reads a ghost that 7.4 of another unit creates, and 7.4 is
far down.

| Now | Later |
|---|---|
| **`next` takes first the ready leaf that most others wait for** (inside what the agent holds). The brief of a waiting leaf says for whom it waits, and that row is on top of the tree's *waiting* | **pull forward**: a leaf that others need is moved out of its unit into a small unit of its own (`shared: find_discount`), which both units need. It is *one task for both* without the joining, and it comes with that answer in phase 5 |
| a waiting leaf whose creator's unit has **not started** is a situation, `creator-not-started`: by default it is shown to you in *Your turn* with **Start it** | |

## 6. A new codebase, and a project with no git

| The project | What works |
|---|---|
| **existing code, git** | everything |
| **a new, empty repository** | everything. Every node of the first plan is a ghost; the folders and files are its first step (§2). The plan is the skeleton of the program, drawn dashed, before a line is written. `kind` is required on every `creates`, so the tree has the right icons with no code to read |
| **no git** | one checkout, no branches. Tasks, touches, ghosts, needs, the log, drift by hash: yes. Flags between branches, *on a branch*, as built: no, and each says *needs git*. The store is `.vnoc/local/tasks/` ([`../storage/01`](../storage/01-where-it-lives.md) §2) |
| **git, no commit yet** | as no git, until the first commit **[check]** TK0 |

| Rule for an address that does not exist | Why |
|---|---|
| the path is inside the project, `/`-separated, no `..` (`RepoPath`) | as everywhere |
| a name after `::` must be one the file's driver could give. It is not checked by a pattern of letters: Python has `outer.<locals>.inner`, TypeScript has `C.#secret`, `api."my-key"`, `C.[Symbol.iterator]` (30 §4.4). The check: it is not empty, has no line break and no `::`, and does not end in `#` and digits unless that is meant as the n-th def of the name. For a file with no driver, there is nothing after `::` | a ghost must be able to become real by its address. An address no code can ever have is a ghost for ever. |
| the kind and the address agree: a `function` or `class` has a `::`, a `file` and a `folder` have none | |

## 7. The ghost tree

Do all the ghost nodes and their paths have to be worked out first, and a folder tree built in memory and linked?

**Yes. It is built in memory each time the plan is read, and never stored.** It is small: a plan has tens or hundreds of ghosts.

```
 1. collect     every address a creates touch names, from every open task of every unit
 2. split       each into its chain: app/ → app/discounts/ → app/discounts/store.py → …::find_discount
 3. ask         the index, link by link: is it in the code here?   (and from TK13: in another worktree?)
 4. make        a ghost for each link that is not: with its creating leaf, or implied (no leaf creates it yet)
 5. link        each ghost ⇄ the leaf that creates it, the leaves that write into it, the leaves that read it
 6. lay over    the real tree: a ghost folder under a real folder, ghost files in it, ghost functions in those
```

| Rule | Why |
|---|---|
| it is an **overlay**: the index is never changed, and no ghost gets an ID | planned code must not look like code to anything that reads the index (search results are marked, §4) |
| one function answers for any address: *here* · *a ghost* (planned, or on a branch) · *nothing* | every other part of tasks asks it and nothing else (`tasks::code::Code`, [`../build/01`](../build/01-order.md) §2) |
| **it is what finds the missing creation leaves** (§2): an implied ghost with more than one leaf under it is one the core gives a leaf to | "from the tree we can check whether a task needs a parent file or folder that nothing creates" |
| **a ghost goes by itself** when its address is found in the code: the next build of the overlay does not make it | nobody "resolves" a ghost |
| **a clash is refused when the plan is written**: one path used as a file and as a folder · a function planned inside a file that has no driver · a method planned in something that is not a class | a ghost that can never become real |
| **two paths that differ only by case** (`App/` and `app/`) are one folder on macOS and Windows and two on Linux: refused, with both named | the kind of path bug that is found three weeks later on another machine |
| what is stored is only what was typed: the touches. The tree, the states and the links are computed | [`../storage/02`](../storage/02-the-files.md) §2 |

## 8. Why new code is harder

Changing code that exists is simple. A new project, or a new feature, is harder.

It is, for one reason: **in existing code a node is a fact, and in new code it is a guess.**

| | Existing code | New code |
|---|---|---|
| the address | read from the index | a guess. The agent may name it `find_discount_by_code` in the end ([`06`](06-edge-cases.md) D2) |
| the kind, the place | known | decided in the plan, and sometimes again while building |
| a read of it | checked now | a promise to wait |
| a ripple's tie, a `seen` hash, drift | work now | work only once the node exists |
| two agents at once | each on its own nodes | both need the same new files |
| what is planned | the change | **the structure itself**: which folders, which files. That is design, and it is the hard part |

What keeps it simple, with nothing added to the model:

| Habit | What it does |
|---|---|
| **the new folders and files come first, as one step** (§2) | they are real after one commit. From then on, two units do not both create them, and every leaf writes into something that exists |
| **for new code, a leaf is a file; for a change, a function** | a new file of twelve functions is one piece of work. Twelve ghost functions are twelve guesses at names |
| **plan the inside of a branch when its files exist** | a draft is split when it is about to be worked ([`07`](07-plans-and-tasks.md) §4.1), against real nodes, not a month before |
| **a new project starts as one unit** | until its first folders and files have landed there is nothing for two agents to be apart on |
| a name that came out different is asked about, not waited for | *is it this one?* (§1; [`06`](06-edge-cases.md) D2) |

A creation leaf's why is the description of its file or folder. Making a file with its functions as empty shells first is a way
of working an agent may choose, and V-NOC does not need to know.

Next: [`03-needs-flags-experiments.md`](03-needs-flags-experiments.md)
