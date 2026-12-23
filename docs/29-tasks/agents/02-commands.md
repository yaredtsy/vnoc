# 29 · agents 02. The commands

```
commands
├── 1. the list                  the agent's · yours · both
├── 2. rules for all of them
├── 3. the brief                 show: one id, one screen
├── 4. the plan file             plan: a whole tree in one write
├── 5. the work verbs            next · note · touch · ask · answer · finish · hand-back
├── 6. your verbs                approve · send-back · pass · answer · keep · drop
├── 7. exit codes
└── 8. the skill
```

> **This file says the formats and commands as the code has them today.** The model was made smaller on 2026-12-19
> ([`../model/00`](../model/00-one-rule.md)): no `unit`, `step`, ripple or `type`; `description` in place of a write's `why`;
> documents with any names; kinds. The forms after it are in [`../build/06`](../build/06-the-one-rule-again.md) §4, and each of its
> steps (FR1 – FR8) changes this file together with the code: the tests read the examples here.

## 1. The list

`vnoc task <verb>`.

A time the core prints, in the text and on the screens, is said as how long ago (*just now*, *12 min ago*, *3 h ago*, then *yesterday* and the date, `1 Dec`). A due date is a day somebody wrote, and is printed as that day, the day first: `20 Dec`. `--json` keeps the UTC time as it is stored.

