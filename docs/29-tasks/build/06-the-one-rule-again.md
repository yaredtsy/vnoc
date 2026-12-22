# 29 · build 06. The one rule, again: what the code drops, and in what order

```
the one rule, again
├── 1. what this is                  the model was made smaller; the built code is brought to it, before TK7
├── 2. what goes, and what replaces it
├── 3. the steps, in order           FR1 – FR8, each a commit that leaves the branch green
├── 4. the files after it            task.toml · the plan file
├── 5. what the later steps become   TK7 and on · phase 2
└── 6. the documents still to bring in line
```

## 1. What this is

[`../model/00`](../model/00-one-rule.md) was rewritten on 2026-12-19 with the user: the special cases were taken out, so that one
rule repeats at every level. The code built up to increment 8 and TK35 still has them. This file is the work that brings the code
to the model. **It comes before TK7**: TK7 (taking, `next`, `finish`) and phase 2 (meetings between two places) would otherwise be
built on the marks that are gone.

Nothing was released, so no store is migrated and no old form is read: a step changes the format, the code, the tests and the
fixture together. **Nothing refers to a removed key**: no refusal names it, no hint points from it to its replacement, no check
looks for it in a stored file. An old word is an unknown key, refused or kept as every unknown key is.

## 2. What goes, and what replaces it

| Goes | Why | Replaced by | Step |
|---|---|---|---|
| `why` on a write; a parent with no one-line text | not the same shape at every level | `description` on every task, one line; a task with none has the one above it. `why` stays on a read | FR1 |
| the ripple: `type = "ripple"`, `of`, `mode`, `names`, `tie`, `skip`, the `↳` number, `[task.ripple]` in a plan file, the situations `untied`, `wide-ripple`, `ripple-grew`, `ripple-outgrew` | a side effect is a task; a special kind of task is a second path with its own edge cases | a parent (*update all callers*) with one leaf for each write. The kind `list` lets it have many children. *Named in N other nodes* stays as a line of `plan`'s answer | FR2 |
| `type` (`work · ripple · merge · no-code`), `for`, `was`, `closes`, `[run]` | after FR2 one difference is left, and it is two questions: does it write code, and who does it | `no-code = true` and `assigned` on any task (D42, D21); a leaf with no write and no `no-code` is a draft. A leaf handed back as too big is a draft with its old write as its scope (`about`), and nothing more. `[run]` comes with the agent hooks | FR3 |
| creation tasks added by the core: `auto`, the step at place 0, the count that decides | a count picks the path; the core writes tasks; a special number | a new file or folder that no task creates is made by the first task that writes into it, and its brief says so. A creation task is a normal task whoever plans may write | FR4 |
| the marks `unit` and `step`; *no unit inside a unit*; *a task above units is never taken*; the order computed inside a unit; `kind`, labels and typed needs only on a unit | how work is done is the worker's choice, not the plan's | a claim on any task ([`../model/00`](../model/00-one-rule.md) §4, built in TK7); a meeting computed for any two tasks; every field on any task | FR5 |
| no limit on children | a list of twenty is not read | `[tasks] children`, and `children` on a task; `wide` and `single`, said and never refused | FR8 |
| `plan.md` and `rules.md` as the two fixed files of a task | a plan can be its rules; one person has one file, another has five with their own names | documents: any files, any names; `always` makes one reach everything under the task | FR7 |
| `kind` as a bare word; `[tasks] review = unit · step · leaf` | nothing about a bug or a spike belongs in the core; a size is a rule by depth | kinds in the configuration, the default ones too: an icon, a description, an instruction, lines, all editable in `.vnoc/vnoc.toml`; `review = true` and `branch` as lines on any task | FR6 |
| `[tasks] place`; *one checkout holds one unit*; the merge leaf (`type = "merge"`) | control of how people work; a task the core makes | not built, so nothing to remove: they are out of the model. Phase 2 is written again before TK12 (§5) | — |

## 3. The steps, in order

The rules of [`01-order.md`](01-order.md) §2 hold for each. Three more:

- **A removal first, an addition after.** FR1 to FR5 take things out, each making the next one smaller; FR6 to FR8 add: kinds first, because the child limit reads the kind `list`.
- **The examples of [`../storage/02`](../storage/02-the-files.md) §2 and [`../agents/02`](../agents/02-commands.md) §4 are read by the
  tests at compile time.** A step that changes a format changes those examples in the same commit, to the forms of §4 below.
- **Each step ends with the fixture true**: `crates/vnoc/tests/fixtures/miniblog-plan/` (likes, follows, the rename, the top),
  `tools/tasks-try`, and the golden files.

