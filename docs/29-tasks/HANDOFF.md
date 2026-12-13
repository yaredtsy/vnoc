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
- a step that changes a screen runs `tools/tasks-try` at the end and pastes its line to open in the report (`build/01` §2)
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
| **TK5** | done, `b443c69` + `fc7fae6` (what it settled: a table in `build/03` TK5), reviewed |
| **TK5a** | done, `081f039`, reviewed. Owed, as the first commit of TK6's prompt: the fixture's rename keeps the wire (`Post.to_dict` writes `body`; the ripple is the four users of `build/01` §4, the two tests out). `names` is a new key of a ripple's `task.toml` (`storage/02` §2): Fable to hear of it |
| **TK6** | done, `d27871f` + `081f0c0`, reviewed. Owed, as the first commit of TK24's prompt: a `done` leaf may be dropped; `approve` takes the top of what is proposed |
| **the order** | **by increments** ([`build/01`](build/01-order.md) §1, D26): a thing is built with its screen and the user tests it by hand before the next. **Next is increment 1, before TK7:** TK21 for the tree and the panel only, TK22, TK23, read-only, written out in `build/05` (*Increment 1, written out*); its rows of `build/01` §6 are decided; its prompt is in §7. After each increment the user's by-hand notes become rows of `build/01` §6 |
| **increment 1** | built and reviewed: TK21 `345296e`, TK22 `3babe2c`, TK23 `f6e6779`, what it settled `2069afd` (a table in `build/05`). The user's by-hand notes are not in yet (the user chose to go on): when they come, each becomes a row of `build/01` §6 |
| **increment 2** | built and reviewed: TK6's fixes `cd4baa0`, TK24 `381882b`, what it settled `4d2bf02` (a table in `build/05`). `tools/tasks-try` leaves Miniblog ready in `../vnoc-tasks-try/miniblog`. Owed, as TK7's first commit: *leaves* not *steps* in a plan's summary; `drop`'s `--help`. The user's by-hand notes of increments 1 and 2 are not in yet |
| **next: increment 3, edit** | the order is now (user, 2026-12-13): 3 edit (TK24a) · 4 planned code (TK9, TK25) · 5 work (TK7) · 6 answer, review (TK8, TK26) · stop 1. CRUD and the screens first; side effects and edge cases (what is learned, what a change sets off) after the core. TK24a is written out in `build/05`, its rows decided; its prompt is in §7. The disk had 1.8 GB free: the user frees space before the next prompt |
| **guarding against the agent** | no new rule and no new code now (hooks come later): the answer with no code, one row under *later, with hooks*, and go on. These need not go to Fable |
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

## 7. The prompt for the next step: increment 3 (TK24a, editing on screen)

Earlier prompts are in git (`git log -p -- docs/29-tasks/HANDOFF.md`).

```
You are implementing increment 3 of docs/29-tasks in the vnoc repo: TK24a (making and changing
tasks on screen), after one small commit of fixes owed by increment 2.
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: TK1 to TK6, increments 1 and 2 (TK21 to TK24, 381882b), and the plan's edits after them.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "Increment 3, written out" (all of it), and
    "Increment 1, as built" and "Increment 2, as built" (what was settled: follow it)
  docs/29-tasks/build/01-order.md §2 (the rules of every step, tools/tasks-try among them) and
    in §6 the rows of TK24a (all decided)
  docs/29-tasks/build/03-phase-1-files-and-commands.md, the first paragraph of TK7 (the fixes
    owed by increment 2)
  docs/29-tasks/design/02-screens.md §2 (the tree: drag, `+`) and §4 (the dock)
  docs/29-tasks/agents/02-commands.md §4 (what a plan's task must have) and §6 (your verbs)
  crates/vnoc/src/tasks/edit.rs, plan_file/, act.rs, serve.rs, cli/task/plan.rs, you.rs,
  server/tasks.rs, extension/src/tasks.ts, taskActions.ts, webview/src/sidebar/tasks/,
  webview/src/task/ as increment 2 left them

Commit 1: the fixes of TK7's first paragraph (a plan's summary and Your turn count leaves, not
  steps; drop's --help). Commit: `tasks TK24: a plan's summary counts leaves; drop's help`
Commit 2: TK24a, the files and tests of its section.
  Commit: `tasks TK24a: making and changing tasks on screen`

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model. Where you settle something the docs leave open
(a look, a word, a size), write it in a table "Increment 3, as built" in build/05, in a `docs:`
commit at the end.

Rules:
- No logic in TypeScript (P1): which edits a task allows, its numbers after a move, and every
  refusal come from the core. The page and the host send the edit and draw the answer.
- Every change goes through the commands' own functions (add, edit, move, restore), by you:
  nothing writes a file of the store but tasks/. A read never writes to the store.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks after each commit: cargo test -p vnoc --lib tasks; cargo test -p vnoc --test task
  (VNOC_DRIVER set to the release Python driver); for TK24a the lifecycle tests you add, the unit
  tests of shared/, webview/ and extension/ you touch, and the window suites VNOC_SUITE=tasks
  with the release drivers, as increment 2 ran them. After the last commit, once: cargo clippy
  -p vnoc --all-targets -- -D warnings and the unit tests of shared/, webview/, extension/ (not
  every window suite). Do not build debug drivers. Do not run cargo fmt or prettier on files
  outside this step. The disk is small: say how much is free at the start and at the end.
- At the end, run tools/tasks-try and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: per commit, what each file does; screenshots of adding a leaf (the quick pick),
of a task's plan open in an editor tab, and of the tree after a move (tools/media); the tests and
their results; the line tools/tasks-try printed; every place where the docs were silent or
disagreed, with the file and the line, and what you settled; anything you could not run.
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
