# TREE5: a walkthrough that should have pages is still a tour

**What was seen.** The film's question ("Walk me through what the last two commits did … Make interactive isometric pages I can play and click: one for the whole idea, and one for each main part.") was asked live twice on Opus 5.5, with the skills of `9d22c92c`. Both times the agent loaded `vnoc` and not `vnoc-tour`, read `vnoc guide page`,
made six good pages, and no tour. Only the description of `vnoc` says "HTML page"; nothing says that a tour can have pages. (An earlier run whose question said "as a tour" loaded `vnoc-tour`.)

Same worktree and rules as TREE4. Change `skills/`, `crates/vnoc/guide/page.md`, `crates/vnoc/tests/guide.rs`, `docs/26-tours/`, `tools/agent-trial/`.

## 1. The texts, word for word
- **`skills/vnoc-tour/SKILL.md`, description:** `Use when the user asks to be walked through code or for a tour (…` becomes `Use when the user asks to be walked through code or a change, or for a tour (` + the same examples with `"walk me through the last two commits"` added + `), also when it should have HTML pages, drawings or interactive pictures (each page then belongs to a stop of the tour)`; the rest stays.
- **`skills/vnoc/SKILL.md`, description,** its last sentence: `For a walkthrough or a tour of code or of a change, also one with HTML pages, use the vnoc-tour skill instead.`
- **`skills/vnoc/SKILL.md`,** the first line of the body: `Asked to walk someone through code or a change, or for a tour, also one with pages: use the vnoc-tour skill (vnoc guide tour). The tour comes first; its pages are made at its stops.`
- **`skills/vnoc/rules.md`,** a line after the one on the `vnoc` skill: ``- A walkthrough or a tour, also one with pages: the `vnoc-tour` skill (`vnoc guide tour`).``
- **`crates/vnoc/guide/page.md`,** the last paragraph before *Make it*: ``Pages asked for in a walkthrough belong to a tour: start the tour first (`vnoc guide tour`), then make each page just before its stop and link it there.`` If the way a stop links a page is not said in `guide/tour.md` or here, say so in the report.
- `tests/guide.rs` pins: both descriptions name pages with a tour, and stay inside the 1,024 characters and the plain YAML rules. `07-plan-as-a-tree.md` §6 gets these texts under a new 6.5, in the same form as 6.1.

## 2. Checks
As in TREE1, once, `CARGO_INCREMENTAL=0`. Build the program the trial uses first, then commit.

## 3. The trial: which skill, and nothing more
`route.py` in `tools/agent-trial`: starts the agent on the question in a project copy, watches its calls, and stops it at the first of: a tour started or `vnoc-tour` loaded (**tour**); `vnoc doc new` or a page file written with no tour before it (**page**); 4 minutes (**neither**). Kept in `runs/route/`: the first ten calls of each run and the seconds.

| # | Question | Runs | Right |
|---|---|---|---|
| w1 | "Walk me through what the last two commits did to make T3 Code's database smaller. Make interactive isometric pages I can play and click: one for the whole idea, and one for each main part." | 3 Opus, 2 Sonnet | tour |
| w2 | "Give me a tour of how the last two commits made T3 Code's database smaller. Make interactive isometric pages I can play and click: one for the whole idea, and one for each main part." | 3 Opus | tour |
| w3 | "Make an interactive HTML page that explains how deleteIdleSteps works." | 2 Opus, 1 Sonnet | page |
| w4 | "Write a doc on why expireCompactedOutput waits two days." | 1 Opus | page (a note) |

One at a time. Never change the wording because of a result. After the last run: delete the project copies and `target/debug` of this worktree (the film needs the disk).

## Report
Commits; checks; the table with one row a run (first skill, outcome, seconds); the first ten calls of every run that was not right; what is not true of the tool; the disk. Do not push. Do not judge.
