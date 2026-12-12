# 29. Handoff: planning and reviewing the tasks build

For the agent that takes this over (Opus). Written 2026-12-09. Read this file first, then the files of §3.

## 1. Your role

You plan and you review. You do not write product code. A coding agent (Sonnet) builds each step from a prompt you write; the
user runs it and pastes its report to you. A third agent (Fable) designed this plan with the user and is asked only the
high-level questions (§8).

| You do | You do not |
|---|---|
| write the prompt for the next step | write code under `crates/`, `extension/`, `webview/`, `shared/` |
| review each report against the diff | take a report's word for anything you can check |
| keep `docs/29-tasks/` true: what was built, what was measured, what is open | decide a design question alone |
| ask the user for the decisions a step needs, each with your pick | edit the plan while a coding step is running in the same worktree |

## 2. Where things are

| | |
|---|---|
| the plan | `docs/29-tasks/`, this folder |
| the branch | `tasks-plan`: the plan **and** the build. No other branch is made. `main` is merged into it (release 0.5.0) |
| the worktree | `../vnoc-tasks-plan`. The checkout `vnoc/` is on `main` and is not touched |
| pushed | nothing after `85e1122`. Pushing is the user's act |
| the user's primers | `../vnoc_playground/primers`: animated walk-throughs of the stories, built by another session. Read only. Never commit there |
| built so far | TK0: `crates/vnoc/examples/tasks_checks.rs` (`4309a85`), its answers in the docs (`246e556`) |

## 3. Read, in this order

1. `README.md`: what ships first, the decisions D1 to D50, the open questions.
2. `model/00-one-rule.md`: the rule everything follows. Where another file says more, this one wins.
3. `build/01-order.md`: the rules for every step (§2), the module (§3), and **§6: what must be decided before which step**.
4. The step you are about to hand out, in `build/03` (phase 1) or `build/04` (phase 2), and every model file it names.
5. `stories/03`, `04`, `05`: the three stories on paper, with their findings.

`agents/06-context-and-seams.md` is a direction, not a build step. Nothing in it is built until the user says so.

## 4. How to work with this user

These are the user's own rules, learned the hard way. They hold for every message.

| Rule | Why |
|---|---|
| **Say back what you understood, and your own view, before you edit the plan.** Never apply a correction literally in the same turn | their messages are short and not in their first language; a literal reading is often wrong. A session before this one rewrote one section four times that way |
| **Explain before you ask them to decide.** Say which decisions were made by an agent | this plan was written by agents; the user is learning it and testing it. A "pick" they never understood is not their decision |
| **One topic at a time.** List the exact edits and wait for a yes | |
| **Plain words.** Short sentences, no jargon, the example from Miniblog | |
| **A finding needs evidence**: the command and its output, a file and a line | "probably" is not a finding |
| **The plan says only what is true now.** Rewrite; never keep "was", "changed on", "moved from" | a builder reads it as the design |
| **If two of their messages seem to disagree, say so and ask which holds** | |
| **Push back when you disagree, with the reason** | they want a partner, not a typist |

Git:

| Rule | |
|---|---|
| stage by explicit path. Never `git add .` or `git add docs`. Never touch `docs/futureplan/` | it once swept in files that were not meant |
| commit a plan edit after the user has said yes to the edit; say that you did | |
| one coding session in a worktree at a time | you and the coder share `../vnoc-tasks-plan` |
| your commits end with your own `Co-Authored-By` line; a prompt never tells the coder which trailer to use | |

Agents you start: no Fable sub-agents (cost). Review yourself, or use Sonnet or Haiku for a search.

## 5. The loop, for every step

1. **Blockers.** Open `build/01` §6. For each open row of the step: explain it in plain words with its example, give the pick,
   ask. When the user answers, write the decision into the model file it belongs to (not as a note: as the design), and take
   the row out of §6.
2. **The prompt.** The shape is in §7. It names the files to read, what to build, what not to touch, the tests, the commit
   message, and the rules below. It never restates the design: it points at the docs.
3. **The report.** The user pastes it. Read **the diff**, not only the report (`git show --stat`, then the files). Check:
   every claim against the code or the docs it changed · that nothing outside the step's files moved · every `[check]` and
   `[measure]` the step owed is answered in the file that asked · what the coder chose where the plan was silent · what it
   could not run.
4. **What is left open** goes into `build/01` §6, on the step it blocks, with a pick.
5. **Tell the user**: what holds, what you found, what they must decide, what is next. Then update the memory file
   `tasks-handoff.md`.

Rules that every prompt carries:

- stage by explicit path; never `git add .` or `git add docs`; do not touch `docs/futureplan/`; do not push
- light checks per commit (`cargo test -p vnoc --lib tasks`, clippy on the crate); **the full suites once, after the last commit of a phase**
- a finding needs evidence; if the plan is wrong or silent, stop and say so
- a step that settles a `[check]` or a `[measure]` writes the answer into the file that asked
- the workspace's tests need the three drivers built at this version (TK0's report: the prebuilt 0.4.0 ones fail 7 tests on
  version strings). `cargo test -p vnoc --lib tasks` needs none

