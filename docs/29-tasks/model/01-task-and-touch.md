# 29 · model 01. A task and a touch

```
task and touch
├── 1. the words
├── 2. a task, and its states
├── 3. a touch
│   ├── the role · the node · the description
│   ├── adds: a write that takes nothing away
│   ├── removes: a function, a file, a folder       the point, or clean-up · after what uses it
│   └── what a node is, in each language
├── 4. side effects are tasks            a parent, and one leaf for each write
└── 5. the check
```

The rule all of this follows is in [`00-one-rule.md`](00-one-rule.md): read that first. The brainstorm's `01-model.md` has the
longer text and the pictures; this file has what the first build needs.

## 1. The words

| Word | Meaning |
|---|---|
| **task** | a piece of work: a title, a description, one parent or none. With no children it is a **leaf** |
| **description** | one line: what the task does. Every task has one, its own or the one above it |
| **touch** | a line of a leaf: *this leaf creates / changes / adds to / removes / reads this node*. A leaf has one write, or none, and any number of reads |
| **ghost** | a node some leaf creates, that is not in the code where you are ([`02`](02-ghosts-and-new-code.md)) |
| **need** | this task cannot start before that one ([`03`](03-needs-flags-experiments.md)) |
| **flag** | two tasks meet on a node ([`03`](03-needs-flags-experiments.md)) |
| **drift** | the code under a task changed, and the task did not do it ([`04`](04-drift-and-as-built.md)) |
| **situation** | anything that may need someone to decide: two tasks that meet, code that moved, a quiet claim. It is a question the core asks, and it has a name and a family ([`05`](05-situations-and-settings.md)) |
| **close** | what happens to a task when its last child is finished: its check, its review, its commit ([`00`](00-one-rule.md) §3) |
| **claim** | who has a task now, and where it is worked. On any task; it covers everything under it ([`00`](00-one-rule.md) §4) |
| **log** | what was said and done about a task, in order |
| **check** | the command that proves a task |
| **kind** | your word for a task, with an icon and an instruction ([`00`](00-one-rule.md) §7) |
| **brief** | what you get for one id ([`../agents/02`](../agents/02-commands.md) §3) |

## 2. A task

| Has | Notes |
|---|---|
| an id | four letters and digits, made once: `k7f3`. What you give an agent. It grows to five or six only if a clash is ever met |
| a title, a description | a leaf's title may be empty: then it is its node's name. The description is one line; a task with none has the one above it |
| a parent, a place among its siblings | the number you read (`2.3`) is computed from the places |
| a state | below |
| touches | leaves only: one write, or none; reads, each with a why |
| a check | §5 |
| `kind`, labels | on any task. A kind is a word with a table in the settings: an icon, an instruction, and the lines it brings ([`00`](00-one-rule.md) §7). (What a planned node is, is `kind` inside its touch: `node-kind` in a plan file) |
| three lines | `commit`: commit here when it closes · `review = true`: review here when it closes · `branch`: the branch this work is meant for ([`00`](00-one-rule.md) §4) |
| `children` | how many children it may have, when not the project's two to five ([`00`](00-one-rule.md) §2) |
| `key` | a stable name of your choosing, shown in place of the number |
| documents | any number, with any names: a file in the task's own folder, a path in the repository, a page. One marked `always` reaches everything under the task ([`07`](07-plans-and-tasks.md) §4.4) |
| skills | names. Rules for one piece of work are a document marked `always`; rules that must last are notes on the code ([`09`](09-context-rules-skills.md)) |
| `experiment` | on any task: it and everything under it ([`03`](03-needs-flags-experiments.md) §5) |
| `[when]` | its own rows of the settings table, for it and everything under it ([`05`](05-situations-and-settings.md) §3) |
| `assigned` | who does it: `"you"`, or an agent's name ([`00`](00-one-rule.md) §2) |
| `no-code` | it writes no code ([`07`](07-plans-and-tasks.md) §4.2) |
| `[[reviewer]]` | the stages of a review, in order: `by = "command"` (with `run`) · `"you"` ([`08`](08-done-and-wrong.md) §6) |
| a claim, a log | [`../storage/02`](../storage/02-the-files.md) |

**The states.** What is stored and what is computed:

