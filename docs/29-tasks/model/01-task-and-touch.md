# 29 · model 01. A task and a touch

```
task and touch
├── 1. the words
├── 2. a task, and its states
├── 3. a touch
│   ├── the role · the node · the why
│   ├── adds: a write that takes nothing away
│   ├── removes: a function, a file, a folder       its own task, or a side effect · after what uses it
│   └── what a node is, in each language
├── 4. the ripple: a task for the side effects
│   ├── what it is, and how it is less than a task
│   ├── with, or after
│   ├── the tie · the three questions
│   ├── the check marks
│   ├── what keeps it honest
│   └── how it is shown
└── 5. the check
```

The rule all of this follows is in [`00-one-rule.md`](00-one-rule.md): read that first. The brainstorm's `01-model.md` has the
longer text and the pictures; this file has what the first build needs.

## 1. The words

| Word | Meaning |
|---|---|
| **task** | a piece of work: a title, a plan, one parent or none. With no children it is a **leaf** |
| **touch** | a line of a leaf: *this leaf creates / changes / removes / reads this node, because…* |
| **ghost** | a node some leaf creates, that is not in the code where you are ([`02`](02-ghosts-and-new-code.md)) |
| **need** | this task cannot start before that one ([`03`](03-needs-flags-experiments.md)) |
| **flag** | two units meet on a node ([`03`](03-needs-flags-experiments.md)) |
| **drift** | the code under a task changed, and the task did not do it ([`04`](04-drift-and-as-built.md)) |
| **situation** | anything that may need someone to decide: two tasks that meet, code that moved, a quiet claim. It is a question the core asks, and it has a name and a family ([`05`](05-situations-and-settings.md)) |
| **unit** | a task with the mark `unit`: worked on its own branch, by one agent at a time. With no mark under a top task, the top task is the unit ([`00`](00-one-rule.md) §4) |
| **close** | what happens to a task when its last child is finished: its check, its review, its commit ([`00`](00-one-rule.md) §3) |
| **claim** | who has a task now, and where |
| **log** | what was said and done about a task, in order |
| **check** | the command that proves a task |
| **ripple** | the task that holds a leaf's side effects: the other nodes that must change because the leaf's node does (§4) |
| **brief** | what you get for one id ([`../agents/02`](../agents/02-commands.md) §3) |

## 2. A task

| Has | Notes |
|---|---|
| an id | four letters and digits, made once: `k7f3`. What you give an agent. It grows to five or six only if a clash is ever met |
| a title, a `plan.md` | a leaf's title may be empty: then it is its node's name |
| a parent, a place among its siblings | the number you read (`2.3`) is computed from the places. The step of new folders and files has place 0 ([`02`](02-ghosts-and-new-code.md) §2) |
| a state | below |
| touches | leaves only |
| a check | §5 |
| `kind`, labels | `kind` on a unit: feature · bug · chore, or any word. (Three different words: the type of a task is `type`; what a planned node is, is `kind` inside its touch) |
| a `type` | `work` (the default: one write on one node) · `ripple` (§4) · `merge` · `no-code`: a leaf that writes no code and is closed by words: a question, a finding, a thing done by hand ([`07`](07-plans-and-tasks.md) §4.2) |
| marks | `step = true`: its leaves are taken together · `unit = true`: worked on its own branch · `commit`: commit here when it closes ([`00`](00-one-rule.md) §4) |
| `key`, `doc` | a stable name of your choosing, shown in place of the number; the documents the task points at, each with a why: a path in the repository, or a `url` ([`07`](07-plans-and-tasks.md) §4.4) |
| rules, skills | `rules.md` (rules for this piece of work: they add up down the plan) and `skills` (names). Rules that must last are notes on the code ([`09`](09-context-rules-skills.md)) |
| `commit` | "commit here when this is done", with the message ([`04`](04-drift-and-as-built.md) §6) |
| `experiment` | on a unit, or on a task above units: then all of them ([`03`](03-needs-flags-experiments.md) §5) |
| `[when]` | its own rows of the settings table, for it and everything under it ([`05`](05-situations-and-settings.md) §3) |
| `[run]` | which agent, which model ([`../agents/03`](../agents/03-agent-and-model.md)) |
| `[[reviewer]]` | the stages of its review, in order: `by = "command"` (with `run`) · `"agent"` (with `agent`, `model`; built after stop 2) · `"you"`. `reviewer = []`: no review ([`08`](08-done-and-wrong.md) §6) |
| a claim, a log | [`../storage/02`](../storage/02-the-files.md) |

