# 29 · stories 01. Testing the design with stories

```
stories
├── 1. why stories
├── 2. what a story is               a start · events · what must be true after each
├── 3. exact and loose               what a story can test, and what only a real agent can
├── 4. four ways to run one          on paper · the model · the commands · real agents
├── 5. what is built, and when       nothing to start · one runner in phase 1 · a second in phase 2
├── 6. the score                     passed · a new word · the talk
├── 7. how the list grows            from the case lists · from what trials show
└── 8. what it changes in the build
```

## 1. Why stories

Yours, 2026-12-02: how do we test whether the design handles every case? There are many edge cases, above all in a new project.
A plan is changed many times, and every change makes updates and messages. A draft is like the first layer of a painting: it is
there, and it is shaped into the real tasks as the agent goes down into it.

This folder has 82 cases in three lists ([`../model/06`](../model/06-edge-cases.md): 59, [`../model/08`](../model/08-done-and-wrong.md)
§7: 14, [`../model/09`](../model/09-context-rules-skills.md) §7: 9). Each is answered by itself, in one line. Nothing shows what
happens when ten of them happen in a row to one plan. A story does.

## 2. What a story is

**A start, a list of events, and what must be true after each event.**

| Part | Is | Example |
|---|---|---|
| **the start** | the tasks there are, and the code there is (a list of addresses, by branch) | an empty repository; one project task with three drafts |
| **an event** | one thing that happens, and who does it | *agent P splits "add post"* · *you approve* · *P finishes 1.1* · *P moves `Post` to another file* · *"add post" lands* |
| **after it** | what the core must say now | who is ready · who waits, and for what · which questions are open, and for whom · who is told what |
| **the talk** | counted after each event | records written · messages to an agent · items in *Your turn* |

An event is one of a short list. A story that needs an event that is not on it is a finding (§6).

| Event | Who |
|---|---|
| write a draft · split a draft · change a plan (words, a touch, an address, the order) | you, or an agent |
| approve · send back · pass · answer · drop | you |
| take · note · finish · hand back · ask · reopen | an agent |
| **the code changes**: an address is created, changed or removed, on a branch, by its holder or by someone else | anyone |
| a branch lands on main · main is brought into a branch | git |
| time passes with no beat | nobody |

A story is short: 8 to 15 events. A long one is cut in two, and the second starts where the first ends.

## 3. Exact and loose

Yours: agents do the work, so the instructions do not have to be exact like code.

Right, and it draws the line for what a story tests.

| | Is | Tested by |
|---|---|---|
| **exact** | what the core computes: ready and waiting · what a parent waits for · where two tasks meet · what moved under a task · done, read from the code | stories, with one right answer after each event |
| **loose** | what an agent decides: how a draft is split · how big a leaf is · the words of a why · when to ask | trials with real agents. Fixed in the skill and in what a command prints, not in the core |

So the core does not need a rule for how each case is **handled**. It needs to say the facts right (*these two meet*, *this
moved*, *this waits for that*) and ask. A story checks the facts. What the agent then does with them is the loose part.

## 4. Four ways to run one

The same story, run by more of the real thing each time. It is written once.

| Way | Run by | Needs | Finds | Phase |
|---|---|---|---|---|
| **on paper** | a person or an agent, reading the model files | nothing | a rule that is missing · two rules for one thing · a case that needs a new word | 0, now |
| **the model** | a test: the core's computing, no disk, no git | TK1, TK3, TK6 | the computing is wrong | 1 |
| **the commands** | a test: a scripted agent that types `vnoc task …` and writes files, in a repository made for the test | TK7, then TK13 for branches | the store, the commands and git do not do what the model says | 1, 2 |
| **real agents** | you start them; a script counts from the logs | the trials, TK11 and TK20 | the loose part: where an agent goes wrong, and how much talk a change costs for real | 1, 2, 3 |

| Rule | Why |
|---|---|
| **one file per story, one expected text.** The model's runner and the commands' runner must both print it | "the commands do what the model says" is checked for free |
| the expected text is printed by the runner and **read before it is kept** (`VNOC_BLESS=1`, as the golden files) | writing the events by hand is the work; typing what follows from them is not |
| a story run on paper keeps its findings in its own file | the first one is [`03`](03-story-1-post-and-comment.md) |
| a real agent's run is never compared word for word | it is not the same twice. It is counted (§6) |

## 5. What is built, and when

Your question: what must be built to start, and is it automated or by hand?

