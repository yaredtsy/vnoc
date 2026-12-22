# 29 · loop 3.2. Writing a plan

```
writing a plan
├── 1. one level at a time    the top, then one branch, when work is near
├── 2. as far as needed       split when the worker cannot do it, and no further
├── 3. two short forms        split · addresses piped in
└── 4. what the planner is given, and what it gets back
```

## 1. One level at a time

A plan is written the way it is read: the promise, then its two to five parts, then the parts of one of them
([`../../model/07`](../../model/07-plans-and-tasks.md) §4.1). A part that nobody is about to work stays a **draft**: a title
and a description.

| Rule | Why |
|---|---|
| **a split makes one level**: two to five children, each a title and a description | Anthropic's planner is kept to the product and the high-level design, because detail planned early is wrong, and its mistakes "cascade" into everything built on it |
| **a child is a draft, or a leaf with its one write** | the planner decides, child by child, whether it can already name the node |
| **the next level is made when work reaches it**: `next` on a draft gives the split as the job | the lower levels of a branch you reach in a month are wrong by then |
| you approve a level, or the settings let an agent go on (`expand`) | a feature approved at level 1 while level 3 does not exist |
| **one level at a time is a choice, not a rule of the core.** A plan file may hold a whole tree, and nothing refuses it | it is how the skill says to work, and how a planner for each level would. The core is the same either way |

## 2. As far as needed

How deep? **Until whoever takes a task can do it.** ADaPT measured this against planning everything first: decomposing only
when the worker fails did better by 27 to 33 points on three benchmarks, because how hard a piece is cannot be known before
someone tries it, and because the depth then fits the worker.

| Rule | In tasks |
|---|---|
| try first | a leaf is taken as it is |
| split when it cannot be done | `hand-back --why too-big`: the leaf is a draft again, with its write as its scope, and is split before anyone takes it again ([`../../model/08`](../../model/08-done-and-wrong.md) §7) |
| a small plan each time | two to five children |
| stop when it works | a leaf that is finished is not split after the fact |

So the depth of a plan is not chosen. It is what the work needed, and the report shows it
([`../4-measure/2-report-and-benchmark.md`](../4-measure/2-report-and-benchmark.md)): a branch that went six levels down was
hard; a planner that goes six levels down before anyone has worked is guessing.

## 3. Two short forms

In the store every task is a plain task, and a plan file already holds many. These two are ways of typing less; neither is a new shape of task, and neither is a key of a plan file.

**Split: one level, from the command line.**

```bash
vnoc task split k2a1 \
  "the model: what a comment holds, and how it is saved" \
  "the api: the routes a reader calls" \
  "the page: a post shows its comments"
```

Each argument is `title: description`. The children are drafts, under the task, in that order. It arrives *proposed*, like any
plan of an agent.

**Addresses piped in: one leaf for each.** The same small change in many places (*update all callers*) is a parent with a leaf for each place. The places are usually found by a search, so the search can feed the command:

```bash
vnoc grep charge_payment --names --addresses | vnoc task add --under callers --changes -
```

`-` reads one address a line (`--addresses` is new on `vnoc grep`: it prints only that). What the search found and the planner left out is the planner's to say: the answer lists each
leaf made, and *named in 14 nodes; 12 have a leaf here* ([`../../model/01`](../../model/01-task-and-touch.md) §4).

| Rule | Why |
|---|---|
| a short form writes what the long form would: the answer of `plan`, the same checks, the same *proposed* | one path in the core |
| piped addresses make leaves only: no reads, no check. Each shows its parent's description until it has its own | it is for what is the same twelve times |
| a parent with twelve leaves is said to be `wide`, like any other. No kind V-NOC starts a project with exempts it; grouping them (by folder, by layer) is the planner's choice | one rule for the number of children. A project may write a kind of its own that says `children = "any"` |
| a plan sent twice writes nothing the second time | an agent retries after a timeout ([`../../agents/02`](../../agents/02-commands.md) §4) |

## 4. What the planner is given, and what it gets back

**Given**, for a split (`show <draft>`, or the brief `next` returns on a draft):

| Part | Is |
|---|---|
| PATH, TASK | the draft and everything above it |
| EXPECTED | each node that other tasks read from this draft, with the reader and its why: *`Post` · 2.1: a comment belongs to a post* ([`../../model/03`](../../model/03-needs-flags-experiments.md) §1) |
| BESIDE | the draft's siblings, and for each one already split, what it creates |
| FOR YOU | the new messages on the draft and on the tasks above it ([`../2-change/1-messages.md`](../2-change/1-messages.md) §6) |
| the code | by its own tools: `vnoc tree`, `vnoc show`, `vnoc find` |

**Back**, from `plan`, `split` or `add`, before anything is approved (`--dry-run` writes nothing):

| The answer says | So that |
|---|---|
| each task, with its number | the planner sees the tree it made |
| what it creates that exists already, or is planned elsewhere (`similar`) | nothing is made twice |
| what each leaf waits for; what it meets | the order, and where two agents would touch |
| a parent outside two to five (`wide`, `single`) | the shape, said and never refused |
| nothing is reviewed; nothing is committed; the project has no kinds | what the plan's lines leave out |
| what the plan costs to read: the brief's size for a leaf, median and largest | [`../4-measure/1-the-ledger.md`](../4-measure/1-the-ledger.md) §1 |

Next: [`3-hooks.md`](3-hooks.md)

Sources: [ADaPT: as-needed decomposition and planning](https://arxiv.org/abs/2311.05772) · [Harness design for long-running apps](https://www.anthropic.com/engineering/harness-design-long-running-apps)