**The states.** What is stored and what is computed:

| Stored in `task.toml` | Computed from it |
|---|---|
| `draft`: a title and words, no children and no write yet, at any depth ([`07`](07-plans-and-tasks.md) §4.1). | |
| `proposed` | |
| `todo` | **ready** (its needs are met, nobody has it) · **waiting** (says for what) |
| `doing` (a claim) | **quiet** (no beat) · **needs you** (an open question in its log, or a situation set to `you` or `confirm`) |
| `review` | |
| `done` | *landed* is a mark on done, read from the code |
| `dropped` | |

A parent stores nothing but `proposed`, `draft` and `dropped`. Everything else about a parent is its children's, added up, and it
shows the state that most needs a look.

**The arrows.** Every way a stored state may change, who may do it, and with what. Anything else is refused
([`00`](00-one-rule.md) §8, S7). `tasks/act.rs` is this table.

| From | To | By | With |
|---|---|---|---|
| — | `draft` | you, an agent | a plan with a task that has words and no write yet |
| —, `draft` | `proposed` | you, an agent | `plan`, or `plan --under`: the draft is split, or gets its write |
| `proposed` | `todo` | you | `approve`. An agent, where the family `expand` says so |
| — | `todo` | you | `plan` or `plan --under` **written by you**, under `your-plan = "off"` (the default): your act is the approval. Under `"you"` it comes out `proposed`. **An agent's plan comes out `proposed`; who approves is `expand`.** Who a command is by: [`../storage/02`](../storage/02-the-files.md) §6 |
| `proposed` | `proposed`, *sent back* | you | `send-back` |
| `todo` | `doing` | an agent, you | `next`, `take`: only when it is ready |
| `doing` | `review` | its holder | `finish` |
| `doing` | `todo` | its holder | `hand-back` (after your `stop`, too) |
| `doing` | `draft` | its holder | `hand-back --why too-big`: it must be split first ([`08`](08-done-and-wrong.md) §7) |
| `review` | `done` | its last reviewer ([`00`](00-one-rule.md) §3): a command, an agent that did not build it, or you; the core, when there is no stage | `pass`, on it or on a task above it |
| `review`, `done` | `doing`, round + 1 | the agent of its unit, you | `reopen`, `send-back`: not once it has landed |
| a leaf that writes no code: `todo` | `done` | you | `answer`. A finding goes the way of a leaf that writes |
| anything not landed | `dropped` | you | `drop` |
| `done` | *landed* (a mark, not a state) | nobody | read from the code |


## 3. A touch

```toml
[[touch]]
role = "changes"
node = "app/checkout.py::checkout_order"
why  = "catch every error from charge_payment, not only a timeout"
```

| Key | Is | Rule |
|---|---|---|
| `role` | `creates` · `changes` · **`adds`** · `removes` · `reads` · `about` | `adds` is below. `about` only on a draft: its scope |
| `node` | the node's address: `path::qualname`, or a path for a file or a folder (21.02's *location* form) | checked when written: the path is inside the project; for a role other than `creates`, the node is found now, or the touch is refused with what is near |
| `id` | the node's ID, when it has one | written by the core, not by the agent. With it a touch follows a rename, as a doc does. Without it a renamed node is *gone* ([`04`](04-drift-and-as-built.md)) |
| `kind` | `function` · `class` · `file` · `folder` | required for `creates` (there is no code to read it from); read from the index otherwise |
| `why` | **one line: what this leaf does to this node, or why it needs to look at it** | **required on every touch a plan writes, with two exceptions:** a node of a ripple has the ripple's `why` unless it has its own (§4); a touch the core writes (`found`, or `about` with `was`) has none. An `about` touch you write may have one. For a write (`creates`, `changes`, `adds`, `removes`): at most 120 characters, no line break, and it must say something (below). For a `reads`: one line, why this node's context is needed ([`09`](09-context-rules-skills.md) §2) |
| `seen` | a hash of the node's lines when the touch was written | written by the core ([`04`](04-drift-and-as-built.md) §2) |
| `tie` | only in a ripple (§4): how this node hangs on the leaf's node: `caller` · `test` · `list` · `user` · `helper` · or a few words | required there; checked |
| `skip` | only in a ripple: this node turned out to need no change, and why | said by the agent |
| `found` | `true` on a touch the core added from the code | [`04`](04-drift-and-as-built.md) §4 |
| `was` | only on an `about` touch of a leaf that became a draft again: the role the touch had (`creates`, `changes`, …), and its `tie` when it was a node of the leaf's ripple | written by the core at `hand-back --why too-big` ([`07`](07-plans-and-tasks.md) §4.1). The split must answer each one |
| `from` | on a read or a change of a node that is not in the code yet: the task that gives it | written by the core when a leaf creates the node; typed when only a draft will. With it the touch follows the node when its address changes ([`02`](02-ghosts-and-new-code.md) §1) |

