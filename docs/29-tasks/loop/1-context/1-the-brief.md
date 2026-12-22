# 29 · loop 1.1. The brief: state in

```
the brief
├── 1. what it is            the whole context of one task, computed
├── 2. seven parts           from general to specific
├── 3. its size              reported by part, never limited
├── 4. a source and a size   for every line
└── 5. what it is not
```

## 1. What it is

The brief is **all an agent is given for one task**. It is computed from the store each time it is asked for
([`../../agents/02`](../../agents/02-commands.md) §3 has what is built: `vnoc task show <id>`). Nothing in it is typed for the
brief's sake; every line comes from a task, a document, a note on the code, or a setting.

Three things follow, and they are this whole plan:

| | |
|---|---|
| the brief is the task's **context** | an agent that has read it needs no conversation before it |
| the brief is what the task **is, now**: its words, and the messages it kept | a change reaches a task as a message, and is shown here from then on ([`../2-change/1-messages.md`](../2-change/1-messages.md)) |
| the brief has a **size** | which is the first half of what a task costs ([`../4-measure/1-the-ledger.md`](../4-measure/1-the-ledger.md)) |

## 2. Seven parts

In this order: the general first.

```
 2.3  + add_comment                                              id k8c2 · ready · leaf · feature
 PATH        Miniblog            a small blog: posts, comments and a feed
             › add comment       a reader can comment on a post
             › the api           the routes a reader calls
 TASK        save a comment on a post that exists
             WRITE  + blog/api/comments.py::add_comment
             CHECK  pytest tests/api/test_comments.py
             KEPT   the id of a post is a text now · from 1.3 + get_post, by claude-A · vnoc task thread e5
 CONTEXT     · blog/store/posts.py::get_post     to refuse a comment on a post that is not there
                 planned by 1.3 (add post › the store) · todo · you wait for it
             · blog/models/comment.py::Comment   what a comment holds
                 here · written by 2.1
 FROM ABOVE  Miniblog · conventions.md     by layer · tests beside the code · no route touches the store's dict
             feature (kind)                the check passes before you finish; say what you left out
 BESIDE      2.1 + Comment  done    2.2 + save_comment  done    2.4 + clean_text  ready
 FOR YOU     nothing new
 MORE        vnoc task show k8c2 --detail  ·  vnoc task path k8c2 --to <task or node>  ·  vnoc show <node>
 size        1,210 tokens (est.)   path 60 · task 100 (kept 30) · context 240 · from above 620 · beside 60 · for you 10 · more 40
```

| Part | Is | From |
|---|---|---|
| **PATH** | every task above this one, the top first: its title and its description, one line | the tree. It is the dendrogram, read down to here |
| **TASK** | this task: its description (its own, or the nearest above), its write, its check, and **the messages it kept**, one line each | the task, and its log |
| **CONTEXT** | each node it reads: the why, and **where that node is**: here · on another branch · planned, by which task · nobody's | the reads, and the path to each ([`2-the-graph.md`](2-the-graph.md) §2) |
| **FROM ABOVE** | what holds for it from above: documents marked `always`, the instruction of each kind, rule notes on the code it writes | the walk ([`../../model/00`](../../model/00-one-rule.md) §7), [`../../model/09`](../../model/09-context-rules-skills.md) |
| **BESIDE** | its siblings, one short line each: what else is at this level, and in what state | the tree |
| **FOR YOU** | what waits for an answer or was not yet read: a new message on this task or on a task above it, an answer to a question, a *sent back* | the logs of the path ([`../2-change/1-messages.md`](../2-change/1-messages.md) §6) |
| **MORE** | the commands for one level more | fixed |

A parent's brief is the same seven, with its children in place of a write. A draft's says *split it*, and what others expect
from it. An agent that holds a parent is given the brief of the leaf it started, never the parent's with every leaf in it: the parent is a
line of PATH, and its other leaves are BESIDE. The whole of a parent in one text is `show <id> --prompt`, when somebody asks for it.

## 3. Its size

| Rule | Why |
|---|---|
| **the size is reported, never limited**: no budget, no cap, no setting that cuts a brief | the tool says what a task costs to read. What to do about it is yours |
| **it is counted by part, and by source**: `vnoc task show <id> --size` ([`../4-measure/1-the-ledger.md`](../4-measure/1-the-ledger.md) §1) | *"under add comment a leaf is given 3,400 tokens; 2,900 of them are `conventions.md`"* is how you find a document that costs too much |
| long text is **named, never printed**: a document in the repository, a page for people, a log | they were never part of the brief; each is one line, with its size and its command |
| **one limit is not ours**: Claude Code cuts what a hook says at 10,000 characters. A brief longer than that is given as its first parts, whole, and one line for each part left out, with its command | a cut must be a line, never silence |
| tokens are **estimated**: characters divided by four. Every number of a brief says `est.` | the core calls no model. The estimate is for comparing briefs with each other, and it is good enough for that |

## 4. A source and a size, for every line

`vnoc task show <id> --json` gives each part as data: its lines, the task or file each comes from, its size. The same data
draws the panel on screen.

| Used by | For |
|---|---|
| you | *why is my agent told this*: every line names where to change it |
| the ledger | *context given*, by part, for a task and added up for a parent |
| the benchmark | two versions of a brief, the same task, the result compared |

## 5. What it is not

| Not | Because |
|---|---|
| the plan | an agent on one leaf is shown its path and its level. The rest is a command away ([`3-zoom-and-pages.md`](3-zoom-and-pages.md)) |
| the code | a node is named, with where it is. The agent opens what it needs |
| a place for long text | a document in the repository is named with its why, never printed |
| a memory of the session | what the last holder left is its finish or handoff note, in the log, shown under FOR YOU |

Next: [`2-the-graph.md`](2-the-graph.md)