| Group | Command | Does | Phase |
|---|---|---|---|
| **read** (anyone) | `show <id>` | the brief (§3). `--size`: what it costs to read, by part and by source, and the documents it names and does not print. `--log`, `--docs` (every document that reaches it, in full, each with where it is from; its own are numbered in their order, `1.` first, the ones from above after them and not numbered; a page for people is named and never printed), `--json`. `--changes`: what changed in its words since the tasks under it were written. `--rules`: every rule it is told, in full, with where each is from. On a task with tasks under it: `--prompt`, the brief as a prompt to paste, with the whole commit message `finish` will say. Its MORE has the line that lists the commits that hold the task (§3) | 1 |
| | `list` | the tree: units; `<id>` for one level under it; `--all`; `--state ready`; `--mine` | 1 |
| | `turn` | *Your turn*: everything that waits for a person | 1 |
| | `kinds [--defaults]` | the kinds in force: each with its icon, its lines and the file it is from (`.vnoc/vnoc.toml`: every kind is there, the default ones too). `--defaults` is yours: it writes the six V-NOC starts a project with that the file does not have. `vnoc init` writes them into a new project | 1 |
| | `outline [<id>] [--depth n] [--nodes]` | the tree, as a plan draws it, from the top or from any task down: levels, keys, states, one line each (the title). `--nodes`: each leaf's write beside it, with a ghost marked | 1 |
| | `path <id> --to <id or address>` | the way from a task to a task or to a node: up to the lowest task above both, then down, one line a task (number, mark, title, state with progress and who holds it, description). `--to` is the task that has exactly that id (a task's number is refused, with its id, §2); else an address, when it has `::`, `/` or `.`, or is a node; else the start of an id. For a node the path ends at the leaf that creates it, else at the one leaf that changes it (several: no path, each with its state), and it says what is true: here, planned, finished and not in this checkout, or nobody plans it (of a node whose creator was dropped: *nobody plans it any more: 1.1.3 was to create it, and is dropped*; a creator that was deleted is named by its id, *and is deleted*) ([`../loop/1-context/2-the-graph.md`](../loop/1-context/2-the-graph.md) §2). `--json`. It writes nothing | 1 |
| | `check` | every open situation, computed now ([`../model/04`](../model/04-drift-and-as-built.md) §5). Exit `1` if any is `you` or `confirm` | 2 |
| | `config` | the settings table in force ([`../model/05`](../model/05-situations-and-settings.md) §3) | 2 |
| | `built <id>` | planned and as built | 2 |
| **the agent's** | `plan --file <f>\|-` | a whole tree, proposed (§4). `--under <draft>`: split one draft into its subtasks. `--experiment`, `--replace`, `--dry-run` | 1 |
| | `next [<id>]` | give me work: **start one leaf** and print its brief. Holding a task, the next ready leaf under it; holding nothing, the next ready leaf that nobody holds and that is assigned to nobody or to this agent's program, which it claims. In both, the leaf most others wait for first, then the plan's order; one handed back as `waiting` last. With a leaf started already it starts no other. `next <id>`: under that task. Never a question, and never what is assigned to someone else. Exit `1` when none was started. It says first what others changed (§1.2) | 1 |
| | `take <id> [--over]` | I take this task. A leaf: claimed and started. A task with tasks under it: claimed, all of it reserved, and **one** leaf of it started. A leaf under the task held: started too, with no second claim. `--over`: from the name that holds it, what it had started staying started. A leaf assigned to someone else, to the user too, is taken by its name, and the answer says so: *it is assigned to the user*. Taking a task above it never starts it, and a question is never started. `--as <name>` on both. It says first what others changed (§1.2) | 1 |
| | `note "<text>" [--ran "<command>" --got "<result>"] [--on <id>]` | a line in the log of the leaf in hand: what you will do, or what was just done and what came of it. `--on`: on any task, held or not. `--as <name>`, as on every command here | 1 |
| | `touch reads <node> --why "…"` | "I must also read this node": a read on the leaf in hand. A write found while working is a new leaf beside it (`add --changes <node>`), never a second write on the leaf | 1 |
| | `ask "<text>" --option "…" --option "…" --pick <n> --why "…"` | a question; the leaf needs you; go to `next`. In the first build it goes to you; once leads are built, to the lead above the leaf, who decides or passes it up ([`../model/07`](../model/07-plans-and-tasks.md) §4.5) | 1 |
| | `object "<why>"` | say no, once, to a change that was passed down to the leaf in hand. The lead or you decide | after stop 2 |
| | `lead <id>` | for the agent named as the lead of a task: its open jobs (a question or an objection on its way up; a change to pass down, from you or from an answer above), each with its thread and its command | after stop 2 |
| | `answer <q> up --why "…"` | a lead passes a question to the lead above. A lead that decides for a change makes it (`edit`, `add`, `pass-down <id> --for <q>`), and it comes down step by step to whoever it concerns. A no goes back down the path the question came up | after stop 2 |
| | `pass-down <id> --file <f>\|-` | the lead's answer to a change of `<id>`: for each open task under it, `still-right` with a why, or the change to its plan. One proposal, all or nothing | after stop 2 |
| | `finish [<id>] --changed "…" --left-out "…" --unexpected "…"` | run the check, write the finish note; the leaf is `done` (a state `review` is L3). With no id, the leaf in hand and nothing else; `finish <parent>`, everything left under a task held. Its answer says whether to commit now, and prints the message whole, on lines of its own, to be copied as it is: it ends with a blank line and `Task: <id>` ([`../model/04`](../model/04-drift-and-as-built.md) §6). `--json`: the same text, in `message`. `--nothing "<why>"`: its node needed no change. `--left-out "…" --as-task` (not built): a leaf is proposed for what is left. It says first what others changed (§1.2) | 1 |
| | `hand-back [<id>] --why <reason> --next "…" --tried "…" --watch-out "…"` | the leaf is ready again, with its branch. With no id, the leaf in hand: a claim on a parent stays. `hand-back <parent>` lets go of all of it. `--why too-big`: it becomes a draft again, to be split first ([`../model/08`](../model/08-done-and-wrong.md) §7). `--why waiting`: a need of the leaf is not met; the agent keeps what it holds | 1 |
| | `review <id>` | for the agent named in a review stage: the closing review as a brief. It ends with `pass <id> --why "…"` or `send-back <id> "<line>"`. Refused for the agent that built it ([`../model/08`](../model/08-done-and-wrong.md) §6) | after stop 2 |
| | `reopen <leaf> --why "…"` (`--replan --why-now "…"` · `--undo`) | go back to a finished leaf of the unit in hand: a new round ([`../model/08`](../model/08-done-and-wrong.md) §4) | 1 |
| | `answer <q> <option> --why "…"` | **the one way to answer anything the core asks** ([`../model/05`](../model/05-situations-and-settings.md) §6): a meeting (`first <id>` · `at-merge` · `no-effect`; the record keeps `a-first` or `b-first`, [`../storage/02`](../storage/02-the-files.md) §5), a drift (`still-right` · `replanned`), where a merge leaf goes (`now` · `at-the-end` · `not-now`), code on another branch (`take` · `wait`), a check of the plan (`ok`). The settings table says whether an agent's answer counts, is a proposal, or is a note | 2 |
| | `wait [--timeout <s>]` | block until there is something | 4 |
| | `hook <event>` | for the agent's program, not for the model ([`01`](01-reaching-the-agent.md) §3, [`../loop/3-agent/3-hooks.md`](../loop/3-agent/3-hooks.md)): `session-start` · `prompt` · `edited` · `stop` · `pre-compact`, with the event's JSON on standard input. It changes no state and no claim, prints nothing in a project with no store, and never exits `2` for an error of its own (§1.1) | 1 |
| **yours** | `add "<title>" [--under <id>] [--description "…"] [--creates\|--changes\|… <node>]` | one task by hand. A top task (no `--under`) needs its `--description`. `--node-kind` says what a new node is, so it goes with `--creates` and is refused without it | 1 |
| | `edit <id>` | title, `--description`, plan, `--doc <name> [--file <from>] [--always [true|false]] [--at <n>] [--remove]` (one of its documents: a file of its folder, with any name, written whole, marked `always`, put at place `n` of its own documents (`1` is first, the others move down; `show --docs` numbers them), or taken away; an agent may use each), check, kind, labels, `--due <date>` (`none` removes it), `--assigned <you|name|none>` (who does it), `--no-code <true|false>`, `--review <true|false|none>` and `--branch <name|none>` (the two lines of [`../model/00`](../model/00-one-rule.md) §4; `false` under a task that is reviewed says this one is not), `--reviewer` (the stages of its review); a read's why (`--why --touch <n>`); `--node <new address>` for a node not built yet: whoever reads it follows. Run by an agent, on a task under what it holds: `--node` is a proposal (`renamed`), and so are a title and a description (`replanned`), except on a task that is still proposed or a draft, which is edited at once; the other lines are made at once, and the answer says which were which. On a task it does not hold, a new name or new words are refused ([`../model/05`](../model/05-situations-and-settings.md) §2). `--node` is made with no other flag but `--why` (and `--as`, `--json`): with another the command is refused, the flags named, with a line for the name and one for the rest. `--touch` needs `--why`. An edit that only proposes does not print what each leaf is told. **An edit is checked for the touches it changes** (a new or a changed one, as `plan` checks it), not for one that was there and stays: a node that has left the code, or whose creator was dropped, stops no due date and no new words | 1 |
| | `move <id> --under <id>\|--before <id>\|--after <id>` | | 1 |
| | `approve <id> [--without <id>…]` | a proposed plan becomes todo | 1 |
| | `send-back <id> "<line>"` | say no (§6). Works on any leaf that has not landed, passed or not | 1 |
| | `pass <id>` | a reviewed leaf is done. On a unit: the closing review, which passes every leaf of it not passed yet | 1 |
| | `answer <id> yes` · `answer <id> no --why "…"` (`--of renamed\|replanned`) | your answer to an agent's proposal on a task: a new name, or new words ([`../model/05`](../model/05-situations-and-settings.md) §6). The only answers built so far | 1 |
| | `answer <id or q> [<option>\|--text "…"]` | the same verb, yours: answer an agent's question · close a leaf that writes no code (a question, a thing done by hand) · answer a situation that is yours · with no option: take the agent's proposed pick · `--reopen "<why>"`: open again what an agent decided | 1 |
| | `give <id> --to <name>` | hand a task to a named agent | 1 |
| | `stop <id>` | ask its holder to hand back | 1 |
| | `need <id> --on <id> --why "…"` · `--remove` | a need by hand. An agent may add one between leaves of the unit it holds. `--remove` also takes away a need on a task that is nowhere, its id given whole (a start of it names nothing): how the wait on a deleted task is ended. A new need on such an id is refused | 1 |
| | `drop <id> "<why>"` · `keep <id>` | call a task off; keep an experiment | 1 · 2 |
| | `delete <id>` · `restore <entry>` | to the trash and back: any task, with what is under it. It says who waits for what goes, as `drop` does (*Waiting on it:*, a line each), and then the line that puts it back. **A deleted task stands as a dropped one**: a leaf that needs it, or reads what it was to create, waits, and its brief says *WAITS FOR `145t  the colour  (deleted, nobody has it)`*; `take`, `next` and `finish` use the same words. The `[[need]]` line stays in the file, so `restore` makes it as before; `need … --remove` ends the wait. A delete is no damage: `list` names no problem of the files for it | 1 |
| | `export [<id>]` · `import <file>` | the plan, or one task with what is under it, as one file | 1 |
| | `start <unit>` · `run <id>` | a worktree for a unit; start an agent ([`03`](03-agent-and-model.md)) | 4 |

### 1.1 `hook <event>`

The program sends its JSON on standard input: `session_id`, `cwd`, and `source` at `session-start`, `stop_hook_active` at `stop`. The session is that id, the folder that `cwd`. **Standard output is what the agent reads**: nothing else is written there, and with nothing to say not one byte.

| Event | Says |
|---|---|
| `session-start`, a leaf started | (after the news, §1.2) that leaf's brief, cut to what is left of 10,000 characters; with no driver to make it, *you have started 2.3 add_comment: `vnoc task show k8c2`*. Two started: that line for each |
| `session-start`, a task held and nothing started | *you hold 2 add comment · 5 leaves, 2 done · nothing is started: `vnoc task next`* |
| `session-start`, nothing held | *no task in hand: `vnoc task next`*; a line for each task another holds (at most ten, the ones that moved last first, then the count and `vnoc task list --all`): *2 add comment · claude-A · 2.3 add_comment is started · last moved 12 min ago · `vnoc task take k8c2 --over` goes on with it*, one you hold saying *held by the user* and no command; *asked for something that has no task: add one first* |
| `prompt` | the news (§1.2), and nothing else; with none, not one byte |
| `edited` | nothing: it touches the beat of the task held ([`../storage/02`](../storage/02-the-files.md) §5) |
| `stop` | nothing. With `stop = "remind"` and a leaf started: once for a leaf in a session, the question about it on **standard error**, and exit `2`, which is where the program reads it |
| `pre-compact` | what the summary must keep: the ids of the started leaf and of the task held, and the notes this session wrote, the newest first, under 10,000 characters. Holding nothing: nothing |

The switches, in `.vnoc/vnoc.toml` `[tasks.hooks]` and nearer in this clone's `settings.toml` `[hooks]`: `session-start`, `prompt`, `edited`, `pre-compact` are `"on"` (built in) or `"off"`; `stop` is `"off"` (built in) or `"remind"`. Another value is a problem, said where the settings' problems are and never by the hook. An error of the hook's own (JSON it cannot read, a store it cannot read, a lock it does not get, an event it does not know) is exit `1` and one line on standard error.

### 1.2 What others changed

A session is told every change somebody else makes inside the part it holds, **once**, before anything else: at `prompt`, at `session-start`, and by `next`, `take` and `finish`, which print the same lines first and then a blank line, a refused command too (`--json`: `news`, a list of lines, absent when there is nothing). No answer is asked for. With `prompt = "off"` it is said by the next of the others.

| Changed, by someone else | The line |
|---|---|
| the leaf it started was dropped, deleted or taken over | first: *2.1 save_like, which you started, was dropped by the user: "<why>". Stop work on it* |
| the task it holds was dropped, deleted or taken over | *2 add comment, which you held, was taken over by ben. You hold nothing: `vnoc task next`*; ended in another way: *was finished by*, *was handed back by*, *was let go by* |
| a task added, or moved in | *new under 2, by the user: 2.4 clean_text: `vnoc task show m3p7`* |
| moved out | *2.5 list_comments is not under 2 any more: the user moved it under 5* (*to the top*) |
| dropped, or deleted | *2.5 list_comments was dropped by the user: "<why>"* · *… was deleted by the user* |
| approved | *2.4 clean_text was approved by the user: `vnoc task show m3p7`*. Several: *3 tasks under 2 were approved by the user: …*. A tree approved together is one thing |
| the answer to a proposal | *2.4 clean_text: your new description was refused by the user: "<why>"* · *… your new title was accepted by the user*: what was proposed (a title, a description, a name), and what became of it. *claude-A's new title …* when another agent proposed it. `show --log` keeps its own words |
| anything else in a task's log | *2.4 clean_text, by the user: description was "…", now "…": `vnoc task show m3p7`*: the words `show --log` has (a note: its text), on one line, cut at 160 characters |

One line for each kind and each who: several tasks give the count, the first five and `vnoc task outline <the task held>`; several entries on one task, *3 changes on 2.4 clean_text, by the user: `vnoc task show m3p7 --log`*. A tree that came or went together is one thing: *2.5 comments and 3 under it were dropped by …*. **Never told:** what the name wrote itself, what `vnoc` wrote alone, `seen` and `read`. *you, through claude* is the user. A name is told nothing the first time, and nothing of a part it has just taken. The hooks' news is cut to 8,000 characters, with the count of the lines left and the command that shows them. What was told is kept in `news/` ([`../storage/02`](../storage/02-the-files.md) §5): a hook writes it before it prints, and a command whose file cannot be written goes on.

**Quiet.** A task an agent holds, and the leaf it has started under it, say *quiet 40 min* when nothing was heard of it for 10 minutes: no record of its holder and no beat. On the rows, the cards, the panel and `list`. A leaf that is only reserved is never quiet, and neither is a task you hold.

## 2. Rules for all of them

| Rule | Why |
|---|---|
| **a command with no id means the started leaf** under what this session's name holds: `note`, `touch`, `finish`, `hand-back`, `ask` | an agent types the least possible; and cannot write to a leaf it does not hold |
| **with nothing started, it is refused, and writes nothing.** With leaves left under the task held, the one line offered is `vnoc task next`. With nothing left under it, it is the line that closes the part: `vnoc task finish <the task held>`, or `hand-back` when none of it was done. Never with the words that were typed | the words of one leaf would close the whole part |
| **in an answer, *you* is who reads it.** To an agent the user is *the user*, in every command's answer and refusal: *assigned the user*, *waits for the user's yes*, *needs the user*, *nothing waits for the user*. To the user, and on the screens, the same lines say *you*. `--json` and `show --log` keep the stored words | an agent that reads *assigned you* takes it for itself |
| **`<id>` is a task's id, never its number.** The start of an id is enough when one task has it. A text that is the number of a task, and no task's exact id, is refused by every command, `--to`, `--under`, `--on`, `--before`, `--after` and `--without` too, with the id: *1 is a number, and numbers move: Add likes is `w6j1`*. Nothing is written | numbers move when the plan does, and a number can also be the start of another task's id: a wrong `drop` or `delete` is worse than one more line |
| **held is not started.** A claim (`[claim]`) is on any task and reserves everything under it: its leaves stay `todo`, *reserved*, ready for the holder only. A started leaf is `doing`. `next` and `take` write the claim and start one leaf, under the store's lock, from the plan read there | two sessions never get one leaf |
| **one claim for a name**, you too, and one or none on any path from the top to a leaf | one way through the code |
| every command prints the inbox first ([`01`](01-reaching-the-agent.md) §2), from TK19, with the hooks | |
| **a text that breaks a rule is refused when it is written, with every reason at once** (tours D9) | the agent is in a loop with a shell: it reads the refusal and sends it again |
| `--json` on every command, with `"schema": 1` | as the rest of `vnoc` |
| long texts come from a file or standard input: `--body-file <f>\|-` wherever a `"<text>"` is | an agent's quoting breaks on the third backtick |
| a refusal names the command that would work | *errors that teach* (21.02 §4) |
| an agent writes only on a task its name holds, plus `plan`, `ask` and `note --on <id>` anywhere | it cannot write to a leaf it does not hold |
| **yours are not on the agent's allow list** (D22). The list written by `vnoc agent install` has the *read* and *agent's* groups by name. One of yours, run by an agent, makes its tool ask you | your click, by the tool that already asks you things |
| a command of yours run inside an agent's session (the program's own environment says so: Claude Code sets `CLAUDECODE`) is logged `by: "you, through <agent>"` | when you did say yes to the prompt, the log still shows how it came |
| **who a command is by** ([`../storage/02`](../storage/02-the-files.md) §6): `--as` or `VNOC_AGENT` · a known agent program · a terminal is you · else **not known**: treated as an agent, and what only you may do is refused with *run it again with `--as you`* | when it cannot tell, it gives the lesser power |
| **`plan` by you** is approved as written (`your-plan`, default `off`); **by an agent** or by a writer not known, it comes out proposed | your act is your approval; an agent's plan waits for a yes |