### The why

One line, used in four places:

| Where | What it does there |
|---|---|
| a flag | *"both change `checkout_order`"* becomes *"A: refuse an unknown code before reserving · B: catch every error"*. You can often settle it from those two lines |
| a ghost | it is the ghost's description: what search finds it by, and what its dashed card says |
| the brief | `WRITE ✎ checkout_order · catch every error…`: the agent's job in one line |
| review | planned *why* beside what was built |

| Rule | Why |
|---|---|
| a `why` that only repeats the role or the name is refused: *"changes checkout_order"*, *"update function"* | the one text an agent will try to fill with nothing. The check is small: after dropping the role's word and the node's name, at least three words are left |
| the `why` is the leaf's, not the node's | two leaves that change one node have two different reasons |
| changing a `why` wakes a settled flag on that node: a changed touch is a new question | |

### Adds: a write that takes nothing away

A write that only adds is not a change, and two of them do not collide ([`03`](03-needs-flags-experiments.md) §4 has the whole story).

| Role | Mark | Means | Example |
|---|---|---|---|
| **adds** | `⊕` | the node exists; this leaf puts something more into it and **takes nothing away and changes nothing that is there** | a route added to a table · a line in `create_app` that registers a blueprint · a field added to a class · a name added to `__all__` · a case added to a list of handlers |

| Rule | Why |
|---|---|
| it is a write: it has a `why`; it can be a leaf's write or a node of a ripple (§4) | |
| **two units that both add to one node do not collide the way two changes do**: neither has to wait, and the two additions are put together at the merge | [`03`](03-needs-flags-experiments.md) §4. It is the difference between "we both rewrite `checkout_order`" and "we both add a line to the route table" |
| a read of a node that another unit adds to is **no flag** | what the reader read is still there. This removes the flag that would be raised most often and matter least (adding a field to `OrderRequest` while ten leaves read it) |
| **it is checked when built:** the node's old text must still be inside the new one, in order, with nothing missing (white space aside) | an agent cannot write `adds` everywhere to keep its plan quiet. When it took something away, the touch becomes `changes`, marked *said adds, changed*, and every flag it would have had is raised then ([`04`](04-drift-and-as-built.md) §4) |
| creating a node in a file that exists is an **implied `adds`** on that file (and on its class, for a method) | two units that each put a new function into one file meet on the file, mildly: the same case |

### Removes: a function, a file, a folder

Deleting a function, a file, a folder, any node: is it a task of its own, like a side effect, and is it done before or after?

**Before or after: after.** Removing is creating, backwards. A new thing is made container first, then what is in it, then what
uses it. A thing is removed in the other order: **what uses it stops first, then the node goes, then the file or folder it leaves
empty.** The core works that order out; nobody types it.

```
 creating                                        removing
 1  + app/discounts/            the folder       1  ✎ checkout_order            stops calling find_discount
 2  + app/discounts/store.py    the file         2  − …store.py::find_discount  now nothing uses it
 3  + …store.py::find_discount  the function     3  − app/discounts/store.py    now it is empty
 4  ✎ checkout_order            uses it          4  − app/discounts/            now it is empty
```

