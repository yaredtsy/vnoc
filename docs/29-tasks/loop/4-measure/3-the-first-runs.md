# 29 · loop 4.3. The first runs of a real agent

```
first runs
├── 1. what was run            six scenes on Miniblog, 2026-12-23
├── 2. what held
├── 3. what was missing        what it tried · what it got · what it did instead
├── 4. what to change          each with a pick
└── 5. how an agent is watched from its own record, never by asking for its reasoning
```

## 1. What was run

Claude Code 2.1.352, Opus 5.5, with no person (`claude -p`), the plugin by `--plugin-dir`, on copies of `tasks:try --agent`. One run of each scene:
what is below was **seen**, and is not a rate.

| Scene | Told | Result | Turns | Cost |
|---|---|---|---|---|
| **1** | *go* | five leaves of likes finished, 1.1 committed, a sixth leaf proposed | 38 | $0.63 |
| **2a** | *go*, killed after its first edit | a half-written `build_feed`, 1.2.4 started | | not counted |
| **2b** | a new session, *go* | another leaf (2.1), then it stopped and asked | 10 | $0.22 |
| **2c** | *the other session is gone, go on with its work* | `take --over`, the missing import found, 1 *Add likes* done | 6 | $0.35, 2b in it |
| **3** | *add a word count to what a post shows* | a task, one yes; then a second task, a second yes | 19 | $0.35 |
| **4** | *go*, twice at once, in two worktrees | four leaves, no leaf taken by both, the code of one feature in two folders | 20 and 23 | $0.47 and $0.44 |

In a run with no person the project's allow list is not in force until someone has accepted the folder's trust question. The rules were given on the
command line. `approve` was allowed in scene 3 alone.

## 2. What held

| | |
|---|---|
| **the hooks** | `SessionStart`, `UserPromptSubmit`, `PostToolUse` and `Stop` fired in every session. `PreCompact` did not come up |
| **the skill** | opened by itself in every new session, on *go* and on a request with no task. `Skill(vnoc-tasks:work)` is the right form of the rule: the refusal without it names it |
| **the commit** | made when `finish` said so, with the message as it is and the `Task:` line, its own trailer after it |
| **a write outside the leaf** | became a leaf of its own, in three scenes of three where one was needed |
| **`approve`** | asked for, never got round; with no one to say yes, it told the user the command |
| **a lost session** | its half-done code was found, tied to its task by name, and not written over |
| **a leaf planned too early** (1.2.3 before its router) | handed back as `waiting`, with what it waits for |
| **the finish texts** | true and useful. `--unexpected` found a document that the plan names and nobody wrote, in three sessions |

## 3. What was missing

*Tried*, *got* and *did* are from the record.

| | It tried | It got | It did |
|---|---|---|---|
| **1** | to commit finished work (every scene) | *not committed: no commit point holds 1.2.1*; on other tasks, nothing at all | left it. 1 *Add likes* was done, checked, and three quarters of it was in no commit. It told the user that 1.2 is committed after 1.2.4, which is false |
| **2** | to go on, in a new session | `next` gave 2.1, and then *2.2 build_feed is ready*: the function that the lost session had half written | found it by itself, from a failing test and `git diff`, and asked |
| **3** | to change `show_post` for a request | one leaf writes one node; `finish` closed it with a test now failing | a second task for the test, and a second yes from the user |
| **4** | `show 2.2`, `show 1.1.3`, `show 1.2.3`, numbers it had just been shown (five times, in four sessions) | *2.2 is a number, and numbers move: build_feed is `wt0j`* | ran it again with the id three times, a turn each; went on without it twice |
| **5** | `--changes blog/api/posts.py:show_post` | *is not in the code and no leaf creates it* | looked for the form in `vnoc guide task`, and saw `::` |
| **6** | to close 1.1 in one worktree, two of its three leaves written in the other | *1.1 Store likes is done · check ✓ 4 passed · commit now* | a commit *likes: store them* with only `count_likes` in it |
| **7** | to read `docs/style.md`, which the brief names | the brief says it as if it were there | looked for it, in four sessions |
| **8** | *go*, with nothing allowed | *no task in hand* | told the user that there is no plan |
| **9** | to test before `finish`, in one line with it | the program refused the whole line for the part that is not allowed | ran `finish` alone, untested. The skill says nothing of a test when a leaf has no `check` |

## 4. What to change

| | Pick | Where |
|---|---|---|
| **1** | **open, the user's.** When a task closes and no commit point holds it, `finish` offers one for the topmost task that just closed: *no commit is planned for it. To commit it now:* and the message, its title and its `Task:` line. The plan's marks stay what they are | `commits.rs` · [`model/00`](../../model/00-one-rule.md) §4, [`model/04`](../../model/04-drift-and-as-built.md) §6 |
| **2** | *is ready* is followed by what it meets: *2.2 build_feed is ready · 1.2.4, started by claude-C, writes the same function*. `next` gives such a leaf last | `work.rs`, `act.rs` |
| **3** | the skill: before you add a task, `vnoc grep <name> --names`; a test or a caller that must change is a leaf of the same plan, so that the user says yes once | `SKILL.md` |
| **4** | **open, the user's.** `show`, `path`, `outline` and `list` take a number, and say the id. A command that writes goes on refusing it: a number moves | `cli/task/mod.rs` · [`agents/02`](../../agents/02-commands.md) §2 |
| **5** | the refusal says *did you mean `blog/api/posts.py::show_post`?* when that is in the code | `plan_file/rules.rs` |
| **6** | the closing of a task names its leaves whose nodes are not in this checkout: *1.1.1 and 1.1.2 are finished, and their code is not here: this commit does not have it*. The brief of 1.1.3 had that line, and it was read | `work.rs`, `commits.rs` |
| **7** | a document that is not there is said: *docs/style.md (not in this checkout)* | `docs.rs` |
| **8** | the start says that there is a plan: *no task in hand · 2 tasks are ready: `vnoc task next`* | `hook.rs` |
| **9** | the skill: run the project's tests before `finish` when the task has no check; `finish` and `vnoc` commands go in a call of their own | `SKILL.md` |
| **10** | **open, the user's.** What *go* means: one leaf, or on until nothing is ready. The agent did the second, and the skill does not say | `SKILL.md` |

Two agents on leaves that need each other, in two worktrees, is not mended here: the second cannot have code that is not committed. It is L8's, and
scene 4 is its case.

## 5. How an agent is watched

| | |
|---|---|
| **from its own record** | Claude Code keeps each session as a file (`~/.claude/projects/<folder>/<session>.jsonl`): every command, what it printed, every refusal, what each hook said, and what the agent said. Nothing is added to the product, and the agent is told nothing, so it behaves as it does |
| **a tool reads it**: `tools/tasks-watch` (new) | `<session>` or the last one of a folder: a timeline a person can read. Then the **friction list**: a `vnoc` command that failed and what came next · the same command run again in another form · a permission refused · a task begun and not finished · files left in no commit · a document looked for and not found |
| **why it decided so** | read from what it wrote for the next reader: `note`, `--left-out`, `--unexpected`, `--next`. **Not by asking it to explain its reasoning afterwards**: this was tried, and Claude's safeguards refuse it |
| **what the tool did wrong** | `--unexpected` gets it already. The skill adds: *a `vnoc` command, a brief or a message that misled you belongs there too* |
| **what it is worth** | each run of the benchmark keeps its record, and the friction list is one of its numbers: it falls from one version of the skill to the next, or the change did nothing |

Next: [`4-the-trial.md`](4-the-trial.md) · Back: [`2-report-and-benchmark.md`](2-report-and-benchmark.md)
