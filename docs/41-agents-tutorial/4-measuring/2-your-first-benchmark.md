# 4.2 Your first benchmark ▶

```
your first benchmark
├── the question        does the state-keeper plugin make the agent better?
├── do, free            run the harness with a stand-in agent
├── read it             one trial, in five moves
├── do, real            six runs first, then eighteen
└── the built-in one    claude plugin eval
```

## The question

One question, two arms:

| Arm | Is |
|---|---|
| `plain` | Claude Code, and the task written in `STATE.md` |
| `plugin` | the same, with the state-keeper plugin of [1.5](../1-hooks/5-a-plugin.md) |

Three tasks on the toy project, three trials each. Both arms get the same words: *Do the task in STATE.md.*

## Do, free

`fake_claude.py` is a stand-in for the agent: it writes a canned answer and prints the kind of result Claude Code prints. It
costs nothing, and it is wrong on purpose now and then. Use it to see the harness work before you pay for a run.

```bash
cd docs/41-agents-tutorial/try/5-bench
python3 bench.py --claude ./fake_claude.py
```

*You should see* eighteen lines, one for each run, and then:

```
 arm      pass rate all trials off plan handoff  turns  cost $  total $
 plain   8/9       2/3              3     0/9       7   0.039     0.35
 plugin  9/9       3/3              0     9/9      10   0.037     0.39
```

| Column | Is |
|---|---|
| pass rate | runs whose code does what the task says, of all runs |
| all trials | tasks that passed in **every** trial: the honest number ([4.1](1-the-words.md)) |
| off plan | files changed that the task did not list |
| handoff | runs that left a handoff note |
| turns, cost $ | the middle value of a run |
| total $ | what the whole arm cost |

These numbers are made up by the stand-in. The table's shape is what you are checking.

## Read it

Open `bench.py`. One trial is five moves, and each is there for a reason:

| Move | In the code | Why |
|---|---|---|
| **1. a clean start** | the toy project is copied to a new, empty folder | no trial can see what another did. Agents have been caught reading an earlier trial's files |
| **2. the task goes in** | `STATE.md` is written from `tasks.json` | the same task, the same words, for both arms |
| **3. the agent runs, alone** | `claude -p "…" --output-format json`, and for the second arm `--plugin-dir` | `-p` runs one prompt with no person; the result comes back as JSON |
| **4. the outcome is graded** | the task's check is run; the files are compared with before; `STATE.md` is read | three graders, all on what is in the folder. None reads what the agent said |
| **5. a row is written** | `results.csv`, and one JSON file for each run | the table comes from the rows, and the files are for reading |

The flags of move 3:

| Flag | Does |
|---|---|
| `-p "<prompt>"` | one prompt, no conversation, then exit |
| `--output-format json` | the result as one JSON object: `result`, `is_error`, `num_turns`, `total_cost_usd`, `duration_ms`, `session_id` |
| `--permission-mode acceptEdits` | edits need no yes: nobody is there to give one |
| `--allowedTools "Bash(python3 *)"` | it may also run Python, to run the tests |
| `--max-budget-usd 0.50` | a run stops when it has spent this much |
| `--plugin-dir <folder>` | load a plugin for this run |

Hooks run in a `-p` run, which is why this can test a plugin. (`--bare` would switch them off.)

The check for a task is one line of Python that the agent never sees:

```python
import greet; assert greet.shout('Ann') == 'HELLO, ANN!'; assert greet.greet('Ann') == 'Hello, Ann!'
```

It checks the new thing, and that the old thing still works.

## Do, real

This runs Claude Code for real. **I did not run it while writing this, so I cannot tell you what it costs**; the cap is the
only promise: no run spends more than `--budget`.

```bash
python3 bench.py --trials 1 --model sonnet        # 6 runs. At most 6 × $0.50
```

Look at the table, then open two of the JSON files under `results/` and read what the agent said it did. Then:

```bash
python3 bench.py --trials 3 --model sonnet        # 18 runs
python3 bench.py --trials 1 --keep                # keeps each run's folder: go and look at one
```

Your own global plugins and `CLAUDE.md` are in both arms. They do not change the comparison; they do change the numbers.

**Then change one thing and measure again.** Three good first experiments:

1. Make `guard_edit.py` only warn (exit `0`, and print nothing) and see whether *off plan* rises.
2. Add a fourth task that needs a file the task does not list, and see what each arm does.
3. Kill the agent half way: give the first run a budget of a few cents, then run a second `claude -p "go"` in the same
   folder. Does the second run finish the task? That is the test of [2.2](../2-context/2-state-not-history.md), with a number.

## The built-in one

Claude Code has a benchmark for plugins built in:

```bash
claude plugin eval --help
claude plugin eval init          # asks you questions and writes a first suite
```

From its help: it runs the cases in a plugin's `evals/` folder, by default **with and without the plugin** and reports the
difference; `--runs` is 3 by default; `--json` gives every score; `--max-cost-usd` is a hard limit; `--threshold` makes it
fail below a score. Its graders are files, and a small model judges where code cannot.

Use `bench.py` first, because you can read all of it. Move to the built-in one when you want more cases and a report. I have
not used it: its help and its documentation are the guide.

Next: [3. Reading the results](3-reading-the-results.md)

Sources: [Run Claude Code programmatically](https://code.claude.com/docs/en/headless) · [Demystifying evals for AI agents](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents) · `claude --help`, `claude plugin eval --help` (2.1.325)