**Its own task, or a side effect: both exist, and one question tells them apart: is the removal the point, or the clean-up?**

| | The removal is **the point** | The removal is **clean-up** |
|---|---|---|
| example | "drop the old discount lookup" · "delete the legacy exporter" | `checkout_order` no longer needs `_round_half`, and nothing else used it · the test of a function that is gone |
| it is | **a leaf of its own**: `removes`, one node, a why | **a node of the ripple** of the leaf that caused it, with the role `removes` |
| the tie | — | `helper`: the leaf's node named it, and no longer does. Or `test`. Checked by text the other way round from a caller: **the leaf's node, before the change, names the removed node** |
| when | **last**: after every leaf of its unit that still reads or changes it, and after what is in its ripple | `with` its leaf when the code would not run with it left in; else `after`, which is the usual case: dead code can wait a commit |
| what uses it | must be dealt with **by this plan**, in one of two ways: changed by an earlier leaf (then the removal waits for that leaf), or in the removal's own ripple, `with` (its callers stop in the same commit) | it had one user, the leaf's node. That is what makes it clean-up |

| Rule | Why |
|---|---|
| **a removal waits for every open leaf of its unit that reads or changes the node, or whose write is on a node that names it** (the caller that stops calling it), but its own ripple, and `plan` refuses an order that says otherwise. *Names* is by name, as for a tie: a node of the same name elsewhere can add a wait, and that is accepted | the order of [`03`](03-needs-flags-experiments.md) §2: this is the "after" |
| **which names are searched**: a removed function or class, by its own name; a removed file or folder, by the names of the functions and classes at its top. **A method, a nested function or class, a member of an object (`web/api.ts::routes."/posts"`), or a second definition (`f#2`) is never searched**, removed alone or with what holds it. Its callers are left to the leaf's check. A planner who wants the order says it: a `reads` on the removed method in the caller's leaf makes the removal wait (the rule above) | a method is called through a variable (`store.get(…)`): its bare name finds what is not a use (in Miniblog, `get` is named in 8 nodes, one of them a TypeScript getter, `get word()`), and its full name (`MemoryStore.get`) finds nothing. A wrong wait, or a refused plan, from a word like `get` costs more than the caller the check catches |
| **the ripple of a removal is `with`, never `after`** | callers that still call a function that is gone do not run. "The check passes with the leaf done and this not" is false by definition |
| **still used?** For every `removes`, `plan` looks for the nodes that name it, by the names above. Each must be changed by this plan before the removal, or be in its ripple. One that is not is the situation `still-used`: *"`find_discount` is still named in `app/api.py::lookup`, which nothing here changes"* | a deletion that forgets a user is the plan most likely to break the build. The agent must deal with it, or say why it is not a use (a comment, a string, a name that only looks the same) |
| it is looked at **again when the removal is taken**, and when main moves under it: *"since this was planned, 1 more node names it"* | a caller that landed last night ([`06`](06-edge-cases.md) A4, for a ripple: the same check) |
| **removing a file or a folder removes everything in it.** Each node inside is removed too, without a touch of its own; a leaf of the same unit that writes a node in there afterwards is refused, and one that writes it before is warned about: *"2.1 changes a function in a file that 3.4 removes"* | "touching a folder means all of it". And work on something about to be deleted is usually a mistake in the plan |
| a file or folder is removed **after what it holds stops being used**, by the same rule one level up | |
| **between units**: another unit that reads, changes or adds to a node this one removes is *used while removed*, and that flag is always yours ([`05`](05-situations-and-settings.md) §2). Two units that both remove one node are no flag: the second finds it gone, and its leaf is *nothing to do* | the first is the flag that breaks code. The second is two people throwing away the same thing |
| **done is read from the code**: the address is no longer there, and no node with its ID is anywhere. If the ID turns up at another address, it was **moved**, not removed, and review says so | a deletion that was really a move would lose the node's notes for nothing |
| **its notes.** A node that has V-NOC notes (and above all a `rule` note on a folder, [`09`](09-context-rules-skills.md) §3) is named in the brief and in review: *"`app/discounts/` has 3 notes, 1 of them a rule: move them, or let them go"*. V-NOC's own flow for a node that is gone takes over from there (Missing, relink, the trash) | deleting a folder must not quietly delete the rules of the project |
| a planned node that will not be built after all is not removed: its leaf is **dropped** | a ghost has nothing to delete |
| a removal is undone by git, not by V-NOC. A reopened removal leaf whose node is back is marked *undone* ([`08`](08-done-and-wrong.md) §7) | |

