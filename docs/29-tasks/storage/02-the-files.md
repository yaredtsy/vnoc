# 29 · storage 02. The files

```
the files
├── 1. the layout
├── 2. task.toml
├── 3. documents               any files in a task's folder, any names
├── 4. log.jsonl               the records
├── 5. the store's own files   store.toml · rev · lock · journal.json · answers.jsonl · settings.toml · beats/ · news/ · checked/ · trash/
├── 6. who works, and on what  a session, its name, the task it holds
└── 7. rules for every file
```

> **This file says the formats and commands as the code has them today.** The model was made smaller on 2026-12-19
> ([`../model/00`](../model/00-one-rule.md)): no `unit`, `step`, ripple or `type`; `description` in place of a write's `why`;
> documents with any names; kinds. The forms after it are in [`../build/06`](../build/06-the-one-rule-again.md) §4, and each of its
> steps (FR1 – FR8) changes this file together with the code: the tests read the examples here.

## 1. The layout

```
<store>/                                  = <git common folder>/vnoc/tasks/      (01 §2)
├── store.toml                            format = 1
├── rev                                   a number. Every write adds one. What a watcher looks at
├── lock                                  held for the milliseconds of one write
├── journal.json                          the change being written, whole; there only while a write runs, or after a crash
├── settings.toml                         this clone's settings                   (model/05 §3)
├── answers.jsonl                         every answer to a flag, lines only added
├── names.toml                            each agent session's name: its session id → `claude-A`   (§6)
├── tasks/
│   ├── k2b0/                             one folder per task, all in one flat list
│   │   ├── task.toml                     what it is: fields, touches
│   │   ├── plan.md  spec.md  notes.md …  its documents: any files, any names (§3)
│   │   └── log.jsonl                     what happened, lines only added
│   └── k7f3/
│       └── …
├── sessions/<session id>                 one small file for a session of an agent's program   (§5)
├── beats/k7f3                            an empty file; its changed-time is the last beat
├── news/<hash of a name>                 what that name was last told of others' changes      (§5)
├── checked/k7f3.json                     the last drift check of that task, with what it read   (model/04 §5)
└── trash/20261201T101502_k9d1/           a deleted task and everything under it, restorable
```

- **Flat.** A task's folder is its id. Its parent is a line in its own `task.toml` (as tours'
  "flat, with id chains"). The tree is built in memory. Moving a task under another parent changes one line of one file.
- **The folder is the list.** No index file: every folder under `tasks/` that holds a `task.toml` is a task.
- Ids are four characters of `0-9a-z` without `l`, `o`, `i`, `u` (no word, no look-alike), five or six only after a clash, made by
  the core, checked against the folder, never reused. `vnoc task show k7` works when one id starts so.

## 2. `task.toml`

A leaf:

```toml
# <store>/tasks/k7f3/task.toml
id          = "k7f3"                  # repeats the folder's name; the folder wins
title       = ""                      # empty on a leaf: its main node's name is shown
description = "catch every error from charge_payment, not only a timeout"   # one line: what the task does. A write has no why of its own: this is it
parent      = "k2b0"
place       = 1.0                     # among its siblings. Between two: their middle
state       = "doing"                 # draft · proposed · todo · doing · review · done · dropped
check       = "pytest tests/test_checkout.py"
# commit = "checkout: catch every payment error"    # on any task: commit here when it is done (model/04 §6)
made        = 2026-12-01T09:02:00Z
by          = "you"                   # or "claude-A via you"

[claim]                               # only while someone has it
who      = "claude-D"
via      = "yared"
since    = 2026-12-01T10:40:00Z

[[touch]]
role = "changes"
node = "app/checkout.py::checkout_order"
id   = "0Q8V5W4T2F7KX9M3B6D1RZ4H7K"   # when the node has an ID
seen = "5d20a1c47be093f2"

[[touch]]
role = "reads"
node = "app/payments.py::charge_payment"
why  = "what it raises when the card is declined"
seen = "91c4e07a3d58b2c6"

[[touch]]
role = "reads"
node = "app/discounts.py::find_discount"
why  = "to look the code up"
from = "k3d8"                         # not in the code yet: the task that gives it (model/02 §1)

[[touch]]
role  = "changes"
node  = "app/checkout.py::cancel_checkout"
found = true                          # added by the core from the branch (model/04 §4)
```

