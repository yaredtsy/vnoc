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
| **Plain words.** Short sentences, no jargon, the example from Miniblog or Minicart | |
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
- light checks per commit (`cargo test -p vnoc tasks`, clippy on the crate); **the full suites once, after the last commit of a phase**
- a finding needs evidence; if the plan is wrong or silent, stop and say so
- a step that settles a `[check]` or a `[measure]` writes the answer into the file that asked
- the workspace's tests need the three drivers built at this version (TK0's report: the prebuilt 0.4.0 ones fail 7 tests on
  version strings). `cargo test -p vnoc tasks` needs none

## 6. Where the build stands

| Step | State |
|---|---|
| **TK0** | checks 1, 3, 4, 7, 8 run, answers in the docs. **Checks 2 and 5, and the agent runs of 6, are by hand: the user's, not done.** The guide-word sweep (`build/02`, `stories/01` §8) is not done: yours, on paper |
| **TK1** | done, `760041c`, reviewed. One fix owed, **TK1a**: the top task has no number (`build/03` TK1). Its prompt is in §7 |
| **TK2** | done, `dd12a57` + `eb96482` (its answers), reviewed. The race test ran on macOS only: CI runs it on Windows once the branch is pushed |
| **TK2a** | the journal (a write is all or none), `trashed.toml`'s keys, a `.git` that points at nothing (`build/03` TK2a). Its prompt is in §7, after TK1a's |
| TK3 and on | each has rows in `build/01` §6 |

What TK0 found that the plan did not know, each now a row of §6:
the fixture imports `vn_logger` (TK3) · *landed* cannot tell "landed, then changed" from "never landed"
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

## 7. The prompts for the next steps: TK1a, then TK2a

One coding session at a time: TK2a is handed out after TK1a's report is reviewed. Then TK3.

### TK1a

```
You are implementing step TK1a of docs/29-tasks in the vnoc repo: one fix to TK1 (760041c).
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.

The fix: the top task has no number; every task under it is numbered by its place.
TK1 numbers a top task with no unit mark under it as "1" and its tasks "1.1", "1.2". The docs say
otherwise. Read first:
  docs/29-tasks/build/03-phase-1-files-and-commands.md, TK1, the row of tasks/plan.rs
  docs/29-tasks/model/07-plans-and-tasks.md §4.6, the picture: "Add discount codes" has no
    number, its tasks are 1 and 2
  docs/29-tasks/agents/02-commands.md §3, the first two lines of the brief:
    "2.3 ✎ checkout_order … under Add discount codes › 2 Apply a discount"

What changes, in crates/vnoc/src/tasks/plan.rs only:
  - every task with no parent has no number, whether it is a unit, above units, or a leaf
  - the tasks under a top are 1, 2, … by place; under them 2.1, 2.2, …; a ripple 2.3↳; as now
  - two tops each number their own tasks from 1
  - what could not be placed has no number, as now; label() is unchanged (key, else number,
    else id)
  - the doc comments of number(), number_the_tree() and the tests say the same

Tests: change the tests that expect a top to be "1" (they encode the wrong rule; say which ones
in the report). Add one: "Add discount codes" with "Store and look up codes" (place 1) and
"Apply a discount" (place 2, with three leaves): the top has no number, 2.3 is the third leaf.

Rules:
- Only crates/vnoc/src/tasks/plan.rs changes. No docs change.
- Stage by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks: cargo test -p vnoc tasks, and cargo clippy -p vnoc. Not the full suites.
- One commit: `tasks TK1a: the top task has no number`. Do not push.
- If the docs are wrong or silent, stop and say so, with the file and the line.

Report: what changed, which tests changed and why, the test results.
```

### TK2a

```
You are implementing step TK2a of docs/29-tasks in the vnoc repo: the journal, so that a write
to the store is all or none. Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan.
Do not create a branch. TK2 (dd12a57) built the store; TK1a fixed the numbers.

Read first, in this order:
  docs/29-tasks/build/03-phase-1-files-and-commands.md, the section "TK2a" (all of it), and in
    TK2 the paragraph about Change and its table of what a reader sees
  docs/29-tasks/model/00-one-rule.md §8 (S6, and "the writes that touch several tasks": all
    of it is written, or none of it)
  docs/29-tasks/storage/02-the-files.md §1 (journal.json in the layout), §5 (journal.json,
    trash/ and trashed.toml), §7 rule 4 (a torn last line)
  docs/29-tasks/storage/01-where-it-lives.md §2, rule 3 (a .git file that points at nothing)
  crates/vnoc/src/tasks/store.rs and place.rs as TK2 left them
  crates/vnoc/src/userdata/atomic.rs (write_atomic: the temporary file, sync, rename)

Build, in crates/vnoc/src/tasks/store.rs and place.rs only:
  - the journal: every Change is written whole into <store>/journal.json first, atomically;
    the rename is the moment the change counts; then it is applied in TK2's order; then the
    journal is deleted. A Change that only adds one line to one log writes no journal.
  - every open of the store that finds a journal, a read too, takes the lock, looks again,
    finishes it, deletes it, and only then reads or writes.
  - applying is safe to do twice: whole files replaced; a log line whose id the log holds is
    skipped; a torn last line (no \n) is cut off before a line is added; a trash move whose
    source is gone and whose target is there is done; rev is set to the number the journal
    holds, never increased.
  - trashed.toml: the keys id, at, tasks (removed_at goes).
  - a .git file whose gitdir points at nothing: Place::find refuses with the reason, and
    nothing is made. The test at place.rs that expects NoGit there changes, and says why.
The form of journal.json is store.rs's own (storage/02 §5): no other file reads it.

Tests: the list under "Tests" in TK2a. TK2's tests that stop a Change after a step and look
(what_a_reader_sees_between_the_writes, a_crash_after_any_step_…) change to say what the
journal gives: after a crash and an open, all of the change; the table of what a reader sees
during a write stays true.

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line.

Rules:
- Only crates/vnoc/src/tasks/store.rs, place.rs (and testgit.rs if a helper is needed) change.
  No docs change, unless the step finds something to answer: then a second commit.
- No process is started by the code. No git is called by the code.
- A finding needs evidence: the test and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks: cargo test -p vnoc tasks, and cargo clippy -p vnoc --all-targets -- -D warnings.
  Not the full suites.
- One commit: `tasks TK2a: the journal: a write is all or none`. Do not push.

Report: what changed in each file; which tests changed and why; the test results; the cost of
the journal on one write (the time of TK2's write with and without it, release build); every
place where the docs were silent or disagreed, with the file and the line.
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
