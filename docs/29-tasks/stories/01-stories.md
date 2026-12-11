# 29 · stories 01. Testing the design with stories

```
stories
├── 1. why stories
├── 2. what a story is               a start · events · what must be true after each · what can go wrong at each
├── 3. exact and loose               what a story can test, and what only a real agent can
├── 4. four ways to run one          on paper · the model · the commands · real agents
├── 5. written and generated         the rules that always hold, checked after every event of a random story
├── 6. what is built, and when       nothing to start · one runner in phase 1 · a second in phase 2
├── 7. the score                     passed · a new word · the talk · the tagging sheet for trials
├── 8. how the list grows            the case lists · guide words · what trials show
└── 9. in the build
```

## 1. Why stories

How do we know the design handles every case? There are many edge cases, above all in a new project. A plan is changed many
times, and every change makes updates and messages.

This folder has 84 cases in three lists ([`../model/06`](../model/06-edge-cases.md): 61, [`../model/08`](../model/08-done-and-wrong.md)
§7: 14, [`../model/09`](../model/09-context-rules-skills.md) §7: 9). Each is answered by itself, in one line. Nothing in a list
shows what happens when ten of them happen in a row to one plan. A story does.

## 2. What a story is

**A start, a list of events, and what must be true after each event.**

| Part | Is | Example |
|---|---|---|
| **the start** | the tasks there are, and the code there is (a list of addresses, by branch) | an empty repository; one top task with three drafts |
| **an event** | one thing that happens, and who does it | *agent P splits "add post"* · *you approve* · *P finishes 1.1* · *P moves `Post` to another file* · *"add post" lands* |
| **after it** | what the core must say now | who is ready · who waits, and for what · which questions are open, and for whom · who is told what |
| **the talk** | counted after each event | records written · messages to an agent · items in *Your turn* |
| **what can go wrong here** | the edge cases that hang on this event, each by its id | at *"add post" lands*: B3 (the other still works on that node), B9 (it is reverted), F1 (a squash merge) |

An event is one of a short list. A story that needs an event that is not on it is a finding (§7).

| Event | Who |
|---|---|
| write a draft · split a draft · change a plan (words, a touch, an address, the order) | you, or an agent |
| approve · send back · pass · answer · drop | you |
| take · note · finish · hand back · ask · answer · reopen | an agent |
| **the code changes**: an address is created, changed or removed, on a branch, by its holder or by someone else | anyone |
| a branch lands on main · main, or another branch, is brought into a branch | git |
| time passes with no beat | nobody |

A story is short: 8 to 15 events. A long one is cut in two, and the second starts where the first ends.

**Every edge case hangs on an event of a story.** A story is the main path; a case is what can go wrong at one of its steps. So
each case in the three lists names its story and the event, and a case that fits no event of any story is not tested, and says so.

## 3. Exact and loose

Agents do the work, so the instructions do not have to be exact like code. That draws the line for what a story tests.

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
| **on paper** | a person or an agent, reading the model files | nothing | a rule that is missing · two rules for one thing · a case that needs a new word | 0 |
| **the model** | a test: the core's computing, no disk, no git | TK1, TK3, TK6 | the computing is wrong | 1 |
| **the commands** | a test: a scripted agent that types `vnoc task …` and writes files, in a repository made for the test | TK7, then TK13 for branches | the store, the commands and git do not do what the model says | 1, 2 |
| **real agents** | you start them; a script counts from the logs | the trials, TK11 and TK20 | the loose part: where an agent goes wrong, and how much talk a change costs for real | 1, 2, 3 |

| Rule | Why |
|---|---|
| **one file per story, one expected text.** The model's runner and the commands' runner must both print it | "the commands do what the model says" is checked for free |
| the expected text is printed by the runner and **read before it is kept** (`VNOC_BLESS=1`, as the golden files) | writing the events by hand is the work; typing what follows from them is not |
| a real agent's run is never compared word for word | it is not the same twice. It is counted and tagged (§7) |

## 5. Written and generated

A written story tests what someone thought of. A generated one finds what nobody did.

| | A written story | A generated story |
|---|---|---|
| its events | chosen by hand | drawn at random from the list of §2, each one allowed by the state it is drawn in |
| checked against | its expected text | **the rules that always hold** ([`../model/00`](../model/00-one-rule.md) §8), after every event |
| run by | all four ways | the model only: thousands of them in a second |
| when it fails | the text differs | the sequence is cut down to the shortest one that still fails, printed with its seed, and **kept as a written story** |

| Rule | Why |
|---|---|
| a generated story has two agents or three, and their events are mixed in any order | what two agents do in an order nobody planned is where a store breaks |
| the generator may also make the events no honest agent makes: a finish with nothing changed, a write outside the plan, a store file edited | [`../agents/05`](../agents/05-going-around.md): an agent goes around the command |
| the same seed gives the same story | a failure can be run again |
| a rule that a generated story breaks is a bug in the code, or a rule that was wrong: either way the list of rules or the code changes, never the story | |
| **[check]** TK6a: the crate for it. `proptest` has the state-machine form; whether it is kept up is looked at before it is depended on. A small generator of our own is 200 lines | |