### What a node is, in each language

A node is a folder, a file, a class or a function. Functions and classes come from a language driver, and
there are three: Python, Bend, and TypeScript with JavaScript (`../../30-typescript-driver.md`).

| The file is | A touch can name |
|---|---|
| Python, Bend, TypeScript, JavaScript (`ts` `tsx` `mts` `cts` `js` `jsx` `mjs` `cjs`) | the folder, the file, a class, a function, a method |
| anything else (Rust, a config file, markdown) | the folder or the file |

| For TypeScript | |
|---|---|
| an interface, a type alias, an enum, a namespace is a node of the kind **`class`** | the wire has two kinds (30 §3). `+ Post`, kind `class`, is right for `interface Post` |
| a name can hold what a Python name never does: `C.#secret`, `api."my-key"`, `C.[Symbol.iterator]` | an address is taken as the driver gives it ([`02`](02-ghosts-and-new-code.md) §6) |
| one name can be defined more than once in a file: the second definition **with a body** is `path::name#2` (two functions of one name; a getter and a setter, `web/api.ts::PostQuery.word#2`). An overload's signatures and its body are one node | the location key, as everywhere in V-NOC. A touch on the name with no `#n` means the first; `plan`'s answer says when there are more |
| a declaration file (`.d.ts`) has nodes and no call tree | tasks never ask for a call tree (below) |

**Tasks ask a driver for outlines and text, never for a call tree.** Every check in this folder (a node exists, its hash, what names
it, as built) is made from the index and from `outline_text`. So a TypeScript project costs tasks nothing of what a call tree costs
there (a program of 70 to 400 MB, three kept at most: 30 §4.2). The one idea that would need it, reads nobody declared
([`06`](06-edge-cases.md) B10), stays later for that reason too.

In a project of two languages (V-NOC itself: Rust and TypeScript) one plan has leaves of both sizes: a function in `webview/`, a
file in `crates/`. Two leaves in one Rust file meet on the file. That is coarse and still true: they edit the same file. It gets
finer the day a driver for that language exists, with no change to tasks: it just did, for TypeScript.

## 4. The ripple: a task for the side effects

**A leaf writes one node.** What else must change because of it is not put into
the leaf, and is not thirteen leaves: it is **one task of its own kind, hanging on that leaf, holding a list of nodes, each with
its check mark.** The name is **ripple**: what a change sets moving around it.

```
 2.3  ✎ charge_payment              takes the order, not the amount                         ◐ doing · claude-A
 2.3↳ ripple · with                 everyone who calls charge_payment passes the order      7 of 12
        ↳ callers 9     ✓ checkout_order   ✓ retry_charge   ✓ refund_order   ○ capture_later   – void_order   +4  ▸
        ↳ tests 2       ✓ test_charge      ○ test_charge_declined
        ↳ lists 1       ✓ ⊕ ROUTES · the route POST /charge/order
```

### What it is, and how it is less than a task

| A ripple has | |
|---|---|
| its own id, its own folder, `type = "ripple"` | it is found, shown, logged and handed over like a task |
| `of`: the leaf it hangs on | its place is right after that leaf; its number is the leaf's with `↳` |
| a `why`: one line for all of it | *"everyone who calls charge_payment passes the order"*. A node may have its own `why` when it needs other words |
| a **list of touches**, each with a `tie` | the nodes to update. Roles: `changes`, `adds`, `removes`; `creates` only with the tie `test` |
| a check mark on each node | below |
| a mode: `with` or `after` | below |

"Crippled", as you put it. What a ripple cannot do:

| It cannot | Why |
|---|---|
| exist without its leaf; be moved to another parent; outlive it (dropping the leaf drops it) | it has no reason of its own |
| have children, or a ripple of its own | one level: the write, and what hangs on it |
| have reads of its own | it works from its leaf's |
| hold a node that does not hang on the leaf's node | the tie, checked (below) |
| be more than two for one leaf | at most one `with` and one `after` |