| Step | What it does | Where, in the code as it stands | Its proof |
|---|---|---|---|
| **FR1** | **`description`.** A key of every task in `task.toml` and in a plan file. A write touch has no `why`; a read keeps its `why`. A task with no description shows the nearest one above it, marked as from above. The three-word check (`why.rs`, `[tasks] why-min-words`) moves to the description of a leaf that has its own; the setting is `description-min-words`. `plan` refuses `why` on a write with the fix *say it as the task's `description`* | `task.rs` (`TaskFile`, `Touch.why`), `plan_file.rs` (`TASK_KEYS`), `plan_file/build.rs`, `plan_file/rules.rs`, `why.rs`, `brief.rs`, `told.rs`, `serve.rs`, `shared/tasks.ts`, the panel's Brief | every fixture plan reads; the brief of a leaf with no description names its parent's; rule S9 as [`../model/00`](../model/00-one-rule.md) §8 has it |
| **FR2** | **The ripple is tasks.** `type = "ripple"`, `of`, `mode`, `names`, `tie`, `skip` and `[task.ripple]` are gone, with their four situations and the `↳` number. `rename.toml` is written again: a parent with the leaf that changes `Post`, and a parent *update all users* (`kind = "list"`) with one leaf for each of the four users. `kind = "list"` is a word here, as every kind is until FR6; its table and its `children = "any"` come in FR6 and FR8. A `[[task]]` that nothing hangs under needs no `key`. `still-used` and *named in N other nodes* stay, read from the tasks of the plan | `task.rs`, `plan.rs`, `plan_file.rs`, `plan_file/build.rs`, `plan_file/rules.rs`, `plan_file/answer.rs`, `compute.rs`, `act.rs`, `brief.rs`, `sections.rs`, `ghosts.rs`, `onnode.rs`, `board.rs`, `edit.rs`, `when.rs`, `cli/task/read.rs`; the panel (`Touches.tsx`, `Lists.tsx`, `BriefTab.tsx`), `TaskRow.tsx`, `state/planned.ts` | the rename plan gives the same ghosts, needs and meetings as before, with every touch on a leaf of its own; no code path asks whether a task is a ripple (`grep -ri ripple crates webview extension shared` finds nothing) |
| **FR3** | **No `type`, no `was`; `no-code` and `assigned`.** `TaskType`, `was`, `for`, `closes` and `[run]` are gone. `no-code = true` on any task (it walks): the task writes no code; with `options` it is a question; a write under it is refused. A leaf with no write and no `no-code` is a draft, whatever its state. `assigned` on any task (it walks): *Your turn* lists a ready task assigned to you. `▶` copies the line with no program | `task.rs`, `plan.rs`, `plan_file/*`, `compute.rs`, `turn.rs`, `told.rs`, `brief.rs`, `edit.rs`, `serve.rs`, `shared/tasks.ts`; the panel's fields | a plan with a question, a piece of research and a thing done by hand reads and prints, with no `type` and no `closes`; an idea with neither line is a draft |
| **FR4** | **No task is made by the core.** `auto` and the step at place 0 are gone. A new file or folder that no task creates is an *implied* ghost, as today; the brief of each leaf that writes into it says *`blog/store/likes.py` does not exist yet: create it if it is not there*. `plan`'s answer keeps NEW FOLDERS AND FILES, each with the leaves that write into it, and says which have no task of their own. Numbers start at 1 everywhere | `plan_file/build.rs` (the `unmade` pass, `place = 0`), `plan_file/rules.rs` (`new_tree`), `compute.rs` (the number), `ghost_tree.rs`, `brief.rs` | the likes plan has the tasks its file names and no other; its numbers move down by the step that is gone, and every golden file follows |
| **FR5** | **No `unit`, no `step`.** The two keys are unknown keys in a plan file and in `task.toml`. `unit_of`, `NoUnit` and the order computed inside a unit are gone. **A meeting is computed for any two open tasks** that touch one node (the weak rule as today), kept per leaf and added up to every parent; it is information, and never a need. `kind`, `[labels]` and `[[need]]` are read on any task. What each screen grouped by unit, it groups by the children of the task in focus: the TASKS tree shows the tree from the top; the Overview, the List, the Backlog (an idea is a draft child of the focus) and the Board (a card is a child of the focus) follow | `compute.rs`, `plan.rs`, `act.rs`, `store.rs`, `order.rs`, `backlog.rs`, `overview.rs`, `list.rs`, `board.rs`, `turn.rs`, `serve.rs`, `similar.rs`, `here.rs` (`unit` becomes `task`), `plan_file/*`; `webview/src/sidebar/tasks/*`, `webview/src/taskspage/*` | the likes and rename plans show *meets on 2 nodes* on each other at every level below the top; the Order draws needs only; an idea under the top task has a row in the tree. **A by-hand look by the user comes after this step**: the tree, the Overview and the Board on Miniblog and on `--big` |
| **FR6** | **Kinds, and two lines.** `[tasks.kind.<name>]` in `.vnoc/vnoc.toml`: `icon`, `description`, `instruction`, and any line a task may have. **The core has no kind of its own: every kind is read from the configuration, the default ones too.** The seven V-NOC starts a project with (`feature`, `bug`, `spike`, `question`, `research`, `by-hand`, `list`) (`research` brings `no-code = true`; `by-hand` and `question` bring `no-code = true` and `assigned = "you"`) are part of what `vnoc init` writes into `vnoc.toml`, as tables like any other, with a comment line that says they are yours to edit; `vnoc task kinds --defaults` writes the ones a project's file does not have (a person's command, refused for an agent, never run by `plan`), and `vnoc task kinds` lists the kinds in force with the file each is from. A kind edited or removed in the file is edited or removed, with nothing behind it. The walk of `told.rs` reads a task's kind as lines on that task, under the task's own. A brief prints the instructions that reach it, each with its source. Every row and card draws the icon. `review = true` and `branch = "<name>"` are read on any task and in a plan file; the brief shows the branch; `plan`'s answer says once when nothing is reviewed, as it does for `commit`, and once when the project has no kinds, with the command | `when.rs`, `told.rs`, `task.rs`, `plan_file.rs`, `brief.rs`, `serve.rs`, `cli/` (`init`, `task kinds`), `shared/tasks.ts`; the row and card views; `tools/tasks-try` and the fixture get the seven in their `vnoc.toml` | a `spike` is an experiment with no review without either line typed on the task, and stops being one when `experiment` is taken out of its table; a kind of the project's own (`spec`) shows its icon and its instruction; with the tables removed, `bug` is a word with a plain icon, named once; `init` on a project that has kinds changes none of them |
| **FR7** | **Documents.** A `[[doc]]` has one of `file` (a file in the task's own folder), `path` (in the repository) or `url`, and may have `name`, `why`, `always`. Any `.md` file in a task's folder with no `[[doc]]` line is its document. A brief prints the task's own files; the files of the tasks above it marked `always`, the top first, 40 lines in all and then by name; `path` and `url` are named, never printed. `edit --doc <name> --file <from> [--always]` writes one; `edit --rules-file` is that command with `--doc rules.md --always`. In a plan file: `plan` (the text of `plan.md`), and `[[task.doc]]` with `text`, `path` or `url` | `store.rs` (`read_text`, `put_text`: any name), `task.rs` (`Doc`), `told.rs`, `brief.rs`, `edit.rs`, `cli/args.rs`, `plan_file.rs`; the panel's Brief and its *Edit rules* | a task with `spec.md` and `notes.md` shows both; a file marked `always` on the top task is in the brief of a leaf three levels down, with its source; a task with one file and nothing else works |
| **FR8** | **The child limit.** `[tasks] children = { min = 2, max = 5 }` in the settings; `children` on a task (`{ max = 9 }`, `"any"`); the nearest wins. `plan`'s answer names each parent outside it: `wide`, `single`. `ok = { wide = "<why>" }` on the parent answers it. Never a refusal. A row outside its limit has a quiet mark in the tree and the List | `when.rs`, `told.rs`, `plan_file/rules.rs`, `plan_file/answer.rs`, `list.rs`, `serve.rs`; the row views | the top of `--big` is named `wide`; a parent of the kind `list` is not, by the `children = "any"` of its table. kinds, documents and the limit are looked at after FR9 |
| **M1** | **`main` merged in.** The 49 commits of `main` after 0.5.0 (0.5.1, 0.5.2: HTML documents on nodes and their viewer) are merged into `tasks-plan`; the conflicts resolved toward both: tasks as FR8 left them, `main`'s features whole | the extension, the webview, the CLI, `Cargo.lock`, the docs | every suite of both sides passes once; a node's HTML document opens as on `main`; the TASKS screens as after FR8 |
| **FR9** | **HTML documents for people.** Any `.html` file in a task's folder is a document, with no line; a `path` or a `[[task.doc]]` too. The brief names it, never prints it, outside the 40 lines. The panel's **Open** shows it in an editor tab, in `main`'s sandboxed viewer; ✎ opens its source | `docs.rs`, `brief.rs`, `sections.rs`, `serve.rs`, `shared/tasks.ts`, the panel, `webview/src/docs/HtmlDoc.tsx` (reused) | a task with `likes-flow.html` shows it under DOCUMENTS with Open; it runs its script; the brief names it; an agent writes one. **A by-hand look by the user comes after this step** |

### FR1, written out

Its rows of [`01-order.md`](01-order.md) §6 are decided. One commit, then a `docs:` commit with *FR1, as built* under this section.
The ripple is not touched: its `why` and its touches' whys stay as they are until FR2, and are not flagged.

| File | What changes |
|---|---|
| `tasks/task.rs` | `description` on `TaskFile`, read and printed. A `[[touch]]` that writes has no `why`; one in a stored file is one line of `problems`, and the rest loads. A read's `why` stays required |
| `tasks/why.rs`, `tasks/when.rs` | the check of one line, 120 characters, holds for every description; the count of words (`[tasks] description-min-words`, 3) holds for a leaf's own: the role's word and the node's name dropped first. `why-min-words` is gone |
| `tasks/plan_file.rs`, `plan_file/rules.rs`, `plan_file/build.rs` | `description` in `TASK_KEYS`. `why` on a task with a write is refused, with the fix *say it as the task's `description`*. A top task with no description is refused (S9) |
| `tasks/told.rs`, `tasks/brief.rs` | the description is one walk up the tree ([`../model/00`](../model/00-one-rule.md) §7): the task's own, or the nearest above, with where it is from. The brief's WRITE line prints it; one from above ends *(from 1.2 Store likes)* |
| `tasks/ghosts.rs` | a ghost's description, its dashed card and what search finds it by, is the leaf's description, its own or from above |
| `tasks/edit.rs`, `tasks/act.rs`, `cli/args.rs`, `cli/task/{read,plan,you}.rs` | `edit --description` on any task; `edit --why` needs `--touch <n>` and that touch is a read; `add --description`, required with no `--under`; `add --changes <node>` takes no `--why`. `plan`'s hint for a leaf with no line says `edit <id> --description` |
| `tasks/serve.rs`, `shared/tasks.ts` | `description` and `description_from: { id, title } \| null` on what the panel and the rows get; the `edit` verb takes `description`; the `why` an edit allows becomes `description` |
| `extension/src/taskActions.ts` | the inputs *Why: what does it do to …* (Add a leaf, New Task Here) ask for the leaf's description |
| the panel's Brief, and every view that shows a write's why | the description, and *from above* when it is not the task's own. Every hit of `why` in `webview/src`, `extension/src` and `shared` is a read's why, a need's, a doc's, a drop's, or becomes the description |
| the fixture `miniblog-plan/` | `likes.toml`, `follows.toml`: each write's `why` becomes the leaf's `description`; parents get one where the tests need it; `miniblog.toml` gets *a small blog: posts, comments and a feed*. `rename.toml`: the leaf `post`'s `why` becomes its description, and `rename` gets one; its `[task.ripple]` stays as it is |
| `tools/tasks-try/run.mjs`, `--big` | the plans it writes carry descriptions, not a write's why |
| `storage/02` §2, `agents/02` §4 | their examples, to the forms of §4 above for `description` only; in the same commit as the code |

Tests: every fixture plan reads; `show` of a likes leaf with its own description, and of one with none (*from above*, its
source named); `plan --dry-run` with `why` on a write (the refusal and its fix), with a top task with no description, and with
a leaf's description *changes save_like* (the count of words); `edit --description` on a parent and on a leaf; `edit --why` on a
write refused; a stored `task.toml` with `why` on a write loads with one problem; the window test of the panel's Brief. The
golden files made again and read.

Commit: `tasks FR1: a description on every task; a write has no why`.

### FR1, as built

What the rows above leave open, settled while FR1 was built. Where two documents differ, the one that is the model wins; each row says which line it reads.

| What | As built |
|---|---|
| `why` on a `[[task]]` with no write | refused too, with the same fix (*say it as the task's `description`*): the key stays in the list of keys so that it can carry the message. FR1 says it only of a write |
| the count of words (`description-min-words`) | for a leaf's own description when the leaf has a write. A parent's, and a leaf's with no write (a question, a draft), are held to the line alone: one line, 120 characters. A description that is written and empty is refused (*it is empty*); one that is left out is the one above. A ripple's nodes keep the why they had and are held to the same count until FR2 |
| S9, a top with no description | refused by `plan`, `plan --under`, `add` and `edit --description ""`, with the fix. Not refused when the file names an `under` that is not there: that is its own refusal. A store written by hand with a top that has none loads, and the brief shows no description |
| a task with no `[[touch]]` write and a stored `why` on a write | one line of the file's problems, as the rows say; the same line is a refusal if the task is changed through `edit` |
| the wire | snake case, as every other key of it: `description` and `description_from: { id, title } \| null` on a row and on the panel's sections; the brief as data has `description: { text, from: { id, number, title } \| null }`. [`§3`](#3-the-steps-in-order) of FR1's table says `descriptionFrom`. A ghost's `why` is `description`; a node's mark row `why` is `line` (the leaf's description when it writes the node, a read's why when it reads it); the panel's `why` is `description` and the note the suites read has `description` and `descriptionFrom` |
| where the brief says it | on the WRITE line, after the node; a task that has no WRITE line (a parent, a draft, a question) says it on a `DESCRIPTION` line before PLAN. One from above ends *(from 1.2 Store likes)*, with the number when the task has one: *(from Miniblog)* for a top |
| a ripple's `why` | shown as the ripple's description, from no one, in its brief and panel, until FR2. Its touches' whys are still edited with `--why --touch` |
| `edit --description` | on any task but a ripple (its words are its leaf's); an empty one takes it away. The log keeps *description was "…", now "…"* as a note. It clears `auto` as an edit of the why did |
| `edit --why` | needs `--touch <node>`; accepted on a read, and on a ripple's node; refused on a write, naming `--description`. With `--node` it is still the reason of the new name (a proposal's), not a touch's |
| `add` | `--description` replaces `--why`, and `--why` is no flag of it any more: nothing is kept for it. `--description` is required with no `--under`, by the core's rule and not the flag's |
| `Allows` | `description` for any task that is not a ripple; `why` is true when some touch of the task has a why to edit (a read; a ripple's node) |
| the core's creation leaf | its line (*holds save_like, count_likes*) is its description, not checked against the 120 characters, as it was not before |
| the difference of `--replace` | says *the description changed* where it said *the why changed*. [`../stories/04`](../stories/04-story-2-the-names-move.md) and [`03`](03-phase-1-files-and-commands.md) TK5 still have the old words: not rewritten |
| on screen, a top task | no screen adds one: `vnoc/tasksDo` `add` always has a task to hang under, and the two inputs of Add a leaf and New Task Here ask for a leaf's description. Nothing to ask for a top, and the core refuses one that comes with none |
| the panel | *Why* is *Description*, with *(from …)* as a link that selects the task it is from, and a pencil where `allows.description` says. A leaf's write row has no why line. The suite's key is `description:<text>` |
| the fixture | `miniblog.toml`: *a small blog: posts, comments and a feed*. `likes.toml`: *Add likes*, *Store likes* and *Show them* have one; the class `Like` has none and says its part's, so a test has both. `follows.toml`: *Follow users* has one. `rename.toml`: `post`'s why is its description, and `rename` has one. Its `[task.ripple]` is as it was |
| `tools/tasks-try --big` | each unit has a description; a part has none; each leaf has its own |
| what is left to FR2 | the ripple's one `why` and its nodes' whys; the `touch` that the LEAVE line of a brief names is not built, and its words are not changed |
| the skill | [`../agents/02`](../agents/02-commands.md) §8 rule 2 still says *say why in one line*: the skill is written again at TK10 |

### FR2, written out

Its rows of [`01-order.md`](01-order.md) §6 are decided. Two commits, each green, then a `docs:` commit with *FR2, as built*
under this section.

**Commit 1, owed by FR1** (§1: nothing refers to a removed key): `why` out of the plan file's keys of a task, and its special
fix; `edit --why`'s hint that names `--description`; the problem line for a stored write's `why`. Each is then what any unknown
key or wrong touch gets.

**Commit 2, the ripple is tasks:**

| Where | What changes |
|---|---|
| `tasks/task.rs` | `type = "ripple"`, `of`, `mode`, `names`, `tie`, `skip`, a ripple's `why` and `ok = { wide-ripple, untied }` are not read: no field holds them |
| `tasks/plan_file.rs`, `plan_file/build.rs`, `plan_file/rules.rs`, `plan_file/answer.rs` | `[task.ripple]` and its nodes are not keys. The checks of a ripple go: its words, `tie`, `untied`, `wide-ripple`. `named` searches the node's own name and counts the nodes a leaf of the plan writes. `still-used`: a caller is answered when a leaf of the plan writes it, or by `ok`. `not-given` deletes the reader's read, with a `touch removed` record that keeps the why. A `[[task]]` that nothing hangs under needs no `key` |
| `tasks/compute.rs`, `tasks/plan.rs` | `NeedKind::After`, `RemovalRipple`, `ripples()`, the `↳` number: gone. A leaf's number is its place under its parent, as every task's |
| `tasks/when.rs`, `tasks/plan_file.rs` (`OK_NAMES`) | the situations `untied`, `wide-ripple`, `ripple-grew`, `ripple-outgrew` are not names |
| `tasks/brief.rs`, `sections.rs`, `told.rs`, `ghosts.rs`, `ghost_tree.rs`, `onnode.rs`, `board.rs`, `edit.rs`, `act.rs`, `list.rs`, `order.rs`, `serve.rs`, `testplan.rs`, `store.rs`, `why.rs`, `cli/task/read.rs`, `cli/task/plan.rs`, `cli/args.rs` | no RIPPLE section, no ripple row or mark, no `skip` filter: every touch is a leaf's, and every leaf is shown as a leaf |
| `shared/tasks.ts`, the panel (`Touches.tsx`, `Lists.tsx`, `BriefTab.tsx`), `TaskRow.tsx`, `ListRowView.tsx`, `state/planned.ts` | the ripple's fields and drawings go |
| `storage/02` §2, `agents/02` §4 | the ripple's example goes; a side effect is the form of §4 above (a parent, `kind = "list"`, one leaf each). In the same commit |

**The fixture's `rename.toml`**, the form of §4:

| Task | Under | What |
|---|---|---|
| `rename` | the top | *Rename Post.body to text*, its description, `unit = true` (FR5 takes the mark away) |
| `post` | `rename` | `changes = "blog/models/post.py::Post"`, its description as FR1 left it |
| `users` | `rename` | *update every user of the field*, `kind = "list"`, description *everything that reads or writes a post's body says text* |
| four leaves | `users` | `changes` `update_post`, `show_post`, `search_posts`, `rank_posts`; each one's description is its old why |

**In commit 2 too:** the golden files made again and read (a ripple golden is renamed or deleted, said in the report), and
`tools/tasks-try` true.

Tests: the rename plan gives the same ghosts as before, and every touch is on a leaf of its own; its needs are those of before,
less what `after` gave (the rename is `with`: none); *`Post` is named in N other nodes; 4 of them are changed by this plan*;
`still-used` on a removal whose callers are leaves of the plan; `not-given` deletes the read and logs it; `[task.ripple]` in a
plan file is refused as an unknown key, with no word of what it was. `grep -rni ripple crates/vnoc/src webview/src extension/src
shared tools/tasks-try` finds nothing (tests included).

Commits: `tasks FR1: no check names a removed key` · `tasks FR2: the ripple is tasks`.

### FR2, as built

What the rows above leave open, settled while FR2 was built. Where two documents differ, the one that is the model wins.

| What | As built |
|---|---|
| **the line *named in N other nodes*, and the number the rename was to give** ([`§3`](#3-the-steps-in-order) FR2's tests, and [`01-order.md`](01-order.md) §6: *`Post` is named in N other nodes; 4 of them are changed by this plan*) | built as decided: the node's own name, the nodes that name it but for itself and what is in it, and how many of those a leaf of the plan writes (the node, or one that holds it). **On Miniblog the rename's line is `Post` is named in 6 other nodes; 0 of them are changed by this plan**: the four users read `post.body` and never write the word `Post`, so none of them is among the nodes that name it. A user of a field names the field, not its class: for a rename the line does not tell what the old `names = "body"` told. Not changed: it is for the user to say whether the word searched should be another |
| the line is on every leaf that changes or removes | as before: each of the four users has one too (*`update_post` is named in 1 other node; 0 of them are changed by this plan*) |
| the likes plan's own ripple (the rows name only `rename.toml`) | the leaf `register` (`adds blog/api/app.py::create_app`, *the app serves the new likes router: register it*), the last child of *Show them*. Likes has now 7 leaves, one more than `OPEN_AT` (6): the Order first draws its lane folded, and the tests that click a leaf of it open the lane by hand. The one leaf that registers the router has the full rules of `create_app`'s folders (the ripple's node had their titles only) |
| keys in `rename.toml` | the four users have keys (`update`, `show`, `search`, `rank`) so that the tests can name their ids: a key is not stored. A leaf with no key is read as before (`#7`: the number of its place in the file) |
| `not-given` | the reader's read is deleted from its file (the answer says *their touches are gone*); the `touch removed` record has the read as it was, **with the splitter's why in its `why`** (the read's own why is not in that record: it is in the log before) |
| `with` and `after` | no need of the kind is left, and the loop of two removals says only *make them one leaf (all their `removes` touches in it)*. That sentence is older than S2 (a leaf has one write) and is not true of it: not changed here |
| the situations and the answers | `ok = { similar, still-used }` are the two names a plan answers; any other (the old `untied`, `wide-ripple`) is refused as any unknown name. The answer of `plan` has no *widest* list, no `untied`; `named_in` is `{ node, others, changed }` |
| the wire | `RowKind` has no `ripple`; a touch of the panel has no `depth`, `tie`, `skipped`; the panel has no `widest`; a mark's `how` is `writes · reads · about`; a lit node has no `ripple`; the brief has no `ripple` and no `rules.ripple`; `vnoc task show --rules` has no `ripple`. The panel of a proposed task keeps its summary line and loses *Widest ripples*: nothing takes its place until FR8 (`wide`) |
| a `why` on a task of a stored file, or `type = "ripple"` | `why` is a key like any other that is kept; `type = "ripple"` is an unknown type (*is not one of work, merge, no-code*): both as any unknown word. In a plan file a `why` on a task is refused as an unknown key, whose nearest key is `key` (*did you mean `key`?*: what the distance of two letters gives) |
| the golden files | `task-panel-ripple.json` is deleted; `task-panel-list.json` (the panel of the parent *update every user of the field*) takes its place in the list of panels. `task-order.json` is asked with likes opened, so that it still has a lane with a date and a commit; the other 30 that changed follow the fixture, and each was read |
| `storage/02` §2, `agents/02` §4 | the ripple block and `names` are out of storage/02 (its examples are 5, not 6; the *about* example has one touch, and *its write is its scope*); the plan file example of agents/02 has a list parent with two leaves and a leaf that registers the router (10 tasks); the brief's RIPPLE part, `skip <node>` and the rules of a ripple are out of agents/02. **Left**: agents/02 §8 rule 2 (the skill: *ripple … each node with its tie; prefer `after`*), for TK10 |
| `crates/vnoc/examples/tasks_checks.rs` | the TK0 measurement keeps its own copy of the old plan file (a `ripple` table, `tie`): it is the measure of check 6 and is not read by the product. Not changed |
| the test of an unknown table | no source file spells the removed key: the unit test makes the word from two pieces |

### FR3, written out

Its row of [`01-order.md`](01-order.md) §6 is decided (D21, D42). Two commits, each green, then a `docs:` commit with *FR3, as
built* under this section.

**Commit 1, owed by FR2** (HANDOFF §6): the refusal for two removals that name each other says *put them under one parent, with
the check on the parent* (S2: a leaf has one write); the four users' descriptions in `rename.toml` say what the leaf does
(*writes post.text from the request*), not what the code does now.

**Commit 2, `no-code` and `assigned`:**

| Where | What changes |
|---|---|
| `tasks/task.rs` | `TaskType`, `Touch.was`, `for`, `closes` and `[run]` are gone: no field holds them. `no-code` (a boolean) and `assigned` (text) on any task, read and printed. The one-write rule holds for every leaf |
| `tasks/told.rs` | the walk gives `no-code` and `assigned`, each the nearest, with where it is from |
| `tasks/plan_file.rs`, `plan_file/build.rs`, `plan_file/rules.rs` | the keys `no-code` and `assigned` on a `[[task]]`; `type`, `closes` and `[task.run]` are not keys. `options` needs `no-code` (its own or from above). A write under a `no-code` task is refused |
| `tasks/plan.rs`, `tasks/compute.rs` | a leaf with no write and no `no-code` is a draft, whatever its state; one with `no-code` is closed by an answer. `writes_code` and `is_yours` read `no-code` and `assigned` |
| `tasks/turn.rs` | *Your turn* lists a ready task assigned to you: `question` when it has options, `assigned` otherwise. A `no-code` task not assigned to you is not in it |
| `tasks/brief.rs`, `tasks/sections.rs`, `tasks/serve.rs`, `shared/tasks.ts`, the panel | no `WITH` line and no `with` field. The panel's fields show `assigned` and `no-code` with where they are from. `▶` copies the line for the agent with no program in front |
| `tasks/edit.rs`, `cli/args.rs` | `edit --assigned <you\|name\|none>` and `edit --no-code <true\|false>` on any task; `edit --run` is gone |
| the fixture, `tools/tasks-try` | `likes.toml`'s `[task.run]` goes; its top gets `assigned = "claude"` so the walk is shown. The question `own` of `tools/tasks-try` is `no-code = true`, `assigned = "you"`. A test plan has research (`no-code`), a thing done by hand (`no-code`, assigned you) and an idea (neither) |
| `storage/02` §2, `agents/02` §4 | the examples, to these forms; in the same commit |

Tests: the three `no-code` tasks and the idea read, print and show as above; `options` without `no-code` refused; a write under a
`no-code` parent refused; `assigned` from the top reaches a leaf three levels down, with its source; *Your turn* has the ready
task assigned to you and not the research; `type`, `closes` and `[task.run]` are unknown keys, with no word of what they were;
`grep -rn "TaskType\|closes\|task_type\|for_flags" crates/vnoc/src shared webview/src extension/src` finds nothing.

Commits: `tasks FR2: what it owes (one parent for two removals; the users' descriptions)` · `tasks FR3: no-code and assigned;
no type, was, closes or run`.

### FR3, as built

What the rows above leave open, settled while FR3 was built. Where two documents differ, the one that is the model wins.

| What | As built |
|---|---|
| **commit 1: the fix for two removals that name each other** | the refusal says *put them under one parent, with the check on the parent*, as the row asked. **It does not clear the refusal**: the test of the loop (`two_removals_whose_nodes_name_each_other…`, `compute.rs`) already has the two removals as two leaves under one parent, and they still wait for each other, because a removal waits for every open task that names its node whatever the parent ([`../model/01`](../model/01-task-and-touch.md) §3). With S2 (a leaf has one write) the one leaf that held both is not a way out either. The sentence is as decided; the way out is a question for the model (does a meeting of two removals under one parent make a need?) |
| `no-code` is `Option<bool>` | `no-code = false` is a line. Under a task that says `true` it says this one writes: the nearest wins, as [`../model/00`](../model/00-one-rule.md) §7 has it, and `edit --no-code <true\|false>` has the two words. `told::no_code` gives the nearest line and where it is from; `told::is_no_code` is the answer. The brief shows the line only when it is `true` |
| `assigned` | text, trimmed; `you` is the one word that means a person, and an agent's name is any other. `assigned = ""` is refused in a plan file (*is empty*) and in `edit` (*says who does the task*). `edit --assigned none` takes the line off, and the one above holds: a task under one that is assigned has no way to say *nobody* except another name. A stored file with an empty one reads as if it had none |
| who may set them | anyone, an agent too: unlike `--due` and `--rules-file`, which are yours, `edit --assigned` and `edit --no-code` refuse nobody. D21 says nothing is refused |
| a draft, and `no-code` | the rule is read through the walk, so a leaf with no write under a task that is `no-code` is a task, not a draft. A leaf already stored as `draft` stays one when `edit --no-code true` is said on it: the arrow out of `draft` is `plan --under` ([`../model/01`](../model/01-task-and-touch.md) §2), so `edit` refuses it with that command. `plan --under` now keeps `no-code`, `assigned` and `options` of the draft's own entry (it kept only its title, description and plan) |
| a write under a `no-code` task | refused by the problem the fold already had, one line with its fix in the sentence (*put the task under another task, or write `no-code = false` on it*), and the fix line of the refusal is the generic *see `vnoc guide task`* every problem of a file has. A stored file with the same is one problem, and the rest loads. `edit --no-code true` on a task with a write under it is refused with the leaves |
| `options` | needs `no-code`, its own or from above: refused with *write `no-code = true` on it (or on a task above it)*. Fewer than two options is refused for any `options`. **`reads` on a leaf with no write is still refused in a plan file**, as before; [`../model/07`](../model/07-plans-and-tasks.md) §4.2 says a piece of research may have `reads`. Not changed: it is a rule of the model to settle |
| *Your turn* | a ready **leaf** assigned to you, whether it writes code or not. `question` when it has `options`, else `assigned` (mark `▸`, *needs you*, *assigned to you*). **Only a leaf**: before, a parent that rolled up *needs you* made a row of its own for each question under it (the test of the step found the unit and the top beside the leaf). A leaf with an open `ask` in its log has the `ask` and no second row. Research and a task assigned to an agent are not in it |
| the keys that are gone | `type`, `closes`, `for`, `was` and `[run]` are no field. In a stored `task.toml` each is kept and written back as any key this version does not know, and no problem is raised; in a plan file each is *unknown key `<it>`*, whose fix is the nearest key or the list of keys: for `run` the nearest is `due`, by the distance of two letters (*did you mean `due`?*), the same rule as for any word. The test spells `closes` from two pieces |
| `[lead]`, the review stage `agent` | not touched. `Agent` is the struct of `[lead]` now, with no second use; `Run` is gone |
| the wire | `Brief` has `assigned` and `no_code`, each `{ value, from: { id, number, title } \| null }` or `null` (`no_code` only when true), and no `with`. The panel's Fields have `assigned`, `assigned_from`, `no_code`, `no_code_from` (snake case, as `description_from`); the note the suites read has `assigned`, `assignedFrom`, `noCode`, `noCodeFrom`. `allows` has `assigned` and `no_code` (true on any task: nothing draws a control for them yet). A row of *Your turn* has the kind `assigned` |
| the brief, as text | two lines under `under`: `assigned claude (from 1 Add likes)` and `no-code (from 1.2 Research)`, each only when the task or one above it says it, with no *from* when it is the task's own |
| `▶` | copies what it copied: *Work on task <id>: run `vnoc task show <id>` first*. It never had a program in front; `[run]` was read by the brief's WITH line and nowhere else |
| `edit` | `--run-agent` and `--run-model` are gone; `--assigned <you\|name\|none>` and `--no-code <true\|false>` are the two lines, each a note in the log (*assigned was claude, now none*) |
| the fixture | `likes.toml`: the top *Add likes* is `assigned = "claude"`, and the `[task.run]` is out. The question `own` of `tools/tasks-try --worked` is `no-code = true`, `assigned = "you"`. **The test plan with research, a thing done by hand, a question and an idea is in the tests** (`plan_file/tests.rs`, `tests/task.rs`), not in `miniblog-plan/`: no other test needs it |
| `storage/02` §2, `agents/02` §4 | storage/02: the `was` line and the merge leaf (`type = "merge"`, `for`: a leaf the core made, out of the model) are out of the examples; a question (`no-code`, `assigned`, `options`) is the new fourth example, so the examples are still 5; `[run]` is out of the unit's, `assigned` is in. agents/02: the `edit` row, the WITH line and its table row, and the rule for `no-code`. **Left**: the banner of storage/02 that names the words the model dropped, agents/02 §3's *a merge leaf's brief* (phase 2) and §8 rule 2 (the skill, TK10) |
| the grep of FR3's tests | `grep -rn "TaskType\|closes\|task_type\|for_flags" crates/vnoc/src shared webview/src extension/src` as written finds the English word *closes* in 130 places that have nothing to do with a key (`closest(`, *✕ closes the panel*). `TaskType`, `task_type` and `for_flags` find nothing, and the word as a key is spelled nowhere |
| `examples/tasks_checks.rs` | the TK0 measurement keeps its own copy of the old plan file (`type`, `closes`): as after FR2, not changed |
| the drivers of the checks | no release driver was built in this worktree: `VNOC_DRIVER` and `VNOC_TEST_DRIVERS` were the 0.5.0 release drivers of `../vnoc/extension/bin` (Python, TypeScript), whose sources and protocol are those of this tree (`git diff 807d490a HEAD -- drivers/python crates/vnoc-driver-protocol` is empty) |

### FR4, written out

Nothing in its row is open. Two commits, each green, then a `docs:` commit with *FR4, as built* under this section.

**Commit 1, owed by FR3** ([`01-order.md`](01-order.md) §6, FR4): a removal does not wait for a task that removes a node naming it
([`../model/01`](../model/01-task-and-touch.md) §3), and the special text of the loop refusal goes (a loop left is the plain
refusal of S10); `reads` are allowed on a `no-code` task, and a draft still has none.

**Commit 2, no task made by the core:**

| Where | What changes |
|---|---|
| `tasks/task.rs` | `auto` is gone: no field holds it |
| `tasks/plan_file/build.rs` | `append_creation_leaves` and the step *new folders and files* are gone; `made_steps` and the filters on `auto` with them |
| `tasks/ghost_tree.rs`, `tasks/compute.rs` | `unmade()` becomes the list of implied files and folders with the leaves that write into each, one writer or many; no need is computed from it. A leaf that a plan writes to create a file or folder is waited for by the leaves that write inside it, as today |
| `tasks/plan.rs`, `tasks/compute.rs` (the number) | no place 0 and no number `.0`: the first child is 1 |
| `tasks/plan_file/rules.rs`, `plan_file/answer.rs`, `cli/task/plan.rs` | NEW FOLDERS AND FILES: each implied one with the leaves that write into it, marked *no task of its own* |
| `tasks/brief.rs`, `sections.rs` | the brief of each leaf that writes into an implied file or folder says *`blog/store/likes.py` does not exist yet: create it if it is not there*; one line for each, the outermost first |
| `tasks/edit.rs` | the `auto` mark and its clearing go |
| the screens | no row *new folders and files*; the panel's Brief shows the line above |
| the fixture, `tools/tasks-try`, the golden files | the likes plan has the tasks its file names and no other; numbers and needs follow (`save_like` and `count_likes` need nothing for `likes.py`) |
| `storage/02` §2, `agents/02` §4 | the examples, if one shows `auto` or a place 0; in the same commit |

Tests: the likes plan makes no task it does not name; `plan`'s answer lists `blog/store/likes.py` with `save_like` and
`count_likes`, *no task of its own*; both briefs carry the line; a plan that names a leaf creating the file makes both wait for
it; no number ends in `.0`; two removals whose nodes name each other plan, with no need between them; research with `reads`
plans. `grep -rn "auto\b\|unmade\|new folders and files" crates/vnoc/src` finds only what is not this (an English word, `CommitMark::Auto`).

Commits: `tasks FR3: what it owes (a removal does not wait for a removal; reads on no-code)` · `tasks FR4: no task made by the
core`.

### FR4, as built

What the rows above leave open, settled while FR4 was built. Where two documents differ, the one that is the model wins.

| What | As built |
|---|---|
| **commit 1** | `compute.rs`: the `caller` rule skips a leaf whose write is a `removes`, so two removals whose nodes name each other plan with no need and no refusal (a removal still waits for a caller that *changes*, and a caller placed after it is still refused). The loop refusal has one fix, the general one. `plan_file/build.rs`: `reads` on a leaf with no write are refused only when it is not `no-code` (its own or from above); the refusal for a draft says so and names `no-code = true`, `about`, and a write as the ways out. [`FR3, as built`](#fr3-as-built)'s two rows about both are superseded and not rewritten |
| **numbers** | no other number moved: the step was place 0, so `1.1` was `1.1` before. Only counts fall (likes has 6 leaves, 9 tasks, not 7 and 11). [`§3`](#3-the-steps-in-order)'s *its numbers move down by the step that is gone* does not describe it. A first child at place 0 (or below it) is `1`; the "place 0" rule of `plan.rs` is gone |
| **`needs` for `likes.py`** | [`§3`](#3-the-steps-in-order)'s *`save_like` and `count_likes` need nothing for `likes.py`* is true of a creation task (no leaf is waited for, `save_like` has no wait on the file). **`count_likes` still needs `save_like`, kind order, node `likes.py`**: two leaves of one unit that write into one new file are worked in the plan's order (the unit's `Order` need, [`../model/03`](../model/03-needs-flags-experiments.md) §2), as for any file. FR5 turns that need into a meeting. Not changed here |
| **the answer: NEW FOLDERS AND FILES** | `NewNode` has `no_task` (nothing creates it) and `writers` (every leaf of the plan that writes into it, in the plan's order, not only the new ones); `waiting` is for a node a leaf creates. The text says *`blog/store/likes.py    no task of its own  · written into by 1.1.2, 1.1.3`*. `AnswerTask.appended`, `steps_without_commit` and the line *NO COMMIT POINT: … new folders and files* are gone with the step |
| **the brief** | `Write.implied` is a list: one line for each new file or folder the write sits in that no leaf creates, the outermost first, *`blog/badges` does not exist yet: create it if it is not there*. A folder has no trailing `/`. The *rest of file* line is not printed when the file is one of them, as before. A read has none. Once the first leaf has made the file, the ghost is gone and so is the line |
| **the panel** | `TouchRow.implied` (`TaskTouchRow.implied`, and `implied` in the note the suites read) carries the same lines for a write; the panel draws them under the write's row, in the core's words with their backticks as they are |
| **what an implied ghost has** | no description: a text search for the made-up *holds save_like, count_likes* finds nothing now (`find-planned` lost that hit). The tree says *created by the first of 1.1.2, 1.1.3* |
| **a creation leaf after its writers** | a plan that names the leaf creating a file or folder must put it before the leaves that write inside it: after them, the leaf meets what they imply and the plan is refused as a loop of needs (S10), with the general fix. The same as before FR4 for a leaf the plan wrote; found when the big plan's folder leaf was first put last |
| **`edit`** | `edit --description` no longer clears a mark, and `export` writes every task of the plan (it skipped the core's, and moved what hung on them) |
| **the fixture** | `likes.toml` is as it was: the plan names no creation task, so it has 9 tasks and its file is implied. `tools/tasks-try`'s `bigPlan` (and the `big_plan` of `lifecycle.rs`, and the extension's `bigPlan`) start the first unit with a part *Make the folder* of one leaf that creates `blog/gen` (`blog/big`), so that the units wait for one another as before (200 leaves wait for it); their files are implied. `--worked` marks `1.2.3` done, where `1.0.1` was. `thousand_tasks_plan` has ten leaves in each part (1000 leaves; nine plus a creation leaf before) |
| **the golden files** | none renamed or deleted. 37 changed and each was read. `task-panel.json` is the panel of `count_likes`, not `save_like`: with `Like` in review `save_like` waits for nothing now, and the shared test wants a golden with a wait. Likes (6 leaves) is no more than `OPEN_AT`, so the Order draws it open at first: `task-order*.json` have it as one lane with its six leaves, and the tests that opened its lane by hand open it only if it is folded |
| **the tests** | the window suites: the page's tests of 7 leaves and `1.0.x` follow the plan; `taskspage` ran once whole (5 of its 29 failed on numbers: the file group's count, `Waits for 1`, arrows ≥ 4, cards ≤ 14, and a fold-back of likes that was open) and once again alone after fixing them: 29 pass; `tasks` 21, `turn` 14, `tasksedit` 14, `taskscode` 13 passed on the first run |
| **left, said** | [`../model/02`](../model/02-ghosts-and-new-code.md) §6's *the folders and files are its first tasks* (line 182) and §8's habit *the new folders and files come first* (line 236) read as if the core made those tasks; they hold only as what whoever plans may write. Not changed |

### FR5, written out

Its rows of [`01-order.md`](01-order.md) §6 are decided. Four commits, each green, then a `docs:` commit with *FR5, as built*
under this section. **The user looks by hand after it.**

**Commit 1, owed by FR4** (HANDOFF §6): the line *`<path>` does not exist yet* is drawn with its path as code, not with
backticks.

**Commit 2, meetings, not order.** The need `NeedKind::Order` (two writes that meet, inside a unit) is gone. In its place, for
**any two open tasks** whose touches meet (`meets`, the weak rule as today, and the table of
[`../model/03`](../model/03-needs-flags-experiments.md) §3: *both change*, *both add*, *read while changed*, *both create*, *used
while removed*), one meeting: the two tasks, the node, the name. Not for two tasks that each write into one new file nobody
creates ([`../model/02`](../model/02-ghosts-and-new-code.md) §2). Kept per leaf; a parent has those of the tasks under it **with
tasks outside it**. A meeting makes no need. The needs left: what a task reads that another creates, a removal (as FR3 left
it), a leaf that creates a file or folder others write into, a typed `[[need]]`. The brief and the panel get MEETS; rows and
cards *meets N*; the Order draws needs only.

**Commit 3, no `unit`, no `step`:**

| Where | What changes |
|---|---|
| `tasks/task.rs`, `plan_file.rs` | `unit` and `step` are unknown keys |
| `tasks/plan.rs`, `tasks/compute.rs` | `unit_of`, `NoUnit`, `Item.unit`, *a task above units is never ready*: gone. A leaf is ready when its needs are met; a parent is ready when a leaf under it is |
| `tasks/act.rs`, `tasks/turn.rs`, `plan_file/build.rs`, `cli/args.rs` | `approve <id>` on any task: what is proposed under it; *Your turn*'s `proposed` row: each topmost proposed task; `plan --replace <id>` on any task |
| `plan_file/rules.rs`, `tasks/similar.rs` | two `creates` of one address: refused in one plan file; between plans, the meeting *both create it* |
| `tasks/here.rs`, `store.rs` | `unit` becomes `task` (the task taken, `here.toml`); `trash` takes any task |
| `tasks/brief.rs`, `edit.rs`, `ghosts.rs`, `told.rs`, `cli/task/*` | no unit mark (`▣` stays for the top); `kind`, `[labels]` and `[[need]]` read on any task |
| the fixture, `tools/tasks-try` | `unit = true` and `step = true` go from every plan; `--big`'s made-up plans the same |
| `storage/02` §2, `agents/02` §4 | the examples; in the same commit |

**Commit 4, the screens by the focus's children.** What each view grouped by unit, it groups by the children of the task in
focus (at the top: the top task's children): the Overview's parts, the List's groups, the Order's lanes, the Board's cards (a card
is a child of the focus), the Backlog (an idea is a draft child of the focus). The TASKS tree shows the tree from the top, every
task, so an idea under the top task has a row. The core says the groups (P1); the page draws them. `overview.rs`, `list.rs`,
`order.rs`, `board.rs`, `backlog.rs`, `frame.rs`, `serve.rs`, `shared/tasks.ts`, `webview/src/sidebar/tasks/*`,
`webview/src/taskspage/*`.

Tests (on the fixture: likes and follows both only read `Post`, and `rank_posts` and `build_feed` are two functions of one file,
so they do not meet): likes and the rename meet on `rank_posts` (*both change*) and on `Post` (*read while changed*), follows and
the rename on `Post`, each on its leaves and on the three tasks under the top, and not on the top; likes and follows have no
meeting; in a plan made for the test, two leaves under one parent that meet show it on themselves and not on the parent; `count_likes` needs nothing for
`likes.py`; the Order of likes draws needs only; `approve` on a part approves it alone; *Your turn* has *Add likes*, not its
tasks; `unit = true` is an unknown key; an idea under the top task is a row of the tree; the Board focused on *Add likes* has its
two parts as cards. `grep -rnw "unit\|unit_of\|NoUnit\|is_unit" crates/vnoc/src/tasks webview/src shared` finds only English
words and the tours' own (`tours/` is not tasks).

Commits: `tasks FR4: what it owes (a path drawn as code)` · `tasks FR5: meetings for any two tasks; no order inside a unit` ·
`tasks FR5: no unit, no step` · `tasks FR5: the screens by the children of the focus`.

### FR6, written out

Its rows of [`01-order.md`](01-order.md) §6 are decided. Three commits, each green, then a `docs:` commit with *FR6, as built*
under this section.

**Commit 1, owed by FR5** (HANDOFF §6, [`01-order.md`](01-order.md) §6 FR6): every rule about removal goes from the code: the
removal needs (and FR3's *a removal does not wait for a removal*), the refusal and the warning by position, `still-used` (its
check, its situation, its `ok` name), and the refusal of a write into a file another leaf removes
([`../model/01`](../model/01-task-and-touch.md) §3). The meeting *used while removed* stays. And the Overview's part card gives the
chip *meets N* its own room: the name, the bar, the chip and `⌖` all show at the card's usual width.

**Commit 2, kinds:**

| Where | What changes |
|---|---|
| `tasks/when.rs`, `tasks/told.rs` | `[tasks.kind.<name>]` read from `.vnoc/vnoc.toml` (the project's only): `icon`, `description`, `instruction`, and any line a task may have. The walk reads a task's kind as lines on that task, under the task's own; `instruction`s add up, the top first, each with its source. A word with no table is kept, with no lines |
| `cli/` (`init`, `task kinds`) | `vnoc init` writes the seven below into `vnoc.toml` when it has no `[tasks.kind]`, with the comment line; on a project that has kinds it changes none. `vnoc task kinds` lists the kinds in force (icon, lines, the file). `vnoc task kinds --defaults` writes those of the seven the file does not have; yours, refused for an agent; never run by `plan` |
| `tasks/brief.rs`, `sections.rs`, `serve.rs`, `shared/tasks.ts` | the brief prints INSTRUCTIONS (each with its source); the kind's icon and word on every row and card, a plain icon for a word with no table; the panel's fields show the kind and where each line from it comes from |
| `plan_file/answer.rs`, `cli/task/plan.rs` | once: *the project has no kinds: `vnoc task kinds --defaults`*; once per plan, each word with no table |
| the fixture, `tools/tasks-try` | the seven in Miniblog's `.vnoc/vnoc.toml`; the fixture's `kind = "refactor"` stays a word with no table (it shows the plain icon) |

The seven, written by `init` and `--defaults` (icons are VS Code's codicon names):

```toml
# the kinds this project uses: yours to edit, remove, or add to (docs: vnoc guide task)
[tasks.kind.feature]
icon        = "sparkle"
description = "something new people can use"
review      = true

[tasks.kind.bug]
icon        = "bug"
description = "something is wrong, and is put right"
instruction = "Write the failing test first. Say in your finish note what caused it."
review      = true

[tasks.kind.spike]
icon        = "beaker"
description = "an experiment: find out whether something works"
instruction = "Answer the question in your finish note. The code may be thrown away."
experiment  = true
reviewer    = []

[tasks.kind.question]
icon        = "question"
description = "something to decide"
instruction = "Pick one of the options, and say why."
no-code     = true
assigned    = "you"

[tasks.kind.research]
icon        = "search"
description = "something to find out before building"
instruction = "Put the answer first in your finish note, then how you know."
no-code     = true

[tasks.kind.by-hand]
icon        = "person"
description = "something a person does: a trial, a release"
instruction = "Say in one line what you did."
no-code     = true
assigned    = "you"

[tasks.kind.list]
icon        = "list-unordered"
description = "a plain list: update all callers, a backlog"
children    = "any"
```

`children` is read from FR8; until then it is a line kept and not read.

**Commit 3, two lines:** `review = true` and `branch = "<name>"` on any task and in a plan file, by the walk (the nearest wins).
The brief and the panel show both; `plan`'s answer says once when nothing in the plan is reviewed, as it does for `commit`. Nothing
else reads them before TK7.

Tests: a `spike` task is an experiment with no reviewers without either line typed, and is not one when `experiment` is taken
out of its table; `kind = "bug"` on a parent brings `review = true` and its instruction to a leaf two levels down, with the
source; a kind of the project's own (`spec`, with an icon and an instruction) shows both; with the tables removed, `bug` is a word
with the plain icon, named once; `init` on a project with kinds changes none; `--defaults` as an agent is refused; a research
task (`kind = "research"`) is `no-code` with no line typed; no removal need, no `still-used` anywhere.

Commits: `tasks FR5: what it owes (no rule about removal; room for meets on a card)` · `tasks FR6: kinds in the settings` ·
`tasks FR6: review and branch on any task`.

### FR7, written out

Its rows of [`01-order.md`](01-order.md) §6 are decided. Two commits, each green, then a `docs:` commit with *FR7, as built*
under this section.

**Commit 1, owed by FR6** ([`01-order.md`](01-order.md) §6, FR7's first four rows): the List's names keep 12 characters (the bar
and *meets N* give way first, to the row's hover); every line of a kind is read as if written on the task (`check`, `commit`,
`[when]` too); `edit --review <true|false|none>` and `edit --branch <name|none>`; `plan`'s answer says once *nothing here
commits*, as it says *nothing is reviewed*; `feature` brings `review = true` (`kinds.rs`'s text and `--defaults`).

**Commit 2, documents** ([`../model/07`](../model/07-plans-and-tasks.md) §4.4):

| Where | What changes |
|---|---|
| `tasks/task.rs` | `[[doc]]` has one of `file`, `path`, `url`, and may have `name`, `why`, `always`. A `file` is in the task's folder |
| `tasks/store.rs` | `read_text` and `put_text` take any file name in the task's folder; every `.md` file there is a document of the task, with no line needed |
| `tasks/told.rs`, `tasks/brief.rs`, `sections.rs` | the task's own files, then the files marked `always` of the tasks above, the top first, each with its source; 40 lines in all, then named only; `path` and `url` named with their why. No PLAN or RULES section of a fixed file: one DOCUMENTS. A rule note on a folder keeps its RULES |
| `tasks/edit.rs`, `cli/args.rs` | `edit <id> --doc <name> --file <from> [--always]`, `--doc <name> --remove`, `--always false`; `--rules-file` is gone, and so is any flag for `plan.md` alone: `--doc plan.md` |
| `plan_file.rs`, `plan_file/build.rs` | `plan` writes `plan.md`; `[[task.doc]]` with `name` and `text` (a file), or `path`, or `url`, and `always`, `why`; `rules` is an unknown key |
| `serve.rs`, `shared/tasks.ts`, the panel (`BriefTab.tsx`), `extension/src/draftDocs.ts` | one DOCUMENTS block: own files (by name, text, ✎; `plan.md` first), `always` from above (with source), `path` and `url` (named); **+ document** asks a name; ✎ and + open the file by the flow of *Edit plan* |
| the fixture, `tools/tasks-try` | the `rules` key in `miniblog.toml` and `likes.toml` becomes a `[[task.doc]]` `rules.md` with `always = true`; one task gets `spec.md` and `notes.md` |
| `storage/02` §2, `agents/02` §4 | the examples, to the forms of §4 above; in the same commit |

Tests: a task with `spec.md` and `notes.md` shows both, by name; a file marked `always` on the top is in the brief of a leaf three
levels down, with its source; a task with one file and nothing else works; past 40 lines the rest are named; a `path` is named
with its why, never printed; `rules` in a plan file is an unknown key; `edit --doc` writes, `--remove` takes away, `--always
false` takes the mark off; the panel's + document and ✎ on Miniblog.

Commits: `tasks FR6: what it owes (names keep 12 characters; every line of a kind; edit review and branch)` · `tasks FR7:
documents with any names`.

### FR8, written out

Its rows of [`01-order.md`](01-order.md) §6 are decided. Two commits, each green, then a `docs:` commit with *FR8, as built*
under this section.

**Commit 1, owed by FR7** ([`01-order.md`](01-order.md) §6, FR8's first three rows): a document's line breaks are kept on screen;
the once-only notices (*nothing here commits*, *nothing is reviewed*, *no kinds*) come from `plan` only, never from `edit`; an
agent may write any document, `always` too.

**Commit 2, the child limit** ([`../model/00`](../model/00-one-rule.md) §2, [`../model/05`](../model/05-situations-and-settings.md)):

| Where | What changes |
|---|---|
| `tasks/when.rs`, `tasks/told.rs` | `[tasks] children = { min = 2, max = 5 }` built in, then `.vnoc/vnoc.toml`, then `<store>/settings.toml`; `children` on a task (`{ min = …, max = … }`, either alone, or `"any"`) and in a kind's table; the nearest wins, with its source |
| `plan_file/rules.rs`, `plan_file/answer.rs`, `cli/task/plan.rs` | each parent outside its limit is named once: `wide` (*7 children under Miniblog: group them*), `single` (*1 child under X: is it a split?*). A draft counts as a child; a dropped task does not. `ok = { wide = "<why>" }` and `ok = { single = "<why>" }` answer it, printed as answered. Never a refusal |
| `tasks/list.rs`, `serve.rs`, `shared/tasks.ts`, the tree's and the List's rows | a parent outside its limit: a dim count after its name, its tooltip *7 children: the limit is 2–5*. The core says it |
| `plan_file.rs`, `task.rs` | `children` read on a `[[task]]` and in `task.toml` |
| `storage/02` §2, `agents/02` §4 | the examples, if one shows `children`; in the same commit |

Tests: the top of `--big` is `wide`, with the mark; *update every user of the field* (`kind = "list"`) is not, by the kind's
`children = "any"`; a parent with one child is `single`; `ok = { wide = "…" }` is printed as answered; `children = { max = 9 }` on
a task wins over the settings; an idea counts and a dropped task does not; `edit` prints no notice.

Commits: `tasks FR7: what it owes (line breaks; notices from plan only; an agent writes any document)` · `tasks FR8: the child
limit`.

### M1, written out

`main` is merged into `tasks-plan`, once, before FR9. One merge commit, then a `docs:` commit with *M1, as built* under this
section.

A trial merge (`git merge-tree HEAD main` at `6bebc17f`) meets nine conflicts: `crates/vnoc/src/protocol.rs`, `search.rs`,
`userdata/mod.rs`; `extension/package.json`, `shared/package.json`, `webview/package.json`; `webview/src/tour/text.ts`,
`text.test.ts`, `stage/Rich.tsx`. Each is resolved **toward both**: `main`'s features whole (HTML documents on nodes, their viewer
`webview/src/docs/HtmlDoc.tsx`, `vnoc doc read` of an HTML page), and tasks as FR8 left them (FR7's line breaks in a document:
`Rich`'s `breaks`). A version is `main`'s. Nothing of either side is rewritten beyond what the conflict needs.

Proof: every suite of both sides passes once on the merge: `cargo test -p vnoc` (lib and the integration tests that need no debug
driver), clippy, the unit tests of `shared/`, `webview/`, `extension/`, `tsc`, `pnpm build`, and the window suites of tasks
(`VNOC_SUITE=tasks`) and of HTML documents (`html.test.ts`'s suite). A node's HTML document opens as on `main`; the TASKS screens
are as after FR8.

Commit: `Merge branch 'main' into tasks-plan` (git's own message, with a body that lists each conflict and how it was resolved).

### FR9, written out

Its rows of [`01-order.md`](01-order.md) §6 are decided ([`../model/07`](../model/07-plans-and-tasks.md) §4.4: an `.html` document is
for people). Two commits, each green, then a `docs:` commit with *FR9, as built* under this section. **The user looks by hand
after it.**

**Commit 1, owed by FR8** ([`01-order.md`](01-order.md) §6, FR9's first two rows): a `children` line's missing side falls back on
the next line's; anything under the minimum is `single`, with its count.

**Commit 2, HTML documents for people:**

| Where | What changes |
|---|---|
| `tasks/docs.rs`, `tasks/store.rs` | any `.html` file in a task's folder is a document, with no line, as a `.md` is; a `[[doc]]` `file` or `path` ending in `.html` too; in a plan file, a `[[task.doc]]` with `name = "<x>.html"` and `text` |
| `tasks/told.rs`, `tasks/brief.rs`, `sections.rs` | a page is **named, never printed**: *`likes-flow.html` · a page for people: open it on screen*, with its source; it is not counted in the 40 lines. `always` reaches below as any document's |
| `serve.rs`, `shared/tasks.ts`, the panel's Documents | a page is a row with **Open** (and ✎: its source in the text editor). The core says which documents are pages |
| `extension/src/surfaces.ts` (and what opens a node's HTML document), `webview/src/docs/HtmlDoc.tsx` | **Open** shows the page in an editor tab of its own (*likes-flow.html · Add likes*), in `main`'s viewer as it is: `<iframe sandbox="allow-scripts">`, with its theme. Nothing of the viewer is changed beyond what a second caller needs |
| `vnoc task show --docs` | a page is named, with the line above; its text is not printed |
| the fixture, `tools/tasks-try` | *Add likes* has `likes-flow.html`: a small page with a script (a button that draws the like's path), for the tests and the user's look |
| `storage/02` §2, `agents/02` §4 | the examples, if one shows a document's file; in the same commit |

Tests: `likes-flow.html` on *Add likes* is in the panel's Documents with Open; Open shows it in a tab and its script runs; the
brief of a leaf under it does not name it (it is not `always`); marked `always`, the brief names it with its source and prints
none of it; a `[[task.doc]]` page in a plan file is written; an agent's `edit --doc page.html` is written; the 40 lines do not
count it.

Commits: `tasks FR8: what it owes (a missing side falls back; under the minimum is single)` · `tasks FR9: HTML documents for people`.

### DOC1, written out: the documents viewer

From the user's look at FR9. Its rows of [`01-order.md`](01-order.md) §6 are decided. Two commits, each green, then a `docs:`
commit with *DOC1, as built* under this section.

**Commit 1, the order** (core and CLI):

| Where | What changes |
|---|---|
| `tasks/docs.rs`, `tasks/told.rs` | a task's own documents have an order: the order of its `[[doc]]` lines; a file with no line comes after them, pages first, then by name. The panel and `show --docs` list them in it, numbered; those from above after, each with its source |
| `tasks/edit.rs`, `cli/args.rs` | `edit <id> --doc <name> --at <n>`: `1` is first, the others move down; a file with no line gets one. An agent may use it |
| `serve.rs`, `sections.rs`, `shared/tasks.ts` | the panel's documents in that order, each with what the screen needs to act (own or from above, page or not, `always`); a `move` of a document is the core's `--at` |

**Commit 2, the viewer** (the screens):

| Where | What changes |
|---|---|
| the panel (`Documents.tsx`, `BriefTab.tsx`) | DOCUMENTS is one viewer: a dropdown of the documents (own ones with a drag handle; from above, with their source, not draggable), the chosen one's actions (**Always** on/off, **✎**, **⤢**: a page in its tab, Markdown in an editor; **🗑**, asking first; from above: *Go to <task>*), and the chosen one shown: a page live in `main`'s sandboxed viewer, Markdown with its line breaks, a link with its why and Open. The first is chosen when the panel opens. The viewer's height is at most the panel's visible height (from the Brief and Log tabs to the bottom of the panel), and it scrolls inside; scrolling outside it moves the panel on to the next sections |
| `TasksPage.tsx` (the panel beside the views) | its left edge drags to resize; the width is remembered per window; a minimum, and a maximum that leaves the List its 12 characters |
| the Overview's Documents box (`overview.rs` and its view) | a `path` ending in `.html` opens as a page |
| `model/00` §2, `model/05` (`single`) | already brought in line by the planner |

Tests: `--at 1` on `spec.md` makes it first in `show --docs` and in the panel; a drag sends the same; an agent's `--at` is
written; with no order, a page is first; Always off and on, and 🗑, from the panel; a document from above has no handle and no 🗑;
a 200-line document does not push TOUCHES below the panel's height, and scrolls inside; the page previews and its button works;
⤢ opens its tab; the panel, widened, keeps its width after the page is reloaded; the List keeps 12 characters at the panel's
widest.

Commits: `tasks DOC1: the order of a task's documents` · `tasks DOC1: the documents viewer; the panel resizes`.

### TF1, written out: one focus for the tree and the page

From the user's look at DOC1. Its row of [`01-order.md`](01-order.md) §6 is decided. Two commits, each green, then a `docs:`
commit with *TF1, as built* under this section.

**Commit 1, what DOC1 left untried:** `pnpm build` in `webview/` and `extension/`, then the window suites `VNOC_SUITE=tasks` and
the html suite, with DOC1's new tests (the viewer in `tasksedit`, the width in `taskspage`); what they find is fixed here.
`shots-fr9.mjs` follows the viewer's selectors. The untracked `webview/src/taskspage/TasksPage.tsx.bak` is DOC1's own leftover:
removed if it is.

**Commit 2, one focus:**

| Where | What changes |
|---|---|
| `tasks/serve.rs` (`tree`), `shared/tasks.ts` | the tree's rows for a focus: the focus's children as the top level, each with what is under it, and the path (the crumbs) with each step's id and title. The tabs (All · On node · Your turn) are computed inside the focus |
| the window's state (`extension/src`), `shared/messages.ts` | one focus per window, held where the page's focus is held now; the tree and the page both read it and both set it; it is kept across a reload, as the panel's width |
| `webview/src/sidebar/tasks/*` | a focus bar above the tree when there is a focus, drawn as the Structure tree's (`FocusBar.tsx`: `⌖`, the crumbs, `←` one level up, `✕` clear), each step of the crumbs a link; `⌖` and `Enter` on a parent focus; `⊞` and a double-click open the page |
| `webview/src/taskspage/*` | the page's focus is the window's: set by its path and `⌖` as today, read from the window when the tree sets it |
| [`../screens/02`](../screens/02-the-screens-plan.md) §5 | the line *the outline itself stays whole* is brought in line by the planner |

Tests: `⌖` on *Add likes* in the tree shows *Store likes* and *Show them* at the top, with the crumbs *Miniblog › Add likes*; `←`
goes to the top; `✕` clears; the page, open, follows; `⌖` on the page moves the tree; *Your turn* focused on *Add likes* lists
only what waits under it; the focus is there after a reload; `⊞` opens the page on the focus.

Commits: `tasks DOC1: its window suites, run` (if anything needs fixing; else none, and the report says so) · `tasks TF1: one
focus for the tree and the page`.

### LOOK1, written out: two notes of the user's look after TF1

Its rows of [`01-order.md`](01-order.md) §6 are decided. Three commits, each green, then a `docs:` commit with *LOOK1, as built*
under this section.

**Commit 1, a leaf's touches as WRITE and READS** (the panel):

| Where | What changes |
|---|---|
| `tasks/sections.rs`, `serve.rs`, `shared/tasks.ts` | a leaf's panel has its write apart from its reads: the write with its role as a word (*creates*, *changes*, *adds to*, *removes*), its node, its place, and the line about a file that does not exist yet; each read with its why, its place, and, when another task makes the node, *planned 1.1.2 · waits for it*. A parent keeps its rolled-up line (*creates 4 · reads 5*) |
| the panel (`Touches.tsx`, `BriefTab.tsx`) | two blocks, **WRITE** and **READS**, as the brief has (WRITE and CONTEXT); a leaf with no write (a draft, a `no-code` task) has no WRITE block |

**Commit 2, planned nodes off by default, and a switch that shows its state:**

| Where | What changes |
|---|---|
| `extension/src/extension.ts`, `tasks.ts` | **Show Planned Nodes** is **off** until it is switched on; kept per workspace as today |
| the Structure panel's title bar, the canvas's top bar (`webview/src/sidebar/*`, `webview/src/canvas/top-bar/*`), `extension/package.json` | a button in each that switches it and shows its state: pressed or not, with a check or a filled icon when on, and a tooltip that says which (*Planned nodes: shown* / *hidden*). The palette's and the `⋯` menu's item keep their check (`toggled`). The two buttons and the menu are one setting |
| the panel, *Tasks on This Node* | while it is off, a task's touch on a ghost says *planned: not shown (Show Planned Nodes is off)*, with the switch; selecting a task still lights the code nodes it touches |
| [`../screens/02`](../screens/02-the-screens-plan.md) §7 | *on by default* is brought in line by the planner |

**Commit 3, one selection:** whatever selects a task (a ghost clicked on the canvas or in the Structure tree, a row of the page,
*Tasks on This Node*, a link in a brief or the panel) selects it in the TASKS tree too: its parents unfolded, the row selected and
scrolled into view. The selection is the window's, as the focus is (TF1). A task outside the tree's focus clears the focus to the
top; inside it, the focus stays. `webview/src/sidebar/tasks/*`, `extension/src` (where the selection is held), `shared/messages.ts`.

Tests: a leaf's panel has WRITE with one node and READS with its reads, each with its why and its wait; a draft has no WRITE; a new
workspace shows no ghost and no *+N planned* in the Structure tree or on the canvas; the button turns them on and shows it, and the
menu's item has its check; after a reload the state is kept; with it off, a task's ghost touch says *not shown*.

Tests of commit 3: a ghost of *count_likes* clicked on the canvas selects *1.1.3 count_likes* in the TASKS tree, *Add likes* and *Store likes* unfolded, the row in view; the same from a row of the page; focused on *Follow users*, the click clears the focus; focused on *Add likes*, it stays.

Commits: `tasks LOOK1: a leaf's touches as write and reads` · `tasks LOOK1: planned nodes off by default; a switch that shows it` ·
`tasks LOOK1: one selection, shown in the tree`.

After LOOK1: **TK7**, as §5 has it.

### LOOK1, as built

What the rows above leave open or had wrong, settled while LOOK1 was built. Three commits: `tasks LOOK1: a leaf's touches as write and reads` · `tasks LOOK1: planned nodes off by default; a switch that shows it` · `tasks LOOK1: one selection, shown in the tree`. The four rows marked **(the user)** were asked before the first commit.

| What | As built |
|---|---|
| **the panel's wire** | `sections.touches` is now three lists, `write`, `reads` and `about`, and `counts` has the same three. Each row has `word`, the role as the core says it (*creates*, *changes*, *adds to*, *removes*). Each block has its count |
| **a draft's `about` nodes** | the row *a leaf's panel has its write apart from its reads* names neither them nor where they go: they are neither written nor read (the brief's CONTEXT has reads only, `told.rs`), so they are a third block, **ABOUT** |
| **what is in WRITE** | every touch with a write's role, a `found` one too (the brief leaves those out; nothing writes one today), so no row is lost |
| ***waits for it*** | only on a read whose node another task makes while this one still waits for it (an unmet need on that node). With its maker done it says *planned 1.1.1*. A write's place is unchanged |
| **a parent's rolled-up line** | nothing changed: it is the proposed plan's line in the panel's head; an approved parent has none, as before |
| **the check of the `⋯` item** (the user) | the row says the palette's and the menu's item *keep their check (`toggled`)*. **They never had one**: VS Code (1.151.1, `menusExtensionPoint`) reads `icon`, `enablement`, `category`, `title`, `shortTitle` and `command` of an extension's command, and `toggled` is none of them; `menus.test.ts` only asserted the field. Now two commands with `when` clauses, *Show Planned Nodes* while off and *✓ Show Planned Nodes* while on |
| **the two buttons** | the Structure view's title (two more commands, for their words): `circle-large-outline` off, `pass-filled` on, tooltips *Planned nodes: hidden* and *shown*; VS Code redraws it a moment after (73 ms measured). The canvas's bar: the same icons, pressed, the same words; a tour's bar has none |
| **the one setting** | `plannedNodes { set? }` for the webviews; kept under the key it had, so a workspace that had switched it keeps what was chosen |
| **where *not shown* is said** (the user) | the task panel only, under each planned row of WRITE, READS and ABOUT, with **Show**. The tree's *On the selected node* says nothing of it |
| **the page's *Your turn* and the focus** (the user) | [`../screens/02`](../screens/02-the-screens-plan.md) line 143 said the view keeps its focus; the row above clears it. **The row above wins**, and line 143 is changed |
| **a filtered tree that does not hold the task** (the user) | the tree goes to **All** |
| **the focused task itself** | it is not outside the focus, and has no row: the focus stays and no row is marked; the focus bar names it |
| **a dropped task** | it has no row, so nothing unfolds; outside the focus it still clears it (the path is the core's) |
| **a folded TASKS section** | stays folded, and shows the row when it is opened: nothing opens by itself |
| **the same task again** | a click that selects it again shows its row again (`taskRevealed`), so a row folded away since comes back |
| **its path** | `vnoc/taskNodes` answers `path`, the ids above the task from the top; the host asks it only with a focus set. The tree unfolds by its rows' `parent` |
| **what a reload keeps** | planned nodes and the focus. **The selected task and the tree's folds are not kept across a reload of the window**, as before: *the selection is the window's, as the focus is* could ask for it: left to the user |
| **the suites** | only `taskscode` assumed planned nodes on: its first test is the new workspace, and switches them on by the canvas's button. New hooks: `plannedSwitch`, `plannedClick`, `clickCard`, `taskDrawn.notShown`, `tasksDrawn.inView` |
| **tests** | `serve.rs` (write and reads with the wait, a met one, a draft's ABOUT); `lifecycle.rs` (the two lists, `path`; six goldens, read: five panels and `task-nodes.json`); `shared`; webview `drawn.test.ts`, `rows.test.ts` (the parents, what the tree does); extension `tasks.test.ts` (the focus rule), `menus.test.ts` (the buttons, the ✓); the window suite `taskscode` (the new workspace, the panel's words, the switch kept across a reload of the webviews, the ghost clicked, a row of the page, the two focuses, *Your turn*) |
| **two window tests, mended after** | the run after the last commit failed two. `taskspage` still expected *Touches 2* (commit 1's miss: that commit alone does not pass it). In `tasks`, *a click on its source selects that task* is the failure TF1 recorded as *cause not known*, and here it failed in 2 of 2 runs. **The cause, from the host's log:** the test clicked the row of the leaf already selected and at once the source; the side bar and the canvas answered in the other order, and the row's answer took the selection back. It now clicks the row only when the leaf is not selected. Why it now lost every time was not measured |
| **not changed, and stale** | [`../screens/02`](../screens/02-the-screens-plan.md) §6's picture and row still say TOUCHES; `tools/tasks-try/shots-blocks.mjs` and `shots-doc1.mjs` wait for that block, and `shots-code.mjs`, `shots-node.mjs` and `shots-structure.mjs` for ghosts with the switch untouched (their pictures were their own steps'). A ghost file's name is squeezed to nothing beside *created by the first of …* in a narrow side bar (seen in the pictures; the row was not touched) |
| **the disk** | 2.0 GB free at the first start: stopped. The user had the debug builds cleared (`target/debug` of this worktree and of the three `language_driver_rs` crates): 20 GB, and nothing was deleted after |
| **pictures** | `../vnoc-tasks-try/shots/look1-1-new-workspace-nothing-planned.png`, `-1b-the-menu-while-off`, `-2-planned-shown-after-the-button`, `-2b-the-menu-while-on`, `-3-panel-of-like_post`, `-4-panel-of-a-draft`, `-5-panel-not-shown`, `-6-ghost-clicked-selected-in-the-tree`, `-7-focused-on-follow-users`, `-7b-the-focus-cleared`, `-8-after-a-reload`; taken by `tools/tasks-try/shots-look1.mjs` on a copy of `--big`'s Miniblog with one draft added |

### TF1, as built

What the rows above leave open, settled while TF1 was built. Two commits: `tasks DOC1: its window suites, run` · `tasks TF1: one focus for the tree and the page`. Where two documents differ, each row says which line it reads.

| What | As built |
|---|---|
| **commit 1: what DOC1's suites found** | the suite's note of the panel was not posted again when another document was picked (`docChosen`); the page's note is posted again when the panel's box changes size (under reduced motion every property has a 0.01 ms transition, `style.css`, so a new width is laid out a frame after it is set; the panel itself was right). Three faults of the tests: `--as` passed to `task show`; the `plan.md` test reading the log before the save was drawn; `shots-fr9.mjs` on the old selectors. `TasksPage.tsx.bak` was the file as it was before `410df579`, byte for byte: deleted. *a document marked always … a click on its source selects that task* failed once (the host kept the leaf selected) and passed on every later run: **a cause is not known** |
| **where the focus is held** | the `focus` of the page's kept state (`TasksPageState`, the workspace's own), as the row says. The host owns it: `taskFocus { set? }` moves or gives it, `taskFocused` tells every webview, and `tasksPageState` never writes it (a page's save a moment later cannot move it back). The page's `data-focus` attribute and the `focus` of `tasksPageOpen` are gone; `vnoc.openTasks` given a task moves the window's focus and opens |
| **the core** | `vnoc/tasks` and `vnoc/tasksTurn` take `focus`; the tree answers `focus`, `focus_gone`, `project`, `crumbs` (the page's `Crumb`), `dropped` (of the focus's children) and, with nothing under the focus, *nothing under this task*. A focus that is gone or dropped gives the whole tree, and whoever hears it (tree or page) clears the window's focus |
| **Your turn under a focus** | what waits **at or under** it, as the Overview's *Your turn* reads *under* (`overview.rs`); the row above says *under it*. So a focus on a proposed plan lists the plan itself |
| **the count of Your turn** | **everything that waits**, under a focus too: it is the number on the TASKS title and in the status bar. With rows elsewhere and none here the list says *nothing under Add likes waits for you*. The documents are silent |
| **the page's head, *Your turn N*** | the whole project, as before: [`../screens/02`](../screens/02-the-screens-plan.md) §5's line 143 says *everything that waits for a person*, its line 138 *every view shows only what is under the focus*. It is a list over the view, not a view |
| **On node under a focus** | the touching tasks under the focus, and their count; the focus itself is no row |
| **`Enter`** | on the **selected** parent it focuses, on an unselected one it selects, as on the page and [`../screens/02`](../screens/02-the-screens-plan.md) lines 91 and 444 (*selects, then focuses*); the row above says *`Enter` on a parent*. `Space` only selects |
| **double-click** | on a row of the tree it opens the page (the row above, [`01-order.md`](01-order.md) §6). **On the page a double-click still focuses**: [`../screens/02`](../screens/02-the-screens-plan.md) line 91 says so of every surface and was written before this; its line 91 is to be brought in line by the planner |
| **the bar** | above the tabs, under the section's head. The words are the page's crumbs (`Miniblog › 1 Add likes`, with the number; the row above's example has none), the count of a parent outside its limit after its step. Parts reused: `CrumbButton`, `FoldedCrumbs`, `foldCrumbs`, `ChildCount`; `Crumbs` and `BackButton` are tied to the structure's session and were not. Under 520 px the earlier steps fold into `…` |
| **the page's store in the other webviews** | `main.tsx` is one bundle, so `taskspage/store.ts` also started in the canvas, the docs tab and a task's page, each with its own copy of the kept state. It did little before; with `taskFocused` each copy wrote its old state over the page's (found by the window test of the Board: `view: list` kept while the page was on the Board). It now starts only on the Tasks page |
| **tests** | `serve.rs` (the rows under a focus and the path; dropped and nothing under it; a gone focus; *Your turn* at and under; On node under a focus); `lifecycle.rs` (the focused tree's golden `task-tree-focus.json`, the focused *Your turn*, a bad id refused); `task-tree.json` and `task-tree-on-node.json` gained `focus`, `focus_gone`, `project`, `crumbs`; `shared/tasks.test.ts`; webview `rows.test.ts` (`Enter`, the bar's steps); extension `tasks.test.ts`; the window suite `taskspage` (both ways of following, *Your turn*, `Enter`, the crumbs, double-click, and, last, a reload of the webviews) |
| **flakes of `taskspage`** | *a plan of two hundred tasks …* (*waiting for other rows*) is the one M1 recorded; it failed in 2 of 3 runs while the reload stood before it, in 0 of 3 with the reload out, so the reload is now the suite's last test. One run of 7 minutes (load average 6 to 7) failed *the Order at likes* (*timed out waiting for the Order*), and one run failed it reading no arrows: **neither cause is known** |
| **the disk** | 7.0 GB free at the start; `target/debug/incremental` of this worktree (2.3 GB) deleted once, at 2.9 GB |
| **pictures** | `../vnoc-tasks-try/shots/tf1-1-tree-focused-on-likes.png`, `tf1-2-tree-and-page.png`, `tf1-3-your-turn-focused.png`, `tf1-4-after-clear.png`, `tf1-5-after-a-reload.png`, taken by `tools/tasks-try/shots-tf1.mjs` on `--big`'s Miniblog |

### DOC1, as built

What the rows above leave open, settled while DOC1 was built. Two commits: `tasks DOC1: the order of a task's documents` · `tasks DOC1: the documents viewer; the panel resizes`. Where two documents differ, each row says which line it reads.

| What | As built |
|---|---|
| **where `plan.md` stands** | [`01-order.md`](01-order.md) §6 says *pages first, then the rest by name*; FR7 and [`../agents/02`](../agents/02-commands.md) said *`plan.md` first, then by name*. **Read together: the files with no line are the pages, then `plan.md`, then by name** (`docs::sort`, `bare_rank`), so that a task of `.md` files lists as it did. Not read: *plan.md among the rest, by name*, which would have moved `notes.md` before it in every brief |
| **lines first** | the order is *the `[[doc]]` lines as written, then the files with no line* (`docs::arrange`), as the row says, and **a `path` and a `url` are lines**: in the fixture *Add likes* is `rules.md`, the three links, `likes-flow.html`, `plan.md`. So a page is first only where no line is before it (*with no order, a page is first*). The brief prints its own files in that order, so on *Add likes* `rules.md` comes before `plan.md` and the page's line after the links (`task-show-parent.txt`, read); the brief's words and parts are the same. **Looked at by hand this may want another rule** (a page above the links?): left to the user |
| **each task's own order, and the ones from above** | the same `arrange` is used for each task on the way up, so the ones from above are in their task's order, the top first, after the task's own. `docs = [...]` pointers and `always` filter as before |
| **what `--at` counts** | the task's own documents, **paths and urls too** (a line is a place); `1` first. A `path` or `url` with a `name` is placed by that name; one with none cannot be named, and its row has `doc: null`. `--at 0`, a place past the last (*the task has 7 documents of its own*, with `--at 1` to `--at 7`), a document that is not there (*to place*), and `--at` with `--remove` are refused, each naming the command that would work. `--at` goes with `--file` and `--always`. The log says *spec.md is document 1*, and nothing when the place is the one it had |
| **which lines are written** | the lines of the task are made again from the whole order (`docs::lines_for`): **every document up to the last that is not where it would be with no line has a line, and the files after it have none**; a line that says nothing but its file is kept only for that. Two consequences: marking a file `always` writes lines for the files before it, so that **marking does not move it**; and `--always false` on a file whose line is only a place **keeps the line** while a line follows it (it did remove it before; the test says so) |
| **`show --docs`** | numbers only the task's own, `1. spec.md (this task)`; the ones from above have no number and come after; `--json` has `n` (null for those). The brief (`show`, `--prompt`) is unchanged in words |
| **the panel's wire** | `documents.files` and `documents.links` are one list, `docs`, of `DocRow`: `n`, `kind` (file · path · url), `name`, `at`, `doc` (what `edit --doc` is given: the file, or a line's `name` when it is valid; null from above and for a link with no name), `text` (a file of the task's own or `always`, a page's words too; null for what is only named), `lines`, `always`, `why`, `from`, `missing`, `page`. **`head` and *Show all* are gone**: the viewer scrolls a long document. The count of DOCUMENTS is the rows and the unknown pointers. `shared`'s goldens read the new shape (five panel goldens, read) |
| **what the viewer is** | `Documents.tsx`, `viewer.ts` (`chosenOf`, `canDrag`, `dropAt`: pure, with tests). The chosen document is in the panel's store by `from:kind:at` (none: the first; a task that is another: none again). A page is `HtmlDoc` as `main` has it, **in the panel**, with its own key (`…#panel`) so that no note of the host takes it for the tab; its words are the core's when it has them (own, `always`), else the host's (`taskPage`: a page that is a `path`, or a file of a task above that a pointer names). Its height is the panel's visible height (least 160, 360 until it is measured); Markdown is at most that tall and scrolls inside. The visible height is the part of the Brief tab that scrolls (`visibleHeight.ts`: the left column in the dock, the whole tab on the page) |
| **the actions** | on a document of the task's own that has `doc`: **Always** (on and off), **✎** (a file: its source; a `path` page: the file in the editor), **⤢** (a page: its tab; Markdown: the editor), **🗑**. **⤢ and ✎ open the same editor tab for Markdown**: there is no rendered tab to open, and both were asked for. From above: ⤢ for a page, and **Go to <task>**; no handle, no Always, no 🗑. A link has **Open** (a `path`: the editor; a `url`: the browser; a file of a task above: its editor) |
| **🗑 and the host** | the page sends `taskDoc { id, doc, change }` (`always` · `at` · `remove`); the host asks first for a remove, in a message with one button (*Delete spec.md*): dismissed, nothing is sent; then the core's own `edit --doc`, by you, and what came back is said. Which place fits is the core's: a refusal is said as an error |
| **the drag** | a row of the dropdown with a handle (`⠿`) is `draggable`; a drop on another of the task's own sends **the core's `n` of the row it was dropped on** as `at` (the dragged one takes that place). The dropdown stays open after a drop. Done with a real drag in the pictures (the order changed as `--at` would); the suite sends the same by `docmove:<i>:<n>` |
| **the panel's width** | `TasksPageState.panel` (px or null), kept for the window with the rest of the page's state (the workspace's own: *per window*). Default 420, **least 300, most = the page's width − 346** (the List's three columns that stay at their least, 56 + 180 + 104, and the 6 px bar: `panelWidth.ts`, computed from `columns.ts`). The bar (`PanelResize.tsx`) is only drawn while the panel is beside the views, not under them (under 900 px); it drags, and takes the arrows (16 px), Home and End; the width is shown at once while it drags and kept when it lets go. A width kept on a wide screen is held to the most on a narrower one |
| **the notes for the suites** | `taskDrawn.viewer` and `tasksPageDrawn.panelViewer` (`ViewerDrawn`: the document, its place, a frame or not, the body's height against the most, whether it scrolls, the dropdown's rows), `tasksPageDrawn.panelWidth`; the keys `docpick:<i>`, `docalways`, `docdelete`, `docmove:<i>:<n>`, `docexpand`, and on the page `panelwidth:<px>` |
| **the Overview** | its Documents box opens a `path` that ends in `.html` as a page (`taskOpenPage`), the core saying which (`html`, now `docs::is_page`: **`.htm` is not one** and a `url` never is: FR9 as built). Its `at` is still the `path` as the line has it, **without the task's `home`**, as before: for a task with a `home` the click opens the wrong file. Not changed |
| **not changed, and stale** | [`../screens/02`](../screens/02-the-screens-plan.md) §6's DOCUMENTS row (*links; one line of what each is*) still describes FR7's block; `tools/tasks-try/shots-fr9.mjs` reads `[data-part="document"]` and `open-page`, which the viewer does not draw (its pictures were FR9's); `shots-doc1.mjs` takes DOC1's |
| **tests** | `docs.rs` (`arrange`, `lines_for`, the default order); `told.rs`, `brief.rs`, `store.rs` (the new order); `plan_file/tests.rs` (`--at`: first, last, a place it has, a named path, the refusals, an agent); `serve.rs` (the numbered list, a page's text, a path with none); `overview.rs` (`.htm` and a url are no page); `tests/task.rs` (`show --docs` numbered, `--at` and the file's lines, the brief in the order, the refusals, an agent); `lifecycle.rs`; five panel goldens and `task-show-parent.txt`, each read; `shared/tasks.test.ts`; webview `viewer.test.ts`, `panelWidth.test.ts`, `page.test.ts` (the kept width), `drawn.test.ts`, `taskPageRef.test.ts`; extension `taskActions.test.ts` (`doc`: marked, placed, the delete asks); the window suites `tasksedit` (*the documents viewer*: five tests) and `taskspage` (the width, kept across a close and an open, and the most) — **written and type-checked, not run** (see the disk) |
| **the checks** | `cargo clippy -p vnoc --all-targets -- -D warnings` clean after one fix (`type_complexity` in a test, mended in commit 1) · `--lib` 1052 (`tasks` 399) · `--test task` 97 · `--test lifecycle` 146 (the release Python driver, as an absolute path) · `shared` 448 · `webview` 1021 · `extension` unit 393 · `tsc` in `webview` and `extension`. **Not run**: the window suites (`VNOC_SUITE=tasks`, `html`) and `pnpm build` after the last change: the disk fell under 3 GB a second time (the rule said stop). Commit 1 was made again with the clippy fix inside it (`git commit-tree`, since `HANDOFF.md` and `README.md` have the other session's edits) |
| **the disk** | 6.6 GB free at the start; `target/debug/incremental` (2.1 GB) deleted once at 2.5 GB, before clippy; 4.0 GB after; 2.4 GB after the full tests: stopped |
| **pictures** | `../vnoc-tasks-try/shots/doc1-1-the-viewer-and-its-dropdown.png`, `doc1-1b-after-the-drop.png` (a drag of the last of its own on the first: `spec.md` first, the others down), `doc1-2-the-page-previewed.png` (its button clicked twice in the panel: *2 of 4 steps drawn*), `doc1-3-two-hundred-lines-scrolling-inside.png` and `doc1-3b-touches-in-reach.png` (the body 503 px of the 503 visible, 7044 px of words scrolling inside; TOUCHES at 648 px, reached by scrolling outside), `doc1-4-a-document-from-above.png` (no handle, no Always, no 🗑, *Go to Miniblog*), `doc1-5-the-panel-widened.png` (420 → 1056 px, the List beside it with Add likes, Store likes, save_like), `doc1-6-the-page-expanded-in-its-tab.png`; taken by `tools/tasks-try/shots-doc1.mjs` on a copy of `--big`'s Miniblog, before the clippy fix |

### FR9, as built

What the rows above leave open, settled while FR9 was built. Where two documents differ, the one that is the model wins; each row says which line it reads. Two commits: `tasks FR8: what it owes (a missing side falls back; under the minimum is single)` · `tasks FR9: HTML documents for people`.

| What | As built |
|---|---|
| **commit 1: each side falls back** | `told::children` collects every `children` line on the way up (a task's own, its kind's, each task above's, this clone's settings, the project's, built in) and takes, for `min` and for `max` on their own, the nearest line that says it. **`"any"` is a line that says both sides as none**, so it stops the fallback for both: [`../model/00`](../model/00-one-rule.md) §2 says *either alone* and §7 *the nearest wins*, and neither says what `"any"` does to a side; this is the literal reading. A limit that comes from two lines names both, each with its side: `(at most: this task · at least: built in)` (`brief::limit_because`, on `show`'s `children` line and on `plan`'s answer). One line gives one source, as before. `Limit.besides` has the other side's source. `FR8, as built`'s row *`children` is one line, and the nearest wins whole* is superseded |
| **commit 1: under the minimum** | `single` is any count from one up that is under `min`; **a parent with every child dropped (count 0) is named by neither**: [`01-order.md`](01-order.md) §6 says *anything under the minimum*, and a parent with no child has no split to question. With one child the sentence is as before (*is it a split?*); with more, *2 children under X: the limit is 3–5*. `plan`'s line does not give the limit twice: `SINGLE: 2 children under X: the limit is 3–5 (at least: this task · at most: built in)`. [`../model/00`](../model/00-one-rule.md) §2 and [`../model/05`](../model/05-situations-and-settings.md) lines 98-99 still say *one child*: not changed |
| **commit 1: clippy** | the first version of `children()` had a type clippy refuses (`type_complexity`); it was found by the last run and mended in commit 1 itself |
| **what is a page** | [`docs::is_page`](../../crates/vnoc/src/tasks/docs.rs): a name that ends in `.html`, in any case. **`.htm` is not one**: [`../model/07`](../model/07-plans-and-tasks.md) §4.4 says `.html`, and the Overview's old `html` flag also takes `.htm` (it is only read by the core's own tests). A `file` or a `path` can be a page; **a `url` never is** (nothing is fetched). `docs::is_document` (`.md` or `.html`) replaced `is_markdown` at the four places that decide *a document with no line*: the store's listing, the walk, `edit --doc`, a plan file's `[[task.doc]]`. `is_markdown` and `is_page` compare bytes: the old one cut a name in the middle of a letter of another script and would have panicked on `a€b` |
| **a pointer** | `docs = ["likes-flow"]` names `likes-flow.html`, as it names `storage.md` by `storage` |
| **where a page's text is** | `DocRef.text` is **none for a page**, wherever it is from, so nothing that prints a document can print one by mistake (`brief`, `prompt`, `show --docs`, the answer's *what each leaf is told*). The words are in `DocRef.page_text`, read by the panel only, for the tab that opens it. A `path` page has none: the core never reads the repository |
| **the brief** | a page is a link, not a file: `LinkLine { kind: file or path, page: true }`, named as `likes-flow.html   a page for people: open it on screen · <why>   ← <source>` (`brief::PAGE_WORDS`). It is not one of the 40 lines and does not make `cut`. **`always` is said for a file but not for a link, and is not said for a page**: a page marked `always` reaches the leaf below with `← from 1 Add likes` and no *· always*; `show --docs` says it. `show <id> --prompt` names it too. `plan`'s *what each leaf is told* lists no page (it lists what is told in full) |
| **the wire** | `page: bool` on a panel's `DocFile` and `DocLink`, on a brief's `LinkLine` and on `show --docs`' `DocOut` (`text` is null for a page there), always written. A page that is the task's own or marked `always` is a **file** of the panel's Documents, with its text, `head: null`; a page that is a path, or a file of a task above that a pointer names, is a **link** with `page: true`. Seven panel goldens and two `show` goldens gained `page: false`, one row for `likes-flow.html`, and the count 6 → 7; each was read |
| **the panel** | a page is a row with its name, the *always* badge, its why, **Open**, the source's ✎ (only when it is the task's own, as for any file) and *from …*; no words (`A page for people: it opens on screen.`). A page that is a `path` has ✎ too: it opens that file as text in the editor (`openAt`). **Open** on a file asks for `{ id of the task it is from, file }`, on a `path` for `{ id, path }` (`task/panel/pages.ts`). The suite's key is `openpage:<file or path>` |
| **the tab** | a fourth mode of the one bundle, `data-mode="page"`, with `data-page-id` and `data-page-file` or `data-page-path` on the root, one tab for each page (`Surfaces.showTaskPage`, view type `vnoc.taskPage`; opened again, the same tab is shown). Its title is *likes-flow.html · Add likes*: the file's name and the task's line from the core's panel. It asks the host for its page (`taskPage`) and again on each `tasksChanged`, so a save in the ✎ tab loads the page again; **a page that is a file of the repository is read as the editor has it and is not live while it is typed in: it is read when the tab opens and when the tasks change**. It is `HtmlDoc` as `main` has it, **not changed**: `<iframe sandbox="allow-scripts">` and its theme; the second caller is `docs/TaskPage.tsx`, which only says which page and where its words come from. Nothing is restored after a restart (no serializer) |
| **what the viewer cannot do for a task's page** | a relative link in the page opens nothing (`openLink` resolves it against a doc of a node, and a task's page has no folder); an `http(s)` link opens in the browser as in a node's doc. *Open in Editor* of the viewer's own notice (the page navigated away) does nothing, for the same reason. The warnings `doc new` and `check` give for a page (`page_warnings`: an inline handler, `eval`, a `src`) are not said for a task's page: **an agent that writes `onclick=` into a task's page is not told, and the page does not run it**. Not done here |
| **a path out of the repository** | the host reads a `path` page only inside the repository's root (`insideRepo`); `../x.html` and an absolute path have no text and the tab says *This page is not there any more.* |
| **the Overview** | not changed: its Documents box still opens a `path` that ends in `.html` as text (`openAt`), and its *?* card still says *an .html opens as a page*, which is not true there. A click on it could use `taskOpenPage`: left, for the user to say |
| **the fixture** | `likes.toml`: *Add likes* has `likes-flow.html` (a `[[task.doc]]` with a `text`, 44 lines: four steps and a button that lights the next with `addEventListener`; no inline handler, which the box does not run). It is a file of the folder with no line. `tools/tasks-try` reads the same file, so every `tasks:try` has the page; `tools/tasks-try/shots-fr9.mjs` takes the pictures |
| **the examples** | [`../storage/02`](../storage/02-the-files.md) §2: `design.html` with a `why` (*a file that is not `.md` has a line*) is `likes-flow.html` with a `why` (a page, named never printed) and `scratch.txt` (a file that is neither); the five examples are still five, and the test of the documents reads six lines. §2's and §3's sentences say pages. [`../agents/02`](../agents/02-commands.md) §4's example has a `[[task.doc]]` page (the 10 tasks are still 10), and its rows for `show`, DOCUMENTS and the plan file say pages. `children`'s sentence in both says each side |
| **tests** | `docs.rs` (page and document names, a pointer, a name of another script); `told.rs` (a page of the task's own, one `always` above, a path and a url, a pointer without the ending, `children` per side: `{ max = 9 }`, `{ min = 3 }`, `"any"`, the layers, a part under a top); `brief.rs` (named never printed, not in the 40 lines, `always` below, a path page); `serve.rs` (the panel's file and link, the brief's words); `plan_file/tests.rs` (`[[task.doc]]` pages and a path; `edit --doc` of a page has no line, `--always` has one; `SINGLE` with a count); `tests/task.rs` (the fixture's page named by `show`, `show --docs`, `--json`, `--prompt`, and by a leaf only when `always`; an agent's `edit --doc page.html`; a plan file's page and path page; the layers of `children` on the command line); `lifecycle.rs` (the panel of a page written by `edit`); `shared`'s goldens; the webview's `taskPageRef.test.ts` and `drawn.test.ts`; the extension's `taskActions.test.ts` (Open, the tab's title and text, `insideRepo`); the window suite `tasksedit` (*a page for people*: the row, the tab, one tab for each page, the frame loaded, ✎, a save loads it again) |
| **the checks** | `cargo test -p vnoc --lib tasks` 396 · `--lib` 1049 · `--test task` 96 · `--test lifecycle` 146 (the release Python driver, as an absolute path) · `cargo clippy -p vnoc --all-targets -- -D warnings` clean after the fix of commit 1 · `shared` 448 · `webview` 1014 · `extension` unit 392 · `tsc` and `pnpm build` in `webview` and `extension` · the window suites with the release drivers, run after the amend of commit 1: `html` 4, `tasks` 21, `turn` 14, `tasksedit` 16, `taskspage` 30, `taskscode` 13, all passed. `tasksedit` failed once, before that amend, in *the plan.md of likes edited in its editor tab* (the log's last entry was *made plan* where *edited plan.md* was expected, with no change of code between) and passed whole, 16 of 16, the next time: its `until` is already true when the fixture's own `plan.md` is listed, before the save is drawn, so it can read the panel too early; **not proven**. The disk: 5.8 GB free at the start; `target/debug/incremental` of this worktree (5.6 GB, a cache) was deleted once at 3.7 GB free, before clippy; 6.3 GB at the end. Pictures: `../vnoc-tasks-try/shots/fr9-1-documents-of-add-likes.png`, `fr9-2-the-page-open-after-its-button.png` (after two clicks the page said *2 of 4 steps drawn*: only its own script writes it) and `fr9-3-its-source.png`, taken by `tools/tasks-try/shots-fr9.mjs` on a copy of `--big`'s Miniblog (`VNOC_TRY_COPY`), so that `../vnoc-tasks-try/miniblog` is as `tasks:try --big` made it. That script's `VNOC_TRY_COPY` is in the `docs:` commit: it changes no file a test reads |

### M1, as built

One merge commit, `f72ccf63` (`Merge branch 'main' into tasks-plan`; `main` was `64b7ba1b`, 49 commits ahead; a version is `main`'s: 0.5.2). **No commit after it**: nothing the merge caused needed a fix. Nine conflicts, as the trial merge said, and no other.

| What | As built |
|---|---|
| **`crates/vnoc/src/protocol.rs`** | both sides appended at the end of the file: kept the tasks requests, `TasksChanged` and its `impl`, then `main`'s `mod tests` (the `DocFormat` round trips of `AttachParams`, `DocInfo`, `SearchDoc`) after it |
| **`crates/vnoc/src/search.rs`** | one `use` each: the tasks imports (`PlannedKind`, `split_name`, `GhostEntry`) and `main`'s `{DocFormat, DocTexts}` |
| **`crates/vnoc/src/userdata/mod.rs`** | one `pub use` block each: the union: `MAX_DOC_BYTES`, `html_text` (`page_title`, `page_warnings`, `starter_page`) and `page_markdown` from `main`, `TasksLock` and `TasksLockError` from tasks, beside the tours' locks |
| **the three `package.json`** | only the lists of tests: each side's tests kept (`main`'s `html.test.ts` in `extension`'s `test`, `docFormat.test.ts` and `addDocBox.test.ts` in its `unit`; `docFormat.test.ts` in `shared`; `pageForFrame`, `frameRules` and `textLarge` in `webview`), in the place `main` had them. The version is `main`'s, which git took without a conflict |
| **`webview/src/tour/text.ts`** | tasks' `renderer(breaks)` (two instances, `md` and `mdBreaks`) with `main`'s `link_open` (a link to a doc says *Open the doc*), written with the renderer's `m` |
| **`webview/src/tour/text.test.ts`** | both sides added a test at the same place: all kept (tasks' line breaks; `main`'s doc link, link action, large text) |
| **`webview/src/tour/stage/Rich.tsx`** | tasks' `breaks` and `main`'s `diagrams` (`"pane"` · `"fit"`) in one signature and one comment. `Documents.tsx` still asks `Rich breaks`; the HTML viewer FR9 reuses is `main`'s `webview/src/docs/HtmlDoc.tsx`, which the merge brought untouched |
| **fixes after the merge** | none |
| **the checks** | `cargo build -p vnoc` · `cargo clippy -p vnoc --all-targets -- -D warnings` clean · `--lib` 1044 (996 + 48 of `main`) · `--test task` 94 · `--test lifecycle` 146 · `agent` 33 · `guide` 14 · `write` 8 · `release_version` 2 (the release Python driver, as an absolute path) · `shared` 448 · `webview` 1011 · `extension` unit 389 · `tsc` in `webview` and `extension` · `pnpm build` in both · the window suites with the three release drivers: tasks 21 + 14 + 15 + 30 + 13 and `html` 4, all passed |
| **failures that are not the merge's** | `--test cli`: 293 passed and **10 failed**, the same ten on `6bebc17f` (276 passed + the same 10): `a_def_in_each_language_is_shown_and_its_code_printed`, `a_driver_that_cannot_start_among_two_is_a_failed_line_and_the_other_language_works`, `a_folder_with_no_python_files_says_so_on_the_drivers_line`, `a_tour_stop_on_a_typescript_private_name_is_written_and_found_again`, `an_empty_project_names_each_drivers_extensions`, `every_driver_beside_the_binary_is_found_with_no_flag_and_no_environment`, `status_lists_each_driver_when_they_come_from_vnoc_drivers`, `status_lists_each_driver_when_two_are_given_with_the_flag`, `the_calls_of_a_bend_def_are_answered_by_the_bend_driver`, `typescript_names_with_hash_quotes_and_brackets_are_named_by_the_cli_and_found_by_search`. Two causes: *the driver given with --driver does not exist: …/drivers/{bend,typescript}/target/debug/…* (no debug drivers are built) and the prebuilt drivers' `0.4.0` against the workspace's `0.5.x`. `languages` (7 of 7) and `driver_conformance` (1 of 1) fail on both with *the python driver is not built at …/drivers/python/target/debug/…*. None touches a file of the merge |
| **flakes** | in the first whole run of `VNOC_SUITE=tasks`, `taskspage` failed *a plan of two hundred tasks is drawn only for what is on screen* (*timed out waiting for other rows*, after `scroll:2400`; the page took 55 s that time and 25 s after), and the first run of `VNOC_SUITE=html` failed in its `suiteSetup` (`listed.find(…)` of `vnoc/docs` had no page: the index had read one of the two docs yet). **Run again, each passed**: `taskspage` alone 30 of 30, the whole of tasks twice more, `html` alone twice, 4 of 4. A cause is not known: not looked for on `6bebc17f` |
| **pictures** | `../vnoc-tasks-try/shots/m1-1-node-html-document.png` (the page *How the feed is built* on `blog/feed.py::build_feed`, in the docs tab, its button written with `addEventListener`) and `m1-2-list-with-panel.png` (the List at the top, *Search the blog* open: its Documents block, and the count after *Miniblog*), on a copy of `tools/tasks-try --big`'s Miniblog (`doc new … --html --body-file`: the page is in the copy only; `../vnoc-tasks-try/miniblog` is as the tool made it) |
| **the disk** | 8.4 GB free at the start, 5.9 GB at the end; nothing deleted. `target/debug/vnoc` is the merge's build |

### FR8, as built

What the rows above leave open, settled while FR8 was built. Where two documents differ, the one that is the model wins; each row says which line it reads. Two commits: `tasks FR7: what it owes (line breaks; notices from plan only; an agent writes any document)` · `tasks FR8: the child limit`.

| What | As built |
|---|---|
| **commit 1: line breaks** | the panel's documents are drawn by the tours' renderer (`tour/text.ts`, markdown-it) with `breaks: true`: a line break inside a paragraph is a line break. The renderer is two instances, so a tour's step is read as before; only `Documents.tsx` asks for the other (`Rich breaks`). Nothing else on the page draws a document |
| **commit 1: notices** | what `plan` says and a change by hand does not: *nothing here commits*, *nothing is reviewed*, *the project has no kinds*, each word with no table, and (commit 2) `wide` and `single`. **Said by `plan` and `import`** (`check`); **not by `edit`, `move`, `need` (`check_changed`) and not by `add`** (a task made by hand: `check_saying(…, false)`). The row says *`plan` only, never `edit`*; `add` is not `plan`, so it says none: a task added under a wide parent makes it wide and says nothing, and the quiet count shows it |
| **commit 1: an agent writes any document** | the refusal *it is yours* is gone from `edit --doc`, for a document that is `always` before or after the edit and for `--remove` of one. The help of `--always` and the row of `edit` in [`../agents/02`](../agents/02-commands.md) §1 lost *one that is always is yours*. `--due` is still a date that is yours: not touched |
| **`children` is one line, and the nearest wins whole** | a task's `children`, else its kind's, else the one of the nearest task above (each of those: its own, else its kind's), else this clone's settings, the project's, built in. **`children = { max = 9 }` is a limit with no minimum**, and `{ min = 3 }` has no most; a line is never mixed with the one it beats. [`../model/00`](../model/00-one-rule.md) §7 says *the nearest wins* and §2 says *either alone*; neither says whether a side a line leaves out is the next one's. The reading is the literal one, and the one that can say *no minimum*. **To settle if per-side is meant**: `told::children` is the one place |
| **what a line may be** | `"any"` (no limit), or `{ min, max }` with either alone. Refused as the line of a task and as a problem of a stored file (*`children`: …*): any other word (*is not a limit: write `"any"`, or `{ min = 2, max = 5 }`*), `{}` (*a limit says `min`, `max` or both*), a key other than the two, `min` more than `max`, a negative number or a text. In a plan file the same sentence is a refusal with the fix *write `children = "any"` for a plain list, or … `{ min = 2, max = 9 }`*. `export` writes it inline, as it writes `ok` |
| **`wide` and `single`** | a parent with more children than `max` is `wide`; a parent with **exactly one** child, where `min` is more than one, is `single`. [`../model/05`](../model/05-situations-and-settings.md) lines 98-99 name only these two (*a parent with one child*). **With `min = 3` a parent with two children is under its limit and is named by neither**: no third name is made. A parent whose only child is dropped has none; a leaf, a dropped task and a plain list are never outside |
| **what counts** | the tasks under it that are not dropped; a draft counts (an idea, a task with a title and no write). Counted on the plan as it would be: a plan that adds three children to a parent that has four is judged at seven |
| **which parents `plan` names** | the parents the plan touches: each task it makes (or a draft it splits) that has tasks under it, and **the task each of them hangs under**, including one that was there before. So the first plan under a top with one other plan says `SINGLE` of the top, and a plan under a top that already has five says `WIDE` of it. A parent the plan does not touch, wide for years, is not named again. The line is `check`'s and not the store's: **a wide parent that nobody touches is told by its quiet count, not by a command** |
| **the answer** | `answer.outside` (`--json`): `{ id, number, title, situation, count, limit, from, says, answered }`. In the text, after `SCOPE`: `WIDE: 7 children under Fix the feed: group them (the limit is 2–5, built in)` and `SINGLE: 1 child under Tidy the store: is it a split? (the limit is 2–5, built in)`; an answer follows as `; answered: <why>`. The limit's source is *built in* · *.vnoc/vnoc.toml* · *this clone's settings.toml*, or for a line of a task: nothing (its own), *from 1 Add likes*, *kind list*. The sentences are [`§3`](#3-the-steps-in-order)'s, with the limit added |
| **`ok`** | `ok = { wide = "<why>" }` and `ok = { single = "<why>" }`: `OK_NAMES` is `similar · wide · single`, in one table of one key, as `similar`. **It answers the parent it is on, and holds whatever its count becomes**: nothing records the count it was given at, and an `ok` on a parent that is inside its limit says nothing and is kept, never refused. `when::who(Wide / Single)` is `Show` (*model/05* §2: `show` in every preset): said, never asked. `edit` has no flag for it: it is a line of a plan file. `plan --under <draft>` now keeps `children` and `ok` of the draft's own entry (it kept neither) |
| **the settings, and where they are read** | `[tasks] children` of `.vnoc/vnoc.toml`, and **`children` at the top of `<store>/settings.toml`**: [`../model/05`](../model/05-situations-and-settings.md) §3's example for that file has `[when]` where `.vnoc/vnoc.toml` has `[tasks.when]`, so the file's keys have no `[tasks]` above them. The project's file is the one of the opened project's git root, as the kinds are (FR6, as built), **and not the main checkout's, which §3's rule says**: the two documents disagree and the code follows the one that is built. Read when a store is opened (`Store::in_project`, which replaces `with_kinds(Kinds::read(…))` at its six callers) and given to every plan (`Plan.settings`); a line that does not fit is a problem of the store (one line of `list`), and its layer says nothing |
| **the mark** | `RowView.children { count, situation, words }`, absent when the parent is inside its limit: *`7 children: the limit is 2–5`*. A dim count (`text-muted-foreground`, 11 px) **right after the name**, in the tree's rows and the List's Task cell; no colour, no sign. It is not in the right side that a narrow row gives up, and not in `extras` of the List: it shows at any width. **Cards (the Overview, the Board) do not draw it**: the row says *the tree and the List* |
| **the top has no row** | the tree's rows are the top's children and the List's rows the tasks under the top ([`FR5, as built`](#fr5-as-built), *the screens*): **the project's own task has no row to carry a mark**, and [`§3`](#3-the-steps-in-order) says *a row*. The frame says it: `Frame.project_children` after the project's name in the page's head, and `Crumb.children` after the name of the focus and of each task above it. The sidebar's TASKS section has no head that names the project: it has no mark for the top |
| **`show`, and the panel** | the brief's head has a `children` line for a task that has tasks under it, **when a line writes the limit** (its own, its kind's, from a task above, a file of settings) **or the task is outside the built-in one**: *`children 7 children · the limit is at most 9`* with where it is from after it (`(from 1 Add likes)`, `(kind list)`, `(.vnoc/vnoc.toml)`, `(built in)`). A leaf says none (a line above it does not make it one). The panel's `fields.lines` has `children`. The line is data too: `children_limit` (a `Said<String>`) |
| **the notes of the suites** | `tasksDrawn` rows have `children: { count, words } | null`; `tasksPageDrawn` rows too, and `headChildren: { name, count, words }[]` for the names of the head that carry one (`DOM` is not read by the suites: the pictures of the report are) |
| **the fixture, `tools/tasks-try`** | **not changed**: no plan of `miniblog-plan/` has a parent outside its limit (Add likes: two parts; each part: three leaves), and the tests that need one make theirs (`limit_part` in `tests/task.rs` and `lifecycle.rs`, `limit_plan` in `plan_file/tests.rs`), as FR3's test plan is. `--big` has Miniblog with seven children, each unit with six (the folder part and five parts), each of the twenty parts with ten, and the part that makes the folder with one: 22 parents are `wide` and 1 is `single` there. [`§3`](#3-the-steps-in-order) names only the top of `--big` |
| **the golden files** | none renamed or deleted; 8 changed, each read: `task-plan.json`, `task-plan.txt` and `task-plan-similar.txt` (the likes plan is the second child of a top that has one: `SINGLE: 1 child under Miniblog …`, and `outside` in the answer); `task-panel-list.json` (the brief of the list parent has `children 4 children · the limit is any number (kind list)` and the panel's line); `task-order-folded.json`, `task-order-opened.json`, `task-overview-stuck.json`, `task-backlog.json` (a count on a parent of the test project: Miniblog with six children in the order's lane, a part of one leaf in the overview, and the frame's `project_children`) |
| **the examples** | [`../storage/02`](../storage/02-the-files.md) §2: `children = { max = 9 }` in the example of the lines any task may have, and `children` in the sentence before it. [`../agents/02`](../agents/02-commands.md) §4: a row for `children` and the answer's two names, and `ok`'s row says *`similar`, and `wide` and `single` on a parent*; §1's row of `edit` lost *one that is always is yours*. **Left**: [`../model/05`](../model/05-situations-and-settings.md) §2's example sentence (*"9 children under 2: group them"*), which the code does not say: it follows [`§3`](#3-the-steps-in-order) (*7 children under Miniblog: group them*) |
| **tests** | `task.rs` (`Children`: the forms, printing, problems); `when.rs` (the layers: a clone beats the project, a line that does not fit); `told.rs` (two to five, a draft counts, a dropped task does not, the nearest wins whole, a task above, the kind `list`, the layers); `plan_file/tests.rs` (`wide`, `single`, `ok`, `any`, `{ max = 9 }`, every refusal, `add` and `edit` say none; an agent writes any document; the notices are a plan's); `tests/task.rs` (the lines of `plan --dry-run`, `show`'s line, the project's and the clone's file, a bad line, an idea and a dropped task, `edit` and `add` say none); `tests/lifecycle.rs` (the count on a row of the tree and of the List, none on a list parent); the webview's `text.test.ts` (breaks) and `page.test.ts` (the head's marks); the window suite `taskspage` (the count on the List's rows, the tree's and the head's) |
| **the checks** | `cargo test -p vnoc --lib tasks` 391 · `--lib` whole 996 · `--test task` 94 · `--test lifecycle` 146 (the release Python driver, as an absolute path) · `cargo clippy -p vnoc --all-targets -- -D warnings` clean · `shared` 445 · `webview` 991 · `extension` unit 381 · `tsc` in `webview` and `extension` · `pnpm build` in `webview` · the window suites with the release drivers: 21 + 14 + 15 + 30 + 13 passed (the first whole run had one failure in `taskspage`, the new test: it expected seven children under Miniblog where the suite's plan has six, and the page's head had no count because the List and the Overview build their own copy of the frame's fields, which got `project_children` after it; the suite was run again, `taskspage` alone, 30 passed). `--test cli` was not run (the debug drivers are not built here). The pictures: `tools/tasks-try/shots-fr8.mjs`. The disk was 10 GB free at the start and 8.4 GB at the end; nothing was deleted |

### FR7, as built

What the rows above leave open, settled while FR7 was built. Where two documents differ, the one that is the model wins; each row says which line it reads. Two commits: `tasks FR6: what it owes (names keep 12 characters; every line of a kind; edit review and branch)` · `tasks FR7: documents with any names`.

| What | As built |
|---|---|
| **commit 1: the List's names** | the Task column is a container: its bar, its count and its `meets N` chip are drawn from 270 px, and the row's hover (`title`) says them below it; the name has `min-width: 12ch` of its own font, and the cell hides what overflows. Measured on the List with its panel open: the narrowest name (`Like`, `save_like`) is 94 px, which is 12 characters of that font. The other chips (`!`, `?`, `◎`, `↩`) are kept at any width |
| **commit 1: `check`, `commit` and `[when]` of a kind** | `told::check` and `told::commit` read **the task's own line, else its kind's table, and not the one of a task above**: a check runs, and a commit is made, when *this* task closes ([`../model/00`](../model/00-one-rule.md) §4 says it of `commit`; §7 lists neither under the nearest-wins lines). `told::when(plan, task, row)` is the walk of `[when]`, row by row, the nearest winning; **nothing in the product asks it before TK12** (a task's own `[when]` was kept and not read either), so it is built and tested and not wired |
| **commit 1: `edit --review`, `--branch`** | anyone may run them, an agent too (D21: nothing is refused for a line, as for `--assigned`); `Allows` has no key for them (no screen draws a control). A note each (*review was not written, now false*). The words `none` take the line off |
| **commit 1: `nothing here commits`** | said once, when no task of the plan, no kind of one and no task above one has `commit`; **every `edit`'s answer carries it too** (and *nothing is reviewed*, as before), because `edit` goes through the check of a plan |
| **`feature` is reviewed** | its table has `review = true` (`kinds.rs`, `init`, `--defaults`); [`FR6, written out`](#fr6-written-out)'s block of the seven is FR6's and is not rewritten. Every golden of a feature gained its `review` line |
| **a document** | `[[doc]]` has **exactly one of** `file`, `path`, `url` (a problem of the file otherwise); `why` is **optional** for all three ([`../model/07`](../model/07-plans-and-tasks.md) §4.4, line 196, says *may have*; it was required for a `path` and a `url` before). A `file` is a plain name: no `/`, `\`, `:`, `*`, `?`, `"`, `<`, `>`, `|`, no control character, no trailing dot or space, at most 100 bytes, and not `task.toml` or `log.jsonl` (`tasks/docs.rs`; the characters a Windows disk refuses are refused everywhere) |
| **what is a document with no line** | any `.md` file of the folder (case-insensitive). Any other file is one when a `[[doc]] file` names it. A line is written only for what a file needs said: `always`, a `name`, a `why`, or a name that is not `.md`; `--always false` on a `.md` file with nothing else takes the line away. A file a line names and the folder lacks is listed as *not in the task's folder* |
| **the name of a document** | its line's `name`, else its file's name. A pointer (`docs = ["storage"]`) matches the `name`, the file name, or the file name without `.md`; **a file of a task above that a pointer names is named in the brief and never printed** (only its own files and the `always` ones are, as the row says) |
| **the order, and the 40 lines** | **the row of FR7 (own first, then the `always` ones above, the top first) is built, and [`../model/09`](../model/09-context-rules-skills.md) disagrees**: §4 (line 101) says rules add up *the project task's, then each parent's, then its own*, and §6 (line 144) says the work's come *the top task, then each task down to this one, its own last*. With a limit of 40 lines the order decides what is cut: the task's own words are kept and the rules above are named. Not changed in `model/09` |
| | the 40 lines of documents ([`../model/07`](../model/07-plans-and-tasks.md) §4.4, line 199) and the 40 lines of rules ([`../model/09`](../model/09-context-rules-skills.md) §6, line 145: *40 lines of rules in all*) are **two budgets**: the rule notes on the code keep `RULE_LINES`, the documents have `DOCUMENT_LINES`. A file that does not fit whole is named, and so is every file after it; a file of exactly the lines left is printed. The file is named with its length and `vnoc task show <id> --docs` |
| **the brief** | one `DOCUMENTS` part **after SKILLS**, where RULES and DOCS were (not before WRITE, where PLAN was: a brief that carries documents hides the task, [`../model/09`](../model/09-context-rules-skills.md) §6); no PLAN part. Each file: its name, its lines, and `← this task · always · <why>` or `← from 1.2 Store likes · always`; a path, a url and a pointed-at file: the place, the why, the source. The data has `documents: { files, links, unknown, lines, cut }`, and `rules` has `code` only. The head's *under* line still reads the first line of the **top's `plan.md`** (the one file whose name is read) |
| **`show`** | `--plan` is gone (a flag for one file): `--docs` prints every document in full with its source, a path/url/pointer named, and the pointers that name nothing; `--rules` is the rule notes and skills. `show <id> --prompt` has a *Documents* part after *Rules*: its own files and the `always` ones, whole |
| **`edit --doc`** | `--doc <name> [--file <from>] [--always [true\|false]] [--remove]`, `--file -` is standard input. **An empty file is an empty document and is kept** (`--rules-file` with an empty file took the rules away: that is `--remove` now). `--remove` also takes away a `path`/`url` line whose `name` is the one given. `--always` and `--always false` on a file the task has not written are refused (the note names the command that writes and marks it). **An agent may write a document that does not reach everything under the task; one that is `always` (before or after) is yours**, as the rules were. Nothing but the name is checked by the flag: the rest is the core's ([`../agents/02`](../agents/02-commands.md) §1). `edit --body-file` is gone with `--rules-file`; **`add --body-file` stays** (it makes the `plan.md` of the new task: a plan file's `plan` key does the same) |
| **the log** | *edited spec.md* · *removed spec.md* · *spec.md is always: it reaches everything under the task* · *spec.md is no longer always* |
| **plan files** | `[[task.doc]]` has `name` and `text`, or `path`, or `url`, and `always`, `why` (`name` is also the name of a `path`/`url`). Refused: none or two of the three; a `text` with no `name`; a name with a folder in it; an empty `text`; one file written twice (`plan` is `plan.md`); `rules` and `file` are unknown keys. A `.md` file with no `always` and no `why` gets no line. `plan --under` of a draft keeps the doc lines and texts of the file. `export` is as it was: `plan` only, no `[[task.doc]]`, no `home`, no `docs` |
| **what a leaf is told, in the answer** | `WHAT EACH LEAF IS TOLD` lists `documents:` beside `rules:`; the files **the plan itself writes** are counted (the answer reads the store plus the plan's own texts), so a plan that carries its `rules.md` says it. `lines` is the rule notes' and `document_lines` the documents'; either past 40 is *over the limit* |
| **the panel** | one `Documents` block **under Description, in the left column** (it was Plan's place: a person reads the words of a task first); *Rules* stays, with the rule notes only, and has no ✎. Own files by name with text and `✎`, `plan.md` first; the files from above with an `always` badge and their source as a link; paths, urls and pointed-at files in one line; *not in the task's folder yet*, *Empty*; **+ document** at the block's head. A text of more than 8 lines is cut with **Show all** (a key for each file). The text is markdown: two lines of `rules.md` read as one paragraph |
| **the editor tab** | `vnoc-task:/<id>/documents/<name>` (the folder `documents/` so that a file named `brief.txt` is not the agent's brief); the text is read from the panel's own file. **+ document** asks a name, **has the core write the empty file first** (so the core refuses a bad name, and nothing opens), then opens it; a name the task already has is only opened, never blanked. **The row names `extension/src/draftDocs.ts` for the flow of *Edit plan*: that file is the drafts' *Show Diff* provider (nothing to do with a task); the flow is `taskPlanFiles.ts`, `taskActions.ts` and `extension.ts`** |
| **the wire** | `allows.documents` replaces `plan` and `rules`; `sections.documents` is `{ files, links, unknown }` (the sections have no `plan`, `plan_lines`, `plan_head`); `counts.documents` is files + links + unknown, `counts.rules` the notes; the panel has no `own_rules`; the host messages are `taskEditDoc { id, file }` and `taskAddDoc { id }`; `vnoc/tasksDo` `edit` has `doc`, `text`, `remove`, `always` (no `body`, no `rules`); the suites' note has `docsShown` where it had `planShown`, and the keys `editdoc:<file>`, `adddoc`, `showall:<file>`, `docfrom:<n>` |
| **the Overview** | its Documents box is as it was: the focus's `plan.md` and the `path`/`url` documents of the tasks above (a `file` line is the panel's); the click on the plan opens its editor tab |
| **the fixture** | `miniblog.toml`: `rules.md` (always) as a `[[task.doc]]`; `likes.toml`: `rules.md` (always) on the top, `spec.md` and `notes.md` on *Store likes*. `tools/tasks-try --big`: the first unit has a `spec.md` and a `notes.md`. `shots-blocks.mjs` clicks the ✎ of a document where it clicked *Edit rules* |
| **the golden files** | none renamed or deleted. 34 changed, each read: 22 only swap `plan`, `rules` for `documents` in a row's `allows`; the panels (`task-panel*.json`) gain `documents` and lose `docs`, `plan`, `own_rules`, `rules.work`; `task-show*` and `task-plan*` have the DOCUMENTS part and the leaves' `documents:` line; `task-show-prompt.txt` has *Documents*; `task-show-rules.txt` loses the work's rules |
| **the examples** | [`../storage/02`](../storage/02-the-files.md) §2 has the `[[doc]]` example with `file`, `always`, a page and a path, and §3 is *Documents* (the test's marker is that heading); [`../agents/02`](../agents/02-commands.md) §4's example has a `[[task.doc]]` with a `text` and one with a `path`. §1's rows (`show --docs`, `edit --doc`), §3's brief and its parts table say it. **Left**: §8 rule 2 and the other words of the skill (TK10) |
| **tests** | `tasks/docs.rs` (names, order, pointers); `store.rs` (any name, `read_files`); `told.rs` (own first, `always` above, pointers, a file named by a line and missing, a path/url/file only named); `brief.rs` (spec + notes, `always` from the top, one file, 40 lines, 41 lines, a path named); `plan_file/tests.rs` (`rules` unknown, `[[task.doc]]` forms and refusals, `edit --doc` in each way and for an agent); `tests/task.rs` (`edit --doc` on the command line, an agent, `show --docs`, the documents of a task); `lifecycle.rs` (the panel's edit by `doc`/`text`); the webview's `drawn.test.ts`; `taskActions.test.ts` (a document's tab, **+ document**); the window suites (`tasks`, `turn`, `tasksedit` with a document's tab and **+ document**, `taskspage`, `taskscode`) |
| **found while looking** | (1) the shared golden test no longer checks the shape of a rule row: no panel golden has a note on the code, and the rules of one piece of work were its only rules; the shape is checked by the Rust unit test of the panel. (2) `edit`'s answer says *nothing here commits* each time (above). (3) A document of two lines is one paragraph in the panel (markdown). (4) `plan.md` has three special uses and no other file has any: a plan file's `plan`, the first line of the top's under the head, and its place first in a list |
| **the checks** | `cargo test -p vnoc --lib tasks` 380 · `--test task` 91 · `--test lifecycle` 145 (the release Python driver, as an absolute path) · `cargo clippy -p vnoc --all-targets -- -D warnings` clean · `shared` 445 · `webview` 989 · `extension` unit 381 · `tsc` in `webview` and `extension` · `pnpm build` in `webview` · the window suites with the release drivers: 21 + 14 + 15 + 29 + 13 passed (the first run of `tasks` and `tasksedit` found the old words of the panel in three tests and a key the page did not have; each was fixed and the suites run again whole). The disk was 7.4 GB free at the start; `target/debug/incremental` of this worktree (3.3 GB, a cache) was deleted once at 3.9 GB free; it is back to 10 GB free at the end. `cargo test -p vnoc --lib` whole: 985 passed. `--test cli`: 276 passed and **10 failed**: the version strings of the prebuilt drivers (known) and the tests that start the debug TypeScript or Bend driver, which were not built (*the driver given with --driver does not exist*); none touches documents or kinds |

### FR6, as built

What the rows above leave open, settled while FR6 was built. Where two documents differ, the one that is the model wins. Three commits: `tasks FR5: what it owes (no rule about removal; room for meets on a card)` · `tasks FR6: kinds in the settings` · `tasks FR6: review and branch on any task`.

| What | As built |
|---|---|
| **commit 1: what "every rule about removal" took with it** | `NeedKind::Removal`; `RefusalKind::RemovedBefore` (the refusal by position, and the refusal of a write into a file another leaf removes: one function); `Warning` and `Computed::warnings` (only the removal used them); `callers_of`, `removed_name`, `both_moves`; `Code::nodes_in` (only the removal and `still-used` asked it) with its two tests; `when::Name::StillUsed`; the `ok` name `still-used`, which is now any other unknown name (*`ok` has no answer called …*, the list of the names there are, no word of what it was); `check_order` is the loop alone. The meeting *used while removed* stays, and with no need to order the two, **a removal and a leaf that reads, changes or adds to its node now always meet**, in either order (tested). The step's own test spells the old name from two pieces, as FR2's did. [`../agents/02`](../agents/02-commands.md) §4 (the row on `removes` and the `ok` row) says it |
| **the tests that were about a refusal by position** | `lifecycle.rs` and `tasksedit.test.ts` moved a removal before the leaves that name its node and expected the refusal with both moves. They now say the move is made (*a removal is a write like any other*) |
| **room for `meets N`** | on a **card**, the chips are drawn on the card's second line, after the state, the size and the date; the first line keeps the mark, the number, the name, the bar, `done/all` and `⌖`. A row of a tree and of the List keeps them where they were |
| **where the kinds are read from** | the `.vnoc/vnoc.toml` of the opened project's **git root** (each worktree its own; the store is git's common folder and is shared). `Plan` carries `kinds: Arc<Kinds>`; `fold_with(files, kinds)` makes it, because a task's state (*draft*) already needs `no-code`, which a kind may bring. `Store::with_kinds` gives it to every plan a store reads, and a plan file is checked with the plan it joins' kinds. A plan made with no project has none |
| **a kind's table** | `icon`, `description` and `instruction` are the kind's own; **every other key is read as the lines of a task** (`TaskFile`, with the same problems). Lines the walk reads today: `no-code`, `assigned`, `experiment`, `reviewer`, `review`, `branch`, each *the task's own, else its kind's, else the task above*. **`check`, `commit`, `[when]` and `children` may be in a table and are kept: nothing reads them through the walk yet** ([`../model/00`](../model/00-one-rule.md) §7 says a kind may hold them; `check` and `commit` are read from a task's own file, as before; `children` is FR8). Not specified in the docs: when the walk reads them |
| **`experiment`** | is `Option<bool>` (it was a flag), so that `experiment = false` on a task under a spike is the nearest line and wins, as `no-code = false` does |
| **where a line says it is from** | `(kind spike)` when the task's own kind says it; `(from 1.2 Store likes)` when a task above writes it; `(kind bug of 4 Fix likes)` when the kind of a task above does. The brief, `show --json` (`kind` on the line) and the panel say it |
| **the brief** | head lines `review`, `branch`, `experiment`, `reviewers` each only when a line says it (`review` and `experiment` only when `true`; `reviewers none` for `reviewer = []`), and an **`INSTRUCTIONS`** part after PLAN and before WRITE, one line for each kind on the way up, the top first. A word with no table brings none |
| **the panel** | `fields` has `kind_icon`, `kind_description`, `assigned_kind`, `no_code_kind`, `lines` (`review`, `branch`, `experiment`, `reviewers`, each `{ name, text, from, kind }`) and `instructions`. The page draws them and chooses nothing (P1); the suite's note has the same names in camel case |
| **the icon** | `kind_icon` on the core's row: the table's `icon`, `circle-outline` for a word with no table, none for a task with no kind. Drawn by the task row, the card, the List's row and the panel's head; a row narrower than 240 px leaves it out, as it leaves out the right side. `task_kind` (the word) stays on the List's rows |
| **`vnoc init`** | writes the header and the seven into `vnoc.toml` **when it has no `[tasks.kind]`**: a new project, and a project started before kinds (its other lines are not touched; the answer has a `kinds` line, `--json` has `kinds`). A project that has kinds: nothing changes, byte for byte. `doc new` and the other first writers of `.vnoc/` do not write kinds: `plan` says once that the project has none |
| **`vnoc task kinds`** | one row for each kind: its name, icon, description and file, then `instruction:` and `lines:` (the table's other keys, one `key = value` each); `--json` has the same. With none: a line that says so and names `--defaults`. Opens no store and starts no driver |
| **`vnoc task kinds --defaults`** | appends, at the end of the file, the tables of the seven the file does not have (the header only when it has no kind); none of the file's own is touched. **Yours** (`act::kinds_defaults`): an agent named by `--as` or `VNOC_AGENT` is refused with the reason and what to ask; an agent program with no name is yours through it, as for `approve`. In a project with **no `.vnoc/`** it is refused and names `vnoc init`: making `.vnoc/` also decides whether notes write `ID:` lines, and that is the owner's. [`../model/00`](../model/00-one-rule.md) §7 is silent on that case |
| **the answer of `plan`** | `notices` gets: *the project has no kinds: `vnoc task kinds --defaults` writes …* (once, whatever the plan says); *`refactor` is a kind with no table in .vnoc/vnoc.toml: it has a plain icon and brings nothing* (once for each word of the plan's tasks with none); *nothing in this plan is reviewed: …* (once, when no task of the plan is reviewed by its own line, its kind or a task above). **The row says *as it does for `commit`*: no such line exists** (FR4 took away the only one, NO COMMIT POINT; [`../model/00`](../model/00-one-rule.md) §4 says `plan`'s answer says each once). The `commit` line is not built here |
| **`review` and `branch` in a plan file** | `review` is a flag (refused otherwise); `branch` is a name (refused when empty, with the form); `plan --under` keeps the draft's own; `export` writes both. **`edit --review` and `edit --branch` are not built**: the rows do not ask for them, and a change goes by `plan --replace` or by the file |
| **the fixture, `tools/tasks-try`, the suites** | a project gets its seven by `vnoc init`: `put_notes` of `tests/task.rs` already ran it, `lifecycle.rs`'s `tasks_project` and `tools/tasks-try` now do. `rename.toml`'s `refactor` stays a word with no table (plain icon, 13 rows of the goldens). The window suites' Miniblog (`runTest.ts`) has no `.vnoc/`: its rows have the plain icon for `feature` |
| **the golden files** | 22 of lifecycle (every one only gains `kind_icon`, and in a panel `kind_icon`, `kind_description`, `assigned_kind`, `no_code_kind`, `lines`, `instructions`; the icons are `sparkle`, `list-unordered`, `circle-outline` for `refactor`, and null) and 3 of `task` (`task-plan.json`, `.txt`, `task-plan-similar.txt`: the *nothing is reviewed* line). Each was read |
| **found while looking** | the List's *Task* column, with the panel open, gives its name 1 to 3 characters (*A*, *F.*, *R*): it did so before (*St…*, *Sh…* in FR5's picture) and the icon takes 16 px more. Not changed: [`../screens/02`](../screens/02-the-screens-plan.md) §4's *a name is never cut below 12 characters* is not kept by the List with its panel open, which is a step of the screens |
| **the checks** | `VNOC_DRIVER=../vnoc/extension/bin/vnoc-driver-python` of the prompt is **relative to the test's folder** and does not exist there: the absolute path was used. `tests/cli.rs` has 6 tests that fail with the release drivers of `../vnoc/extension/bin` (they report 0.4.0 where the tests expect the workspace's 0.5.0: `status_lists_each_driver_…`, `every_driver_beside_the_binary_…`, …); no debug driver was built. They do not touch kinds |

### FR5, as built

What the rows above leave open, settled while FR5 was built. Where two documents differ, the one that is the model wins. Four commits: `tasks FR4: what it owes (a path drawn as code)` · `tasks FR5: meetings for any two tasks; no order inside a unit` · `tasks FR5: no unit, no step` · `tasks FR5: the screens by the children of the focus`.

| What | As built |
|---|---|
| **commit 1** | the panel's `implied` is `{ path, says }`: the page draws the path as code (`Mono`) and the core's words after it. The brief, as text and as data, keeps its line with backticks |
| **a meeting** | `compute::Meeting` (two tasks, the node, the name) for every pair of **open leaves** (not dropped; a draft's `about` is no touch) whose touches meet: `meets` (the weak rule) and the table of [`../model/03`](../model/03-needs-flags-experiments.md) §3 (`meet_name`). `NeedKind::Order` is gone with the `order` arrow of the Order; the removal needs stay. A node inside another meets on the whole one |
| **what is no meeting** | (1) two writes into one new file or class **that is a ghost, whether a leaf creates it or not**: [`../model/02`](../model/02-ghosts-and-new-code.md) §2 says *no task creates it*, and the third rule of its table says a file that *exists*; the implied `adds` is kept only for a container that is in the code. (2) Two leaves that a **need** already puts in order, either way ([`../model/03`](../model/03-needs-flags-experiments.md) §3: *and are not already in order by a need*): a removal that waits for a caller is no *used-while-removed*. (3) A creation meets only a creation of the same address (*both create it*). Not in the rows of FR5 |
| **a parent's meetings** | `Computed::meets_of(plan, task)` for any task: the meetings of the leaves under it with leaves outside it, each outside task named as `waits_on` names one (the task directly under the deepest task above both). Two leaves under one parent that meet show it on themselves. The count on a row is the **nodes** met, each once |
| **where it is shown** | the brief: `MEETS` after `WAITS FOR` (`mine ~ other   node · name`; a leaf has no `mine`), and `meets` as data (`with`, `with_id`, `mine`, `node`, `name`, `words`). The panel: a **Meets** block (`sections.meets`, `counts.meets`). A row and a card: a chip `meets N` (`mark: "meets"`, tooltip *meets other tasks on N nodes*). The Board's `meets` are the computed ones (the other **cards** whose leaves meet this one's): the rule of before, *a node both write, exactly*, is gone. No question, no situation, no record |
| **the big plans** | with no order inside a unit, the leaves of a part had no chain. `tools/tasks-try`'s `bigPlan`, the `big_plan` and `thousand_tasks_plan` of `lifecycle.rs` and the extension's `bigPlan` make each step **read** the one before it (a chain of real needs), so that the Order has depth to draw, the same numbers as before. `--big` therefore still has chains inside its parts; between units it has the folder leaf's 200 waiters, as FR4 left it |
| **`count_likes`** | waits for nothing for `likes.py` and is now **ready**. The golden panel of the shared test (`task-panel.json`) is `rank_posts` (waits for `count_likes`, and meets the rename's), and `task-panel-waited.json` is `count_likes` (waited for by `rank_posts`) |
| **removal, with no unit** | [`../model/01`](../model/01-task-and-touch.md) §3 says every open task, FR3's *as built* says *whatever the parent*, FR5's row says *as FR3 left it*, and the code scoped it to the unit. **Built: the need is for every open leaf, under any parent and any top task.** The refusal *the caller before the removal* and the warning (a position in the plan's order) are **for two leaves under one top task**: a position across two plans means nothing. Not in the docs: to settle |
| **keys** | `key` is unique **in its plan**: under the task one level below the top that holds it (`Plan::work_of`), as it was unique in its unit. [`../build/03`](03-phase-1-files-and-commands.md) still says *unit* |
| **the top** | `Plan::top()`: the only task with no parent, **when it has tasks under it**; with several tops, or one that is a leaf, there is none (the project is the folder, and the level is each top). `Plan::level(focus)` is the children of the focus, or at the top the top's children. A plan of one task with tasks under it now has that task for its top (the head says its title: [`screens/02`](../screens/02-the-screens-plan.md) §5 says *the top task's title when the store has one*) |
| **a row** | `RowKind` is `parent` or `leaf` (wire: `"parent" · "leaf"`). The head's glyph `▣` is the top's alone (a task with no parent); a plan is `◇`. The line of a parent that is **at the top of a tree** is bold. `unit_kind` is `task_kind` on the wire. A row says `proposed` on its right when it is the topmost task that is proposed |
| **ready** | a leaf when its needs are met, a parent when a leaf under it is; a task above anything is no more never ready. `RefusalKind::NoUnit` and `Item.unit` are gone |
| **approve** | any task, what is proposed under it. **The refusal *in the middle of a proposed plan* is gone**: a part is approved alone and the task above stays proposed. The state records say `approved` on the task and `approved with <its title>` under it. `send-back`'s line for planning again is `plan --replace <id>` for every task |
| **Your turn** | `proposed`: each task that is **stored** proposed and whose parent is not (a task that only rolls up to *proposed* is no row). A project's task planned alone by you and left proposed is a row of its own that holds all the plans: the fixture, `tools/tasks-try` and the suites write it `todo`, as an approval would, so that the three plans are the three rows. `what would move a leaf` names the topmost proposed task that holds what it waits for |
| **delete, replace, export, here.toml** | `delete` (the trash) takes any task and refuses what has work started, saying *drop it instead*; `plan --replace <id>` takes any proposed task (a part too: the new tree stands in its place); `export <id>`; `here.toml` keeps `task` (the task taken), and an agent proposes a new name only for a leaf under the task it holds |
| **show --prompt** | the guard `step` is gone, so it is for **any task with tasks under it**; a leaf is refused (`not_a_parent`). [`§5`](#5-what-the-later-steps-become) says TK7 makes it the brief of a parent taken whole; the text is as it was |
| **similar** | two `creates` of one address: refused when another leaf of **the same plan file** creates it (`SameFile`), a meeting when it is a plan already in the store (`OtherPlan`, said) |
| **the answer of `plan`** | *waited for by … elsewhere in the plan*: the leaf another task waits for with no commit point, where *elsewhere* is under another task one level below the top |
| **the screens** | the tree's rows are the top's children, every task: an idea under the top has a row (depth 0). The Overview, List, Board, Order and Backlog take the children of the focus; at the top, the top's. A head says *N tasks · M leaves* at the top only, and leaves · nodes · files inside a task. The **Backlog** has a list for **every task that has tasks under it** (an idea is a draft child of it); a leaf has none (*a leaf has no ideas under it*). The Board at the top does not count an idea as a leaf |
| **`kind`, `[labels]`, `[[need]]`** | were already read on any task by the parser; the List's *group by kind* and *by a label* take the nearest at or above a leaf |
| **the unknown keys** | `unit = true` in a plan file is *unknown key `unit` in a task*, fix *the keys of a task are key · under · …* (no nearest key, and no word of what it was); the same for `step`. In a stored `task.toml` both are kept as any key this version does not know |
| **the golden files** | none renamed or deleted; `task-panel-waited.json` is new. Every other that changed was read: the chips `meets`; `unit`/`part` → `parent`; `unit_kind` → `task_kind`; the head's `unit` and `step` out; `count_likes` ready; the Order with three columns and a longest chain of three (Add likes), the arrows without `order`; the Overview's *lately* has the first task of each plan only |
| **the examples** | [`../storage/02`](../storage/02-the-files.md) §2 and [`../agents/02`](../agents/02-commands.md) §4 have no `unit` or `step` to change; their prose rows were brought to the code (the marks, the trash, `approve`, `export`, `delete`, `here.toml`). **Left**: [`../agents/02`](../agents/02-commands.md) §3's MEETS example (it shows a held task and a second line of what the settings let an agent do: TK14), §8's rules 2 and 8 (the skill: TK10); [`03`](03-phase-1-files-and-commands.md) and [`../model/04`](../model/04-drift-and-as-built.md), [`../model/06`](../model/06-edge-cases.md) as §6 says |
| **left, said** | `examples/tasks_checks.rs` is not formatted and not changed; `compute.rs`, `order.rs`, `plan_file.rs` and `lifecycle.rs` had rustfmt differences before the step and have them still (no file was formatted that was not clean) |

## 4. The files after it

Not read by any test: these are the forms the examples of [`../storage/02`](../storage/02-the-files.md) §2 and
[`../agents/02`](../agents/02-commands.md) §4 take, step by step.

A leaf, and a parent, in the store:

```toml
# <store>/tasks/k7f3/task.toml         a leaf
id          = "k7f3"
title       = ""                       # empty on a leaf: its node's name is shown
description = "catch every error from charge_payment, not only a timeout"
parent      = "k2b0"
place       = 1.0
state       = "doing"
check       = "pytest tests/test_checkout.py"

[[touch]]
role = "changes"                       # the one write: it has no why, the task's description is it
node = "app/checkout.py::checkout_order"
seen = "5d20a1c47be093f2"

[[touch]]
role = "reads"
node = "app/payments.py::charge_payment"
why  = "what it raises when the card is declined"
seen = "91c4e07a3d58b2c6"
```

```toml
# <store>/tasks/k2b0/task.toml         a parent
id          = "k2b0"
title       = "Give the stock back when a payment fails"
description = "a failed payment cancels the order and frees its stock"
kind        = "bug"                    # its table in .vnoc/vnoc.toml brings review = true and its instruction
commit      = true
branch      = "fix-stock-leak"         # shown in the brief; nothing more
due         = "2026-12-20"

[[doc]]
file = "spec.md"                       # in this task's folder: printed in its brief

[[doc]]
file   = "rules.md"
always = true                          # reaches everything under this task

[[doc]]
path = "docs/payments/webhooks.md"     # in the repository: named, with its why
why  = "the events we must handle, and their order"
```

A change with its side effects, in a plan file:

```toml
[[task]]
key         = "order"
title       = "charge_payment takes the order"
description = "charge_payment takes the order, not the amount"
check       = "pytest tests/test_payments.py"
commit      = true

[[task]]
under   = "order"
changes = "app/payments.py::charge_payment"

[[task]]
key         = "callers"
under       = "order"
title       = "update all callers"
description = "everyone who calls charge_payment passes the order"
kind        = "list"

[[task]]
under   = "callers"
changes = "app/checkout.py::checkout_order"

[[task]]
under   = "callers"
changes = "app/refunds.py::refund_order"

[[task]]
under       = "callers"
changes     = "app/retry.py::retry_charge"
description = "passes the order it already loads; the amount argument goes"
```

The check is on `order`, so it runs once, when `order` closes: the code may be broken between its leaves. Whoever takes `order`
takes all of it.

## 5. What the later steps become

Each is brought to the planner's loop as its own rows of [`01-order.md`](01-order.md) §6 before it is written out.

| Step | As written | Becomes |
|---|---|---|
| **TK7** | `next` takes a unit and gives a leaf; a step is given whole; a unit inside a unit is refused | **a claim on any task** ([`../model/00`](../model/00-one-rule.md) §4): `next` gives the next ready leaf under what the caller holds, or the next that nobody holds; `take <id>` takes any task, whole; `finish` on a held parent finishes what is under it. S5 is the one refusal: a task under or above a held one. `here.toml` keeps the task taken and the leaf in hand. `show <id> --prompt` is the brief of a parent taken whole |
| **TK8** | a leaf handed back as too big keeps `was` and `tie`; the ripple's `skip` | handed back as too big: a draft with its write as `about`. A leaf that needed no change is finished with `--nothing` and its line |
| **TK10** | the skill teaches leaf, ripple, step | the skill teaches: split until a leaf is one write; side effects are leaves under a parent; two to five children; give the top a kind |
| **TK12** | fifteen families, `[tasks] place`, `[tasks] review` | the families as [`../model/05`](../model/05-situations-and-settings.md) has them; neither setting |
| **TK13 – TK20** (phase 2, [`04`](04-phase-2-two-worktrees.md)) | flags between units, the merge leaf, `main-moved` as where the merge leaf goes | **read again against the model before TK12, and written again**: a planned meeting becomes a question when both tasks are in hand in two places (C10); a landing is one message to each holder that must bring main in; *nothing lost, nothing doubled* is checked when the second side closes |
| the screens after increment 8 | a row and a card for a unit | a row and a card for a child of the focus, with its kind's icon |

## 6. The documents still to bring in line

The model files `00`, `01`, `02`, `03`, `05`, `07`, `08`, `09`, `10`, the README and the outline say the model as it is now.
These still use words that are gone (`unit`, `step`, `ripple`, `tie`, the merge leaf, `rules.md`). Where one of them and
[`../model/00`](../model/00-one-rule.md) differ, the model wins.

| File | What it still says | When it is brought in line |
|---|---|---|
| [`../storage/02`](../storage/02-the-files.md), [`../agents/02`](../agents/02-commands.md) | the formats and commands as built | by each step of §3, with the code, in the same commit |
| [`03`](03-phase-1-files-and-commands.md), [`05`](05-phases-3-to-5.md): the *as built* tables | what was built | never rewritten: they are true of the commits they name. Each FR step adds its own *as built* |
| [`03`](03-phase-1-files-and-commands.md) TK7 – TK11, [`04`](04-phase-2-two-worktrees.md), [`05`](05-phases-3-to-5.md): the steps not built | the steps in the old words | by the planner, each before its prompt is written (§5) |
| [`../model/04`](../model/04-drift-and-as-built.md), [`../model/06`](../model/06-edge-cases.md) | *unit* where *the place a task is worked* is meant; cases A1 – A8 about a ripple | by the planner, before phase 2: a case about a ripple is a case about the leaves under a list parent, or is gone |
| [`../agents/01`](../agents/01-reaching-the-agent.md), [`03`](../agents/03-agent-and-model.md) – [`06`](../agents/06-context-and-seams.md), [`../screens/02`](../screens/02-the-screens-plan.md) | a unit's agent; the unit's row and card | with TK7, TK10 and FR5 |
| [`../stories/`](../stories/01-stories.md) | Miniblog's stories with units and ripples | with the step that first runs a story (TK11) |
