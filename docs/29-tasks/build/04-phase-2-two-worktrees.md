# 29 · build 04. Phase 2: two worktrees

```
phase 2                                     two units, two branches, two agents; still the command line only
├── TK12  the settings table                situations · presets · four levels · vnoc task config
├── TK13  git                               the branch of a claim · base · on a branch · met by where the code is · landed
├── TK14  flags                             five planned meetings · answered with answer
├── TK15  experiments                       asleep flags · keep
├── TK16  drift                             seen · the seven situations · answer <q> still-right
├── TK17  as built                          two outlines compared · found touches · adds checked · vnoc task built
├── TK17a at the merge                      parked flags · main moved: now, at the end, not now · the merge leaf · nothing lost
├── TK17b work with no task                 read from the code · Adopt
├── TK18  beats, quiet, check
├── TK19  hooks                             Claude Code first
└── TK20  the trial with two agents         STOP 2
```

Written after phase 1's plan and before its trial: the files and the tests of each step are named, the test lists are shorter than
phase 1's, and **TK11's numbers may change this file**. It is read again, and corrected, in the `docs:` commit that closes phase 1.

---

### TK12 The settings table

| Files | What |
|---|---|
| `tasks/when.rs` | `Family` (the fifteen of [`../model/05`](../model/05-situations-and-settings.md) §2) and `Situation` (every name there, each with its family and, for a meeting, *planned* or *happened*; `Other(String)` is read as `yours`); `Answer`: off · show · agent · confirm · you (`lead` is read as `you` until leads are built, after stop 2); the three presets as tables **of families**; the floors; a row may be a family or a name, and a name's row wins over its family's; `Settings::load(place, project)`: built in → `.vnoc/vnoc.toml` of the main checkout (`Place::main_checkout`), else this worktree's → `<store>/settings.toml`; then **the walk** of `tasks/told.rs` ([`../model/00`](../model/00-one-rule.md) §7): the `[when]` of every task from the top down to the one asked about; `answer(situation, task) -> (Answer, Source)`; the other keys of §4 there (`main`, `quiet.after`, `review`, `commit-message`, `why-min-words`, `check-timeout`, `[run]`), by the same walk. Where commits are made is not a setting: it is the mark `commit` |
| `cli/task/read.rs`, `cli/task/plan.rs` | `config` (the table and where each row comes from; `--task <id>`; `--json`); `config set <situation> <answer>` with `--project` \| (this clone) \| `--task <id>`; `config preset <name>` |
| every place in phase 1 that called the stub | now asks the table: `similar` (TK5), `wide-ripple` and `untied` (TK5), `left-the-plan` (TK7's `touch`), `no-check` and `check-failed` (TK7's `finish`), `unreviewed-need` (TK3's *met*), `rework`, `rework-passed` and `replanned` (TK8's `reopen`), `renamed` (TK5's `edit --node` by an agent), `expand` (TK7's split of a draft), `left-out` and `nothing-to-do` (TK7's `finish`) |
| `tasks/inbox.rs`, `tasks/turn.rs` | an open question whose family is set to `agent`, `confirm` or `you` is a must-read; `confirm` and `you` are rows of *Your turn*; *decided by an agent* is its own group |
| golden `task-config.txt`, `.json` | |

Tests: each preset gives its column; a row in `vnoc.toml` wins over the preset, the clone's over that, a task's `[when]` over that, the nearest task first; a name's row wins over its family's; and
`config` names the source of each; a floor cannot be set under (`quiet = "show"` is refused with the reason); an answer the table
does not know reads as `you`; a linked worktree whose branch has another `vnoc.toml` gets the main checkout's; `touch` under
`left-the-plan = confirm`: the touch is written as *proposed*, the leaf is in *Your turn*, and `note` exits `3` until you confirm
or send back; phase 1's golden files do not change under `balanced`.

**The whole plan** ([`../model/07`](../model/07-plans-and-tasks.md)), in this step: the family `your-plan` (a plan or a split you write: `off`, approved as written, the default; or `you`; `agent` and `confirm` are not in this row until after stop 2), the families `expand` (who approves a split: by default `you`; `agent` lets an agent split
an approved draft down to leaves inside its scope, shown and undoable) and `out-of-scope`.

Commit: `tasks TK12: one table for who decides: situations, presets, four levels`

---

### TK13 Git: branches, the base, where the code is

| Files | What |
|---|---|
| `tasks/git.rs` | every call of git in tasks (the rule of [`01-order.md`](01-order.md) §2): `head(worktree)`, `branch(worktree)`, `main_branch(settings)` ([`../model/03`](../model/03-needs-flags-experiments.md) §1), `is_ancestor(a, b)`, `show(commit, path)`, `diff_names(a, b)`, `status(worktree)`, `worktrees()`. No git on the `PATH`, or no repository: each gives `GitError::None`, and the caller says *needs git* |
| `tasks/work.rs` | `next` writes `branch`, `base` and `main` into the claim; **`off-branch`**: the worktree's branch is not the claim's, said at the next command; **a base that is gone** (the branch was rebased: `base` is not under its head): the new start is found (`git.rs::merge_base` with main), written with a `claim` record that says so, and from then on that unit's changed nodes are shown on the unit, not per leaf ([`../model/03`](../model/03-needs-flags-experiments.md) §4) |
| `tasks/code.rs` | `Code` learns **where**: `Found::OnBranch { branch }`: the address is in another worktree of the clone (asked of that worktree's files through the outline, only for the files ghosts name) |
| `tasks/compute.rs` | a ghost's state: planned · on a branch · here; **met** by the rule of [`../model/03`](../model/03-needs-flags-experiments.md) §1; `behind-main`; **landed** (as TK0 check 4 decided: asked and recorded, or computed) |
| `tasks/brief.rs` | CONTEXT's right side says where each context node is; the line *your branch is behind: merge main* |

Tests (two worktrees in a temp repository): agent A creates `save_like` on its branch and finishes 1.2: from the main checkout
the ghost is *on likes*; from A's worktree it is here; a leaf of another unit that reads it stays waiting; after the
branch is merged into main (a merge, and a squash) the other unit's leaf is ready when its own branch has main's commit, and says
*behind main* when it has not; a done leaf is landed after either kind of merge; with no git every one of these says *needs git*
and nothing fails; the worktree switched to another branch: `off-branch` at the next command; the branch rebased onto main: the
base is found again, and `built` shows the nodes on the unit.

**Taken from their branch** ([`../model/03`](../model/03-needs-flags-experiments.md) §1), in this step: **met** is read from the
code: the nodes the needed leaf wrote, in the asker's worktree, have the hashes kept at that leaf's finish. For a needed leaf that is
`review` or `done` on another branch, committed there and not landed, the brief's CONTEXT line has the command (`git merge <branch>`) and *you then
land after <unit>*; not committed yet, the line names the giver's next commit point instead. A unit whose first leaf needs such a branch: `next` says *start from `<branch>`*. When the asker's branch holds
the giver's commits (`is_ancestor`): `lands-after` between the two units, computed and shown on both. Who may take it: the name
`take-from-branch` (built in: you · confirm · agent). The giver dropped with a taker open: a situation for you on the taker. **[check]** the commits that came in with
a taken branch are found (`merge_base`), for TK17. Tests (two worktrees): A finishes 1.1 on `add-post`; B's 2.1 is waiting and its
brief has the command; after `git merge add-post` in B's worktree 2.1 is ready and *add comment · lands after add post*; a worktree
made from `add-post`: ready at once; 1.1 reopened and changed: B's 2.1 has `read-changed` and *take it again*.

Commit: `tasks TK13: a claim knows its branch and its base; a need is met by where the code is`

**Where a unit is worked** ([`../model/03`](../model/03-needs-flags-experiments.md) §2), in this step: `[tasks] place` and `place` on a task, by the walk of
`told.rs`; the claim keeps the place it was taken in; `"worktree"`: `next <unit>` in a checkout that is not the unit's own is refused,
with the command; `"branch"`: the claim has a branch and no worktree of its own, and a checkout on another branch is `off-branch`;
`"here"`: the claim has no branch, the unit's review is against its `base`, and nothing of this step that needs a branch is asked of
it; `"ask"` is a question for you at the first `next`, `"agent"` an answer the agent gives with a why. Tests: each place through
take, finish and review; a second unit in the same checkout is refused in all three; a unit taken `here` with no git.

---

### TK14 Flags

| Files | What |
|---|---|
| `tasks/flags.rs` | `flags(plan, computed) -> Vec<Flag>`: every pair of open leaves under different units that meet, by the table of roles of [`../model/03`](../model/03-needs-flags-experiments.md) §3: five kinds, `both-add` among them, with the implied `adds` of a `creates` on its file or class; a read against an `adds` is no flag; the answer `at-merge` **parks** a flag (no need is made; it is not open and not closed); under `both-add = "show"` a flag is parked by itself; a flag's identity (name, node, the two leaves); `answers.jsonl` (lines of the one `answer` record) read and folded: the last line for a flag wins; a flag **comes back** when one of its touches changed since the answer (the answer keeps both touches' role, node and why) |
| `tasks/act.rs` | `answer(q, option, why, who)`, the function TK8 made, now for a meeting too: under `agent` it closes; under `confirm` it is a proposal (`state: proposed`), and your `answer` with no option takes it; under `you` a note; `--reopen`; *this one first* writes a typed need with `from = "answer:<id>"`; the other unit's holder gets one chance to reopen |
| `tasks/plan_file.rs` | the answer of `plan` lists the flags the plan would raise, with the other side's why |
| `tasks/brief.rs`, `tasks/turn.rs`, `tasks/inbox.rs` | MEETS with what this agent may do; flags in *Your turn* by the table; a new flag on a held leaf is in its holder's inbox |
| `cli/task/work.rs`, `cli/task/you.rs` | `answer <q> first <id> \| at-merge \| no-effect`, and `--reopen`: no new verb |
| golden `task-flags.txt`, `task-answer-proposed.txt`, `task-show-meets.txt` | |

Tests: the Miniblog plans give exactly F1 (*both change* `rank_posts`, likes 2.2 and a node of the rename's ripple) and F2 (*read while
changed*, `Post`: follows B.2 and rename C.1); every cell of the table of roles, as a table test; two units that each `adds` to `create_app`: *both add*,
parked by itself under `balanced`, in *Your turn* under `hands-on`, and neither leaf waits; two units that each create a function
in one file that exists, and in one that does not: *both add*, on the file; two units that create the same named node: *both
create*; a unit that reads `User` while another adds a field to it: no flag; `answer <q> at-merge` on a *both change* parks it;
on a *used while removed*: refused; a need between the two leaves: no flag;
leaves of one unit: no flag; `answer <q> first <id>` under `confirm` is in *Your turn* with the pick, and your `answer <q>` makes the need;
under `agent` it closes at once and is listed *decided by an agent*; `answer <q> --reopen` reopens it; changing 2.3's why brings F1 back;
a settled flag with nothing changed does not come back after a reload; the second agent reopens once, and then it is yours.

**Nodes inside nodes**, in this step: flags use `compute::meets` of TK3, so a touch counts weakly on every node above its own
([`../model/03`](../model/03-needs-flags-experiments.md) §3). Tests: two units that change two functions of one file: no flag; one changes a function
and the other reads, changes or removes the file: the flag of those two roles; one changes a function and the other adds a
function to the file: no flag.

Commit: `tasks TK14: flags between units, and answers that are kept`

---

### TK15 Experiments

| Files | What |
|---|---|
| `tasks/task.rs`, `tasks/plan_file.rs`, `tasks/edit.rs` | `experiment` on a unit; `plan --experiment`; switched by `edit` only while nothing under it was started |
| `tasks/flags.rs` | a flag with an experiment on either side is `asleep`: computed, never a situation; `would meet n` |
| `tasks/compute.rs` | no need is computed on an experiment's ghost from another unit; `needs-experiment` for that reader |
| `tasks/when.rs` | an experiment's families are `hands-off` unless a `[when]` on it or under it says otherwise |
| `tasks/act.rs`, `cli/task/you.rs` | `keep` (the flags wake, the needs appear; refused while a `used-while-removed` would wake against a `doing` leaf), `drop` |
| `tasks/ghosts.rs` | the mark `experiment` |

Tests: the rename plan as an experiment: F1 and F2 are asleep, *Your turn* is empty, `list` shows `would meet 2`; `keep`: both
are in *Your turn*; a third unit that reads an experiment's ghost is not waiting and has `needs-experiment`; after `keep` it waits;
`drop`: the ghosts and the asleep flags are gone, the branch is untouched; inside the experiment, order and needs are as in any
unit; `experiment-merged` when its branch is in main.

Commit: `tasks TK15: a unit can be an experiment: asleep flags, keep or drop`

---

### TK16 Drift

| Files | What |
|---|---|
| `tasks/drift.rs` | `seen(code, touch) -> Hash` (`tours/hash.rs::of`; a file: its text; a folder: none); taken when a touch is written (`plan`, `add`, `touch`); **at approval the drift since the plan was written is shown first** (*3 nodes changed since this plan was written*), and approving takes `seen` again; `check(task, here: &dyn Code, git) -> Vec<Drift>` for the seven situations of [`../model/04`](../model/04-drift-and-as-built.md) §3 but the two that need as built (TK17); `checked/<id>.json`: what was found and the size and changed-time of each file read (the tours' recorded check, D8) |
| `tasks/work.rs` | `next` checks the leaf it gives, always; `answer <q> still-right --why "<why>" \| replanned` for a drift (an `answer` record and a `seen` record, the hash taken again) |
| `tasks/brief.rs`, `tasks/inbox.rs`, `tasks/turn.rs` | CHANGED SINCE PLANNED; a drift under `agent` is a must-read before the leaf's first write; under `confirm` or `you` it is in *Your turn* |
| `cli/task/read.rs`, `cli/task/work.rs` | `list` marks a drifted leaf `~`; `drift` |
| golden `task-show-drift.txt`, `task-drift.txt` | |

Tests: a `todo` leaf whose node is edited by hand (no commit): `changed-under` in `list` and in its brief; the same for a read:
`read-changed`; the node renamed with no ID: `gone`, with the near address; with an ID in the touch: followed, no drift; the file
of a `creates` written by hand: `already-there`; a `doing` leaf whose node changed on main after its `base` (a commit made in the
main checkout): `changed-under` with the commit; the holder's own edits to its node are **not** drift; `--still-right` closes it
and the next check is clean; under `agent`, `note` exits `3` until answered; a second `list` with nothing changed reads no source
file (the recorded check: counted through a `Code` that counts).

**The whole plan**, in this step: **`parent-changed`**: a task keeps a hash of its parent's `plan.md`, title and scope from when
it was written; when they change, its children are marked, and the answers are a drift's (*still right* · split again · ask). The
same for a `[[doc]]` with a `path`: the repository file's hash is kept like a node's. One with a `url` has no hash. Tests: the parent's words edited: its three children are
marked, a grandchild is not; *still right* on one clears that one.

A holder of a leaf under the changed task gets the mark as one line in its inbox at its next command, and `finish` says it again
while it is not answered; nothing is held. The job *pass it down*, its hold, the ladder of leads and `object` are built after stop 2
([`05`](05-phases-3-to-5.md)). Tests: the parent's words edited with a leaf in hand: one inbox line, `finish` is not refused and
repeats the line.

**What a task is told** ([`../model/09`](../model/09-context-rules-skills.md)), in this step: `rules-changed`: a finished or passed task whose rules are not what they
were when it was finished gets the mark, with what changed; nothing is reopened. Tests: a rule note edited after two of three
leaves under that folder were finished: two marks, and the third reads it first.

**Removing**, in this step: `still-used` is looked at again when a `removes` leaf is taken and when main moves: *since this was
planned, 1 more node names it*. For a `removes` touch, `gone` is not a drift: the leaf is *nothing to do*.

**One answer** ([`../model/00`](../model/00-one-rule.md) §6), in this step: a drift is answered with `vnoc task answer <q> still-right --why "…"`
or `replanned`: the verb and the record of TK8 and TK14. A drift and a flag on one node of one leaf are **one question** when both are open (the planned meeting happened): the drift's.

Commit: `tasks TK16: drift: a task notices when the code under it changed`

---

### TK17 As built

| Files | What |
|---|---|
| `tasks/built.rs` | the six steps of [`../model/04`](../model/04-drift-and-as-built.md) §4: changed files (`git.rs`), the outline of each at the base (`driver_host::outline_text(file, text)` on `git show`, the file's name passed so that `.tsx` is read as `.tsx`) and now, a hash per def, matched by ID then address; per node: created · changed · removed; per file: rest of file; **a leaf's share, with no commit needed** ([`../model/04`](../model/04-drift-and-as-built.md) §6): at every `finish` the hash of every node the branch has changed is kept in the `finish` record; a node that is new in that list, or has a new hash, belongs to the leaf that is finishing; its lines are shown against the last commit point before it, or the start of the branch; **`uncommitted`**: at a commit point's `finish`, the files of the tasks it covers that `git.rs::status` still shows as changed; beside the touches: as planned · not in the plan · planned, not touched |
| `tasks/work.rs` | `finish` computes it and keeps it in the `finish` record; a node not in the plan is written as a touch with `found = true`, and flags are computed again |
| `tasks/drift.rs` | `not-in-plan`, `not-touched`, `changed-after-pass` |
| `tasks/built.rs`, `tasks/work.rs` | **going back, noticed** ([`../model/08`](../model/08-done-and-wrong.md) §4): a node that an earlier leaf of the unit wrote and that changes while another leaf is in hand is a round of the earlier leaf (`reopen`, `how: noticed`), not a found touch on the leaf in hand; a round's own as built (the commits of that round); **the net of a unit**; `recheck`: at a `finish`, the checks of the finished leaves that read or write what it changed run again, and a failure is `broke-earlier`; `test-changed`; a finished leaf whose nodes are again what they were at the base is *undone* |
| `tasks/built.rs` | **the plan's honesty** ([`../model/04`](../model/04-drift-and-as-built.md) §4): an `adds` whose node lost something (the base text is not inside the new one, in order, white space aside) is rewritten as `changes`, marked, and the flags computed again (`add-changed`): a parked flag wakes as *both change*; changed lines per node, and `ripple-outgrew`; **a ripple's check marks** (a node is `✓` when it changed on the branch since the ripple was taken); the tie of a ripple node when its leaf creates its node (the added lines name it), else `untied`; `ripple-grew`: when a ripple is taken, and when main moves, `Code::named_in` for the leaf's node against the ripple's list |
| `cli/task/read.rs` | `built <id>`: the table; `--json` |
| the handoff's read half (`tasks/brief.rs`) | leaves done, half, not started · the branch, its commit, what is not committed · as built so far · the check · open flags and questions · the last step |
| golden `task-built.txt`, `.json`, `task-show-handoff.txt` | |

Tests (a worktree where the test plays the agent, with commits): B.2 changes `build_feed` and `rank_posts`: as planned,
and `rank_posts` *not in the plan*, written as a found touch that now flags; an import added to `feed.py`: *rest of file*,
not a found touch; an import added to `blog/store/users.py` by a leaf with no write there: a found touch on the file; a planned write not
made: `not-touched`; two leaves finished on one branch **with no commit at all**: each leaf has its own nodes, by the
hashes kept at each finish; with a commit after each: the same, and each leaf's lines are its own; a commit point finished with a
file left uncommitted: `uncommitted`, naming it; a file with no driver: the file is the node; a passed leaf's node edited again:
`changed-after-pass`; a handoff with no words has the read half and *no words from claude-B*; an `adds` that only added lines, and
one that added an item to a one-line list: both pass; one that reordered two lines: `add-changed`, the touch is `changes`, and the
flag parked on that node is open again as *both change*; a ripple node with 80 changed lines beside a leaf's write with 6:
`ripple-outgrew`, and `built` lists it first; a ripple of three callers with two changed on the branch: `2 of 3`, the third `○`;
after `skip`: `–` with its why, and `finish` says `ripple 2 of 3 · 1 skipped`; a new caller committed on main while an `after`
ripple is open: `ripple-grew`, naming it; while 2.4 is in hand the test edits 2.1's node, with no `reopen`: 2.1 is in review,
round 2, *reopened without words*, and 2.4 has no found touch for it; with `reopen` first: the same, with the why; round 2's
`built` shows only round 2's lines; 2.1 had been passed: it is on *Your turn*, *changed after you passed*; 2.4 changes
`clean_text` so that 2.1's check fails: `broke-earlier` on 2.1, naming 2.4; a test edited that no plan names:
`test-changed`; a leaf's node put back to what it was: *undone*; `built <unit>` lists each node once; a folder's creation
leaf is done when the folder is there with a file in it, and not before.

**Removing**, in this step: a `removes` is done when the address is gone and its ID is nowhere; the ID at another address is
*moved*, said in `built`; `notes-on-removed`: the notes of a removed node, a rule note first, named at `finish` and in `built`.
Tests: a function deleted: as planned; the same function moved to another file with its ID: *moved*, not removed; a folder with a
rule note deleted: the note is named.

**Who reads a planned node follows it, and what came in with their branch** ([`../model/02`](../model/02-ghosts-and-new-code.md) §1), in this
step: at `finish`, a *planned, not created* beside a *created, not planned* of the same kind in that leaf is said in the answer,
*the same?*, with the command that proposes the yes (`vnoc task edit <leaf> --node <built address>`, TK5; by an agent it is the proposal `renamed`, family `plan-change`): once it is confirmed the readers follow, and a no sends the leaf back. As built
leaves out the nodes changed by commits taken from another unit's branch (TK13). Tests: `find_post` built where `get_post` was
planned: asked; after the yes, the reader in the other unit is on `find_post`; with *add post* merged into *add comment*, `built`
for *add comment* shows none of *add post*'s nodes.

**Recheck** ([`../model/08`](../model/08-done-and-wrong.md) §7), in this step: `touching` also takes the finished leaves whose node **names** the
changed one (`Code::named_in`), not only those that declared a read of it. Test: 2.4 changes `clean_text`; 2.1, whose node
calls it and declared no read, has its check run again.

Commit: `tasks TK17: planned and as built: what a branch really changed, node by node`

---

### TK17a At the merge

| Files | What |
|---|---|
| `tasks/merge.rs` | `due(plan, flags, landed, git) -> Vec<MergeDue>`: **`main-moved`**: an open unit that writes a node a landed unit changed on main (a parked flag, a settled one, or none), and whose branch does not have that commit; `pick(due) -> Now \| AtTheEnd` by the state of the open unit's leaf on that node ([`../model/03`](../model/03-needs-flags-experiments.md) §4), and the answer `not-now` (asked once more when the unit's last leaf finishes); **the merge leaf's place**: before the first leaf that has not started and writes such a node (that leaf gets a need on it), else last; the brief names the way to bring main in (`bring-in`); `make_leaf(due) -> Change`: one leaf of `type = "merge"` per unit, a `changes` on each parked node with a `why` written from both sides' whys, `for` naming the flags; made when the store is next written by anyone (a read never writes); a second landing adds a touch to an open merge leaf; `lost(node, landed_before, landed_after, now) -> Vec<Line>`: the lines the landed unit added that are not in the node now; `outside(unit)`: the unit landed with its merge leaf open → the leaf is dropped by the core, *merged outside* |
| `tasks/work.rs` | `finish` on a merge leaf: refused unless the branch has main's commit (`git.rs::is_ancestor`); `lost` → `merge-lost`; the unit's check |
| `tasks/brief.rs` | the merge leaf's brief ([`../agents/02`](../agents/02-commands.md) §3) |
| golden `task-show-merge.txt`, `task-list-merge.txt` | |

Tests (two worktrees, the test plays both agents): two units each add a line to `create_app`, both finish and are passed; the
first branch is merged into main: the second unit has a merge leaf, ready, with both whys in its touch; `finish` before merging
main is refused with the command to run; after `git merge main` with both lines kept: finished, as built shows the node with both,
no situation; the same with the conflict resolved by taking one side: `merge-lost`, naming the dropped line; the second branch
merged by hand before anyone took the leaf: the leaf is dropped, *merged outside*; a squash merge of the first unit counts as
landed; three units: the third gets one leaf with two sides in its why; an experiment gets none; the open unit has not started its
leaf on that node: the merge leaf is before it, and that leaf waits; it is `doing`: the merge leaf is last, and its agent is told;
`not-now` with a why: no leaf, and it is asked again at the last `finish`; `bring-in = "rebase"`: the brief says rebase; with no git: none, and nothing
fails.

**One landing, one message** ([`../model/03`](../model/03-needs-flags-experiments.md) §4), in this step: `due` also makes a merge leaf for an open unit
with **no** parked flag when main changed a node it writes, or when something it needs is on main and its branch is older: one
merge leaf for each landing and each open unit, for all three reasons together. Its brief has GIVES (the leaves that are ready
after it), KEEP BOTH (the parked nodes, both whys), WHEN (`main-moved`'s pick). `behind-main` and `main-moved` send no message of
their own while a merge leaf says them; finishing the merge leaf writes an `answer` (`still-right`, why: the merge) for
`changed-under` and `read-changed` on the nodes it names. Tests: story 1, event 9: one message to C, not four; a need on main
with nothing else to bring in is still `behind-main`; a hand edit is still `changed-under`.

**Nothing doubled**, in this step: beside *nothing lost*, a line that both sides added, the same text, is in the merged node
once, else `merge-doubled` (shown; review opens on it). Both checks also run with no merge leaf worked, when the second unit
lands after a merge you made yourself. Tests: a merge that keeps both registrations: clean; one that takes one side:
`merge-lost`; both branches added the same line and the merge has it twice: `merge-doubled`; the same three after a merge made
by hand.

Commit: `tasks TK17a: both, at the merge: a parked flag becomes a merge leaf, and nothing is lost`

---

### TK17b Work with no task

| Files | What |
|---|---|
| `tasks/untasked.rs` | `find(worktrees, claims, git, code) -> Vec<Untasked>`: for every worktree of the clone with no claim, the main checkout aside: the nodes its branch changed since it left main (`built.rs`'s own steps); held against every open leaf's touches (`meets`); recorded like a drift check, one `git diff --name-only` when nothing moved; `adopt(untasked, title) -> Change`: a unit with one leaf per changed node, `found = true`, state `review` ([`../agents/05`](../agents/05-going-around.md) §4) |
| `tasks/turn.rs`, `tasks/brief.rs` | the row `⑂ <branch> (no task)`; on a leaf: `meets ⑂ <branch>` |
| `cli/task/read.rs`, `cli/task/you.rs` | `list` shows the rows; `adopt <branch> "<title>"` |
| golden `task-list-untasked.txt`, `task-adopt.txt` | |

Tests: a third worktree where the test edits `build_feed` and commits, with no `vnoc task` command ever run there: `list` has
the row, with `meets B.2`; B.2's brief says so; `adopt` makes a unit in `review` with one found leaf, and from then on flags are
computed against it; the main checkout edited by hand: no row (it is drift for the leaves, as before); a worktree that holds a
claim: no row; nothing changed since the last look: no source file is read.

Commit: `tasks TK17b: work with no task is read from the code, and can be adopted`

---

### TK18 Beats, quiet, check

| Files | What |
|---|---|
| `tasks/beat.rs` | `beat(store, leaf)`: touch `beats/<id>`, no lock, no `rev`; every agent's command beats; `quiet(claim, now, settings)`: no beat for `quiet.after`, with the fallback of the newest changed-time among the worktree's tracked and untracked files (`git.rs::status`); *its worktree is gone* |
| `tasks/turn.rs` | the quiet row, with what is not committed |
| `cli/task/read.rs` | `check`: every open situation, computed now, grouped by who it waits for; exit `1` when any is `you` or `confirm` |
| `tasks/store.rs`, `tasks/plan.rs` | **`store-edited`** ([`../agents/05`](../agents/05-going-around.md) §5): on load, a task whose stored state, claim or touches are not what its log leads to; *Keep the file* (a record is written that says so) · *Go back to the log* |
| golden `task-check.txt`, `.json` | |

Tests (the clock is given to the functions, never read inside them): a claim with a fresh beat is not quiet; an old beat and a file
changed a minute ago: not quiet; both old: quiet, in *Your turn* with *1 file not committed*; `quiet.after = "off"`: never; the
worktree removed: *its worktree is gone*; `check` lists a flag, a drift and a quiet claim, and exits `1`; a `task.toml` whose
`state` is changed by hand from `review` to `done`: `store-edited`, naming both; *Go back to the log* restores `review`.

Commit: `tasks TK18: beats and quiet; vnoc task check`

---

### TK19 Hooks, Claude Code first

Built from TK0 check 5's answers, not from [`../agents/01`](../agents/01-reaching-the-agent.md) §3 as it was first written. If a
hook there cannot do what that section says, the section is corrected first, in a `docs:` commit, and this step builds what is true.

| Files | What |
|---|---|
| `tasks/inbox.rs` | **the inbox** ([`../agents/01`](../agents/01-reaching-the-agent.md) §2), which the hooks deliver: `unread(here, logs) -> Vec<Message>` (records of the held tasks, by someone else, after the last `read`); `must_read(messages)`: `sent-back`, `stop`, **dropped** (the holder of a dropped task: story 2, F8), a change by someone else to the plan of the leaf in hand (its touches, its ripple, `plan.md`, by a hash kept in `here.toml` when it was taken), a rule that changed on a node or a task above it. Every `vnoc task` command also prints it first; a must-read not read makes the next write exit `3` (*read first*), and `show <id>` reads it |
| `tasks/act.rs`, `cli/task/you.rs` | `stop <id>`: a `stop` in the holder's inbox; its next write exits `3` with *hand it back*, and only `hand-back`, `finish` and `show` work |
| `tasks/hook.rs` | `handle(event, stdin_json, place) -> HookAnswer`, with no process and no clock inside: **session start** (the session's id and model into `here.toml`; the brief of the leaf in hand) · **after a tool** (a beat; a must-read message, once) · **before an edit** (is the file in the leaf's touches, or the rest of such a file; who else writes in it; by `left-the-plan`: a line, or a refusal) · **stop** (a leaf in hand with no finish, hand-back or ask since the claim: *do not stop*, once; the second time the core writes the handoff's read half) |
| `cli/task/work.rs` | `vnoc task hook <event>`: reads standard input, prints the answer in the agent's form; **any error of its own: nothing printed, exit `0`** |
| `agents.rs` | `plan_hooks`, beside `plan_permissions`: only when the user said yes; only V-NOC's own marked entries are ever added or replaced; a deny rule for writes under `.git/vnoc/` where the agent's program has such rules |
| `tasks/hook.rs`, `cli/task/work.rs` | **the guard** ([`../agents/05`](../agents/05-going-around.md) §6): `[tasks] guard`: watch · remind · hold, for the hook before an edit and for **git's own `pre-commit`**: `vnoc task hook pre-commit` (the staged files against the plan of the leaf in hand; a linked worktree with no task); `vnoc task guard install` \| `remove`: one marked line in the repository's hooks, what is there is kept; with `core.hooksPath` or husky it prints the line to add and writes nothing **[check]** in this step |
| `tests/agent.rs` | |

Tests: the inbox: a `send-back` by you is in front of the agent's next command and its next tool use, once, and `note` exits `3` until `show`; a `drop` of the leaf in hand: *dropped*, and its next write is refused; `stop`: only `hand-back`, `finish`, `show` work; `plan.md` of the leaf in hand edited by hand, and a rule above it edited: each a must-read; each event with the JSON recorded in TK0 check 5 as its input (kept in `tests/fixtures/hooks/`): the answer's exact form;
garbage on standard input: exit `0`, nothing printed; an edit of a file in the plan: nothing; outside it: the line; `stop` holding
a leaf: *do not stop* the first time, let through the second, and the log has a handoff with no words; install writes the hooks
only with the flag, and an install over the user's own hooks keeps them; `guard = "hold"`: a commit of a file outside the plan
is refused with the `touch` command to run; `remind`: the line is printed and the commit goes through; `watch`: nothing; a commit
from the main checkout is never held; `guard install` over an existing `pre-commit` keeps it and adds one line; with
`core.hooksPath` set it writes nothing and prints the line.

Commit: `tasks TK19: hooks for Claude Code: alive, told at once, never silent with a leaf in hand`

---

### TK19a The stories' runner, with branches

| Files | What |
|---|---|
| `crates/vnoc/tests/stories.rs` | the commands' mode learns `on = "<branch>"`, worktrees, *lands*, and *is brought in*: it runs `git` in the temp repository as the story says |
| `tests/stories/three-features-land.toml`, `.txt`; the rest of stories 1 and 2 | story 3, and the events of 1 and 2 that needed a second branch |

Tests: stories 1 to 3 print the same text on the model and through the commands, to their last event.

Commit: `tasks TK19a: stories with branches, worktrees and landings`

---

### TK20 The trial with two agents (stop 2)

No product change, except what the trial finds. Two worktrees of one copy of the Miniblog fixture, two agents at once:
A adds follows, B renames `Post.body`. Three runs, then one with B's unit as an experiment, then one where you commit a
change to `build_feed` on main while both work.

| Measured | |
|---|---|
| **flags** | F1 and F2 appear when B's plan is proposed, before B writes a line · under `balanced`, who proposed what, and whether the proposal was sensible (read by hand) · flags that were noise (you would have said *no effect* to all of them) |
| **drift** | the commit on main reaches both agents' briefs · what each answered · how long after the commit each was told: with hooks, and with the inbox alone |
| **as built** | for every finished leaf: as planned, not in the plan, not touched · against `git diff` read by hand: did as built miss or invent a node |
| **silence** | any run that ended with a leaf `doing` · what the stop hook did |
| **the experiment** | nothing of B's reached *Your turn* · `keep` woke both flags |
| **your side** | every time `vnoc task turn` was not enough and you opened a file of the store to understand something: that list is the first input to phase 3's screens |

One more run, for [`../model/03`](../model/03-needs-flags-experiments.md) §4: each of the two features also adds an API route, and
both must register it in one function. Measured: did both agents plan it as `adds` with the tie `list` · did either wait for the
other (it must not) · the merge leaf appeared when the first landed · who did the merge, and are both lines there · and one run
where you resolve the merge by hand, wrongly, to see `merge-lost`.

And once, by hand, before the first lands: `git merge-tree` between the two open branches. Count the conflicts it reports that no
flag had predicted. Near zero: the flags are enough. More: trial merges in `vnoc task check` become a step of their own (open
question Q8). The run is also story 3 with real agents: it is tagged and its talk counted, as in TK11.

**Stop 2 is reached when:** both flags are raised before the second agent's first write in every run · no finished leaf's as built
disagrees with `git diff` · the commit on main is told to both agents before their next write on that node · you have settled a
flag and passed a review using only `turn`, `show` and `built`.

After the last commit of the phase, once: the full suites ([`01-order.md`](01-order.md) §2).

Commits: `tasks TK20: the trial's fixes`, then `docs: 29: TK20's numbers; phase 2 as built; phase 3 written out`.

Next: [`05-phases-3-to-5.md`](05-phases-3-to-5.md)