### With, or after

The one question that matters: **with the leaf's write done and the ripple not, does the code still pass its check?**

| | `mode = "with"` | `mode = "after"` |
|---|---|---|
| the answer is | **no**: nothing runs until both are done | **yes**: the ripple can wait |
| example | `charge_payment` now takes an order: every caller breaks | `charge_payment` accepts the order **and still** the amount: callers can move one by one |
| taken | with its leaf: `next` gives both, in one brief | by itself, when its leaf is in review or done. By the same agent or another |
| state | its leaf's. It has none of its own | its own: ready, doing, review, done |
| finished, checked, reviewed | with its leaf: one `finish`, one check, one review, the leaf's node on top and the ripple's groups under it | by itself: its own `finish`, its own review. The check is its leaf's unless it has one |
| handed over half done | with its leaf | by itself, and whoever takes it sees which nodes are done, **read from the code** |

Neither mode is a rule of its own ([`00`](00-one-rule.md) §8): `with` is *taken together*, as a step's leaves are, and the two
close as one; `after` is a need on its leaf.

`after` is the better plan whenever it is possible: the work can stop in the middle with the code still running, and the nodes can
be done in any order. What `plan` answers to a wide `with` ripple, and what the skill says before:

```
 instead of                                        make the change in steps that each pass
 2.3  ✎ charge_payment   takes the order           2.3  ✎ charge_payment   accepts the order and, for now, still the amount
 2.3↳ ripple · with      12 callers                2.3↳ ripple · after     12 callers pass the order
                                                   2.4  ✎ charge_payment   the amount is no longer accepted
```

When that cannot be done (a rename, a type that cannot be both), `with` is honest, and the ripple's `why` says so.

### The tie, and the three questions

What makes a node a side effect is that **it hangs on the leaf's node**. The tie says how, and the core checks it by text:

| `tie` | The node… | Checked |
|---|---|---|
| `caller` | calls the leaf's node | its text names that node |
| `test` | tests it | it is under a tests folder or its name starts with `test`, and its text names that node |
| `list` | lists it: a route table, a registry, `__all__`, a function that wires things up | its text names that node |
| `user` | uses it otherwise: imports it, takes it as a type | its text names that node |
| `helper` | was used only by the leaf's node, and is removed with it (a ripple node with the role `removes`) | the other way round: the leaf's node, before the change, names it |
| any other words | something the four do not cover | its text names that node |

"Names" is the node's own name as a whole word (for a quoted or a computed TypeScript name, `api."my-key"`, the text inside the quotes or brackets). **A ripple may say the word instead: `names = "body"`, or a list**: a ripple node is tied if it names any of them. It is for a change the code calls by another word than the node's name: the rename of the field `Post.body` changes the class `Post`, and its users say `post.body`. *Named in N other nodes*, in `plan`'s answer, searches the same word, and is a line, never a refusal. **Finding the ripple's nodes is the agent's job** (`vnoc grep <word> --names`); V-NOC proposing them from the code is after stop 2 ([`../build/05`](../build/05-phases-3-to-5.md)). It is cheap, it works in every language, and it is what the tie means. When the
leaf's node exists, the check is made when the plan is written. When the leaf creates its node, the check is made when the work is
finished: the lines added to the ripple's node name the new one.

Leaf, ripple, or another leaf? Three questions, in this order. The skill teaches them; the core checks the second and catches the
other two afterwards.

| # | Question | If the answer is |
|---|---|---|
| 1 | Does this node name the leaf's node (or will it)? | **no → another leaf.** It is not a side effect of this one |
| 2 | Would this change be made if the leaf's write were not? | **yes → another leaf.** It has a reason of its own |
| 3 | With the leaf's write done and this one not, does the check pass? | no → the ripple `with` · yes → the ripple `after` |

### The check marks