## 3. The brief

`vnoc task show <id>`, and what `next` prints. A leaf of the likes plan, as printed (the ids are the tests' own):

```
 1.1.3  + count_likes                               id k1b3 · ready
 PATH        Miniblog           a small blog: posts, comments and a feed
             › 1 Add likes      people can like a post, and see how many likes it has
             › 1.1 Store likes  where a like lives, and how it is counted
 assigned claude (from 1 Add likes)
 review (kind feature of 1 Add likes)

 HANDOFF     next: write test_count_likes first · tried: a SQL count: the store is a dictionary · watch out: a post that does not exist · out-of-context claude-B · 1 h ago
 WRITE       + blog/store/likes.py::count_likes     how many likes a post has, zero when it has none
             + `blog/store/likes.py` does not exist yet: create it if it is not there
 LEAVE       everything else. A node you find you must change is a leaf of its own: vnoc task add "<title>" --under k1b0 --changes <node>
 DOCUMENTS   plan.md                   Count the likes of one post. A post that has none has zero, not an error.   ← this task
 CONTEXT     · blog/models/like.py::Like     what a like holds · planned by 1.1.1 (Add likes › Store likes) · review
             · blog/store/base.py::Store     the store's own shape, to follow · here
                   notes: "put returns the id" · "Why a dictionary"     vnoc show blog/store/base.py::Store
 RULES       blog                      Tests live in tests/, one file per part.
                                       One folder per part of the blog.   ← a note on blog: Layout
             blog/store                A store is a class with put, get and all.
                                       Nothing outside blog/store/ reads the dictionary.   ← a note on blog/store: Stores
 SKILLS      store-contract  from the rules of blog/store
 DOCUMENTS   rules.md                  stage files by path
                                       never touch tests/snapshots by hand   ← from Miniblog · always
             rules.md                  a like is never deleted by a post's author   ← from 1 Add likes · always
             docs/style.md  how every part of the blog is written   ← from 1 Add likes
 BESIDE      1.1.1 + Like  review    1.1.2 + save_like  doing
 MORE        vnoc task show k1b3 --log · --docs · --rules
             vnoc task path k1b3 --to <task or node>
             vnoc task show k1b0
             in the commit of 1.1 Store likes: git log --grep '^Task: k1b0$'
 size        604 tokens (est.) · path 59 · task 195 · context 78 · from above 200 · beside 16 · more 56
```

A leaf whose parent another name has taken over, on two of its lines:

```
             › 1.1 Store likes  where a like lives, and how it is counted · held by claude-C · 0 of 3 done
 claude-B started this 2 h ago and did not finish it: look at what is written before you write
```

The order is the seven parts', from the general to the specific ([`../loop/1-context/1-the-brief.md`](../loop/1-context/1-the-brief.md) §2), under the labels of their blocks. The last line says the size: tokens estimated, the characters of the part as printed divided by four; the total is the sum of the parts. `--size` counts each part by source. `--json` gives the parts, their lines, and each line's source and size.

| Part | Its blocks |
|---|---|
| **path** | **PATH**: every task above, the top first, with its number, its title, its own description (the first line, `…` when there is more), and *held by claude-B · 2 of 5 done* when the claim is on it |
| **task** | the head; `due`, `assigned` and the other lines of the task; *proposed:*; the line of a leaf somebody else started; SENT BACK · HANDOFF · RENAMED; DESCRIPTION; WRITE or UNDER IT; LEAVE; CHECK; WAITS FOR; MEETS; its own DOCUMENTS |
| **context** | **CONTEXT** |
| **from above** | INSTRUCTIONS · RULES · SKILLS · the DOCUMENTS of the tasks above |
| **beside** | **BESIDE**: the other tasks under the same parent, but the dropped ones. Up to 12, each with its number, mark, title and state; more, the counts by state and `vnoc task outline <parent>` |
| **more** | **MORE**: the commands for one level more. The last is git's, and V-NOC does not run it: `git log --grep '^Task: <id>$'` lists the commits of the task, on the current branch. A task with no `commit` of its own (or its kind's) is in the commit of the nearest task above that has one: the line is that task's, and names it (*in the commit of 1.1 Store likes: …*). None above either: no line |