**`description`** is one line of at most 120 characters, on any task: what it does. A task with none has the one of the nearest task above it
([`../model/00`](../model/00-one-rule.md) §7); a top task has its own. A `why` belongs to a read.

A leaf that was handed back as too big is a draft again, and its write is its scope, and nothing more
([`../model/07`](../model/07-plans-and-tasks.md) §4.1):

```toml
[[touch]]
role = "about"
node = "blog/api/posts.py::create_post"
```

A side effect is a task ([`../model/01`](../model/01-task-and-touch.md) §4): a plain parent with one leaf for each write (more than five is said, `wide`, never refused), the forms of
[`../build/06`](../build/06-the-one-rule-again.md) §4. The core makes no task: a new file or folder that no task creates has none, and the first leaf that writes into it makes it ([`../model/02`](../model/02-ghosts-and-new-code.md) §2); a plan that wants a task for it writes a leaf with `creates`, like any other.

A task with no `state` (written by hand) is read as `proposed`: it waits for your approval.

The mark ([`../model/00`](../model/00-one-rule.md) §4) is one line on any task: `commit = "<message>"` (commit here when it closes). A claim is on any task, and holds for everything under it (TK7).

A task has documents ([`../model/07`](../model/07-plans-and-tasks.md) §4.4): none, one or many. A `[[doc]]` is **one of three**: a `file` in the task's own folder, a `path` in the repository, or a `url` outside it; it may have a `name` (what a `docs` pointer calls it), a `why` and `always = true` (it reaches everything under the task). A `.md` file in the task's folder is a document with no line at all, and so is an `.html` file, **a page for people** ([`../model/07`](../model/07-plans-and-tasks.md) §4.4): a brief names it and never prints it, and on screen it opens in a tab of its own, its scripts running in a sandboxed frame. A line is for what a file needs said, for a file that is neither, and for a place: **a task's own documents are in the order of its `[[doc]]` lines, and the files with no line come after them, the pages first, then `plan.md`, then by name** (`edit <id> --doc <name> --at <n>` writes the lines that make an order; a line that says nothing but its file is kept only where a file with no line would not come in that place). A task may have `home` (a folder its documents' paths are read from) and `docs` (the names it points at, of the tasks above it). A task's brief has its own files, the files above it marked `always`, and the paths and pages it names ([`../model/07`](../model/07-plans-and-tasks.md) §4.4):

```toml
[[doc]]
file = "spec.md"                           # a file in this task's folder: printed in its brief (a `.md` file needs no line, nor an `.html` page)

[[doc]]
file   = "conventions.md"
always = true                              # it reaches everything under this task: rules for one piece of work are such a file

[[doc]]
file = "likes-flow.html"                   # an `.html` file is a page for people: a document with no line, as a `.md` file is. Named in the brief, never printed; on screen, Open shows it in a tab
why  = "how a like gets from the post to the feed"

[[doc]]
file = "scratch.txt"                       # a file that is neither `.md` nor `.html` is a document when a line says so
why  = "what was tried first"

[[doc]]
path = "docs/payments/webhooks.md"         # in the repository: named, with its why, never printed
why  = "the events we must handle, and their order"

[[doc]]
url  = "https://docs.example.com/api/webhooks"
why  = "the provider's own list of events"
```

A task that writes no code says so, and who does it is a line of its own ([`../model/07`](../model/07-plans-and-tasks.md) §4.2). `no-code = true` and `assigned` are on any task and hold for everything under it, the nearest winning ([`../model/00`](../model/00-one-rule.md) §7); `no-code = false` on a task under one that says `true` says this one writes. With `options = ["…", "…"]` a `no-code` task is a question. A leaf with no write and no `no-code`, its own or from above, is a draft:

```toml
# <store>/tasks/k9m2/task.toml         a question: it is in Your turn, because it is assigned to you
id          = "k9m2"
title       = "Which store do likes live in?"
description = "decide where a like is kept, before the leaves that write it are taken"
parent      = "k2b0"
place       = 2.0
state       = "todo"
no-code     = true                     # it writes no code
assigned    = "you"                    # who does it: "you", or an agent's name
options     = ["a table of the database", "a file of the repository"]
```

