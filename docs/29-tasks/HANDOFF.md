# 29. Handoff: planning and reviewing the tasks build

For the agent that takes this over (Opus). Read this file first, then the files of §3. **§6 and §7 say where the build stands and
what to do first** (last written 2026-12-19: the model was made smaller, and the code is brought to it before TK7).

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

1. `README.md`: what ships first, the decisions D1 to D57, the open questions.
2. `model/00-one-rule.md`: the rule everything follows, and **the test at its top for every addition**. Where another file says more,
   or another thing, this one wins. Several files still use the words of before (`unit`, `step`, `ripple`): `build/06` §6 lists them.
3. **`loop/README.md`**, then the folder: the agent loop (context, change as messages, the agent's side, measuring) and its build
   order: three phases, slices L0 to L9. Fable's, 2026-12-21 and 22, from the user's direction of those days. **The user said yes to
   its order on 2026-12-22.** L0 (checks, no product code) is done; TK7 is its L1, which starts by clearing the
   ground (`loop/5-build/1-slices.md` §4). `loop/README.md`, *Still open*, has what is not decided, and by which slice.
4. `build/06-the-one-rule-again.md`: what the built code drops, the steps FR1 to FR8 in order, the formats after them, and what
   TK7 and phase 2 become. **It is the work in front of you.** `model/10-later.md` is not to be built.
5. `build/01-order.md`: the rules for every step (§2), the module (§3), and **§6: what must be decided before which step**.
6. The step you are about to hand out, in `build/03` (phase 1) or `build/04` (phase 2), and every model file it names.
7. `stories/03`, `04`, `05`: the three stories on paper, with their findings.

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
| **Short replies (`yes`, `okay`, `continue`) approve your last proposal exactly as written.** `continue to the next task` means go on even if a by-hand pass is not done | they move fast; do not block on notes they chose to skip |
| **They relay Fable by pasting.** A paste may be partial: if it says "as above" or names a thing you cannot find, say so and ask; never guess | |
| **What to build now (the user, 2026-12-13): CRUD and the screens.** Side effects, edge cases and guards against the agent come after the core: pick the answer with no new code, write one row under *later* in `build/05`, move on. Prove the screens and a big plan first | memory: *tasks-simple-now-ui-first* |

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
| **increment 3** | built and reviewed: the fixes owed by increment 2 `e9843c6`, TK24a `d9cbfb8`, what it settled `64c0d87` (a table in `build/05`). **Owed, as the first commit of the next screen step:** the core remembers what it last told the editor in one slot, so a look by anything else can hide a change from the page (the coder made its test wait; the core was not fixed): send `tasksChanged` whenever `rev` moved since that window last heard |
| **the screens' plan** | Fable's [`screens/02`](screens/02-the-screens-plan.md) (`18aaba55`, the user's ask): the Tasks page with eight views, one look, the panel as a person's view, the order A to G (§10). **The order is agreed** (the user, 2026-12-13: it was their ask), with B in two increments, B1 and B2: it is `build/01` §1. Question 2 is answered: a due date, yes (D53); question 3: a release or an area is a top task, a second grouping is a label (§2); question 4: an idea is a draft unit, ranked among its siblings, one list per top task (§5.5); question 5: a selected folder shows the tasks of everything in it, writes first (§8); question 6, what the Overview misses, is the by-hand test of increment 6. All its questions are answered. Piece A is the panel drawn from its parts as data (the user's screenshot of increment 2 asked for it) |
| **increment 4** | built and reviewed: the fix of the one slot `3f2fd86`, TK38 `e522ece`, TK38a `240aabe` (a row's name comes first; the legend's word for `adds`), what they settled `060da50`, `03b6d31` (a table in `build/05`). TK38's coder deleted more than its prompt allowed (build outputs only, said in its report); TK38a's deleted nothing. **Next: the user's by-hand pass of increment 4** (open three tasks: can a brief be read without reading every word?); its notes become rows of `build/01` §6. Two looks for that pass, from the as-built table: below 240 px a row has no right side and no node icon, and a leaf's mark stands left of its parent's; *Your turn*'s `Look` button does not give way at 210 px |
| **increment 5** | built and reviewed: TK33a `ba12fc6` (the due date), TK33b `99eed2e` (the core answers the List; 1 122 tasks in 182 ms), TK33 `fb44991` (the page); what it settled is a table in `build/05`, written by the reviewer (the coder did not). **Owed, as TK38b's first commit:** the dock's ✕ closes only the dock's panel (`screens/02` §3: each closes on its own); the core says a due date's *after <task> (<date>)* whole. And, from the user's by-hand pass: at the top the page's head shows the project's name as a title, with no `←` and no path (`screens/02` §5, *the focus*). The user's by-hand pass is done (2026-12-14): the head at the top (owed above), and the Brief is messy: three layouts mocked up (`screens/mockups/panel-layouts.html`), the user chose **A, blocks**: **TK38b** builds it, after those owed fixes. *Edit rules* agreed (`edit --rules-file`, TK38b's second commit). TK38b's prompt is in §7. Then B2 written out |
| **TK38b** | built and reviewed: the owed fixes `135bada`, rules edited `a5318d8`, the panel as blocks `2272503`, its rows `5ab518a` (in *Increment 4, as built*). The panel matches layout A. **Found by its coder and confirmed by the reviewer** (on a copy of tools/tasks-try's Miniblog): an agent's `edit --title` is written (exit 0), though `agents/02` §1 says only `--node` is the agent's; `--due` and `--rules-file` are refused. The user: leave it, a row under *later, with hooks* in `build/05`. A possible flake: the window test *a click on a rule's source* timed out once in four runs. **B2 written out: TK33c (the core answers the Overview), TK33d (the Overview); its three choices decided; its prompt in §7** |
| **increment 6** | built and reviewed: TK33c `076e292` (the core answers the Overview), TK33d `0201f47` (the Overview, the task card), as built `7cb9161`. Three lines of TK33c's tests in `build/05` were wrong (the reviewer's: what the test fixture plans, `Post`'s count, an `approved` record) and are rewritten to what is true. **Not settled: the 200 ms budget** of the List and the Overview failed in a release build with the machine busy (load 8 to 9; the List was 182 ms when TK33b measured it): to be measured again on a quiet machine. The user's by-hand pass: the parts run together: **TK33e**, each part a box that scrolls by itself, the name drawn once. And *stuck* is what will not move unless someone acts (the user: waiting is the plan working), in TK33e |
| **TK33e** | built and reviewed: `804745d` (the Overview's parts as boxes, each scrolling by itself; the name drawn once; *stuck* is what will not move), its rows `e1216dc`. On `--big` nothing is stuck. **A repeated flake**: the window test *a click on a rule's source selects the task it is from* (`tasks.test.ts`) failed in two of five runs here and once in four in TK38b, with no change near it: a row for `docs/28` (reliable tests) when that work resumes. Next: the user's by-hand pass, then piece C written out |
| **increment 7** | piece C. **First part built and reviewed:** TK9 `cbb574f`, TK25a `22abfcd`, TK25 `1bda5bb`, as built `8fdf9ab` (TK9's [check]: `vnoc-search` unchanged, ghosts are a corpus of their own). Ghosts in the structure and on the canvas, `▣ n`, the lens, Show Planned Nodes: as `screens/02` §7. `similar.rs` stays an exact-name lookup (build/03 TK9 rewritten); a ghost's `plan.md` in search is a *later* row. The three main-window failures (skeleton, bend) need the Bend driver, as in every step since TK33. **Second part built and reviewed:** TK25b `f701fa1`, as built `643f7d7` (the filter *On node*, `code ▾`, Tasks on This Node, New Task Here). TK25b's test list missed `1.2.2`, which reads `count_likes` in `blog/store` (the reviewer's). **Next: the user's by-hand pass of piece C**; to raise in it: a filtered row's second line repeats its own number (`+ 1.1.2` under `1.1.2 + save_like`); an idea under the top task has no row in the TASKS tree (it lists units) |
| **increment 8** | piece D built and reviewed: TK34a `5c09c3f` (the Order), TK34b `c630e26` (the Backlog), TK34 `c85c3c9` (the views), as built `4e43ffa`. The Order of likes is as `vnoc task show`'s needs give it (four columns, the longest chain 4 leaves); the Backlog ranks by drag. TK34b's test said the three plans are proposed, but the tests' Miniblog plans likes by you (the reviewer's, again). Seen: the Order at the top of `--big` is a tangle (about 11 000 arrows: its made-up parts each write files in one place). **The user's by-hand notes** (2026-12-16): a hovered row's buttons overlap its right side in TASKS; a `?` on each Overview box that says what it shows (both being agreed); all three built and reviewed: TK34c `7232e90` (the Order: cards over arrows, a selected leaf's chain in front), TK38c `612ce9d` (a hovered TASKS row's buttons keep their room), TK33f `b54b474` (a `?` on each Overview box), as built `fa374ed`. Then **TK38e** `769cba3` (the pages take no padding from the editor: Cursor puts its webview defaults outside any CSS layer) and **TK38d** `0af4153` (the panel's waits grouped by where they are, *tree · flat*), as built `fedd406`, reviewed. **TK38e was checked with Cursor's CSS inside VS Code**: Cursor 3.34.14 refuses Playwright's switches; the user looks once in real Cursor. Seen, not decided: the Order at the top of `--big` is still a tangle of arrows; a hovered Structure row's buttons cover its end as TASKS rows' did |
| **TK25c, TK35a, TK35** | built: TK25c `105cb6d5` (a hovered Structure row's buttons keep their room), TK35a `3cdefa8f` (the core answers the Board), TK35 `2bdfbfa6` + `371b66fa` (the Board, read only); as built in `build/05` (`f008897f`). The Board's drags wait for the work verbs: their row in `build/01` §6 has Fable's answer |
| **the one rule, again** | **2026-12-19, the user with Fable: the model was made smaller.** Gone: the marks `unit` and `step`, the ripple, the task types, the merge leaf, `was` and `tie`, creation tasks made by the core, `[tasks] place` and `[tasks] review`, the fixed files `plan.md` and `rules.md`. New: a `description` on every task, a claim on any task, a meeting computed for any two tasks, two to five children, documents with any names, kinds in the settings, `review` and `branch` as lines. The model files, the README and the outline say it; **the code does not yet**: `build/06`, FR1 to FR8, before TK7. None is written out or started |
| **FR1** | built and reviewed: `bb63b35a` (a description on every task; a write has no why), as built `015292f4`, comments `0f5f30dc`. **Owed, as the first commit of FR2's prompt:** the checks that name a removed key come out (`build/06` §1: nothing refers to a removed key): `why` out of `TASK_KEYS` and its special fix, `edit --why`'s hint naming `--description`, the problem line for a stored write's `why`. The wire is `description_from`, snake case like the rest |
| **FR2** | built and reviewed: `6ca2d6f6` (FR1's owed: no check names a removed key), `91101e7b` (the ripple is tasks; `likes.toml`'s ripple is the leaf `register`), as built `665cb278`. *Named in* on the rename says *`Post` … 0 of them are changed*: right, a field has no node (`build/01` §6). **Owed, as the first commit of FR3's prompt:** the refusal for two removals that name each other says *make them one leaf (all their `removes` touches in it)*, which breaks S2: it says *put them under one parent, with the check on the parent* (`compute.rs` ~907); the four users' descriptions in `rename.toml` say what the leaf does (*writes post.text from the request*), not what the code does now |
| **FR3** | built and reviewed: `5d5ef148` (FR2's owed), `d8be4c85` (`no-code` and `assigned`; no `type`, `was`, `closes`, `[run]`; Your turn lists leaves only), as built `764d60c6`. **Owed, as the first commit of FR4's prompt** (`build/01` §6, FR4): a removal does not wait for a task that removes a node naming it, and the loop refusal's special text goes; `reads` allowed on a `no-code` task. **Two flaky tests, for `docs/28`**: `serve::tests::a_block_has_the_count_the_core_gives…` failed once in five runs of `cargo test -p vnoc --lib tasks` (passes alone; untouched since TK38b); the window test *a click on a rule's source…* failed once more in FR3's first window run |
| **FR4** | built and reviewed: `08cad52e` (FR3's owed), `90b5a22d` (no task made by the core), as built `ffa453fe`. The big made-up plans name the `blog/gen` folder as a leaf of their own, so their units still wait across. **Owed, as the first commit of FR5's prompt:** the panel draws the line *`<path>` does not exist yet* with its backticks: the path is drawn as code. `count_likes` still goes after `save_like` on `likes.py` (the order inside a unit): FR5 takes it away, and nothing replaces it. Two tasks that write into one new file are no meeting (`model/02` §2, `model/03` §3, the user 2026-12-20) |
| **FR5** | built and reviewed: `8cc61a06` (FR4's owed), `c1d4b32a` (meetings for any two tasks), `db79779b` (no unit, no step), `b431fafa` (the screens by the focus's children), as built `c859a3d9`, `ff780f0b`. The Order at the top of `--big` draws needs only: the tangle is gone. **Owed, as the first commit of FR6's prompt** (`build/01` §6, FR6): every rule about removal goes (its needs, the position refusal, `still-used`, the folder rule). **Next: the user's by-hand look** (`VNOC_DRIVER=../vnoc/extension/bin/vnoc-driver-python node tools/tasks-try/run.mjs --big` prints the line that opens it); seen already: the *meets 1* chip crowds the Overview's part cards and clips ⌖ |
| **FR6** | built and reviewed: `1e22a92a` (FR5's owed: no rule about removal), `73c77900` (kinds in the settings), `2c94b021` (`review` and `branch`), as built `d732eaa8`. **Owed, as the first commit of FR7's prompt** (`build/01` §6, FR7): the List's names keep 12 characters; every line of a kind is read; `edit --review`, `--branch`; *nothing here commits* said again; `feature` brings `review = true`. The 6 `--test cli` failures are the prebuilt drivers' version strings. Prompts give `VNOC_DRIVER` as an absolute path (the tests run from `crates/vnoc`) |
| **FR7** | built and reviewed: `dd19f7b1` (FR6's owed), `3d9126ec` (documents with any names), as built `e185d63e`. One DOCUMENTS block; `plan` stays, `rules` is a `[[task.doc]]`. **Owed, as the first commit of FR8's prompt** (`build/01` §6, FR8): a document's line breaks kept on screen; the once-only notices are `plan`'s only; an agent may write any document. The 10 `--test cli` failures: this worktree has no debug drivers, and the prebuilt ones report old versions |
| **FR8** | built and reviewed: `fedda915` (FR7's owed), `58ace286` (the child limit), as built `6bebc17f`. A count after a parent's name outside its limit; the top's in the page's head. Owed to FR9's first commit: a missing side of `children` falls back; under the minimum is `single` |
| **M1** | done and reviewed: `f72ccf63` (`main` merged in, nine conflicts toward both), as built `8c604190`. `main`'s HTML viewer works on the branch. Two window tests failed once and passed on rerun (*a plan of two hundred tasks is drawn only for what is on screen*; the html suite's setup): for `docs/28` |
| **FR9** | built and reviewed: `2f12071a` (FR8's owed), `e3f9f2df` (HTML documents for people), as built `597f3609`. A page is named in a brief and never printed; it runs only in `main`'s sandboxed frame |
| **DOC1** | built and reviewed, from the user's look at FR9: `48f3dbfe` (the order of a task's documents, `--at`), `410df579` (one viewer; the panel resizes), as built `7587739a`. Its window suites ran in TF1's first commit |
| **TF1** | built and reviewed, from the user's look at DOC1: `d7820f47`, `75b06004` (one focus for the TASKS tree and the page), as built `c05b5fac` |
| **LOOK1** | built and reviewed, from the user's look at TF1: `eb994dc9` (WRITE and READS), `c6bafc66` (planned nodes off by default, a switch that shows it), `913fbce8` (one selection, shown in the tree), as built `003b5020`, two window tests `5fa65dac`. Seen by the reviewer: in a narrow side bar a planned file's row in the Structure tree shows *created by the first of …* and no name |
| **L1, commit 1** | built and reviewed: `305f8d6d` (a task is held by a session's name, no place in any state), as built `1ea210b7`. `drop`, `delete` and `move` do not look at a claim yet: rows of `build/01` §6, for commit 4 |
| **L1, commit 2** | built and reviewed: `8ce10ab0` (six default kinds), as built `c3a154ff`. Commit 3 is `1168fb28`, documents only |
| **L1, commit 4** | built and reviewed: `7f886978` (`next` and `take`; a claim in `drop`, `delete` and `move`), as built `401d6ff6`. |
| **L1, commit 5** | built and reviewed: `9964b83f` (`note`, `finish`, `hand-back`; the check; the commit points), as built `9c1d9496`. Four small things go first in 5b's prompt, in a commit of their own (`2-l1.md`, *Commit 5b*). The Windows side of the check (a job object) is compiled and has never run: CI runs its tests when the branch has a PR. Open: a check from a pulled file (`build/01` §6, *L1, 5*) |
| **L1, commit 5b** | built and reviewed: `0feb8a28` (the four mends), `260a9829` (an agent proposes; `answer <id> yes\|no`; Accept and Refuse), as built `148e9d63`. Four small things go first in commit 6's prompt, in a commit of their own (`2-l1.md`, *Commit 6*) |
| **L1, commit 6** | built and reviewed: `ab20cad1` (the four mends), `4c36960f` (`path`), as built `6c73d974`. Two older bugs found in the review go first in commit 7's prompt: a number taken for an id (`drop 1` drops the wrong task), and a task that cannot be edited after a drop |
| **L1, commit 7** | built and reviewed: `9107bc15` (a number is not an id; an edit is checked for what it changes), `a8a6410b` (the brief), as built `778f974f`. The two checks by hand for commit 8 are done, and commit 8 is two: the hooks (8), and what others changed (8b) |
| **L1, commit 8** | built and reviewed: `4f194c63` (a time is said as how long ago), `83b1fb32` (`vnoc task hook`, five events; the beat; quiet), `026a7dca` (help for `answer`), as built `aa14f1ea`. Found in the review: a deleted task is silently not waited for, and a need on it cannot be removed. That and the small ones go first in 8b's prompt (`2-l1.md`, *Commit 8b*) |
| **L1, commit 8b** | built and reviewed: `8aec56b6` (a deleted task is still waited for, and said), `f09be410` (a session is told what others changed), as built `732e5e72`. Four mends go first in 8d's prompt (`2-l1.md`, end of *Commit 8b*) |
| **L1, commit 8d** | built and reviewed: `7fc09423` (what a session is told says who and what; a leaf of the user may be taken by name), `66f8e551` (`Task: <id>`), as built `26c301fb`. Two mends go first in 9's prompt (`2-l1.md`, end of *Commit 8d*) |
| **L1, commit 9** | built and reviewed: `381449cb` (every command says *the user* to an agent), `0497f5fe` (the plugin, the skill `work`, `vnoc guide task`), `8e0d27e3` (the install), as built `d0505cfa`. The first real sessions: [`loop/4-measure/3`](loop/4-measure/3-the-first-runs.md). Its two mends (`2-l1.md`, end of *Commit 9*) go into 9b |
| **before the branch has a PR** | `cargo fmt --all --check` fails on it, in most files of `tasks/` and in `examples/tasks_checks.rs`, and CI runs it: one commit that only formats. `languages` and `driver_conformance` need the drivers built in the worktree, and were not run |
| **a flaky test of the commands** | `an_approval_is_told_as_one_and_a_tree_or_several_are_one_line` (`tests/task.rs`) failed once in the first run of the review of 8d, and its message was not kept. Then 152 runs of it alone and under load, and three of the whole suite, passed. The cause is not known. Whoever sees it fail again keeps the whole output |
| **flaky window tests** | for `docs/28`, none with a known cause: the first test of the suite `cli` (*the core did not answer vnoc/ping within 3 s*, once, the machine at a load of 12: the other six fail with it), *a plan of two hundred tasks is drawn only for what is on screen*, *the Order at likes* (both `taskspage`; the second waits for the lanes, and then finds no arrow yet: `taskspage.test.ts:691`), the html suite's setup. *A click on a rule's source* may be mended by `5fa65dac` (two answers in the wrong order) |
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
| the test for every addition: no rule by depth, by a special type of task, or by a count; no task made by the core; no control of how the work is done (D57) | `model/00`, top |
| every kind is in the configuration, the default ones too: `vnoc init` writes them into `.vnoc/vnoc.toml`, each is edited or removed there, and the core has no kind of its own (D54; the user, 2026-12-19) | `model/00` §7 |
| each write is one small leaf; side effects are leaves under a parent that says what they are; a leaf with no description has its parent's (D7, D8) | `model/01` §3, §4 |
| the designs for later are out of the model files: pass-down and its hold, what is learned going up, the lead and the ladder, an agent as a review stage, a branch that work lands on | `model/10` |
| a task may have a home folder; documents have names; a sub-task points at the ones it needs; `export` writes the tree there (D52). Read in TK4; used for real in TK11a, after stop 1 | `model/07` §4.4, `build/03` TK11a |

Rejected by the user; do not bring back: narrowing a change by the nodes a paragraph names · a commit mark placed by the system ·
the top of a file as a node of its own · automatic trial merges · many tagged markdown files on a task · a special kind of task
(the ripple, the merge leaf, a `type`) · a mark that says how the work is done (`unit`, `step`, `place`) · several writes on one leaf ·
a task the core adds to a plan · a file name that means something (`rules.md`).

Open and not blocking a step: where rules, skills and documents go when a task is done (one *Keep*) · the four questions of
`agents/06` §9 · the hold's trigger (a typo would hold every agent): the user wants a story before it goes into the plan.

## 7. What to do first, in this order

Earlier prompts are in git (`git log -p -- docs/29-tasks/HANDOFF.md`).

1. **L1, written out in `loop/5-build/2-l1.md`**: fifteen commits, one prompt each, the ground first. It is TK7. What L0 found is in
   `1-slices.md` §3. FR1 to FR9, M1, DOC1, TF1 and LOOK1 are done. Commits 1 to 8b, 8d and 9
   are done, and reviewed. A real agent
   ran it on 2026-12-23 ([`loop/4-measure/3`](loop/4-measure/3-the-first-runs.md)). Three models ran a harder plan on
   2026-12-24, with the tool and without ([`loop/4-measure/4`](loop/4-measure/4-the-trial.md)). **Next: 9b**, the four things that come before any release
   (its §5, 1 to 4), and the two mends of 9; **then 9c**, the rest of its §5, the picks of `4-measure/3` §4 and `tools/tasks-watch`. Neither is written out:
   some picks wait for the user. Then the same trial again (`../vnoc-tasks-try/trial/`). The user
   watches a real agent work the likes plan; then 10; then 8c and 11, written out after what was seen. For each commit after it: read the code it names; bring what
   it leaves open as rows of `build/01` §6, each with your pick; write it out (files, tests, the examples of `storage/02` and
   `agents/02` that change in the same commit, the commit message); write its prompt; review its report against the diff and
   against `model/00`. Each step ends with the fixture, `tools/tasks-try` and the golden files true.
2. **Then L2 to L9**, in the order of `loop/5-build/1-slices.md` §2. `loop/README.md`, *Still open*, says what must be decided, and by which slice.
3. **Before TK12: phase 2 (`build/04`) is read against the model and written again** (`build/06` §5): no unit, no merge leaf; a
   meeting is a question only in two places; a landing is one message. Bring it to Fable if a rule of `model/03` does not hold.
4. **The documents of `build/06` §6** are brought in line when its table says, never all at once.
5. **Open from the user's looks:** nothing.
6. **Questions:** L1's are in `build/01` §6 (*L1, 5*: a pulled check, before a release has tasks). `screens/02`'s were all answered on 2026-12-13 (`3cd8f1fb`) and are in the files.
7. **The disk** had 7.9 GB free on 2026-12-23, after 9. Check `df -h` before each prompt; ask the user to free space below 3 GB; never delete.

**One planner at a time.** Two sessions planning in this tree at once edit the same files; the user names which one plans.

Lessons from reviewing TK0 to increment 3 (apply them):

- Check a coder's interpretation against the docs' pictures and examples, not only the line it cites.
- A format printed byte for byte needs a worked example line in the doc. `storage/02` §2, §4, §5's examples are read by TK1's tests
  at compile time: never add or change a fenced example there without the code that matches it, in the same commit.
- When a test passes, read what it sets up. Before a prompt, check its test list asks only for what exists at that step (a verb of
  a later step, a name that the fixture already has, a count the fixture does not give).
- Run what you can yourself (`cargo test -p vnoc --lib tasks`; `--test task` with `VNOC_DRIVER` set to the release Python driver)
  when the disk allows, and `git show --stat` every commit. Look at the screenshots a screen step reports.
- The fixture is Miniblog (`crates/vnoc/tests/fixtures/miniblog`, its plans in `miniblog-plan/`: likes, follows, the rename, under
  the top task `miniblog.toml`). The rename is of the field only (`Post.to_dict` keeps the key `body`); its ripple is four users.

### The prompt of increment 4 (TK38), given 2026-12-13

```
You are implementing increment 4 of docs/29-tasks in the vnoc repo: TK38 (one look for a task;
the panel drawn from its parts), after one small commit of a fix owed by increment 3.
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: TK1 to TK6, increments 1 to 3 (TK21 to TK24a, d9cbfb8), and the plan's edits
after them.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "Increment 4, written out" (all of it), and
    "Increment 1, as built", "Increment 2, as built", "Increment 3, as built" (what was
    settled: follow it; the last row of increment 3's table is the fix of commit 1)
  docs/29-tasks/build/01-order.md §2 (the rules of every step, tools/tasks-try among them);
    §6's row of TK38 says nothing is open
  docs/29-tasks/screens/02-the-screens-plan.md §4 (the parts and the rules of the look), §6
    (the panel: what it must look like), §9 (a long title, a long address)
  docs/29-tasks/design/02-screens.md §4 (the dock), for the look
  docs/29-tasks/agents/02-commands.md §3 (the brief: what each part is)
  crates/vnoc/src/tasks/serve.rs, brief.rs, server/tasks.rs, shared/tasks.ts,
  extension/src/tasks.ts, taskActions.ts, webview/src/task/, webview/src/sidebar/tasks/,
  webview/src/node-card/kinds.ts (the kinds' icons and colours the canvas uses), as
  increment 3 left them

Commit 1: what the editor was last told (Kept.told in serve.rs) is moved only by the poll, by a
  write's own notice, and by the first answer while it is empty; a request no longer moves it.
  The tests of the first paragraph of TK38.
  Commit: `tasks: a look at the core no longer hides a change from the page`
Commit 2: TK38, the files and tests of its section.
  Commit: `tasks TK38: one look for a task; the panel drawn from its parts`

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model. Where you settle something the docs leave open
(a look, a word, a size), write it in a table "Increment 4, as built" in build/05, in a `docs:`
commit at the end.

Rules:
- No logic in TypeScript (P1): every word, count, reason, node kind and the legend's words come
  from the core. The page chooses only how a field is drawn.
- Nothing is stored that is not stored now. `vnoc task show` and its goldens do not change: the
  panel's sections are a new shape of what brief.rs already computes, and `brief::parts` stays
  for the command line.
- One component for each part of screens/02 §4, used on every surface that shows a task: no
  surface draws a task its own way. Words in the window's font; only addresses, commands and
  ids in the editor's. Every colour a variable of the editor's theme.
- The edits of increment 3 (the title, a why, the plan) keep working where they are.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks after each commit: cargo test -p vnoc --lib tasks; cargo test -p vnoc --test task
  (VNOC_DRIVER set to the release Python driver, drivers/python/target/release); the lifecycle
  tests you add; the unit tests of shared/, webview/ and extension/ you touch; the window suites
  VNOC_SUITE=tasks with the release drivers, as increment 3 ran them. Goldens are made again with
  VNOC_BLESS=1 and read before they are committed. After the last commit, once: cargo clippy
  -p vnoc --all-targets -- -D warnings and the unit tests of shared/, webview/, extension/ (not
  every window suite). Do not build debug drivers. Do not run cargo fmt or prettier on files
  outside this step.
- The disk is small: say how much is free at the start and at the end. If it fills, you may
  delete target/debug/incremental of this worktree and nothing else, and say so; if that is not
  enough, stop and report.
- At the end, run tools/tasks-try and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: per commit, what each file does; screenshots (tools/media) of three panels on
tools/tasks-try's Miniblog (the leaf 1.1.2 save_like, the part 1.1 Store likes, the proposed unit
3 Rename Post.body to text), of the legend, and of the agent's brief in its editor tab; the tests
and their results; the line tools/tasks-try printed; every place where the docs were silent or
disagreed, with the file and the line, and what you settled; anything you could not run; the
disk at the start and at the end.
```

### The prompt of TK38a, given 2026-12-14

```
You are implementing TK38a of docs/29-tasks in the vnoc repo: two fixes found in the review of
TK38 (a row's name comes first; the legend's word for adds).
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: increments 1 to 4 (TK38 e522ece and its as-built table 060da50), and the plan's
edits after them.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "TK38a" (all of it) and "Increment 4, as built"
  docs/29-tasks/screens/02-the-screens-plan.md §4 (the task row: the name comes first)
  docs/29-tasks/model/01-task-and-touch.md §3 (what adds is)
  docs/29-tasks/build/01-order.md §2 (the rules of every step)
  ../vnoc-tasks-try/shots/*.png (TK38's screenshots: the sidebar rows cut to nothing)
  webview/src/task/look/, tasks/serve.rs (legend), extension/src/test/suite/tasks.test.ts

One commit: `tasks TK38a: a row's name comes first; the legend's word for adds`
Then, only if you settled something the docs leave open, a row in the table "Increment 4, as
built" in build/05, in a `docs:` commit.

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model.

Rules:
- No logic in TypeScript beyond the drawing: which parts a narrow row hides is a look, decided
  by the row's width; every word stays the core's.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks: cargo test -p vnoc --lib tasks; the golden test the legend changes; the unit tests of
  webview/ and extension/ you touch; the window suites VNOC_SUITE=tasks with the release drivers.
  After the commit, once: cargo clippy -p vnoc --all-targets -- -D warnings.
  Do not build debug drivers. Do not run cargo fmt or prettier on files outside this step.
- The disk is small: say how much is free at the start and at the end. Delete nothing but
  target/debug/incremental of this worktree, and only if the disk fills; say so. If that is not
  enough, stop and report. Do not delete anything else, even a build folder.
- At the end, run tools/tasks-try and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: what each file does; two screenshots (tools/media) of the TASKS tree on
tools/tasks-try's Miniblog, at 210 px and at 400 px, with likes unfolded; the tests and their
results; the line tools/tasks-try printed; anything you settled, could not run, or deleted; the
disk at the start and at the end.
```

### The prompt of increment 5 (TK33a, TK33b, TK33), given 2026-12-14

```
You are implementing increment 5 of docs/29-tasks in the vnoc repo: TK33a (the due date),
TK33b (the core answers the List) and TK33 (the Tasks page: the frame, the focus, the List).
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: increments 1 to 4 (TK38a 240aabe is the last code), and the plan's edits after.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "Increment 5, written out" (all of it), and the
    "as built" tables of increments 1 to 4 (what was settled: follow it)
  docs/29-tasks/build/01-order.md §2 (the rules of every step); §6's rows of TK33 (nothing open)
  docs/29-tasks/screens/02-the-screens-plan.md §3 (one selection), §4 (the parts, the due date),
    §5 (the frame), §5.2 (the List), §9 (empty and problem states, a big plan, the keyboard,
    where the screen's state is kept)
  docs/29-tasks/design/07-tasks-page.md §1, §2, for the look
  docs/29-tasks/storage/02-the-files.md §2 (`due`), agents/02-commands.md §1 (`edit`), §3 (the
    brief's head), §4 (the plan file), model/00-one-rule.md §7 (the walk)
  crates/vnoc/src/tasks/ (task.rs, plan_file.rs, edit.rs, compute.rs, brief.rs, serve.rs),
  server/tasks.rs, protocol.rs, shared/tasks.ts, extension/src/surfaces.ts, extension.ts,
  tasks.ts, relay.ts, webview/src/task/look/, webview/src/task/panel/, tools/tasks-try/

Commit 1: TK33a. Commit: `tasks TK33a: a task may have a due date`
Commit 2: TK33b. Commit: `tasks TK33b: the core answers the List: focus, size, due, group, sort, search`
Commit 3: TK33.  Commit: `tasks TK33: the Tasks page: the frame, the focus and the List`

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model. Where you settle something the docs leave open
(a look, a word, a size), write it in a table "Increment 5, as built" in build/05, in a `docs:`
commit at the end. A [measure] the step owes is written in the file that asked.

Rules:
- No logic in TypeScript (P1, screens/01 §6): focus, size, due, late, grouping, sorting and
  search are the core's. The page sends what was asked and draws the answer.
- The fenced examples of storage/02 §2, §4, §5 and of agents/02 §4 are read by the tests at
  compile time: a fenced example that shows `due` goes in with the code that reads it, in the
  same commit, and agents/02 §4's example keeps its six tasks.
- `vnoc task show` and its goldens do not change for a task with no date.
- "Today" is an argument of the core's computing, never read inside it: the product passes the
  machine's local day, the tests a fixed one.
- The page uses TK38's parts and the one task panel: no surface draws a task its own way.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks after each commit: cargo test -p vnoc --lib tasks; cargo test -p vnoc --test task
  (VNOC_DRIVER set to the release Python driver, drivers/python/target/release); the lifecycle
  tests you add; the unit tests of shared/, webview/ and extension/ you touch; from commit 3, the
  window suites VNOC_SUITE=tasks with the release drivers. Goldens are made again with
  VNOC_BLESS=1 and read before they are committed. After the last commit, once: cargo clippy
  -p vnoc --all-targets -- -D warnings and the unit tests of shared/, webview/, extension/.
  Do not build debug drivers. Do not run cargo fmt or prettier on files outside this step.
- The disk is small: say how much is free at the start and at the end. Delete nothing but
  target/debug/incremental of this worktree, and only if the disk fills; say so. If that is not
  enough, stop and report. Do not delete anything else, even a build folder.
- At the end, run tools/tasks-try --big and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: per commit, what each file does; the [measure] of TK33b (a List of 1 000
tasks); screenshots (tools/media) on tools/tasks-try --big's Miniblog: the List at All tasks,
focused on likes, grouped by file, searching `like`, with a task selected and its panel, Your
turn dropped over the List, the window narrow with the panel under the List; the tests and their
results; the line tools/tasks-try printed; every place where the docs were silent or disagreed,
with the file and the line, and what you settled; anything you could not run or deleted; the
disk at the start and at the end.
```

### The prompt of TK38b, given 2026-12-14

```
You are implementing TK38b of docs/29-tasks in the vnoc repo: the task panel as blocks (the
layout the user chose from a mockup), after two smaller commits: what increment 5 owed, and
editing a task's rules.
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: increments 1 to 5 (TK33 fb44991 is the last code), and the plan's edits after.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "TK38b" (all of it), and the "as built" tables of
    increments 4 and 5 (what was settled; the rows marked owed are commit 1)
  docs/29-tasks/screens/mockups/panel-layouts.html: open it in a browser. Layout A is what is
    built. Its words are tools/tasks-try's Miniblog
  docs/29-tasks/screens/02-the-screens-plan.md §3 (one selection, each panel's ✕), §5 (the
    focus: the head at the top), §6 (the panel: every block, in order)
  docs/29-tasks/agents/02-commands.md §1 (`edit`, `--rules-file`), storage/02-the-files.md §3
    (`rules.md`)
  docs/29-tasks/build/01-order.md §2 (the rules of every step)
  crates/vnoc/src/tasks/ (edit.rs, serve.rs, sections.rs, day.rs, list.rs), cli/args.rs,
  server/tasks.rs, shared/tasks.ts, extension/src/tasks.ts, taskActions.ts, taskPlanFiles.ts,
  webview/src/task/, webview/src/taskspage/

Commit 1: `tasks: each panel closes on its own; a due date's words are the core's; the page's head at the top`
Commit 2: `tasks: your rules edited, on screen and with edit --rules-file`
Commit 3: `tasks TK38b: the panel as blocks`

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model. Where you settle something the docs leave open
(a look, a word, a size), write it in the table "Increment 4, as built" in build/05, in a
`docs:` commit at the end. This commit is part of the step: the report says where it is.

Rules:
- No logic in TypeScript (P1): every word, count and source is the core's; the page draws.
- Layout A is the look: put your screenshots beside the mockup's and say where they differ.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks after each commit: cargo test -p vnoc --lib tasks; cargo test -p vnoc --test task
  (VNOC_DRIVER set to the release Python driver); the unit tests of shared/, webview/ and
  extension/ you touch; the window suites VNOC_SUITE=tasks with the release drivers. Goldens
  are made again with VNOC_BLESS=1 and read before they are committed. After the last commit,
  once: cargo clippy -p vnoc --all-targets -- -D warnings and the unit tests of shared/,
  webview/, extension/. Do not build debug drivers. Do not run cargo fmt or prettier on files
  outside this step.
- The disk is small: say how much is free at the start and at the end. Delete nothing but
  target/debug/incremental of this worktree, and only if the disk fills; say so.
- At the end, run tools/tasks-try --big and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: per commit, what each file does; screenshots (tools/media) of the mockup's
four panels as built (1.1.2 save_like in the dock and on the page, 1.1 Store likes and
3 Rename Post.body to text on the page), of the rules' editor tab, and of the page's head at
the top and focused; where they differ from the mockup; the tests and their results; the line
tools/tasks-try printed; every place where the docs were silent or disagreed, with the file and
the line, and what you settled; anything you could not run or deleted; the disk at the start
and at the end.
```

### The prompt of increment 6 (TK33c, TK33d), given 2026-12-14

```
You are implementing increment 6 of docs/29-tasks in the vnoc repo: TK33c (the core answers
the Overview) and TK33d (the Overview, the first view of the Tasks page).
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: increments 1 to 5 and TK38b (22725038 is the last code), and the plan's edits.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "Increment 6, written out" (all of it), and the
    "as built" tables of increments 4 and 5 (what was settled: follow it)
  docs/29-tasks/build/01-order.md §2 (the rules of every step); §6's row of TK33c (nothing open)
  docs/29-tasks/screens/02-the-screens-plan.md §4 (the parts; the task card), §5 (the frame),
    §5.1 (the Overview: every part and its rule), §9
  docs/29-tasks/model/07-plans-and-tasks.md §4.4 (documents), model/02-ghosts-and-new-code.md
    §5 (`next`: the ready leaf most others wait for first)
  crates/vnoc/src/tasks/ (list.rs, serve.rs, turn.rs, compute.rs, day.rs, sections.rs),
  server/tasks.rs, protocol.rs, shared/tasks.ts, webview/src/taskspage/, webview/src/task/look/,
  extension/src/test/suite/taskspage.test.ts

Commit 1: `tasks TK33c: the core answers the Overview`
Commit 2: `tasks TK33d: the Overview`
Then the `docs:` commit below.

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model. Where you settle something the docs leave open
(a look, a word, a size), write it in a table "Increment 6, as built" in build/05, in a `docs:`
commit at the end, and write TK33c's [measure] where it asks. That commit is part of the step.

Rules:
- No logic in TypeScript (P1): every part, count, order and word of the Overview is the core's.
- The page uses TK38's parts; the task card is one more of them, in webview/src/task/look/.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks after each commit: cargo test -p vnoc --lib tasks; cargo test -p vnoc --test task and
  --test lifecycle (VNOC_DRIVER set to the release Python driver); the unit tests of shared/,
  webview/ and extension/ you touch; from commit 2, the window suites VNOC_SUITE=tasks with the
  release drivers. Goldens are made again with VNOC_BLESS=1 and read before they are committed.
  After the last commit, once: cargo clippy -p vnoc --all-targets -- -D warnings and the unit
  tests of shared/, webview/, extension/. Do not build debug drivers. Do not run cargo fmt or
  prettier on files outside this step.
- The disk is small: say how much is free at the start and at the end. Delete nothing but
  target/debug/incremental of this worktree, and only if the disk fills; say so.
- At the end, run tools/tasks-try --big and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: per commit, what each file does; the [measure] (an Overview of 1 000 tasks);
screenshots (tools/media) on tools/tasks-try --big's Miniblog: the Overview at the top, focused
on likes, and narrow; where they differ from screens/02 §5.1; the tests and their results; the
line tools/tasks-try printed; every place where the docs were silent or disagreed, with the file
and the line, and what you settled; anything you could not run or deleted; the disk at the
start and at the end.
```

### The prompt of TK33e, given 2026-12-14

```
You are implementing TK33e of docs/29-tasks in the vnoc repo: the Overview's parts as boxes,
each scrolling by itself, and stuck as what will not move unless someone acts. Both come from
the user's by-hand pass of increment 6.
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: increments 1 to 6 (TK33d 0201f47 is the last code), and the plan's edits after.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "TK33e" (all of it), and "Increment 6, as built"
  docs/29-tasks/screens/02-the-screens-plan.md §5.1 (its look; the stuck row)
  docs/29-tasks/model/03-needs-flags-experiments.md §1 (needs, `from`, what a parent waits for)
  docs/29-tasks/build/01-order.md §2 (the rules of every step)
  crates/vnoc/src/tasks/overview.rs, compute.rs, webview/src/taskspage/overview/,
  webview/src/taskspage/TasksPage.tsx, extension/src/test/suite/taskspage.test.ts
  ../vnoc-tasks-try/shots/tk33d-*.png (the Overview as increment 6 left it)

One commit: `tasks TK33e: the Overview's parts as boxes, each scrolling by itself; stuck is what will not move`
Then a `docs:` commit: rows in "Increment 6, as built" for what you settled. It is part of the step.

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model.

Rules:
- No logic in TypeScript (P1): which leaves are stuck, and the words of what would move each,
  are the core's.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks: cargo test -p vnoc --lib tasks; cargo test -p vnoc --test lifecycle (VNOC_DRIVER set
  to the release Python driver); the unit tests of shared/ and webview/ you touch; the window
  suites VNOC_SUITE=tasks with the release drivers. Goldens are made again with VNOC_BLESS=1 and
  read before they are committed. After the commit, once: cargo clippy -p vnoc --all-targets
  -- -D warnings. Do not build debug drivers. Do not run cargo fmt or prettier on files outside
  this step.
- The disk is small: say how much is free at the start and at the end. Delete nothing but
  target/debug/incremental of this worktree, and only if the disk fills; say so.
- At the end, run tools/tasks-try --big and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: what each file does; screenshots (tools/media) on tools/tasks-try --big's
Miniblog: the Overview at the top, with a long box scrolled half way, and narrow; the tests and
their results; the line tools/tasks-try printed; every place where the docs were silent or
disagreed, with the file and the line, and what you settled; anything you could not run or
deleted; the disk at the start and at the end.
```

### The prompt of increment 7, first part (TK9, TK25a, TK25), given 2026-12-14

```
You are implementing the first part of increment 7 of docs/29-tasks in the vnoc repo: TK9
(ghosts in find and tree), TK25a (the core answers the code's marks) and TK25 (ghosts and
marks in the structure and on the canvas; the lens).
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: increments 1 to 6 and TK33e (804745d is the last code), and the plan's edits.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "Increment 7, written out": TK9, TK25a, TK25 (not
    TK25b: the second part), and the "as built" tables of increments 1 to 6
  docs/29-tasks/build/03-phase-1-files-and-commands.md, TK9 (its files, tests, [check])
  docs/29-tasks/build/01-order.md §2 (the rules of every step); §6's rows of TK25a, TK25 (nothing open)
  docs/29-tasks/screens/02-the-screens-plan.md §7 (tasks on the code: every row), §3 (one selection)
  docs/29-tasks/model/02-ghosts-and-new-code.md §1 – §5 (ghosts, a new file or folder, search)
  crates/vnoc/src/tasks/ghost_tree.rs, code.rs, compute.rs, serve.rs, search.rs,
  crates/vnoc-search/src/names.rs, docs.rs, cli/find.rs, cli/tree.rs, server/tasks.rs,
  protocol.rs, shared/tasks.ts, webview/src/sidebar/ (the structure tree), webview/src/canvas/,
  webview/src/node-card/

Commit 1: `tasks TK9: planned code is found by vnoc find and drawn by vnoc tree --planned`
Commit 2: `tasks TK25a: the core answers the code's marks: ghosts placed, counts on real nodes, a task's nodes`
Commit 3: `tasks TK25: ghosts and marks in the structure and on the canvas; the lens`
Then a `docs:` commit: TK9's [check] answered where it asks, and a table "Increment 7, as
built" in build/05 for what you settled. It is part of the step.

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model.

Rules:
- No logic in TypeScript (P1): where a ghost stands, what a mark counts and says, and which
  nodes a task lights, are the core's.
- The existing golden files of `find` and `tree` do not change in a project with no store.
- A task never moves the index's revision; a ghost is never counted as code.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks after each commit: cargo test -p vnoc --lib tasks; cargo test -p vnoc --test task and
  --test lifecycle (VNOC_DRIVER set to the release Python driver); the tests of `find` and
  `tree`; the unit tests of shared/, webview/ and extension/ you touch; from commit 3, the
  window suites VNOC_SUITE=tasks and the main window's (the structure and the canvas change)
  with the release drivers. Goldens are made again with VNOC_BLESS=1 and read before they are
  committed. After the last commit, once: cargo clippy -p vnoc --all-targets -- -D warnings and
  the unit tests of shared/, webview/, extension/. Do not build debug drivers. Do not run cargo
  fmt or prettier on files outside this step.
- The disk is small: say how much is free at the start and at the end. Delete nothing but
  target/debug/incremental of this worktree, and only if the disk fills; say so.
- At the end, run tools/tasks-try and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: per commit, what each file does; TK9's [check] answer; screenshots
(tools/media) on tools/tasks-try's Miniblog: the structure tree with blog/store's ghosts
unfolded, the canvas at blog/store with the ghost file, rank_posts's ▣ 2 opened, the lens on
1.1 Store likes, and Show Planned Nodes off; where they differ from screens/02 §7; the tests
and their results; the line tools/tasks-try printed; every place where the docs were silent or
disagreed, with the file and the line, and what you settled; anything you could not run or
deleted; the disk at the start and at the end.
```

### The prompt of increment 7, second part (TK25b), given 2026-12-15

```
You are implementing the second part of increment 7 of docs/29-tasks in the vnoc repo: TK25b
(from a node to its tasks).
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: increments 1 to 6, TK33e, and increment 7's first part (TK25 1bda5bb is the
last code), and the plan's edits after.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "TK25b" (all of it), and "Increment 7 (first
    part), as built"
  docs/29-tasks/build/01-order.md §2 (the rules of every step); §6's row of TK25b (nothing open)
  docs/29-tasks/screens/02-the-screens-plan.md §8 (from a node to its tasks: every row), §3
    (one selection), §5 (the page's `code ▾`)
  docs/29-tasks/model/03-needs-flags-experiments.md §3 (a touch counts on the nodes above it)
  crates/vnoc/src/tasks/ghosts.rs, serve.rs, list.rs, edit.rs, server/tasks.rs, shared/tasks.ts,
  extension/src/tasks.ts, taskActions.ts, webview/src/sidebar/tasks/, webview/src/taskspage/,
  the node menus (webview/src/node-card/, webview/src/sidebar/Row.tsx, extension's editor menu)

One commit: `tasks TK25b: from a node to its tasks`
Then a `docs:` commit: rows in "Increment 7, as built" in build/05 for what you settled. It is
part of the step.

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model.

Rules:
- No logic in TypeScript (P1): which tasks touch a node, how each touches it, and their order
  are the core's.
- An idea added by New Task Here is a draft made by `add`, by you; a leaf is TK24a's add.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks: cargo test -p vnoc --lib tasks; cargo test -p vnoc --test task and --test lifecycle
  (VNOC_DRIVER set to the release Python driver); the unit tests of shared/, webview/ and
  extension/ you touch; the window suites VNOC_SUITE=tasks with the release drivers. Goldens are
  made again with VNOC_BLESS=1 and read before they are committed. After the commit, once:
  cargo clippy -p vnoc --all-targets -- -D warnings. Do not build debug drivers. Do not run
  cargo fmt or prettier on files outside this step.
- The disk is small: say how much is free at the start and at the end. Delete nothing but
  target/debug/incremental of this worktree, and only if the disk fills; say so.
- At the end, run tools/tasks-try and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: what each file does; screenshots (tools/media) on tools/tasks-try's
Miniblog: TASKS filtered on blog/store, on rank_posts, the page's `code ▾` on a node, and New
Task Here's quick pick; where they differ from screens/02 §8; the tests and their results; the
line tools/tasks-try printed; every place where the docs were silent or disagreed, with the file
and the line, and what you settled; anything you could not run or deleted; the disk at the
start and at the end.
```

### The prompt of increment 8 (TK34a, TK34b, TK34), given 2026-12-15

```
You are implementing increment 8 of docs/29-tasks in the vnoc repo: TK34a (the core answers the
Order), TK34b (the core answers the Backlog) and TK34 (the Order and the Backlog on the page).
Work in the worktree ../vnoc-tasks-plan, on the branch tasks-plan. Do not create a branch.
On the branch: increments 1 to 7 (TK25b f701fa1 is the last code), and the plan's edits after.

Read first:
  docs/29-tasks/build/05-phases-3-to-5.md, "Increment 8, written out" (all of it), and the
    "as built" tables of increments 5 to 7
  docs/29-tasks/build/01-order.md §2 (the rules of every step); §6's rows of TK34b (nothing open)
  docs/29-tasks/screens/02-the-screens-plan.md §5.4 (the Order), §5.5 (the Backlog), §4, §5
  docs/29-tasks/model/03-needs-flags-experiments.md §1 (needs: what they are, `from`, by hand),
    model/07-plans-and-tasks.md §4.1 (the draft), model/00-one-rule.md §4 (commit points)
  crates/vnoc/src/tasks/compute.rs (needs, waited_for_by), list.rs, overview.rs, edit.rs,
  serve.rs, server/tasks.rs, protocol.rs, shared/tasks.ts, webview/src/taskspage/,
  webview/src/task/look/, extension/src/test/suite/taskspage.test.ts

Commit 1: `tasks TK34a: the core answers the Order: lanes, columns, needs, the longest chain`
Commit 2: `tasks TK34b: the core answers the Backlog: the line, ideas ranked, Plan it`
Commit 3: `tasks TK34: the Order and the Backlog`
Then a `docs:` commit: a table "Increment 8, as built" in build/05 for what you settled, and
TK34a's [measure] where it asks. It is part of the step.

Where the docs are wrong, silent, or disagree with each other: STOP and say so, with the file
and the line. Do not choose a rule of the model.

Rules:
- No logic in TypeScript (P1): columns, arrows and their reasons, the longest chain, the line
  and the ranks are the core's. A drag sends `move`; the page draws the answer.
- A finding needs evidence: the test or the command, and its output.
- Stage files by explicit path. Never `git add .` or `git add docs`. Do not touch docs/futureplan/.
- Checks after each commit: cargo test -p vnoc --lib tasks; cargo test -p vnoc --test task and
  --test lifecycle (VNOC_DRIVER set to the release Python driver); the unit tests of shared/,
  webview/ and extension/ you touch; from commit 3, the window suites VNOC_SUITE=tasks with the
  release drivers. Goldens are made again with VNOC_BLESS=1 and read before they are committed.
  After the last commit, once: cargo clippy -p vnoc --all-targets -- -D warnings and the unit
  tests of shared/, webview/, extension/. Do not build debug drivers. Do not run cargo fmt or
  prettier on files outside this step.
- The disk is small: say how much is free at the start and at the end. Delete nothing but
  target/debug/incremental of this worktree, and only if the disk fills; say so.
- At the end, run tools/tasks-try --big and leave ../vnoc-tasks-try/miniblog as it makes it.
- Do not push.

Report at the end: per commit, what each file does; the [measure] (an Order of 1 000 tasks);
screenshots (tools/media) on tools/tasks-try --big's Miniblog: the Order at the top and focused
on likes (an arrow selected, its reason shown), the Backlog with three ideas, one dragged to
the top; where they differ from screens/02 §5.4, §5.5; the tests and their results; the line
tools/tasks-try printed; every place where the docs were silent or disagreed, with the file and
the line, and what you settled; anything you could not run or deleted; the disk at the start
and at the end.
```

## 8. What goes to Fable, and what does not

The user wants only the high-level questions to reach Fable. Everything else is yours.

| Yours | To Fable |
|---|---|
| the prompt of a step; the review of a report | a change to the rule of `model/00`, or to one of D1 to D57 |
| stale text, counts, links, a step's wording | a change to `task.toml` or `log.jsonl` after TK1 has landed |
| a row of `build/01` §6 that has a pick and touches one file | a finding that touches more than one model file, or that two decisions answer differently |
| a failing test, a missing tool, a flaky check | bringing anything of `model/10` into the model; the seams of `agents/06`; *Keep* |
| writing a step of `build/06` out; bringing a file of its §6 in line with the model | anything that fails the test of `model/00`: a rule by depth, a special type, a count, a task made by the core |
| what a trial's numbers mean for the skill's words | whether a phase is cut, split or reordered |
| | a message of the user about the design that you can read two ways, after you have asked them once |

To bring a question: write it so it can be answered cold. The question in one sentence · the two or three options · what
each changes, with the file and the section · the evidence · your pick. The user carries it over.