| Stored in `task.toml` | Computed from it |
|---|---|
| `draft`: a title and words, no children and no write yet, at any depth ([`07`](07-plans-and-tasks.md) §4.1). | |
| `proposed` | |
| `todo` | **ready** (its needs are met, nobody has it) · **waiting** (says for what) |
| `doing` (a claim, on it or above it) | **quiet** (no beat) · **needs you** (an open question in its log, or a situation set to `you` or `confirm`) |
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
| `todo` | `doing` | an agent, you | `next`, `take`: only when it is ready. Taking a parent takes every leaf under it as each becomes ready |
| `doing` | `review` | its holder | `finish` |
| `doing` | `todo` | its holder | `hand-back` (after your `stop`, too) |
| `doing` | `draft` | its holder | `hand-back --why too-big`: it must be split first ([`08`](08-done-and-wrong.md) §7) |
| `review` | `done` | its last reviewer ([`00`](00-one-rule.md) §3): a command, or you; the core, when no task above it or itself has `review` | `pass`, on it or on a task above it |
| `review`, `done` | `doing`, round + 1 | the agent that holds it or a task above it, you | `reopen`, `send-back`: not once it has landed |
| a `no-code` leaf: `todo` | `done` | whoever it is assigned to | `answer`, with a line |
| anything not landed | `dropped` | you | `drop` |
| `done` | *landed* (a mark, not a state) | nobody | read from the code |


## 3. A touch

```toml
description = "catch every error from charge_payment, not only a timeout"

[[touch]]
role = "changes"
node = "app/checkout.py::checkout_order"

[[touch]]
role = "reads"
node = "app/payments.py::charge_payment"
why  = "what it raises when the card is declined"
```

| Key | Is | Rule |
|---|---|---|
| `role` | `creates` · `changes` · **`adds`** · `removes` · `reads` · `about` | `adds` is below. `about` only on a draft: its scope |
| `node` | the node's address: `path::qualname`, or a path for a file or a folder (21.02's *location* form) | checked when written: the path is inside the project; for a role other than `creates`, the node is found now, or the touch is refused with what is near |
| `id` | the node's ID, when it has one | written by the core, not by the agent. With it a touch follows a rename, as a doc does. Without it a renamed node is *gone* ([`04`](04-drift-and-as-built.md)) |
| `kind` | `function` · `class` · `file` · `folder` | required for `creates` (there is no code to read it from); read from the index otherwise |
| `why` | **on a read only: one line, why this node's context is needed** | required on every read a plan writes ([`09`](09-context-rules-skills.md) §2). A write has none: what the leaf does to its node is the task's **description** (below) |
| `seen` | a hash of the node's lines when the touch was written | written by the core ([`04`](04-drift-and-as-built.md) §2) |
| `found` | `true` on a touch the core added from the code | [`04`](04-drift-and-as-built.md) §4 |
| `from` | on a read or a change of a node that is not in the code yet: the task that gives it | written by the core when a leaf creates the node; typed when only a draft will. With it the touch follows the node when its address changes ([`02`](02-ghosts-and-new-code.md) §1) |

### The description

One line on the task: what it does. For a leaf it is what the leaf does to its node. It is used in four places:

| Where | What it does there |
|---|---|
| a flag | *"both change `checkout_order`"* becomes *"A: refuse an unknown code before reserving · B: catch every error"*. You can often settle it from those two lines |
| a ghost | it is the ghost's description: what search finds it by, and what its dashed card says |
| the brief | `WRITE ✎ checkout_order · catch every error…`: the agent's job in one line |
| review | the planned description beside what was built |

| Rule | Why |
|---|---|
| **every task has one, at every level**: at most 120 characters, no line break. The top task has nothing above it: it has its own | a plan reads the same from the top to a leaf: a title, and one line |
| **a task with none has the one of the nearest task above it** ([`00`](00-one-rule.md) §7) | twelve leaves under *update all callers* are said once, on their parent. A leaf writes its own when it needs other words |
| a leaf's own description that only repeats the role or the name is refused: *"changes checkout_order"*, *"update function"* | the one text an agent will try to fill with nothing. The check is small: after dropping the role's word and the node's name, at least three words are left (`[tasks] description-min-words`) |
| it is the task's, not the node's | two leaves that change one node have two different reasons |
| changing it wakes a settled flag on that leaf's node: a changed plan is a new question | |

### Adds: a write that takes nothing away

A write that only adds is not a change, and two of them do not collide ([`03`](03-needs-flags-experiments.md) §4 has the whole story).

| Role | Mark | Means | Example |
|---|---|---|---|
| **adds** | `⊕` | the node exists; this leaf puts something more into it and **takes nothing away and changes nothing that is there** | a route added to a table · a line in `create_app` that registers a blueprint · a field added to a class · a name added to `__all__` · a case added to a list of handlers |