A formal model (TLA+, Alloy) would check the same rules over every order, not a sample. It is one more tool to learn; it is
looked at again only if generated stories find ordering bugs in the store that they cannot pin down.

## 6. What is built, and when

**Nothing is built to start. The first stories are run on paper.** Then it is automated one layer at a time, and a story that
was run on paper is the first test of each layer.

| When | What is built | Size |
|---|---|---|
| **phase 0** | nothing. Stories are markdown, in this folder | — |
| **TK6a**, after TK6 | **the model's runner**: `crates/vnoc/tests/stories.rs`. It reads `tests/stories/<name>.toml` (the start and the events), makes the plan as a table and the code as a list of addresses (the `Code` of [`../build/01`](../build/01-order.md) §4), sends each event through `tasks/act.rs` and `tasks/compute.rs`, and prints the tree after each event. **And the generator** (§5), with the rules of `model/00` §8 as one function, `tasks::rules::check(plan, computed)` | small: the two files it drives have no disk already |
| **TK10a**, before the trial | **the commands' runner**, same test file, second mode: a temp repository; each event becomes a command or a file written. "The code changes" writes a small function at that address, in Python or in TypeScript by the file's ending, with the names it must use in its body | medium: one writer of small files, one table from event to command |
| **TK11** | **the counter**: `tasks_checks talk <store>` reads every `log.jsonl` and prints the talk of §7 for a real run. And the tagging sheet | small |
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

## 7. The score

| After a run | Means |
|---|---|
| **passed** | every event was answered by the rules there are |
| **a new word was needed** | a finding. It is written into the model file it belongs to, and the story is run again |
| **two rules answered one event** | a finding of the other kind: one of the two goes |
| **the talk** is over the budget | a finding too: the design is right and too loud |

**The talk.** Many changes of a plan make many updates and messages. It is counted for every event, in three numbers:

| Number | Counted | Budget, to start from |
|---|---|---|
| **records** | lines added to logs | none. It is what makes the other two readable |
| **to an agent** | messages that must be read first | **1 for each agent the event really touches**, 0 for the others |
| **to you** | new items in *Your turn* | **1 for each decision that is yours**, never 2 for one act |

The budget is a guess. The first three stories set it.

**The tagging sheet, for trials.** A real agent's run is read once by a person, and each thing that went wrong gets one tag from a
fixed list, so that two trials can be compared. The list is the fourteen failure kinds of the MAST study of multi-agent systems
([`../research/02`](../research/02-methods.md)), in three groups: **[check]** the names against the paper when the sheet is made.

| Group | Tags |
|---|---|
| **the task was not understood or not kept** | did not follow the task · did not keep to its role · repeated a step · lost what was said earlier · did not know when to stop |
| **two agents, or an agent and you, out of step** | started over · did not ask when it should have · drifted off the task · kept something back · ignored what it was told · did one thing and said another |
| **the work was not checked** | stopped too early · did not check, or not all of it · checked wrongly |

A tag seen twice is a line for the skill, or better, a refusal in a command ([`../agents/04`](../agents/04-the-skill.md)).

## 8. How the list grows

| From | How |
|---|---|
| **the case lists** | each of the 84 cases names the story and the event that has it (§2) |
| **guide words** | a sweep over the events, below. It finds cases by rote, where reading finds them by luck |
| **the project** | [`02`](02-the-project.md): twelve stories on one project, from an empty repository to a change across all of it |
| **generated stories** | a failing one, cut down, becomes a written story (§5) |
| **the trials** | what a real agent did that no story has becomes a story |
| **a bug** | first a story that shows it, then the fix |

**Guide words.** For every event of §2, ask each of these. The answer is a case that exists, a new case, or *cannot happen:
rule S5* (a rule of [`../model/00`](../model/00-one-rule.md) §8). It is done once before TK1, on the events *take*, *finish*,
*split*, *land* and *answer*, and again when an event is added.

| The event is | For *finish* it asks |
|---|---|
| **not done** | the agent stops and never finishes: *quiet* |
| **done twice** | finished twice; finished after it was sent back |
| **done too early** | finished before its needs are met; before its ripple |
| **done too late** | finished after the unit was dropped; after main moved |
| **done in the wrong order** | 2.3 finished before 2.1 |
| **done only partly** | the node changed, the ripple did not; the check did not run to its end |
| **done by someone else** | another agent finishes it; you finish it by hand |
| **stopped half way** | the write to the store was cut off |

## 9. In the build

| Step | Addition |
|---|---|
| **TK0** | beside the eight checks: stories 1 to 3 run on paper, and the guide-word sweep. No product code |
| **TK6a** | the model's runner; stories 1 to 3 as files, their texts read and kept; the generator and the rules of `model/00` §8 |
| **TK7 – TK9** | each step adds the stories it makes possible, as its test |
| **TK10a** | the commands' runner. The same texts must come out |
| **TK11** | the trial is run on Miniblog, built and from an empty repository; the counter; the tagging sheet |
| **TK13 – TK19** | stories with two branches, as each step's test |
| **TK19a** | the commands' runner with branches |
| **TK20** | the second trial: story 3, with two real agents. And once, by hand, `git merge-tree` between the two open branches: how many conflicts did no flag predict (open question Q8) |

Next: [`02-the-project.md`](02-the-project.md)
