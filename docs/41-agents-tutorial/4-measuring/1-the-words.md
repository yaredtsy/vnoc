# 4.1 The words

```
the words
├── six words            task · trial · grader · outcome · transcript · harness
├── three graders        code · a model · a person
├── two pass rates       once is enough · every time
└── what to count        for an agent that writes code
```

An agent does not do the same thing twice. So "I tried it and it worked" says almost nothing. Measuring an agent means: the
same tasks, several times each, graded the same way, before and after one change. The measurement has a name, an **eval**, and
a few words.

## Six words

| Word | Is | In the benchmark of [step 2](2-your-first-benchmark.md) |
|---|---|---|
| **task** | one test: what the agent is given, and what counts as success | "add `shout(name)` …", and a line of Python that checks it |
| **trial** | one attempt at a task. Several, because the result varies | 3 for each task |
| **grader** | the thing that scores a trial. A task may have several | three: the code works · nothing else was changed · a note was left |
| **outcome** | what is true in the world afterwards. Not what the agent said | the files in the folder when the agent has stopped |
| **transcript** | the full record of a trial: every message and tool call | one JSON file for each run |
| **harness** | the program that runs it all | `bench.py` |

The most important line in this file: **grade the outcome, not the claim.** Anthropic's example: an agent says "your flight is
booked"; the outcome is whether a booking exists in the database. An agent that writes "all tests pass" has told you nothing.
Run the tests.

One more pair, which gives the thing you compare its name: an **arm** is one setup under test. Two arms: the agent as it is,
and the agent with your change.

## Three graders

| Grader | Good | Bad | Use it |
|---|---|---|---|
| **code** | fast, free, the same every time | says no to a right answer in a form it did not expect | first, wherever you can: does it build, do the tests pass, is the file there |
| **a model** (an "LLM judge") | can judge what code cannot: is the explanation right, is the plan sensible | varies, costs money, must be checked against people | for quality, after the code graders pass |
| **a person** | the standard | slow and expensive | to check the other two, and to read transcripts |

For an agent that writes code, the code grader does most of the work: the task is solved when the new tests pass and the old
ones still do.

## Two pass rates

Say a task passes 75% of the time, and you run 3 trials.

| | Means | With 75%, 3 trials | Use it when |
|---|---|---|---|
| **at least once** (pass@k) | one of the k trials passed | 98% | one success is enough: you will pick the best of three |
| **every time** (pass^k) | all k trials passed | **42%** | people rely on it: it must work whenever they ask |

The same agent is "98%" or "42%". For a tool people use every day, **every time** is the honest number. The benchmark prints
it as *all trials*.

Two kinds of test set, by what they are for:

| | Starts at | Is for |
|---|---|---|
| **capability** | a low pass rate | things the agent cannot do yet: a hill to climb |
| **regression** | near 100% | things it can do: tells you when a change broke one |

## What to count

For every trial of a coding agent:

| Count | It tells you |
|---|---|
| **passed** | does it work |
| **turns** and tool calls | how much work it took |
| **tokens**, or cost | what it cost |
| **time** | how long you waited |
| what it changed that it was not asked to | can you trust it alone |

A change is good when it passes more often, or as often for less. Cheaper and worse is not an improvement. And judge the cost
of a finished task, not of a request: a cheap run that needs a second run is not cheap.

Next: [2. Your first benchmark](2-your-first-benchmark.md)

Sources: [Demystifying evals for AI agents](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents)