| Rule | Why |
|---|---|
| it is a write: a leaf's one write, like any other | |
| **two tasks that both add to one node do not collide the way two changes do**: neither has to wait, and the two additions are put together at the merge | [`03`](03-needs-flags-experiments.md) §4. It is the difference between "we both rewrite `checkout_order`" and "we both add a line to the route table" |
| a read of a node that another task adds to is **no flag** | what the reader read is still there. This removes the flag that would be raised most often and matter least (adding a field to `OrderRequest` while ten leaves read it) |
| **it is checked when built:** the node's old text must still be inside the new one, in order, with nothing missing (white space aside) | an agent cannot write `adds` everywhere to keep its plan quiet. When it took something away, the touch becomes `changes`, marked *said adds, changed*, and every flag it would have had is raised then ([`04`](04-drift-and-as-built.md) §4) |
| creating a node in a file that exists is an **implied `adds`** on that file (and on its class, for a method) | two tasks that each put a new function into one file meet on the file, mildly: the same case |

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

**It is a leaf, like any write**: `removes`, one node. Where it stands in the plan says what it is:

| | The removal is **the point** | The removal is **clean-up** |
|---|---|---|
| example | "drop the old discount lookup" · "delete the legacy exporter" | `checkout_order` no longer needs `_round_half`, and nothing else used it · the test of a function that is gone |
| it is | a leaf where the plan puts it | a leaf beside the one that caused it, under the same parent |
| when | **last**: after every open task that still reads or changes the node | after the leaf that stopped using it |
| what uses it | must be dealt with **by this plan**: changed by an earlier leaf, and the removal waits for that leaf | it had one user, the leaf's node. That is what makes it clean-up |

| Rule | Why |
|---|---|
| **a removal waits for every open task that reads or changes the node, or that changes a node that names it** (the caller that stops calling it). A task that **removes** a node naming it is no wait: that caller goes too, and two removals that name each other have no order between them; and `plan` refuses an order that says otherwise. *Names* is by name (§4): a node of the same name elsewhere can add a wait, and that is accepted | a need on what is used ([`03`](03-needs-flags-experiments.md) §1): this is the "after" |
| **which names are searched**: a removed function or class, by its own name; a removed file or folder, by the names of the functions and classes at its top. **A method, a nested function or class, a member of an object (`web/api.ts::routes."/posts"`), or a second definition (`f#2`) is never searched**, removed alone or with what holds it. Its callers are left to the leaf's check. A planner who wants the order says it: a `reads` on the removed method in the caller's leaf makes the removal wait (the rule above) | a method is called through a variable (`store.get(…)`): its bare name finds what is not a use (in Miniblog, `get` is named in 8 nodes, one of them a TypeScript getter, `get word()`), and its full name (`MemoryStore.get`) finds nothing. A wrong wait, or a refused plan, from a word like `get` costs more than the caller the check catches |
| **the callers of a removed node are changed before it, under a parent that has the check** | callers that still call a function that is gone do not run. The check is on the parent, and runs once, when both are done (§4) |
| **still used?** For every `removes`, `plan` looks for the nodes that name it, by the names above. Each must be changed by this plan before the removal. One that is not is the situation `still-used`: *"`find_discount` is still named in `app/api.py::lookup`, which nothing here changes"* | a deletion that forgets a user is the plan most likely to break the build. The agent must deal with it, or say why it is not a use (a comment, a string, a name that only looks the same) |
| it is looked at **again when the removal is taken**, and when main moves under it: *"since this was planned, 1 more node names it"* | a caller that landed last night ([`06`](06-edge-cases.md) A4) |
| **removing a file or a folder removes everything in it.** Each node inside is removed too, without a touch of its own; a leaf of the same plan that writes a node in there afterwards is refused, and one that writes it before is warned about: *"2.1 changes a function in a file that 3.4 removes"* | "touching a folder means all of it". And work on something about to be deleted is usually a mistake in the plan |
| a file or folder is removed **after what it holds stops being used**, by the same rule one level up | |
| **in two places**: another task, worked in another place, that reads, changes or adds to a node this one removes is *used while removed*, and that question is always yours ([`05`](05-situations-and-settings.md) §2). Two tasks that both remove one node are no flag: the second finds it gone, and its leaf is *nothing to do* | the first is the flag that breaks code. The second is two people throwing away the same thing |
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

## 4. Side effects are tasks

**A leaf writes one node.** What else must change because of it is more leaves: **one small leaf for each write, under a parent
that says what they are.** There is no second kind of task for it.