| Block | Is |
|---|---|
| SENT BACK | only when you sent it back: your line ([`../model/05`](../model/05-situations-and-settings.md) §5) |
| RENAMED | *since planned:* a node it was planned against has another name now ([`../model/04`](../model/04-drift-and-as-built.md) §3) |
| the line of a leaf somebody else started | the leaf is `doing`, and the name that started it is not the one that holds it now: *claude-A started this 12 min ago and did not finish it: look at what is written before you write*. It goes with the new holder's first note on the leaf |
| the head's `assigned` and `no-code` lines | `assigned claude (from 1 Add likes)` and `no-code (from 1.2 Research)`: one line each under PATH, only when the task or one above it says it (to an agent, a task of yours is `assigned the user`) (`no-code` only when it is `true`); *(from …)* names the task above that says it. In the panel they are two of its Fields ([`../model/00`](../model/00-one-rule.md) §7) |
| the head's `due` line | `due 2026-12-20, from Add likes`, and `· late` or `· due soon`: one line under PATH, only when the task or one above it has a date ([`../storage/02`](../storage/02-the-files.md) §2) |
| DESCRIPTION | only the task's own, and only when it writes nothing: a task that writes says it on its WRITE line. A description from above is in PATH, once |
| WRITE's second lines | the node's notes by title, with the command that reads it; rest of file ([`../model/02`](../model/02-ghosts-and-new-code.md) §3); *"`blog/store/likes.py` does not exist yet: create it if it is not there"* for each implied file or folder the write sits in, the outermost first |
| CONTEXT | each node it must read, **with why**, then where the node is, then that node's notes by title ([`../model/09`](../model/09-context-rules-skills.md) §2). Where it is, in the words `path` uses: *here* · *planned by 1.1.2 (Add likes › Store likes) · ready · you wait for it* · *1.1.2 finished it, and it is not in this checkout* · *nobody plans it* · *nobody plans it any more: 1.1.3 was to create it, and is dropped* (the wait stays under WAITS FOR; a deleted creator the same, by its id, *and is deleted*) |
| RULES · SKILLS | the rules of the nodes it writes and of every folder above them (notes tagged `rule`); the skills they name. Each line with where it is from; past 40 lines, one line per source ([`../model/09`](../model/09-context-rules-skills.md) §6) |
| DOCUMENTS | the task's own files, in their order (the `[[doc]]` lines as they are written, then every `.md` file and `.html` page of its folder that has no line: pages first, then `plan.md`, then by name; an `.html` file is a page for people: named, with *a page for people: open it on screen*, never printed, and not one of the 40 lines), then, further down, the files marked `always` on the tasks above it, the top first, each with where it is from: **40 lines in all**, and past that each file is one line with its length and `vnoc task show <id> --docs`. A `path`, a `url` and a file of a task above that a pointer names are named, with their why, and never printed. The rules of one piece of work are such a file ([`../model/07`](../model/07-plans-and-tasks.md) §4.4, [`../model/09`](../model/09-context-rules-skills.md) §4) |