`kind` on a task is your word for it (feature, bug). `kind` inside a `[[touch]]` is what a planned node is. The word is a table in the project's own `.vnoc/vnoc.toml`, `[tasks.kind.<name>]`: an `icon`, a `description`, an `instruction` (printed in the brief of the task and of everything under it) and any line a task may have, read as if they were written on the task, under the task's own. A word with no table is kept, with a plain icon, and brings nothing ([`../build/06`](../build/06-the-one-rule-again.md) FR6).

A task that mends something that has landed says so: `fixes = "k7f3"` ([`../model/08`](../model/08-done-and-wrong.md) §3).

Any task may have `kind = "bug"`, `[labels]`, and needs given by hand; so may `review`, `branch`, `children`, `assigned`, `no-code`, `[lead]`, `[[reviewer]]`, `[when]`, `experiment = true` and `due` may be on any task: they hold for it and everything under it ([`../model/00`](../model/00-one-rule.md) §7):

```toml
kind     = "bug"            # its table in .vnoc/vnoc.toml: an icon, an instruction, and lines of its own
due      = "2026-12-20"      # when it must be done: a day, no time (below)
assigned = "claude"          # who does it, and everything under it that says nothing else
review   = true              # reviewed when it closes (a kind may bring it: `feature` and `bug` do); `false` here says this one is not
branch   = "fix-stock-leak"  # the branch this work is meant for: shown in the brief, and nothing more
children = { max = 9 }       # how many children it may have before `plan` says so (`wide`, `single`): `{ min, max }`, either alone (the side left out is the next line's), or "any" for a plain list

[lead]                     # the agent that speaks for this task and what is under it   (model/07 §4.5)
agent = "claude"
model = "opus"

[[reviewer]]               # the stages of its review, in order   (model/08 §6). None written: one stage, by = "you"
by  = "command"            # reviewer = [] : no review
run = "ruff check && pytest -q"

[[reviewer]]
by    = "agent"
agent = "claude"
model = "opus"

[[reviewer]]
by = "you"

[labels]
area = "checkout"

[when]                                # this task's own rows of the settings table
gone = "you"

[[need]]                              # only needs typed by hand or made by an answer. Computed ones are never written
task = "k1a2"
why  = "legal has to say yes first"
from = "you"                          # or "answer:f12"
```

| Rule | Why |
|---|---|
| written with `toml_edit`: keys V-NOC does not know are kept, comments too | rule 1 of `04-storage/01` §5; a newer V-NOC and an older one can share a store |
| rewritten whole, atomically, under the lock, for every change | small file; `write_atomic` |
| **not** in it: the number `2.3`, ready, waiting, quiet, flags, computed needs, a parent's anything, the beat | computed. The beat changes every minute and would rewrite the file for nothing |
| times are UTC | |