## 6. Where the build stands

| Step | State |
|---|---|
| **TK0** | checks 1, 3, 4, 7, 8 run, answers in the docs. **Checks 2 and 5 are by hand: the user's, not done** (5 before TK19, 2 before TK21; check 5 also records each agent program's variables and whether its commands have a terminal on standard input: who a command is by rests on it). Check 6's agent runs are measured at TK11. The guide-word sweep (`build/02`, `stories/01` §8) is not done: yours, on paper |
| **TK1** | done, `760041c`, and **TK1a** `5a5c27d` (the top task has no number), both reviewed |
| **TK2** | done, `dd12a57` + `eb96482` (its answers), reviewed. The race test ran on macOS only: CI runs it on Windows once the branch is pushed |
| **TK2a** | done, `b6fc100`, reviewed: a write is all or none (the journal). A leftover temporary file of a journal is a row before TK5 |
| **TK3** | done, `24f86fd`, reviewed. **TK3b** `b0bb3fb` (the step at place 0; a removal waits for its callers) and **TK3a** `2622585` + `fb60766` (the Miniblog fixture, its checks in `build/01` §4), reviewed |
| **TK3c** | done, `f2d84d6`, and the fixture's getter and setter `PostQuery.word` (`9d721cf`), reviewed |
| **TK3d** | done, `cc6d489`, reviewed |
| **TK4** | done, `54b0bda` + `ab54c2d` (the [check]: a folder is found by path, no ID; what the step settled where the docs were silent: a table in `build/03` TK4), reviewed. Its tests' hand-written store says *Minicart* and `blog/store/counts.py`: TK5 moves them onto `plan` and the real likes plan |
| **TK5** | next: nothing open. Decided before it: Q2 (flat TOML), F4, E11, `your-plan` (a 15th family, default `off`) and who a command is by (`storage/02` §6, with `names.toml`) |
| **TK4b** | the project root's rules first in every brief. It floats: done whenever A17 of `docs/21` (docs on the project root, built by the user in another session on its own branch from `main`) is merged into `tasks-plan`. No step waits for it |
| TK4 and on | each has rows in `build/01` §6 |

What TK0 found that the plan did not know, each now a row of §6:
*landed* cannot tell "landed, then changed" from "never landed"
(TK13) · an ID written into a nested def's comment moves the outer def's hash (TK16) · a function moved between files is not
joined by its ID (TK17).

**Phase 2 (`build/04`) was not read through** after the decisions of December. Phase 1 was. Read phase 2 against `model/` before TK12.

Decided with the user, and in the files:

| Decision | Where |
|---|---|
| pass-down with its hold, the ladder of leads, `object`, and an agent as a review stage are **built after stop 2**. The first build: a change above a task is a quiet mark; `ask` goes to the user; review stages are `command` and `you`; `[lead]` and `[[reviewer]]` stay in the file | `model/07` §4.5, `build/05` |
| the ladder: up one lead at a time; a change comes down to whoever it concerns; a no goes down the asker's path; a lead that agrees changes the plan; a lead is a choice, on any task | `model/07` §4.5 |
| a rename is always a change of the plan (`renamed`): the agent proposes, never renames | `model/02` §1 |
| the name is *ripple* · `hand-back --why waiting` · a leaf that becomes a draft keeps its write and ripple as its scope | `model/01`, `agents/02` §5, `model/07` §4.1 |
| the build is on `tasks-plan` | `build/01` |
| a bare repository opened on its own folder has the store its worktrees have; plans of new code work there, work verbs do not | `storage/01` §2 |
| `list`, `next`, `turn` read every `task.toml` and the logs of the tasks that are not done, dropped or landed | `storage/01` §4 |
| where a unit is worked is a choice, `[tasks] place`: a worktree, a branch in this checkout, or this checkout as it is (D51). Phase 1 is `here` | `model/03` §2 |
| a task may have a home folder; documents have names; a sub-task points at the ones it needs; `export` writes the tree there (D52). Read in TK4; used for real in TK11a, after stop 1 | `model/07` §4.4, `build/03` TK11a |

Rejected by the user; do not bring back: narrowing a change by the nodes a paragraph names · a commit mark placed by the system ·
the top of a file as a node of its own · automatic trial merges · many tagged markdown files on a task.

Open and not blocking a step: where rules, skills and documents go when a task is done (one *Keep*) · the four questions of
`agents/06` §9 · the hold's trigger (a typo would hold every agent): the user wants a story before it goes into the plan.

## 7. The prompt for the next step: TK4