A waiting leaf's brief says what it waits for and who has that. A parent's brief has its children as rows in place of a write, and its check.
Never more than one level: `MORE` says what to ask next (*reveal on demand*). `take` and `next` give the leaf that is started, never the
parent with every leaf in it.

**A brief that is cut.** A hook's program cuts what it says past its own limit, so there the brief is given whole under 10,000 characters, and
over it whole parts are left out, each with one line and its command: BESIDE, from above, CONTEXT, PATH. Then of the task's part its own
documents, MEETS, WAITS FOR, CHECK and LEAVE. The head, the notices, DESCRIPTION, WRITE and UNDER IT are never left out: a line of them that is
too long is cut inside, and the block says so. It is a function of the core with no command of its own; the hook of commit 8 is its first user.

**Not built.** FOR YOU and the messages kept in TASK (L3); CHANGED SINCE PLANNED with its question (drift); where a node is on another branch,
and the command that takes it from there ([`../model/03`](../model/03-needs-flags-experiments.md) §1); what the settings table lets an agent do
about a meeting; EXPECTED, on the job of splitting a draft (each node that tasks elsewhere read `from` this draft, with the reader and its
why); LEARNED, what tasks beside it called unexpected when they closed ([`../model/07`](../model/07-plans-and-tasks.md) §4.5); and a merge
leaf's own shape ([`../model/03`](../model/03-needs-flags-experiments.md) §4).

## 4. The plan file

`vnoc task plan --file plan.toml`. One file, one write: all of it becomes tasks, or none of it does. **A TOML syntax error is reported
with its line, and reading stops there; every reason after that (a key, an `under`, a rule) is printed at once.**
The form is a flat list of `[[task]]` tables with keys the agent makes up; `under` names the key of the task it hangs on:

```toml
[[task]]
key         = "unit"
title       = "Add discount codes"
description = "a code typed at checkout takes a percentage off the total"
kind        = "feature"
due         = "2026-12-20"
check       = "pytest"
plan        = '''
A code typed at checkout takes a percentage off the total. Unknown codes are refused before stock is reserved.
'''

[[task.doc]]
name   = "conventions.md"                  # a file in this task's folder, with the words of `text`; any name
always = true                              # it reaches everything under the task: the rules of one piece of work are such a file
text   = '''
Stage files by path. Do not touch the payment provider's sandbox.
'''

[[task.doc]]
name = "discount-flow.html"                # an `.html` name is a page for people: a file of the folder like any other, named in the brief and never printed; on screen, Open shows it in a tab
text = '''
<!doctype html><title>Discount flow</title><p>A code goes from the checkout to the store, and the total comes back.</p>
'''

[[task.doc]]
path = "docs/payments/webhooks.md"         # a file of the repository: named in the brief with its why, never printed
why  = "the events we must handle, and their order"

[[task]]
key         = "store"
under       = "unit"
title       = "Store and look up codes"
description = "where a code lives, and how one is looked up"

[[task]]
key         = "discount"
under       = "store"
creates     = "app/discounts.py::Discount"
node-kind   = "class"
description = "a code and the percentage it takes off"

[[task]]
key         = "find"
under       = "store"
creates     = "app/discounts.py::find_discount"
node-kind   = "function"
description = "look a code up; None when it is not known"

[[task.reads]]
node = "app/discounts.py::Discount"
why  = "what a discount holds"

[[task]]
key         = "refuse"
under       = "unit"
changes     = "app/checkout.py::checkout_order"
description = "refuse an unknown code before reserving stock"
check       = "pytest tests/test_checkout.py"
plan        = "An unknown code is a ValueError, like out of stock: nothing is reserved, nothing is charged."

[[task.reads]]
node = "app/discounts.py::find_discount"
why  = "to look the code up"

[[task]]
key         = "tests"
under       = "unit"
title       = "update the tests"
description = "the tests of checkout cover an unknown code"

[[task]]
under   = "tests"
changes = "tests/test_checkout.py::test_checkout"

[[task]]
under       = "tests"
changes     = "tests/test_refunds.py::test_refund"
description = "a refund is checked against the same unknown code"

[[task]]
key         = "router"
under       = "unit"
creates     = "app/api/discounts.py::discounts_router"
node-kind   = "function"
description = "GET /discounts/<code>: is this code known"

[[task]]
under       = "unit"
adds        = "app/api/app.py::create_app"
description = "register the discounts router"
```

A read is a `[[task.reads]]` table, written after its `[[task]]`, because an inline table (`{ … }`) must stay on one line and a long `why`
wraps. The inline spelling (`reads = [ { node = "…", why = "…" } ]`) is read too, and gives the same tasks. **A side effect is a task**
([`../model/01`](../model/01-task-and-touch.md) §4): one leaf for each write, under a plain parent that says what they are (as `tests` above);
more than five is said (`wide`), never refused. A `[[task]]` that nothing hangs under needs no `key`.

**The same plan sent twice** (an agent retries after a timeout: [`../model/06`](../model/06-edge-cases.md) E11): a file that gives the same
tasks as a unit still *proposed* writes nothing, and the answer says so, so that the agent goes on or changes it. Exit `0`; `--json` has
`{"already": "k1a0", "tasks": 5}`:

```
already proposed: likes (k1a0), the same 5 tasks. Nothing written.
  it waits for the user's approval: vnoc task turn
  to change it:  vnoc task plan --replace k1a0 --file <file>
  to see it:     vnoc task show k1a0
```