**`due = "2026-12-20"`**: when the task must be done, a day with no time. It is typed (D53): in the plan file, approved with the plan, or by
you with `edit --due <date>`; `--due none` removes it; a value that is not a day is refused; each change is the note `edit` writes. The
nearest `due` above a task holds for it ([`../model/00`](../model/00-one-rule.md) §7). Computed from it, never
stored: **late** (today, the machine's local day, is past the date, and the task is not done; a done task is never late) and **due
soon** (within 7 days). A child due after its parent is a quiet mark on the child, *due after <parent> (<date>)*, never a refusal. A
date makes nothing wait and does not change the order `next` gives.

## 3. Documents

A task's folder holds its documents: plain files, with any names (`plan.md`, `spec.md`, `notes.md`, `conventions.md`). No name means anything: a plan can be its own rules, one person keeps one file, another keeps a spec, a plan and notes. Every `.md` file and every `.html` file in the folder is a document with no line needed; any other file is one when a `[[doc]]` names it (§2). An `.html` file is a page for people: whoever writes it, an agent too, writes it as any file (`edit --doc page.html --file <from>`); a `path` that ends in `.html` is a page too, and a `url` never is. The store keeps two other files there, `task.toml` and `log.jsonl`, and a document cannot have those names. A document's name is a file name: it has no folder in it.

Plain markdown, yours or the agent's. No frontmatter: a document is opened in an editor tab and edited as a file. A leaf's `plan.md` can be two lines; it can be missing (then the leaf is its description). A plan file an agent sends ([`../agents/02`](../agents/02-commands.md) §4) puts each task's `plan` text in `plan.md`, and each `[[task.doc]]` that has a `text` in the file its `name` says.

A document marked `always` holds for everything under its task, adding up down the plan: **a rule for one piece of work is such a document** ([`../model/09`](../model/09-context-rules-skills.md) §4). A task may also name skills: `skills = ["db-migrations"]`. Rules that must outlive the work are not documents of a task: they are notes on the code, tagged `rule` ([`../model/09`](../model/09-context-rules-skills.md) §3).

## 4. `log.jsonl`

One JSON record per line; lines are only added. The same kind of file as a tour (tours D2), read the same way: replayed, with a
record of a `type` the reader does not know skipped.

Every record has: `type` · `id` (`e1`, `e2`…, per task, never reused; in `answers.jsonl`: `q1`, `q2`…, per store) · `by` · `at`. Then its own keys.

| Key | Is |
|---|---|
| `by` | whose act it was: `you`, an agent's name (`claude-D`), or `vnoc` when the core did it by itself (a hash taken again, a recheck) |
| `at` | UTC, to the second: `2026-12-01T10:44:00Z` |
| a commit (`finish`, `passed`) | the full hash, 40 characters. With no git it is absent |
| a hash of a node (`seen`, `passed`) | the tours' hash (`tours/hash.rs`): 16 hexadecimal characters |
| a task (`with`, `a`, `b`, `while`, `because.task`) | its id |
| a record (`on`, `upto`) | its id: `e7` |
| a number (`round`, `pick`, `exit`) | a JSON number |

A `?` marks a key that may be absent; an absent key is not written. The keys are written in the order of this table: `type`, `id`,
`by`, `at`, then the record's own keys in the order of its row.

| `type` | Written by | Its keys | Means |
|---|---|---|---|
| **`made`** | the core | `how`: `plan` \| `add` | the first line |
| **`note`** | anyone | `text` · `command`? · `result`? | a line said; or what was just done, the command, and what came of it |
| **`state`** | the core | `from` · `to` · `why`? | every change of the stored state: approved, taken, finished, passed, dropped |
| **`claim`** | the core | `who` | taken |
| **`release`** | the core | `how`: `finish` \| `hand-back` \| `taken-over` \| `stopped` | let go |
| **`ask`** | an agent | `text` · `options`?: [text…] · `pick`?: a number from 1 · `why` · `kind`: `question` \| `approval` | a question, open. With no options there is no pick |
| **`answer`** | you, an agent, or the core alone | `q`: what is answered, one object with one shape in both files: `on` (the id of an `ask` record), or `name` · `node`? · `with`? (a question the core asks: a meeting, a drift, any situation; `with` is the other task) · `a` · `b` (the two tasks of a meeting between two units: in `answers.jsonl` only, never `with` there; `a` is the one whose id sorts first) · `option`?: a word, for a question the core asks · `pick`?: a number, for an `ask`, as its `pick` · `text`? · `title`? · `description`?: {`was`, `now`} · `why`? · `state`: `proposed` \| `answered` \| `reopened` | the one record for every answer ([`../model/00`](../model/00-one-rule.md) §6). A question the core asks is computed and not stored; its answer is. `proposed`: an agent's pick that waits for you (`confirm`). An answer has `option` or `pick`, never both; neither, when it is words (`text`) or `reopened`. **A proposal of a change to the plan** is one too: `name` is `renamed` (`node`: the address now, `text`: the new one) or `replanned` (`title`, `description`: what each was when it was written, and what it would be; an empty description is none). Your yes is a second `answer` with `option: yes`; your no is a `sent-back` whose `on` is the proposal |
| **`finish`** | whoever finishes a leaf; `vnoc`, on a task with subtasks that closes | `round` · `changed`? · `left-out`? · `unexpected`? · `nothing`? · `check`?: {`command`, `exit`, `tail`} · `commit`? | the finish note. `nothing` is the why of `finish --nothing`: then `changed`, `left-out` and `unexpected` are absent. `round` is always written, from 1. `check` is absent when the leaf has no check. `tail` is one text: the last lines of the check's output. `commit` is the worktree's commit when `finish` ran (the agent commits after, when the answer tells it to). `finish` does not write it yet: nothing reads it, and whoever first does adds it. A task with subtasks that closes has `round` and `check`? and no more |
| **`handoff`** | an agent, or the core alone | `why`: `out-of-context` \| `out-of-time` \| `stopped` \| `taken-over` \| `too-big` \| `waiting` · `next`? · `tried`? · `watch-out`? | the written half of the handoff note. With no words: the three are absent, and the note says *no words from …* |
| **`sent-back`** | you | `on` · `text` · `instead`? | [`../model/05`](../model/05-situations-and-settings.md) §5 |
| **`touch`** | the core | `how`: `added` \| `changed` \| `removed` \| `found` · `touch`: {the keys of a `[[touch]]`, in the order of [`../model/01`](../model/01-task-and-touch.md) §3's table, then `ok`} | the plan changed while working |
| **`seen`** | the core | `node` · `was` · `now` | a touch's hash taken again |
| **`passed`** | the core | `nodes`: [{`node`, `hash`}] · `commit`? | your pass, and what each node looked like |
| **`reopen`** | an agent, you, or the core alone | `round` · `why` · `how`: `said` \| `noticed` \| `sent-back` · `while`? (the leaf that was in hand) · `replan`?: {`was`, `now`}, the why before and now · `undo`?: `true`, only when true | a finished leaf is worked again ([`../model/08`](../model/08-done-and-wrong.md) §4). `finish` carries the `round` it closes, always, from 1 |
| **`recheck`** | the core | `because`: {`task`, `round`}, the leaf and round that changed something · `command` · `exit` · `tail` | a finished leaf's check, run again |
| **`read`** | the core | `upto` | the holder has read the log up to that record (the inbox, [`../agents/01`](../agents/01-reaching-the-agent.md) §2) |

One line of each type, as it is written, from the log of the leaf `k7f3` (`answers.jsonl`'s line is in §5):

```json
{"type":"made","id":"e1","by":"claude-A","at":"2026-12-01T09:02:00Z","how":"plan"}
{"type":"state","id":"e2","by":"you","at":"2026-12-01T09:30:00Z","from":"proposed","to":"todo","why":"approved with Add discount codes"}
{"type":"claim","id":"e3","by":"claude-D","at":"2026-12-01T10:40:00Z","who":"claude-D"}
{"type":"note","id":"e4","by":"claude-D","at":"2026-12-01T10:41:12Z","text":"a declined card raises CardDeclined, not PaymentError","command":"pytest tests/test_checkout.py -k declined","result":"1 failed: CardDeclined not caught"}
{"type":"touch","id":"e5","by":"claude-D","at":"2026-12-01T10:41:30Z","how":"added","touch":{"role":"reads","node":"app/payments.py::CardDeclined","why":"which errors a declined card raises"}}
{"type":"seen","id":"e6","by":"vnoc","at":"2026-12-01T10:41:30Z","node":"app/checkout.py::checkout_order","was":"5d20a1c47be093f2","now":"7f03b2d9e41ca658"}
{"type":"ask","id":"e7","by":"claude-D","at":"2026-12-01T10:42:00Z","text":"a declined card: cancel the order, or keep it open for a retry?","options":["cancel it","keep it open"],"pick":1,"why":"a kept order holds its stock","kind":"question"}
{"type":"answer","id":"e8","by":"you","at":"2026-12-01T10:43:05Z","q":{"on":"e7"},"pick":1,"why":"the stock must go back","state":"answered"}
{"type":"read","id":"e9","by":"claude-D","at":"2026-12-01T10:43:20Z","upto":"e8"}
{"type":"finish","id":"e10","by":"claude-D","at":"2026-12-01T10:58:44Z","round":1,"changed":"checkout_order catches every payment error and cancels the order","left-out":"no retry on a timeout","unexpected":"charge_payment raises two kinds of error","check":{"command":"pytest tests/test_checkout.py","exit":0,"tail":"3 passed in 0.41s"},"commit":"c41e7a92d05b3f8e1a6c9d2b4f7e0a3c5d8b1e69"}
{"type":"release","id":"e11","by":"claude-D","at":"2026-12-01T10:58:44Z","how":"finish"}
{"type":"sent-back","id":"e12","by":"you","at":"2026-12-01T11:20:00Z","on":"e10","text":"Cancel the order in a finally, not in each except."}
{"type":"reopen","id":"e13","by":"you","at":"2026-12-01T11:20:00Z","round":2,"why":"Cancel the order in a finally, not in each except.","how":"sent-back"}
{"type":"handoff","id":"e14","by":"claude-D","at":"2026-12-01T11:35:10Z","why":"out-of-context","next":"move the cancel into a finally","tried":"one except per error","watch-out":"refund_order also cancels"}
{"type":"recheck","id":"e15","by":"vnoc","at":"2026-12-01T12:05:00Z","because":{"task":"k4c1","round":1},"command":"pytest tests/test_checkout.py","exit":1,"tail":"1 failed: test_cancel_on_error"}
{"type":"passed","id":"e16","by":"you","at":"2026-12-01T14:10:00Z","nodes":[{"node":"app/checkout.py::checkout_order","hash":"a19c4e7b20d5f386"}],"commit":"c41e7a92d05b3f8e1a6c9d2b4f7e0a3c5d8b1e69"}
```

| Rule | Why |
|---|---|
| keys in a fixed order, no white space, `\n` at the end | as a tour's lines: two writers give the same bytes for the same record |
| a broken line in the middle is one problem; the rest is read. A last line with no `\n` is not read yet | a writer was killed mid-line |
| the read half of a handoff, the times, "handed over 2", *Your turn* are **not** records | computed from these |
| the log of a parent holds its own records only | a parent's log stays a page |

## 5. The store's own files

| File | Is | Rule |
|---|---|---|
| `store.toml` | `format = 1` | the one version gate. A bigger number: the store is read-only, and every write says why |
| `rev` | a number as text | `+1` on every write, inside the lock. A reader that kept a number knows in one read whether to load again. The extension watches this one file. A one-line write that crashes between its line and `rev` leaves `rev` one behind: a watcher sees that line at the next write |
| `lock` | an empty file | held open for one write (`userdata/lock.rs`'s way: a crash never leaves it stale). On its own file, not on a task's: on Windows a lock on a file stops others reading it. **Checked** (TK0 check 3, below): `rev` is written inside it; wait up to 5 s, trying every 5 ms (as `ToursLock`) |
| `answers.jsonl` | every answer to a question that is **between two tasks** (a meeting of two tasks) | the same `answer` record as in a task's log, with both tasks in `q`: `{"type":"answer","id":"q12","by":"you","at":"2026-12-01T10:50:00Z","q":{"name":"both-change","node":"app/checkout.py::checkout_order","a":"k4c1","b":"k7f3"},"option":"a-first","why":"refuse a bad code before catching errors","state":"answered"}` · `option` is `a-first` · `b-first` · `no-effect` · `at-merge` (parked); you type `first <id>`, and the core writes `a-first` or `b-first` · later lines for the same question (`reopened`, a new answer) win. A question's identity is its name, its node and its two leaves |
| `settings.toml` | this clone's settings | [`../model/05`](../model/05-situations-and-settings.md) §3. Its keys have no `[tasks]` above them: `children`, `check-timeout`, and `[hooks]` (the project's are `[tasks]` and `[tasks.hooks]` in `.vnoc/vnoc.toml`) |
| `sessions/<session id>` | a session of an agent's program: `process` (its `CLAUDE_PID`, when it tells one), `started` (seconds, UTC), `reminded` (the leaves the reminder of `stop` was said for) | written by `vnoc task hook` at every `session-start`, before anything is said, and by `stop` when it reminds; no lock and no `rev`. A session id with anything but letters, digits and `-` is no file. A file not written for 30 days goes at a `session-start`. It is how a cleared session finds its name (§6) |
| `beats/<id>` | an empty file per claimed task | its changed-time is the last beat: an edit by the session that holds the task (`vnoc task hook edited`). One for a claim, whichever leaf is started. Written with no lock and no `rev`: it is not a change of the plan. It is read only beside a claim, so one left from an earlier claim says nothing and is not removed. **When a holder last moved** is the latest of the claim's `since`, the last record it wrote on that task or under it, and the beat |
| `news/<hash>` | what one name was last told (`vnoc task hook`, `next`, `take`, `finish`; [`../agents/02`](../agents/02-commands.md) §1.2): `name`, `held`, `started`, and a table `[task.<id>]` for each task of the part: `under` (its parent then), `number`, `title`, `last` (the number of the last entry of its log), `dropped`. One file for a name; the file's name is the 16 characters of `tours/hash.rs` of the name, which may be any text, and `name` inside is compared | TOML, written whole, with no lock and no `rev`: it is no change of the plan. A file that cannot be read, or holds another name, is as none: nothing is told, and it is written |
| `checked/<id>.json` | the last drift check | what was found, and the size and changed-time of each file it read. Deleted freely: it is a cache |
| `journal.json` | the whole of one change, written before it is applied | written atomically; **its rename is the moment the change counts**; deleted once the change is applied. Whoever opens the store and finds one (a reader too) takes the lock and finishes it first, so a crash leaves all of a change or none ([`../model/00`](../model/00-one-rule.md) §8, S6). Its form is `store.rs`'s own: it never outlives a write. A change that only adds one line to one log has none. When the disk fails after the rename, the command reports the error and the change still counts: the next open finishes it. A journal that cannot be read: a read gives one problem and reads the store as it is; a write is refused (*delete it to give the write up*). In a store of a newer `format` it is left to the version that made it. A temporary file a crash left before the rename (`.journal.json.tmp-…`) was never a change: the next writer deletes it under the lock (TK5) |
| `trash/` | deleted tasks | **Delete** moves a task's folders here with a `trashed.toml` (`id`: the task · `at`: when, UTC · `tasks`: every task of the entry, the task first); restore moves them back and never overwrites. Nothing is deleted without your click on *Empty trash* (the rule of `.vnoc/local/trash/`) |

**Checked: two writers and a reader** (TK0 check 3, `tasks_checks race <dir>`, release build, macOS arm64, 2026-12-09). Two copies of the
program, each 200 times: take the lock (the loop of `userdata/lock.rs`), rewrite one `task.toml` of 8 touches atomically (temporary
file, `sync_all`, rename), add one line to one `log.jsonl`, add one to `rev` (read, +1, atomic write). A third process read `rev`, then
`task.toml`, then `log.jsonl`, with no lock, in a loop (7,700 – 9,400 reads in each run).

| Configuration | Runs | Found |
|---|---|---|
| retry 50 ms (`WriteLock`), `rev` inside the lock | 5 | every run: 400 whole lines, 400 distinct, `rev` = 400 |
| retry 5 ms (`ToursLock`), `rev` inside the lock | 5 | every run: the same |
| retry 5 ms, `rev` written **after** the lock is let go | 5 | **`rev` 399 in two of the five runs**: an increment lost; the others 400 (a debug build lost six once, 394) |

In all 15 runs the reader had **no failed read, no half `task.toml`, no broken or unfinished line, `rev` never went backwards and was
never ahead of the log** (read first, so a reader that sees `rev = n` finds at least `n` lines). So: **`rev` is written inside the lock**
(the answer to *whether rev is inside the lock*), and **a reader takes no lock, unless it finds a journal**: then it waits for that write to
end (the lock's 5 s at most); if it cannot, it reads the store as it is, with one problem. One write cycle (two synced atomic writes and an append)
took about 9 ms (400 cycles in 3.4 – 3.7 s), which is how long the lock is held. With both writers in a tight loop the longest wait for
the lock was **1.7 – 2.1 s** at 50 ms and **1.3 – 2.0 s** at 5 ms (never the 5 s limit); the writer that has just let go takes it again before the other wakes
(the lock is not fair: it is polled). An agent writes seconds apart, so this is a ceiling for a burst, not a usual wait; the limit stays
5 s. *Moving* `rev` out of the lock shortens the wait to about 20 ms and loses increments, which is why it is not done. **Windows**: not
run here; TK2's race test, in CI on `windows-latest`, is the answer there.

## 6. Who works, and on what

**A task is held by a session's name**, and all of it is in the store. No place is part of it: no folder, no worktree, no branch,
no machine. Three steps:

| From | To | Kept in |
|---|---|---|
| the id the agent program gives its session, in the environment of every command it runs | the session | with the agent program |
| the session | its **name** | `<store>/names.toml` |
| the name | **the task it holds** | the `[claim]` of that task's `task.toml` (§2): `who` |

| Rule | Why |
|---|---|
| the name: `--as <name>` when given; else `<agent>-<letter>`, the first letter free in the store (`claude-A`, `claude-B`, `codex-A`) | two sessions are two names |
| **who a command is by**, in this order: **1.** `--as <name>` or `VNOC_AGENT=<name>`: that agent (`--as you`: you) · **2.** a known agent program's variables (Claude Code: `CLAUDECODE`, `AI_AGENT`; each program's are in [`../agents/03`](../agents/03-agent-and-model.md) §3, TK0 check 5): an agent, named from its session (Claude Code's is `CLAUDE_CODE_SESSION_ID`, seen in its environment 2026-12-12; other programs': check 5) · **3.** none of these, and standard input is a terminal: **you** · **4.** none of these, and no terminal: **not known**, treated as an agent: its plan comes out proposed, and what only you may do (approve, pass, answer a question that is `you`'s) is refused with *run it again with `--as you`*; its records say `by: "unknown"` | when it cannot tell, it gives the lesser power. Measured 2026-12-12: Claude Code started through its SDK runs its commands with no terminal on standard input |
| **one session, one name**: a session's first write (`plan`, `ask`, `note`, `next`) takes the first free name (`claude-A`) and writes it into `<store>/names.toml` under the lock, keyed by the session's id; every later command of that session is that name. `--as` and `VNOC_AGENT` give the name and need no line. A read takes no name | a planner has no `next`, and in phase 1 a planner and a worker share one checkout |
| **a session that was cleared keeps its name** (`vnoc task hook session-start`, source `clear`): the line of `names.toml` goes, under the lock, from the session that started last in the same process (`CLAUDE_PID`, `sessions/`) to the new one. With no process known, or no earlier session, it is a new session. `--as` and `VNOC_AGENT` win | `/clear` gives the conversation a new session id and keeps the program's process (checked 2026-12-23, Claude Code 2.1.352) |
| **a new session is never given a name that holds a task** | a name given with `--as` has no line in `names.toml`, and the session that got it would hold its task |
| a command of yours (approve, pass, answer) run by a known agent program (row 2) is logged `by: "you, through <agent>"`: its tool asked you first ([`../agents/02`](../agents/02-commands.md) §2, D22) | |
| **this guards against mistakes, not lying**: an agent can type `--as you`. The log records who claimed what, and the skill forbids it | |
| **a claim** is the `[claim]` table of the task's `task.toml`, written under the store's lock after reading the file again: if it has a claim, the command fails and says whose | one write wins, with no ref |
| a claim on a task covers everything under it | |

## 7. Rules for every file

The five rules of `04-storage/01` §5 hold here word for word:

1. **Readers ignore unknown keys; writers keep them.**
2. **Everything is untrusted input.** One day these files arrive from another machine. A `node` is checked as a `RepoPath` (no `..`,
   not absolute). A `check` is a command: it is run only by an agent in its own worktree or by your click, never by V-NOC reading a
   file. An id that is not four to six legal characters is not a task.
3. **A broken file breaks one task, not the plan.** A `task.toml` that does not parse is one line under *Problems* with its path; its
   children are shown under *a task that could not be read*.
4. **No file is written in place** (`write_atomic`), except lines added to a `.jsonl` under the lock. A torn last line (no `\n`: its writer
   was killed) was never a line: under the lock it is cut off before a line is added.
5. **Folder names are ids.** Anything else under `tasks/` is ignored and reported once.

And one of its own:

6. **Nothing outside `crates/vnoc/src/tasks/` knows these formats.** The extension, the pages and the command line ask the core.

Next: [`../agents/01-reaching-the-agent.md`](../agents/01-reaching-the-agent.md)