Earlier prompts are in git (`git log -p -- docs/29-tasks/HANDOFF.md`).

```
You are implementing one step of docs/29-tasks in the vnoc repo: TK4 (reading: vnoc task list,
show with the brief, turn, outline; the rules, skills and notes a task is told).
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: TK1 to TK3d (cc6d489), and the plan's edits after them.

Read first:
  docs/29-tasks/build/03-phase-1-files-and-commands.md, the section "TK4" (all of it). Not
    "TK4b": the project root's rules are a later step; do not build them
  docs/29-tasks/build/01-order.md §2 (the rules of every step), §3 (the module), §4 (the
    fixture and its plans)
  docs/29-tasks/agents/02-commands.md §3 (the brief: its parts, with the example), and the rows
    of list, show, turn and outline
  docs/29-tasks/model/09-context-rules-skills.md §3, §4, §6 (rules on the code and on the task,
    their order, the limit, the picture of a brief)
  docs/29-tasks/model/07-plans-and-tasks.md §4.4 (documents: home, name, always, docs) and §4.6
    (the top task: no number, one line of what the project is)
  docs/29-tasks/storage/02-the-files.md (task.toml, log.jsonl: what the store holds)
  crates/vnoc/src/tasks/ as TK3d left it (plan.rs, compute.rs, code.rs, told.rs, here.rs), and
  crates/vnoc/src/cli/ (args.rs with Tour(TourCommand), style.rs, show.rs) for the patterns

What to build: the files and the tests of TK4's section, and only those. In short:
  - vnoc task list · show <id> (the brief; --log, --plan, --rules, --prompt on a step) · turn ·
    outline; --json with "schema": 1; a start of an id is enough when one task has it
  - tasks/brief.rs (the brief as data, and print), tasks/turn.rs
  - what a task is told: rule notes (the tag through [tasks] rule-tag, default `rule`), skills,
    CONTEXT with each node's why and its notes' titles, each line with its source, the limit of
    40 lines; documents (DOCS): its own, those above it it names in `docs`, those above it marked
    `always`; a task that names none sees its own and the `always` ones
  - `vnoc show <node> --rules`: the rules that reach a node, with no task
  - the [check] of the section: a folder with no note of its own, under one with a rule note,
    is found without an ID. Write the answer into build/03 TK4, where it asks
  - crates/vnoc/tests/task.rs and tests/common/: a helper that copies the Miniblog fixture into a
    temp repository (outside this one) and writes a store from hand-written task.toml and
    log.jsonl files. **These tests run IndexCode on Miniblog for the first time**: a touch's node
    is found, a ghost is not, CONTEXT says where each node is. Use the Python driver
    (VNOC_DRIVER, as tests/cli.rs does). It is built in release at
    drivers/python/target/release/vnoc-driver-python; do not build a debug driver (the disk is
    small). Nothing in this step needs the TypeScript driver
  - the golden files the section names, made with VNOC_BLESS=1 and read before they are
    committed

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model. A brief part that needs something built in a
later step (a commit point's "not yet", a flag, a drift): leave it out and name it in the report.

Rules:
- Nothing under extension/, webview/ or shared/ changes. In crates/, only what TK4 names.
- Nothing outside tasks/ and cli/task/ learns the store's formats. No process is started by the
  code. No git is called by the code. A read never writes to the store.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks: cargo test -p vnoc --lib tasks, cargo test -p vnoc --test task (with VNOC_DRIVER set),
  and cargo clippy -p vnoc --all-targets -- -D warnings. Not the full suites. Do not run
  cargo fmt on files outside this step.
- Commit: `tasks TK4: vnoc task list, show (the brief), turn`, and a `docs:` commit after it if
  the [check] or a gap needs one.
- Do not push.

Report at the end: what each file does; the golden files, with one of them pasted (task-show.txt);
the tests and their results; the [check]'s answer; every place where the docs were silent or
disagreed, with the file and the line; what you left out for a later step; anything you could
not run.
```

## 8. What goes to Fable, and what does not

The user wants only the high-level questions to reach Fable. Everything else is yours.

| Yours | To Fable |
|---|---|
| the prompt of a step; the review of a report | a change to the rule of `model/00`, or to one of D1 to D50 |
| stale text, counts, links, a step's wording | a change to `task.toml` or `log.jsonl` after TK1 has landed |
| a row of `build/01` §6 that has a pick and touches one file | a finding that touches more than one model file, or that two decisions answer differently |
| a failing test, a missing tool, a flaky check | anything about the ladder, pass-down, the hold, the seams of `agents/06`, or *Keep* |
| what a trial's numbers mean for the skill's words | whether a phase is cut, split or reordered |
| | a message of the user about the design that you can read two ways, after you have asked them once |

To bring a question: write it so it can be answered cold. The question in one sentence · the two or three options · what
each changes, with the file and the section · the evidence · your pick. The user carries it over.
