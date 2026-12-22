# 29 · loop 1.2. The plan as a graph

```
the graph
├── 1. four kinds of edge      above · touches · needs · meets
├── 2. the path                from one task to another, or to a node: the shortest way, computed
├── 3. what crosses an edge    which pieces can be worked at the same time
├── 4. what is near            ranked. Later, and only if measured
└── 5. what the structure gives for free
```

The plan is a tree, and it is also a graph: tasks are joined to the code, and through the code to each other. Everything in
this file is computed from the store and the index. **No model is asked, and nothing is searched.**

## 1. Four kinds of edge

```
                      ▣ Miniblog
            above ╱                ╲ above
      ◇ add post                    ◇ add comment
        │ above                       │ above
      1.3 + get_post ◀──── needs ──── 2.3 + add_comment        needs: 2.3 reads what 1.3 creates
        │ touches (creates)             │ touches (reads)
        ▼                               ▼
      blog/store/posts.py::get_post ◀───┘
                                      2.3 ⊕ create_app ──── meets ──── 1.4 ⊕ create_app      both add to one node
```

| Edge | Joins | Comes from | Stored? |
|---|---|---|---|
| **above** | a task and its parent | the tree | yes: `parent` |
| **touches** | a leaf and a code node, with a role: writes, or reads with a why | the plan | yes: `[[touch]]` |
| **needs** | a task and the task that gives what it uses | a read of what another task creates; an answer; you | computed; typed ones stored |
| **meets** | two tasks that touch one node | the touches | computed |

**The edges and a message.** A message goes to the tasks someone names ([`../2-change/1-messages.md`](../2-change/1-messages.md) §3). The edges are what that someone reads to choose: *needs* and *meets* are shown as hints, and *above* is the way a message takes when it is passed level by level.

The code has edges of its own that the index already knows: a function is in a class, a file, a folder. A touch counts,
weakly, on each of those ([`../../model/00`](../../model/00-one-rule.md) §5).

## 2. The path

**The shortest way from one task to another is: up to the lowest task above both, then down.** In a tree there is only one.

```
 vnoc task path k1c1 --to blog/store/likes.py::count_likes

    1.2.1  + like_post    you are here · waiting · nobody has it        POST /posts/<id>/like: one like, then the count
 ↑  1.2    ◇ Show them    waiting · 0 of 3                              a post shows its likes, and the feed ranks by them
 ↑  1      ◇ Add likes    the lowest task above both · review · 0 of 6  people can like a post, and see how many likes it has
 ↓  1.1    ◇ Store likes  review · 0 of 3                               where a like lives, and how it is counted
 ↓  1.1.3  + count_likes  ready · nobody has it                         how many likes a post has, zero when it has none

 blog/store/likes.py::count_likes is planned, not in the code yet. 1.1.3 creates it: ready, nobody has it. You do not wait for it.
```

This is what is printed on the likes plan of Miniblog ([`../../build/01-order.md`](../../build/01-order.md) §4), where `k1c1` is *like_post*. In a
terminal the description is cut to its width.

| Rule | Why |
|---|---|
| a path ends at a task (`--to <id>`) or at a node (`--to <address>`): then it goes to the task that writes the node | *what is planned for comments* and *what is true of `get_post`* are the same question |
| **each step is one line: a title and a description** | the path is all one task needs to know of another. It is why every task has a description at every level |
| **it says what is true at its end**, one of four: the node is here · it is on another branch, finished (until L8 knows the branch: finished, and not in this checkout) · it is planned, by this task, in this state · nobody plans it | the four cases of [`../../agents/06`](../../agents/06-context-and-seams.md) §4 |
| **the brief's CONTEXT has the end of the path for every read**; the whole path is a command | the agent is told where each thing it needs stands, without asking |
| the lowest task above both is where a question about that node belongs | *who decides* and *what is true* are found the same way |
| **a message passed level by level goes the same way**: up to the lowest task above both, then down | one way through the plan, for reading and for telling |

`path` replaces a search for the commonest thing an agent searches a plan for: *does this exist, will it, who has it*.

## 3. What crosses an edge

For any task, add up the needs and the meetings of everything under it **that point outside it**
([`../../model/03`](../../model/03-needs-flags-experiments.md) §1, §3). At every level the same.

```
 ▣ Miniblog
 ├ ◇ add post         waits on nothing · meets add comment on 1 node
 ├ ◇ add comment      waits on add post (2 nodes) · meets add post on 1 node
 └ ◇ add follows      waits on nothing · meets nothing
```

| It tells | |
|---|---|
| **what can be worked at the same time** | two tasks with no need and no meeting between them: *add follows* and anything |
| **where the two will touch** | *add post and add comment meet on `create_app`*: known before either starts |
| **where to cut a plan in two** | where the fewest edges cross |

This is the reason to plan on code nodes at all. A list of issues cannot say it.

## 4. What is near

Not in the first build. The design, for when it is needed:

A leaf may be helped by knowing a little about tasks that are not on its path: the leaf that last changed the function it
reads, the sibling that writes the test it must pass. **What is near** is found by distance in the graph:

| Edge | Distance |
|---|---|
| needs · meets · touches the same node | 1 |
| beside (a sibling) | 2 |
| touches the same file | 3 |
| above | 0: the path is always there |

The nearest few tasks are taken, one line each; each line says the edge that brought it (*reads what
it wrote* · *meets you on `create_app`*). It is what Aider's repository map does for code: rank a graph, fit a token budget.
The shortest way, and not a score, because a line in a brief must be able to say why it is there.

**When to build it:** when a trial shows agents spending turns to find what the graph knew. Until then BESIDE and CONTEXT are
the whole of it. Every part of a brief is an assumption that the agent needs it, and is measured like one
([`../4-measure/2-report-and-benchmark.md`](../4-measure/2-report-and-benchmark.md) §3).

## 5. What the structure gives for free

| Asked of other tools | Here |
|---|---|
| a summary of a part of the project | a parent's line. The tree is a tree of summaries, written by whoever planned it and kept true by the same rule as everything else (RAPTOR builds one by clustering; GraphRAG by communities) |
| an answer at the right level | a search over the titles and descriptions of **every** level at once (`vnoc task list --find "<words>"`): RAPTOR found that searching all levels together beat walking down from the top |
| where the whole stands | every parent is its children added up: the Overview |
| the order of work | the needs, sorted: the Order |

Next: [`3-zoom-and-pages.md`](3-zoom-and-pages.md)
