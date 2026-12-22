# 4.3 Reading the results

```
reading the results
├── noise                 how to know a difference is real
├── the usual mistakes    six, each seen in real benchmarks
├── growing it            from 3 tasks to 30
└── for V-NOC             what to measure in each slice
```

## Noise

The same agent on the same task gives different results. That spread is **noise**, and a change must be bigger than it.

The simplest honest test needs no statistics: **run the same arm twice.**

```bash
python3 bench.py --arms plain --trials 3
python3 bench.py --arms plain --trials 3
```

Nothing changed between the two, so every difference between the two tables is noise. If one says 8 of 9 and the other 7 of 9,
then "the plugin got 9 of 9" tells you nothing yet. A difference counts when it is clearly larger than what two runs of the
same arm show.

| To see | You need |
|---|---|
| "it never works" against "it always works" | 3 tasks, 3 trials |
| 60% against 80% | roughly dozens of runs in each arm |
| 80% against 85% | roughly hundreds or more. Usually not worth it: find a harder task instead |

Three ways to make a difference easier to see, in the order to try them:

1. **Harder tasks.** A test where both arms score 100% can show nothing. This is called saturation.
2. **Count what moves more than pass or fail**: turns, cost, off-plan edits.
3. **More trials.**

## The usual mistakes

| Mistake | What happens | Example |
|---|---|---|
| **an unclear task** | the agent fails for a reason that is not its fault | a test expects a file at a path the task never named. A task that fails in *every* trial is usually a broken task |
| **a grader that refuses right answers** | you measure the grader | one model scored 42% on a known benchmark, and 95% once the grading was fixed |
| **trials that share something** | one run helps or hurts the next | an agent read the git history of an earlier trial. Hence the clean folder |
| **grading the path, not the result** | you punish a good solution reached another way | "it must call the test tool first" |
| **a one-sided set** | you teach the agent to always do the thing | only tasks where it *should* ask a question, none where it should not |
| **never reading a transcript** | the number is right and means something else | the tests pass because the agent changed the test |

The last one is the cheapest to avoid: **read a few runs every time**, the failures first, then two that passed.

## Growing it

Anthropic's order, shortened. You are at step 1.

| Step | Do |
|---|---|
| 1 | **start now, small.** 20 to 50 simple tasks is plenty; 3 is a start |
| 2 | **take tasks from real failures**: every time the agent did something wrong in real use, that is a task. Write down what it was given and what should have happened |
| 3 | **make each task clear enough that two people agree** whether a result passes. Keep one known-good solution for each |
| 4 | **both sides**: tasks where the behaviour should happen, and where it should not |
| 5 | **code graders first**; a model as judge for what code cannot say; a person to check the judge |
| 6 | **read transcripts** |
| 7 | when a set reaches 100%, keep it as a regression set, and write harder tasks |

## For V-NOC

One question for each slice, and what to count. All of it can run on Miniblog's plans first, because their right answers are
already known.

| Slice | The question | Count | Grader |
|---|---|---|---|
| **1 work one task** | does a new session go on from the store alone? | tasks finished in two sessions (the first one killed after its first edit) against one session · turns and cost added by the plugin | code: the leaf's check passes; done is read from the code |
| **2 split one level** | does the agent make a good next level? | parents with 2 to 5 children · children with a description · levels until a leaf is one write | code for the first two. A model or you for: do the children cover the parent, and not overlap |
| **3 stay in the plan** | does the hook keep it in its task? | functions changed that no task names, with the hook and without | code: the plan against what was built |
| **4 talk while working** | do questions reach you, and answers reach it? | questions asked for each task · time a task waits for you · tasks finished on a wrong guess | code, and reading |
| **5 two agents** | are meetings found before the merge? | conflicts at the merge that no meeting announced | code: the merge against the plan |

And one number over all of them, the one that decides whether the tool is worth using:

> **the same plan, worked with V-NOC and without: tasks that pass every time, and what a finished task cost.**

If the tool does not move that number, the screens do not matter. If it does, you will know which part moved it, because you
changed one thing at a time.

Back to the [map](../README.md).

Sources: [Demystifying evals for AI agents](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents) · [How we built our multi-agent research system](https://www.anthropic.com/engineering/multi-agent-research-system) (start with a few cases; read the runs)