| Mark | Means | Comes from |
|---|---|---|
| `✓` | this node was changed on the branch since the ripple was taken | **read from the code** (as built, [`04`](04-drift-and-as-built.md) §4). Nobody ticks it |
| `○` | not yet | the same |
| `–` | not needed after all, with a line of why | said by the agent: `vnoc task skip <node> "passes an order already"`. The one mark that is typed, because the code cannot say "I looked, and it was fine" |

| Rule | Why |
|---|---|
| a mark is never typed as done | an agent that ticks a box has told you nothing. The code changed, or it did not |
| the count is on the card and the row: `7 of 12` | progress you can believe |
| finishing with a `○` left is not refused; the finish note says `ripple 11 of 12 · 1 not touched`, and review opens on that node | the same rule as a failing check: said loudly, never trapped |
| a node can be **added while working**: `vnoc task touch changes <node> --tie caller` on a ripple in hand | the list was a plan. The situation `left-the-plan` says whether that needs your yes |
| **the list is checked against the code again** when the ripple is taken, and when main moves under it: if more nodes name the leaf's node now than the list has, the situation `ripple-grew` names them | a caller that landed on main last night is not in a list written last week. Without this the merge breaks and nobody knew |

### What keeps it honest

How is an agent kept from putting everything into one of these?

| Net | When | What happens |
|---|---|---|
| **the tie is required and checked** | the plan is written | a node that does not name the leaf's node is the situation `untied`: by default the agent must say why (`ok = { untied = "…" }` on that node) or make it a leaf. The line is shown to you on the proposal |
| **a wide `with` must say why not `after`** | the plan is written | a `with` ripple of more than three nodes needs `ok = { wide-ripple = "<why it cannot be done in steps>" }`. Without it the plan is refused, with the picture above. The situation is `wide-ripple` |
| **the widest are shown first** | you look at the proposal | above Approve: the ripples with the most nodes, each with its `why`: `2.3↳ with · 12 (callers 9 · tests 2 · lists 1)`. Abuse is one glance |
| **a side effect outgrew the work** | the work is finished | as built counts changed lines per node. A ripple node with more changed lines than the leaf's node (and more than 20) is the situation `ripple-outgrew`, and review opens on it: *"`checkout_order` +80 −12 in the ripple of `charge_payment` +6 −2"* is two pieces of work |
| **forgetting is caught too** | the plan is written | for every `changes` and `removes`, `plan`'s answer says in how many other nodes that node is named: *"`charge_payment` is named in 12 other nodes; your ripple has 2: `vnoc grep 'charge_payment'`"* |

Every node of a ripple flags like any write: two units that touch two of the same callers meet on those two nodes and nowhere else.

### How it is shown

| Where | How |
|---|---|
| the tree | one row under its leaf: `2.3↳ ripple · with · 7 of 12`. Unfolded: the groups by tie |
| the panel | the leaf's panel has a RIPPLE part under TOUCHES: the groups, each node with its mark; more than three of a kind are folded to a count |
| the canvas | the leaf's node is a full card; the ripple's nodes are small cards joined to it by a line that carries the tie, each with its mark; past three of a kind they fold into one chip, `+9 callers · 6 ✓` |
| the board (later) | a `with` ripple is part of its leaf's card: `✎ charge_payment  ↳ 7/12`. An `after` ripple is its own small card |
| review | the same groups, each row with *as planned · not touched · skipped: why · +lines* |

## 5. The check

| Rule | Why |
|---|---|
| a check is one command, run from the root of the worktree: `pytest tests/test_checkout.py` | |
| **a check runs where it is written** (D9). A leaf with its own: at `finish`. A leaf without: it finishes *not checked*. A parent's: when it closes ([`00`](00-one-rule.md) §3), run by the agent that finished its last leaf | a parent's check cannot pass with half the leaves done, so a leaf does not borrow it |
| the result is kept in the log: the command, the exit code, the last 20 lines, the commit | review shows it without running anything |
| a failing check does not stop `finish`; the finish note says `check ✗` and review shows it first | an agent that cannot make it pass should hand back or ask, and the skill says so; the core does not trap it |
| running a check is running a command from a file that came by `git pull` one day: the same rule as a V-NOC playground (22.05), and VS Code's Workspace Trust | |

Next: [`02-ghosts-and-new-code.md`](02-ghosts-and-new-code.md)