**Nothing is built to start. The first stories are run on paper.** Then it is automated one layer at a time, and a story that
was run on paper is the first test of each layer.

| When | What is built | Size |
|---|---|---|
| **now (phase 0)** | nothing. Stories are markdown, in this folder | — |
| **TK6a**, after TK6 | **the model's runner**: `crates/vnoc/tests/stories.rs`. It reads `tests/stories/<name>.toml` (the start and the events), makes the plan as a table and the code as a list of addresses (the `Code` of [`../build/01`](../build/01-order.md) §4), sends each event through `tasks/act.rs` and `tasks/compute.rs`, and prints the tree after each event | small: the two files it drives have no disk already |
| **TK10a**, before the trial | **the commands' runner**, same test file, second mode: a temp repository; each event becomes a command or a file written. "The code changes" writes a small function at that address, in Python or in TypeScript by the file's ending, with the names it must use in its body | medium: one writer of small files, one table from event to command |
| **TK11** | **the counter**: `tasks_checks talk <store>` reads every `log.jsonl` and prints the talk of §6 for a real run | small |
| **TK19a**, before the second trial | the commands' runner learns branches, worktrees, landing | small: `tasks/git.rs` is there by then |
| phase 3 | nothing new. A story's last tree is what a screen must show; the screens' tests take the same stories as their data | — |

A story file, as the two runners read it:

```toml
# crates/vnoc/tests/stories/post-and-comment.toml
start = "empty"                                  # or the name of the story it goes on from

[[event]]
by   = "you"
does = "plan"
file = "post-and-comment/01-drafts.toml"         # a plan file, as an agent would send it (agents/02 §4)

[[event]]
by   = "P"
does = "split"
task = "post"
file = "post-and-comment/02-post.toml"

[[event]]
by   = "P"
does = "code"                                    # the code changes
on   = "add-post"                                # the branch
creates = "blog/posts/models.py::Post"           # not where the plan said
uses = ["Model"]

[[event]]
does = "lands"
branch = "add-post"
```

| Rule | Why |
|---|---|
| a story has no expected values in it. They are the kept text beside it: `post-and-comment.txt` | one place to read what the design says happens |
| a story may start where another ended | Miniblog is grown by its stories ([`02`](02-the-project.md)) |
| the events are the list of §2 and nothing else | a new kind of event is a change to this file first |
| a step's own test **is a story** from TK7 on, where one fits | not a second set of tests beside them |

## 6. The score

| After a run | Means |
|---|---|
| **passed** | every event was answered by the rules there are |
| **a new word was needed** | a finding. It is written into the model file it belongs to, and the story is run again |
| **two rules answered one event** | a finding of the other kind: one of the two goes |
| **the talk** is over the budget | a finding too: the design is right and too loud |

**The talk.** Your worry: many changes of a plan make many updates and messages. It is counted for every event, in three numbers:

| Number | Counted | Budget, to start from |
|---|---|---|
| **records** | lines added to logs | none. It is what makes the other two readable |
| **to an agent** | messages that must be read first | **1 for each agent the event really touches**, 0 for the others |
| **to you** | new items in *Your turn* | **1 for each decision that is yours**, never 2 for one act |

The budget is a guess. The first three stories set it.

## 7. How the list grows

| From | How |
|---|---|
| **the case lists** | each of the 82 cases gets the name of the story that has it. A case with no story is not tested, and says so |
| **the project** | [`02`](02-the-project.md): twelve stories on one project, from an empty repository to a change across all of it |
| **the trials** | what a real agent did that no story has becomes a story. The skill is made the same way: from failures seen twice ([`../agents/04`](../agents/04-the-skill.md)) |
| **a bug** | first a story that shows it, then the fix |

## 8. What it changes in the build

| Step | Addition |
|---|---|
| **TK0** | beside the eight checks: stories 1 to 3 run on paper, and their findings written into the model files. No product code |
| **TK6a** (new) | the model's runner; stories 1 to 3 as files; their texts read and kept |
| **TK7 – TK9** | each step adds the stories it makes possible, as its test |
| **TK10a** (new) | the commands' runner. The same texts must come out |
| **TK11** | the trial is run on Miniblog as well as on Minicart; the counter |
| **TK13 – TK19** | stories with two branches, as each step's test |
| **TK19a** (new) | the commands' runner with branches |
| **TK20** | the second trial: story 3, with two real agents |

Next: [`02-the-project.md`](02-the-project.md)