*TK0 check 6, what is built:* `tasks_checks planfile` reads this form and a nested JSON one (not the product's), refuses an unknown key, an `under` that names no earlier key, a leaf with two writes or no `why`, a file TOML or JSON itself refuses (a duplicate key, a trailing comma), and counts files that parse, tasks with a wrong or missing field, leaves with more than one write, and the words of each `why`. Run on this plan's example, inline-spelled, and on the same plan nested, both read as the same six tasks with the same whys. What agents write the first time is measured at TK11 (`build/03`), with real agents.

| Rule | Why |
|---|---|
| a task with `creates` / `changes` / `adds` / `removes` is a leaf; one with children has none of them | |
| `description = "…"` on any task: one line, at most 120 characters, what the task does. A leaf's is what it does to its node: after the role's word and the node's name are dropped, at least three words are left. A task with none has the one of the nearest task above it; **a top task has its own, or the plan is refused**. A write has no `why`: a `why` on a `[[task]]` is refused with *say it as the task's `description`* | [`../model/01`](../model/01-task-and-touch.md) §3 |
| a `removes` is a leaf like any other: nothing waits for it, it waits for nothing, and nothing checks what still uses the node (the check on the parent shows a caller left behind). Clean-up (a helper nothing else used, a test) is a `removes` leaf of its own | [`../model/01`](../model/01-task-and-touch.md) §3 |
| **a side effect is a leaf**: *update all callers* is a plain parent, and each caller a leaf under it; more than five is said (`wide`), never refused. **The users are yours to find**: `vnoc grep <word> --names` lists every node that names a word; leave out the ones that only look the same | [`../model/01`](../model/01-task-and-touch.md) §4 |
| `plan = "…"` is the text of the task's `plan.md`. A `[[task.doc]]` is one of three: **`name` and `text`** (a file in the task's folder, with any name), **`path`** (a file of the repository) or **`url`** (a page outside it); it may have `why`, `always = true` (it reaches everything under the task), and a `name` for a `path` or a `url` (what a `docs = ["…"]` pointer calls it). A name that ends in `.html` is **a page for people**: it is written as any file is, a brief names it (*a page for people: open it on screen*) and never prints it, and `show --docs` does the same; a `path` that ends in `.html` is one too. A name with a folder in it, a text that is empty, and two texts for one file are refused. A key the form does not have, `rules` too, is an unknown key | [`../model/07`](../model/07-plans-and-tasks.md) §4.4 |
| the order of the file is the order of the plan | `place` is made from it |
| each read has a `node` and a `why`: the why is required. A read is the one touch that has a why | a context node says what it is needed for |
| `kind` on a task is your word for it (feature, bug): its table in `.vnoc/vnoc.toml` brings an icon, an instruction (the brief's INSTRUCTIONS, each with its source) and lines. What a `creates` makes is `node-kind`: `function` · `class` · `file` · `folder` | one key, one meaning |
| the marks: `commit = "<message>"`, `review = true` and `branch = "<name>"` on any task ([`../model/00`](../model/00-one-rule.md) §4); `review` and `branch` hold for what is under the task, the nearest wins, and a kind may bring `review`. The brief and the panel show them; **`plan`'s answer says once when nothing in the plan is reviewed, and once when nothing in it commits** (*nothing here commits*: no `commit` on a task, its kind or a task above it). A key the form does not have, `unit` and `step` too, is an unknown key | |
| `no-code = true` on any task: it writes no code, and nothing under it does; a write under it is refused. With `options = […]` it is a question: `options` needs `no-code`, its own or from above. `assigned = "you"` or an agent's name says who does it; the nearest wins, and *Your turn* has a ready task assigned to you. A leaf with no write and no `no-code` is a draft | [`../model/07`](../model/07-plans-and-tasks.md) §4.2, [`../model/00`](../model/00-one-rule.md) §7 |
| **a question the plan can answer, it answers**: `ok = { <name> = "<why>" }` on a task. For `similar`, and for `wide` and `single` on a parent (below) | one key for every check of a plan, in place of one key each |
| **how many children**: `children = { min = 2, max = 5 }` (either alone) or `children = "any"` on any task, and in a kind's table; each side is the nearest line's that says it, and a line holds for what is under the task: `{ max = 9 }` has the least of the line under it, and `"any"` says no limit on both sides; `[tasks] children` in `.vnoc/vnoc.toml` and in the clone's `settings.toml` are what it falls back to, and two to five is built in. **`plan`'s answer names each parent it touches that is outside its limit, and never refuses**: `wide` (*7 children under Miniblog: group them*) and `single`, anything under the least (*1 child under X: is it a split?*, *2 children under X: the limit is 3–5*). A draft counts as a child and a dropped task does not. `ok = { wide = "<why>" }` (or `single`) on the parent answers it, and the answer prints it as answered. | a list of twenty is hard to read; the mark is said, and the person decides ([`../model/00`](../model/00-one-rule.md) §2) |
| a read of a node that nothing creates yet says who will: `{ node, why, from = "<key or id of a draft>" }` | a need on that draft, which moves down when it is split ([`../model/03`](../model/03-needs-flags-experiments.md) §1). Without `from` it is refused, with the drafts that could |
| `needs = ["<key>"]` for a need the touches do not give | most are computed and need no line |
| `due = "YYYY-MM-DD"` on any task: when it must be done ([`../storage/02`](../storage/02-the-files.md) §2). It is approved with the plan; after that only you change it | a date is yours: the agent writes the one you gave |
| a key V-NOC does not know is **refused** (Vercel's rule) | a misspelled `chnages` must not become a task that touches nothing |
| it arrives `proposed`, under the name of whoever ran it | |
| **the answer** lists, for every task: its id · its number · ghosts made · needs computed · flags it would raise · `similar` to answer ([`../model/02`](../model/02-ghosts-and-new-code.md) §5) · for a `changes` or `removes`: **in how many other nodes its node is named, and how many of them a leaf of the plan changes** · a leaf **a task elsewhere in the plan waits for** that has no commit point of its own · and **NEW FOLDERS AND FILES**: drawn as a tree, each with its line and the leaves that wait for it; one that no task creates says *no task of its own* and lists the leaves that write into it ([`../model/02`](../model/02-ghosts-and-new-code.md) §2). The core adds no task | the agent sees what its plan does before you do, and can fix it |
| `--dry-run` prints that answer and writes nothing | |
| `--replace <task>` puts a new tree in the place of a proposed task (one that was sent back). Refused once any of it was approved: then tasks are added, edited and dropped one by one | an approved plan is not swapped under an agent that works on it |
| `--under <id> --replace` plans again the part under a task that nobody has started: what is doing, in review or done is kept, and the answer is the difference node by node. On an approved plan it is a `plan-change` | a part of a plan that was wrong is planned again where it is wrong ([`../model/07`](../model/07-plans-and-tasks.md) §4.1) |

## 5. The work verbs

```
 plan ─▶ (you approve) ─▶ next ─▶ note ─▶ work ─▶ note … ─┬─▶ finish ────▶ (you pass, or send back) ─▶ next
                            ▲                             ├─▶ ask ───────▶ (you answer) ──────────────┐
                            │                             └─▶ hand-back ─▶ (anyone: next)             │
                            └─────────────────────────────────────────────────────────────────────────┘
```

| Verb | Refused when | Writes |
|---|---|---|
| `next [<id>]` | nothing is started when: one is started already (it asks whether it is done); nothing is ready (it says what waits, and for what); nothing open is left under the task held (it says `finish` it, or `hand-back` when none was done). Exit `1` | when it holds nothing: the claim on the leaf, a `claim` record. The leaf `todo → doing`, a `state` record. A session's first: its name |
| `take <id> [--over]` | the task is proposed, a draft, done or dropped, or has nothing open; another name holds it, or part of it, or a task above (the refusal names the `--over` line); this name holds another task; it is a question: it is answered, never started | the claim on `<id>` and a `claim` record, unless the name holds it or a task above it; one leaf `todo → doing`. `--over`: first a `release` (`taken-over`) and a `handoff` with no words for the old holder |
| `note` | with no `--on`: no leaf started, or two (the refusal has a line for each). A message that must be read first (not built) | one record, a beat |
| `touch` | the node is not found (and the role is not `creates`); the `why` is missing or empty of meaning | the touch, a `touch` record; flags are computed at once and printed |
| `ask` | fewer than two options; no pick | an `ask` record. The leaf *needs you* |
| `finish [<id>]` | with no id: no leaf started, or two. With one: the name does not hold it, or it is done, dropped, proposed or a draft; a question; a task with no code assigned to another, that this name did not start (you are not refused for that). Neither `--changed` nor `--nothing`, or both. Never for a check that fails or a need that is not met: both are said. No check runs for a refused command | each leaf's check, then each closing parent's, with no lock held; then a `finish` record with the check's result and `done`; on a parent that closes, a `finish` record by `vnoc`; the claim on a closed task is let go (`release`, `finish`). No commit of git is read or made. As built computed and kept: L2 |
| `hand-back [<id>]` | `why` not one of five (`out-of-context` · `out-of-time` · `stopped` · `too-big` · `waiting`; `taken-over` is written by `take --over`); `next` missing (but for `waiting`); with no id, no leaf started, or two; nobody holds what was named, or another does; `too-big` on a task with subtasks | a `handoff` record; state `todo`, or `draft` for `too-big`, its write then its scope (`about`). The claim goes when it is on what was handed back; a claim on a parent stays, and `next` gives the next ready leaf |

## 6. Your verbs

Each is one record, `by: "you"`.

| Verb | On | Effect |
|---|---|---|
| `approve` | **any task**: what is proposed under it. A task in the middle of a proposed plan is approved alone, and what is above it stays proposed | it and everything under it that is proposed becomes `todo`. `--without <id>` drops those first |
| `send-back` | a proposed task · a leaf in review (a proposed title, description or name: `answer <id> no`, and a refused `send-back` of an approved task names it) | [`../model/05`](../model/05-situations-and-settings.md) §5. The line is required |
| `pass` | a leaf in review, or any task above it that has closed. By an agent: refused in the first build. Once an agent's stage is built: only at a stage `by = "agent"` of the task's `[[reviewer]]`, with a why, and never by the agent that finished it or anything under it | `done`; a `passed` record with each node's hash. On a parent it passes everything under it that is not passed yet |
| `answer` | a question | the leaf is ready again; whoever takes it reads the answer first |
| `answer` | a question: an agent's, the core's, a leaf that is one | an `answer` record; it is kept |
| `answer <id> yes\|no` | a task with a proposal that waits (`renamed`, `replanned`) | yes: the change is made as your own, with an `answer` record and who had proposed it. No: nothing changes, and a `sent-back` record with the why |
| `keep` · `drop` | an experiment · any task | [`../model/03`](../model/03-needs-flags-experiments.md) §5 |
| `stop` | a claimed task | a `stop` in its holder's inbox; its next write is refused until it hands back. Built with the hooks (TK19) |

`drop` says what stays, and changes no code ([`../model/06`](../model/06-edge-cases.md) E4):

```
dropped: likes (k1a0) · 2 open tasks dropped, 1 done kept. Nobody was waiting on it.
  in the code, written by its leaves:
    blog/models/like.py::Like          1.1  done
    blog/store/likes.py::save_like     1.2  was doing
  V-NOC changes no code. To take it out: plan a removal, or use git.
```

## 7. Exit codes

The ones `vnoc` has (`cli/mod.rs`), and one more:

| Code | Means |
|---|---|
| `0` | done |
| `1` | nothing: nothing ready, nothing arrived, or `check` found something for a person |
| `2` | refused: the text or the plan breaks a rule. Every reason is printed |
| `3` | **read first**: a message that must not be missed is in the inbox. Printed; run the command again after. From TK19, with the hooks |

`hook` has its own (§1.1): `0` done, `1` an error of its own, and `2` only for the reminder of `stop`, which the program takes as *do not stop*.

## 8. The skill

A third skill, `skills/vnoc-task/SKILL.md`, and `vnoc guide task` (D27), written and measured in TK10 and TK11 as the tours' was.
Its rules, in the order an agent meets them, for the first build. What is built after stop 2 adds to rule 5 (an agent started as a
reviewer passes or sends back that task, never one it built) and to rule 8 (`finish` waits while a change above is passed down;
`object` once, with why):

1. **Plan from the top, one layer at a time.** Branch by what the user can do after it, never by folder. Split only the branch that is about to be worked; leave the rest as drafts.
2. **Plan in nodes.** Read the code with `vnoc` first. Every leaf writes one node; say why in one line. For new code a leaf is usually a file; for a change to code that exists, a function. What else must change because of it goes into that leaf's **ripple**, each node with its tie; prefer `after` to `with`. Say `adds` when you only add. A read of something only a draft will create says which draft: `from`.
3. **Search before you create.** `vnoc find <name>` before any `creates`.
4. **One mark, when you write a plan.** `commit` on the tasks after which the branch should be green and the work is worth a look by itself.
5. **Your plan is proposed.** Do not start before a person approved it. Do not approve, pass or answer anything yourself.
6. **One leaf at a time:** `next`, a `note` on what you will do, the work, a `note` after each thing done (`--ran`, `--got`), then `finish`. In `finish`, say what was unexpected and what you left out: the next task is told. When an earlier leaf turns out wrong, `reopen` it and say why: do not fix it quietly inside the one in hand, and do not make a "fix" task for it.
7. **Stay in the plan.** To change or read a node that is not in your leaf, `touch` it first.
8. **Read what is printed on top.** A command that exits `3` has a message for you. When the plan above you changes, read the line and go on with the work in hand. For anything you cannot decide inside your unit: `ask`. You do not pick who answers.
9. **Never stop in silence:** `finish`, `hand-back` with what is next and what you tried, or `ask` with options and your pick. A leaf too big for one sitting: `hand-back --why too-big`, and it is split first. A check you cannot make pass: hand back or ask.
10. **Commit only when `finish` says so**, with the message it gives. Not after every task.
11. **One way to answer:** whatever the tool asks you, `vnoc task answer <q> <option> --why "…"`.

Next: [`03-agent-and-model.md`](03-agent-and-model.md)
