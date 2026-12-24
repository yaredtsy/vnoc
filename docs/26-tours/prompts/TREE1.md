# TREE1: the tour skill plans from the question down; the first comparison

You are in the worktree `/Users/yared/Documents/Programing/rust/vnoc-tour-top-down`, branch `tour-top-down`. Someone else designed this and reviews your work;
you build this step and stop. The design is `docs/26-tours/07-plan-as-a-tree.md`: read it in full first, then `skills/vnoc-tour/SKILL.md`, `crates/vnoc/guide/tour.md`, `crates/vnoc/guide/page.md`,
`crates/vnoc/tests/guide.rs`, and `tools/agent-trial/README.md`.

## 1. The texts
- Put in the texts of §6. The wording in the fences is final; around it, take out every sentence that says the opposite (12 stops, asking the size first, "find the route first", "do not prepare the whole tour first").
  Nothing may be said twice in the skill. If a sentence of the design is wrong about what the tool does, stop on that sentence and report it: do not reword it.
- The new examples in the guide are real runs on the sample (`tests/guide.rs` runs them). First check by hand on the sample that `add` works on a finished tour and what a second `finish` prints; the text says what you saw.
- `tour.md` may grow to 320 lines and `page.md` to 66: change the two limits in the test, no more. The skill stays under 120 lines.
- Tests in `tests/guide.rs`, in the way of those there: the skill has the 2-5 rule, breadth first, at most 8, the question with branches, the `--from` rule; neither the skill nor the guide says "12 stops"; the help of `tour add` gives the budgets the command uses, read from the constants if they are reachable.
- `docs/26-tours/04-skill.md` §1 row 2 and row 4 and the README's file list get a pointer to 07, one line each; its recorded trial results stay as they are.

## 2. Build and check
- Debug build of `vnoc` only (`cargo build -p vnoc`). The drivers: use the built ones in `/tmp/vnoc-film10/bin` (`vnoc-driver-python`, `vnoc-driver-typescript`), copied beside your binary; do not build them. If one is missing, say so before building anything.
- While you work: `cargo test -p vnoc --test guide` only. Once, at the end: `cargo fmt --check`, clippy for `vnoc`, `cargo test -p vnoc`.
- Disk: 8.7 GB free. Stop and report under 2 GB.

## 3. The comparison (§7)
- Old = the 0.6.0 program `/tmp/vnoc-film10/bin/vnoc` with the skills it installs; new = your build with the skills it installs. Copy the old program out of `/tmp/vnoc-film10` first: other work rebuilds that folder.
- q1's project: the film's export, state `bare` (`../vnoc-t3-storage-film/tools/media/lib/t3s-project.mjs`: read it, and call it with a work folder of your own; change nothing in that worktree). q2's: film 9's export (`lib/agents-project.mjs` there). Each run gets a fresh copy with
  `vnoc init` and `vnoc agent install --agent claude --permissions`; HEAD stays upstream's.
- Claude Code headless, `--model sonnet`, the permissions of the trial harness (what the install writes, plus reading, `git show`, `git diff`, `git log`). Extend `trial.py` with q1 and q2 if that is the smaller change, or write a small script beside it. A cap of 15 minutes a run. A run that stops on a login or a usage limit: stop everything and report.
- One run at a time. Print a line as each starts and ends, and read the log at least once a minute: no silent waits.
- Order: q1 new, then **look at it yourself**. If the skill did not load, or a command it names does not work, fix the cause if it is in your build and say so; else go on: q1 old, q2 new, q2 old, the second runs, then q3.
- **Never change the skill's wording because of a result.** That is the reviewer's.

## Keep and report
- Kept in `tools/agent-trial/runs/tree1/` (git-ignored): for each run the transcript, the tour as JSON and as `show --text`, the last message; and `compare.md` with one row a run: stops, stops at the top, the most children under one stop, depth, seconds to `start` and to the first written stop, total seconds, tool calls, refusals by reason,
  whether a planned stop was read in another place than planned, the question at the end in full.
- Report: 1. commits (hash, message, files). 2. Anything in the design that is not true of the tool. 3. The checks, with their output's last lines. 4. `compare.md` in full. 5. For each of the eight runs of q1 and q2, the outline of the tour (number, node, block titles) and the first stop's intro. Do not judge which is better. 6. What did not go as written; the disk at the end.

## Rules
- Change only `skills/`, `crates/vnoc/guide/`, `crates/vnoc/src/cli/args.rs` (help texts), `crates/vnoc/tests/guide.rs`, `tools/agent-trial/`, `docs/26-tours/`.
- No subagents. Never print or copy a login. Nothing of the user's (name, e-mail) in a run's project.
- Commits small, files staged by explicit path, never `git add .` or `git add docs`; do not push. The design and this prompt are committed already.