```
 2.3    charge_payment takes the order           check: pytest tests/test_payments.py · commit        ◐ 8 of 13
 2.3.1  ✎ charge_payment                         takes the order, not the amount                      ✓
 2.3.2  update all callers             list      everyone who calls charge_payment passes the order   ◐ 7 of 12
        ✓ checkout_order   ✓ retry_charge   ✓ refund_order   ○ capture_later   – void_order   +7  ▸
```

| Rule | Why |
|---|---|
| **each write is a leaf, however small**: a caller that changes two lines is a leaf | a task is a task. One rule for a write means one path in the code, and nothing to learn twice |
| **the parent says what its leaves are**: its title and its description (*update all callers* · *everyone who calls charge_payment passes the order*). A leaf under it needs no line of its own ([`00`](00-one-rule.md) §7) | twelve leaves cost twelve addresses to write, and no more |
| **a parent that is a plain list has the kind `list`**: it may have any number of children ([`00`](00-one-rule.md) §2) | a list of callers is not a branch of the plan to be grouped by five |
| **when the code does not run until all of it is done, the check is on the parent above both**, and none is on the leaves: it runs once, when that parent closes ([`00`](00-one-rule.md) §3). Whoever takes that parent takes all of it | a parent's check cannot pass with half its leaves done (§5) |
| **when each piece can stand alone, each has its own check, or needs the one before it** | the work can stop in the middle with the code still running |

The second way is the better plan whenever it is possible. What the skill says, and what `plan` answers to a parent with many
leaves and one check:

```
 instead of                                          make the change in pieces that each pass
 2.3    charge_payment takes the order               2.3  ✎ charge_payment   accepts the order and, for now, still the amount
 2.3.1  ✎ charge_payment                             2.4  update all callers                12 leaves, in any order
 2.3.2  update all callers      12 leaves            2.5  ✎ charge_payment   the amount is no longer accepted
```

### Done is read from the code

| Mark | Means | Comes from |
|---|---|---|
| `✓` | this leaf's node was changed where the leaf is worked, since it was taken | **read from the code** (as built, [`04`](04-drift-and-as-built.md) §4). Nobody ticks it |
| `○` | not yet | the same |
| `–` | not needed after all, with a line of why | said by the agent: `vnoc task finish --nothing "passes an order already"`. The one mark that is typed, because the code cannot say "I looked, and it was fine" |

| Rule | Why |
|---|---|
| the count is on the parent's row: `7 of 12`, added up like everything a parent shows | progress you can believe |
| a leaf can be **added while working**, under the parent in hand: the situation `left-the-plan` says whether that needs your yes | the list was a plan |

### What keeps it complete

| Net | When | What happens |
|---|---|---|
| **forgetting is caught** | the plan is written | for every `changes` and `removes`, `plan`'s answer says in how many other nodes that node is named, and how many of them have a leaf in this plan: *"`charge_payment` is named in 12 other nodes; 2 have a leaf here: `vnoc grep 'charge_payment' --names`"*. A line, never a refusal |
| **the code moved since** | the parent is taken, and when main moves under it | the same count, again: *"since this was planned, 1 more node names it"* |
| **a small piece outgrew the work** | the work is finished | as built shows each leaf's changed lines beside its plan; review opens on the largest |
| **a write nobody planned** | the work is finished | `not-in-plan`, as for any task ([`04`](04-drift-and-as-built.md) §3) |

*Names* is the node's own name as a whole word (for a quoted or a computed TypeScript name, `api."my-key"`, the text inside the
quotes or brackets). **Finding the nodes is the agent's job** (`vnoc grep <word> --names`): it is cheap, it works in every
language, and it leaves out the ones that only look the same.

## 5. The check

| Rule | Why |
|---|---|
| a check is one command, run from the root of the worktree: `pytest tests/test_checkout.py` | |
| **a check runs where it is written** (D9). A leaf with its own: at `finish`. A leaf without: it finishes *not checked*. A parent's: when it closes ([`00`](00-one-rule.md) §3), run by the agent that finished its last leaf | a parent's check cannot pass with half the leaves done, so a leaf does not borrow it |
| the result is kept in the log: the command, the exit code, the last 20 lines, the commit | review shows it without running anything |
| a failing check does not stop `finish`; the finish note says `check ✗` and review shows it first | an agent that cannot make it pass should hand back or ask, and the skill says so; the core does not trap it |
| running a check is running a command from a file that came by `git pull` one day: the same rule as a V-NOC playground (22.05), and VS Code's Workspace Trust | |

Next: [`02-ghosts-and-new-code.md`](02-ghosts-and-new-code.md)
