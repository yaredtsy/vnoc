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
- light checks per commit (`cargo test -p vnoc tasks`, clippy on the crate); **the full suites once, after the last commit of a phase**
- a finding needs evidence; if the plan is wrong or silent, stop and say so
- a step that settles a `[check]` or a `[measure]` writes the answer into the file that asked
- the workspace's tests need the three drivers built at this version (TK0's report: the prebuilt 0.4.0 ones fail 7 tests on
  version strings). `cargo test -p vnoc tasks` needs none

## 6. Where the build stands

| Step | State |
|---|---|
| **TK0** | checks 1, 3, 4, 7, 8 run, answers in the docs. **Checks 2 and 5, and the agent runs of 6, are by hand: the user's, not done.** The guide-word sweep (`build/02`, `stories/01` §8) is not done: yours, on paper |
| **TK1** | done, `760041c`, and **TK1a** `5a5c27d` (the top task has no number), both reviewed |
| **TK2** | done, `dd12a57` + `eb96482` (its answers), reviewed. The race test ran on macOS only: CI runs it on Windows once the branch is pushed |
| **TK2a** | done, `b6fc100`, reviewed: a write is all or none (the journal). A leftover temporary file of a journal is a row before TK5 |
| **TK3** | nothing open. Its prompt is in §7. Then **TK3a**, the Miniblog fixture (`build/03`), then TK4 |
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

## 7. The prompt for the next step: TK3

Then TK3a (the Miniblog fixture, `build/03`), then TK4. The prompts of TK1 to TK2a are in git (`git log -p -- docs/29-tasks/HANDOFF.md`).

```
You are implementing step TK3 of docs/29-tasks in the vnoc repo: what is computed, with no disk.
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: TK1 and TK1a (the formats, the fold), TK2 and TK2a (the store, the journal).

Read first, in this order:
  docs/29-tasks/build/03-phase-1-files-and-commands.md, the section "TK3" (all of it, with its
    paragraphs "The whole plan", "What a task is told", "Removing", "Needs on what is used",
    "Nodes inside nodes")
  docs/29-tasks/build/01-order.md §2, §3 and §4 (rules for every step; where each file goes;
    the fixture: the three Miniblog plans your tables are written from)
  docs/29-tasks/model/00-one-rule.md (all: it is short, and it wins over every other file)
  docs/29-tasks/model/02-ghosts-and-new-code.md §1, §2, §7 (ghosts; new files and folders; the
    ghost tree)
  docs/29-tasks/model/03-needs-flags-experiments.md §1, §2, §3 (needs; order inside a unit;
    nodes inside nodes)
  docs/29-tasks/model/01-task-and-touch.md §3 (the why; adds; removes)
  docs/29-tasks/model/09-context-rules-skills.md (what a task is told)
  crates/vnoc/src/tasks/plan.rs (the fold: Plan, unit_of, the numbers)
  crates/vnoc/src/node_ref.rs (resolve_ref: what IndexCode wraps), grep.rs (grep: what
    named_in is built on)

Build, with no disk access in what is computed:
  tasks/code.rs, tasks/ghost_tree.rs, tasks/compute.rs, tasks/why.rs, tasks/told.rs
  (and their lines in tasks/mod.rs). Whether a node exists is asked through Code and nowhere
  else; IndexCode is the one file of the module that touches the index.
  Where build/03 says "the settings" (why-min-words, the preset), use what `balanced` says, in
  one place: tasks::when::answer, a stub (build/03, the top of phase 1).

Tests: every list under TK3 in build/03, as tables in the module, with ListCode (a list of
addresses) and a Notes that is a list. No driver, no file, no git. The plans in the tables are
the Miniblog plans of build/01 §4 where the test names them (the likes plan), and small made-up
ones where it does not.

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model.

Rules:
- Nothing under extension/, webview/ or shared/ changes. In crates/, only crates/vnoc/src/tasks/.
- No process is started, no file is read or written by what TK3 builds.
- A finding needs evidence: the test and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks: cargo test -p vnoc tasks, and cargo clippy -p vnoc --all-targets -- -D warnings.
  Not the full suites.
- One commit: `tasks TK3: ghosts, needs, order, ready and waiting, computed (no disk)`.
  If you settle a [check] of this step, a second commit `docs: 29: TK3's answers`. Do not push.
- The disk of this machine is nearly full: build in debug only; do not delete anything outside
  this worktree's target/.

Report at the end: what each file holds; the tests and their result; every place where the docs
were silent or disagreed, with the file and the line; what you chose where they were silent;
anything you could not do.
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
