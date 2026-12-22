# 29 · loop 4.2. The report of a task, and the benchmark of the tool

```
report and benchmark
├── 1. the report        one task, when it closes: what it was given, what it cost, how it went
├── 2. what it points at five things it says without being asked
├── 3. the benchmark     the same plans, with the tool and without, and with one part switched off
└── 4. its limits
```

## 1. The report

`vnoc task report <id>`, and a part of the panel. For any task, at any time; complete when the task has closed.

```
 2  add comment                                    done · passed by you · 9 leaves · 3 levels · 4 sessions · 2 days

 GIVEN      a leaf read 1,180 tokens (median) · the largest 1,940 (2.6)
            path 5% · task 6% · context 21% · from above 53% · beside 5% · the rest 10%
 SPENT                    tokens in / out      cached     cost     turns
            planning         22k /  6k          140k     $0.31       9     2 splits · 1 sent back
            updating          9k /  2k           61k     $0.11       4     3 messages: 1 kept · 2 not mine
            working         118k / 41k         1.9M      $4.90     131     9 leaves · 2 rounds on 2.3
            helpers                                      $0.42             3 searches
            ─────────────────────────────────────────────────────
            in all                                       $5.74     144
 WENT       check ✓ · 3 messages in · 1 passed up · 2 questions to you, waiting 41 min in all
 DEPTH      add comment › the api › 2.3 › 2.3.2      one leaf was handed back as too big, and split
```

| Part | From |
|---|---|
| GIVEN | [`1-the-ledger.md`](1-the-ledger.md) §1 |
| SPENT | the `spend` records under the task, added up by phase |
| WENT | the check, where one is written; the messages and the questions in the logs |
| DEPTH | the tree: how far the work had to be split ([`../3-agent/2-writing-a-plan.md`](../3-agent/2-writing-a-plan.md) §2) |

It is the same at every level: a leaf's report, a feature's, the project's. `--json` gives it to a program; it is one row of
the benchmark.

## 2. What it points at

Lines the report adds by itself, each computed, none from a model:

| It says | When | It means |
|---|---|---|
| *from above is more than half of every brief* | one source weighs most | a document marked `always` that is too long, or too high in the tree |
| *planning cost more than working* | | the plan went further down than the work needed |
| *updating is a tenth of the spend, or more* | | the plan changes often while work goes on under it, or messages are passed too widely |
| *N messages kept on one task* | five or more | its description no longer says what it is: fold them in |
| *N rounds on one leaf* | three or more | the plan of that leaf, not the agent, needs your words |
| *spent outside tasks* | any | work that went around the plan |

## 3. The benchmark

One question decides whether the tool is worth using:

> **the same plan, worked with V-NOC and without: tasks that pass every time, and what a finished task cost.**

| | |
|---|---|
| **tasks** | Miniblog's plans first (likes, follows, the rename): their right result is known, and they are the tests' fixture. Then tasks taken from real failures in the user's own projects, each written down when it happens. Twenty to fifty is the aim; three is the start |
| **arms** | **plain**: the agent, and the plan as one text file · **tool**: the agent with the plugin, the plan in the store · from L7, **jobs**: a fresh agent for each job |
| **one part off** | the tool arm again with one hook switched off, or one part of the brief left out. The difference is what that part is worth ([`../3-agent/3-hooks.md`](../3-agent/3-hooks.md) §5) |
| **trials** | three for each task and arm, each in a new copy of the fixture |
| **graders, all on the outcome** | the task's check passes · the files changed are the files of the nodes planned (from git, in the run's own copy: a grader of the harness, not a rule of the product) · a note was left · a second session went on from the store (the first one was killed after its first edit) |
| **counted** | from the ledger: tokens, cost, turns, time · was each skill opened · questions that reached a person |
| **the number** | tasks that passed in **every** trial; and the cost of a finished task |
| **the harness** | `tools/tasks-bench`: it makes the copies, runs `claude -p` with and without `--plugin-dir`, grades, writes a row for each run. The shape of [`../../../41-agents-tutorial/try/5-bench/bench.py`](../../../41-agents-tutorial/try/5-bench/bench.py), on Miniblog. Claude Code's own `claude plugin eval` runs a plugin's cases with and without it: used once the plugin has cases of its own |

**One question for each slice**, so that every slice ends with a number ([`../5-build/1-slices.md`](../5-build/1-slices.md)):

| Slice | The question | Counted |
|---|---|---|
| L1 | does a new session go on from the store alone? | tasks finished in two sessions against one; what the plugin adds in turns and cost |
| L2 | does the agent make a good next level? | parents with two to five children; children with a description; levels until a leaf is one write |
| L3 | does a change reach the tasks it concerns, and no others? | readings for each change ([`../2-change/2-cases.md`](../2-change/2-cases.md)); tasks that needed it and were never passed it; *not mine* that was wrong |
| L4 | are the numbers right? | the ledger's cost against the run's own total, for the same runs |
| L5 | do questions get through? | tasks finished on a wrong guess; minutes a question waited |
| L6 · L7 | is a fresh agent for each job better than one long session? | the same plan, both ways: tasks that pass every time; cost; the largest context reached |
| L8 | are meetings found before two sessions collide? | conflicts that no meeting announced |

## 4. Its limits

| Limit | So |
|---|---|
| the same agent on the same task gives different results | run the same arm twice first: the difference between the two is the noise, and a change must be clearly larger |
| small tasks all pass, in every arm | count what still moves: turns, cost, nodes off the plan. Then write harder tasks |
| a number can be right and mean something else | read a few runs every time, the failures first: the tests can pass because the agent changed the test |
| a benchmark costs money | every run of the harness has a limit on its spend (`--max-budget-usd`: the harness's own, for your money; the product sets none), and the first run of a new harness uses a stand-in agent |

Next: [`../5-build/1-slices.md`](../5-build/1-slices.md)

Sources: [Demystifying evals for AI agents](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents) · [`../../../41-agents-tutorial/4-measuring`](../../../41-agents-tutorial/4-measuring/1-the-words.md)
