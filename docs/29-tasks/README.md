# 29. Tasks: a plan that knows which code it touches

A plan, nothing built. Checked against the code at `0ad74dc` (`main`, release 0.5.0, with the TypeScript driver of
`../30-typescript-driver.md`). The brainstorm in `vnoc_playground/tasks/` says what tasks **look like**: the
screens, three mockups. This folder says what a task **is**, where it is kept, how an agent works with it, how the design is
tested, and in what order it is built.

**Little here was run.** TK0 ran checks 1, 3, 4, 7 and 8 on 2026-12-09 on macOS (their answers are in the files named in
[`build/02`](build/02-phase-0-checks.md) "Where the answers go"); checks 2 and 5 are by hand and not done; check 6's runs with agents are part of the trial, TK11. Every other `[check]` is
a claim to verify before depending on it; every other `[measure]` is a number to write here once a test gives it. It is not tied to a release number.

```
tasks
├── README (this file)      what ships first · the decisions · open questions · where the code stands
├── HANDOFF.md              for the agent that plans and reviews the build: the role, the loop, where it stands
├── 00-outline.md           the whole plan as one tree, from the promise down to the steps
├── model/                  WHAT A TASK IS
│   ├── 00-one-rule.md              THE RULE: five lines · the same at every size · three marks · two relations · one answer · one walk
│   │                               the rules that always hold
│   ├── 01-task-and-touch.md        task · states · the touch and its "why" · adds · the ripple: a task for the side effects
│   ├── 02-ghosts-and-new-code.md   ghosts · who reads a ghost follows it · a new file or folder · imports · search · a new codebase
│   ├── 03-needs-flags-experiments.md   needs: only what is used · what a parent waits for · taken from their branch
│   │                               order inside a unit · flags between units · both, at the merge · experiments
│   ├── 04-drift-and-as-built.md    code that changed outside the task · planned and as built · commits
│   ├── 05-situations-and-settings.md   one table for "who decides": fifteen families, three presets · saying no · one answer
│   ├── 06-edge-cases.md            61 cases: what the plan does with each, and which are open
│   ├── 07-plans-and-tasks.md       a top-down plan held as tasks: the draft · leaves that write no code · the step · the top
│   ├── 08-done-and-wrong.md        done, and then wrong: reopen, change the plan, or a new task · rounds · the closing review
│   └── 09-context-rules-skills.md  blockers and context nodes · rules and skills as notes on the code · rules for one job on its task
├── storage/                WHERE IT IS KEPT
│   ├── 01-where-it-lives.md        a plain folder shared by every worktree · the ref later · why no SQLite
│   └── 02-the-files.md             task.toml · plan.md · log.jsonl · answers · this worktree's file · rules
├── agents/                 HOW AN AGENT WORKS WITH IT
│   ├── 01-reaching-the-agent.md    four ways, in the order they are built · the inbox · hooks
│   ├── 02-commands.md              vnoc task …: the agent's verbs, yours, the brief, the plan file
│   ├── 03-agent-and-model.md       which agent and which model, per task · starting one
│   ├── 04-the-skill.md             how the skill is made: five places for words · the order of work · ten rules
│   ├── 05-going-around.md          when an agent goes around the command: three layers · work with no task · the guard
│   └── 06-context-and-seams.md     a direction: a clean start for each task · zoom · the path · the finder · seven seams
├── screens/
│   └── 01-first-screens.md         what of the playground's screens is built first, and what waits
├── stories/                HOW THE DESIGN IS TESTED
│   ├── 01-stories.md               a start, events, what must be true after each · written and generated · four ways to run one
│   ├── 02-the-project.md           Miniblog, from an empty repository · the traps built into it · twelve stories and their cases
│   ├── 03-story-1-post-and-comment.md   the first story: ten events, and what the core says after each
│   ├── 04-story-2-the-names-move.md     the second: what is built is not what was planned · nine findings
│   └── 05-story-3-three-features-land.md   the third: three branches, two shared places, one after another · six findings
├── build/                  THE ORDER OF WORK
│   ├── 01-order.md                 five phases, the stop points, the rules for every step
│   ├── 02-phase-0-checks.md        TK0: eight checks and three stories on paper, before any product code
│   ├── 03-phase-1-files-and-commands.md   TK1 – TK11, each with files, tests, commit message · stop 1
│   ├── 04-phase-2-two-worktrees.md  TK12 – TK20: settings · git · flags · experiments · drift · as built · at the merge · hooks · stop 2
│   └── 05-phases-3-to-5.md         TK21 – TK37 as tables: the screens · starting agents · the page
└── research/
    ├── 01-other-tools.md           Beads, git-bug, Agent Mail, Claim Plane, Clash, the agents' own flags: what to take
    └── 02-methods.md               the ideas this design is an instance of, and the methods used to design and test it
```

## 1. What it ships first

One loop, on one machine, with the agents you already run:

```
 you or an agent writes a plan ──▶ you approve ──▶ an agent takes the next leaf ──▶ notes as it works ──▶ finishes
        (tasks on nodes)             (one click)      (in its own worktree)                                   │
                                                                                                              ▼
              you see what waits for you ◀── flags, drift, questions ◀── you review: planned and as built ◀───┘
```

| In the first build (phases 0 – 3) | Out, until that works in real use |
|---|---|
| tasks in a tree, a leaf on a node, touches with a role and a **why**; a leaf's side effects as its **ripple** | a task as a context of its own on the canvas (the blueprint) |
| a plan held as tasks: drafts shaped in place, steps, units, leaves that write no code | boards generated from fields, saved views |
| ghosts: planned code in the tree, the canvas and **in search** | *one task for both* and *Split Again* as answers to a flag |
| needs computed from what a leaf reads; ready and waiting; what a parent waits for | two agents talking on a flag |
| the agent's verbs: plan · next · show · note · touch · ask · answer · finish · hand back | other machines: the ref, push and fetch |
| your verbs: approve · send back · pass · answer · drop | starting an agent from V-NOC (`run`), the Agents view: phase 4 |
| two units in two worktrees: flags, **experiments**, **drift**, and **both, at the merge** | estimates, sprints, limits |
| **one settings table** for who decides what: fifteen families, three presets | a unit mirrored to a GitHub issue |
| planned and as built, and review: stages by a command and by you | **after stop 2 (TK20):** a change passed down by one reader, with its hold · the ladder of leads · `object` |
| the sidebar tree, the task panel, *Your turn*, ghosts on the canvas | **after stop 2:** an agent as a stage of a review |
| **the Tasks page** ([`screens/02`](screens/02-the-screens-plan.md)): Overview, List, Order, Backlog, Board before stop 1; Timeline, Insights, Agents after it | |
| **a due date** on any task, typed; *late* and *due soon* computed | |

## 2. The decisions

Each is one sentence of the design, with its reason and the file that has the rest.

| # | Decision | Why | Where |
|---|---|---|---|
| **D1** | **The words: task · touch · ghost · need · flag · drift · unit.** The command is `vnoc task`. | The core words; every word of the model, each with its one purpose, is in [`model/00`](model/00-one-rule.md) §9. | [`model/01`](model/01-task-and-touch.md) §1 |
| **D2** | **The first build is one loop: plan, approve, take, note, finish, review.** With two units in two worktrees. | The risk is never shipping: the brainstorm has five views and ten states before a line of code. | §1 |
| **D3** | **Tasks live in a plain folder that every worktree of the clone shares: `<git common folder>/vnoc/tasks/`.** With no git: `.vnoc/local/tasks/`. `refs/vnoc/tasks` becomes the way to send the folder to another machine, later. | Plain files are read, watched and locked with what the core has. A ref costs five git processes for every note an agent writes. And tasks write nothing into your working tree. | [`storage/01`](storage/01-where-it-lives.md) |
| **D4** | **A task is a folder: `task.toml`, `plan.md`, `log.jsonl`.** Flat, the parent written on the child. | Moving a task changes one file. | [`storage/02`](storage/02-the-files.md) |
| **D5** | **No SQLite.** The files are read into memory. | Beads kept SQLite beside its files and left that design: keeping the two equal was fragile. | [`storage/01`](storage/01-where-it-lives.md) §4 |
| **D6** | **The log is the history.** Every change the core makes is a line in a task's `log.jsonl`. | Time is read, never typed, and git is not the clock. | [`storage/02`](storage/02-the-files.md) §4 |
| **D7** | **Every touch has a `why`, one line.** On a write: what the leaf does to the node. On a read: why the node's context is needed. | The cheapest text in the system, used four times: a flag, a ghost, the brief, review. | [`model/01`](model/01-task-and-touch.md) §3 |
| **D8** | **A leaf writes one node. What else must change because of it is the leaf's ripple:** one task of its own type, hanging on the leaf, holding a list of nodes with a tie each, taken `with` its leaf or `after` it. Its check marks are read from the code. | A leaf that cannot be green alone is not a leaf, and a list of side effects is not thirteen leaves. | [`model/01`](model/01-task-and-touch.md) §4 |
| **D9** | **A check runs where it is written.** A leaf with its own check runs it at `finish`. A parent's runs when the parent closes. | A parent's check cannot pass with half its leaves done. | [`model/01`](model/01-task-and-touch.md) §5 |
| **D10** | **A new file or folder is created by a leaf:** its own creation leaf when more than one leaf needs it (the core appends the ones a plan left out), the one leaf that needs it otherwise. What is planned inside it waits for it. | It uses the task and the ghost, and adds one small act of the core. | [`model/02`](model/02-ghosts-and-new-code.md) §2 |
| **D11** | **Rest of file goes with the write.** Imports, constants and top-level lines are not nodes; a leaf that writes a node may change them as far as that node needs. | "Change the function" and "import what it now uses" are one act. | [`model/02`](model/02-ghosts-and-new-code.md) §3 |
| **D12** | **A unit of work is a task with the mark `unit`, at any depth:** one agent at a time, in one place (D51). With no mark under a top task, the top task is the unit. A task above units holds words and rules and is never taken. | A rule that changes with the depth does not repeat; a mark does. One owner per branch is what gives "who creates the file" an answer. | [`model/00`](model/00-one-rule.md) §4 |
| **D13** | **Inside a unit, two tasks that meet are put in an order, computed. Between units they are a question.** | Inside one branch an order is always the right answer, and the plan already has one. | [`model/03`](model/03-needs-flags-experiments.md) §2, §3 |
| **D14** | **Ghosts are in search**, marked, found by name, kind, `why` and spec. **`plan` checks every `+`** against real and planned code and says what it found. | No other tool has planned code as nodes ([`research/01`](research/01-other-tools.md) §E). | [`model/02`](model/02-ghosts-and-new-code.md) §4, §5 |
| **D15** | **A unit can be an experiment.** Its flags are asleep, nobody can need its ghosts, and it ends by Keep or Drop. | A real unit must not wait for a spike that may be thrown away. | [`model/03`](model/03-needs-flags-experiments.md) §5 |
| **D16** | **Drift is computed from two things kept on purpose:** a hash on every touch (`seen`), and the commit a claim started from (`base`). | A hash works with uncommitted edits and with no git, and says which node changed. | [`model/04`](model/04-drift-and-as-built.md) §2 |
| **D17** | **One table decides who decides.** Every situation has a name, every name a family, and every family one of six answers: `off` · `show` · `agent` · `lead` · `confirm` · `you`. Fifteen families; a name has a row of its own only when you give it one. | One thing to learn, one place to look. | [`model/05`](model/05-situations-and-settings.md) |
| **D18** | **Three presets and one walk.** `hands-on`, `balanced` (the default), `hands-off`. What holds for a task is found by walking: built in → the project → this clone → the tasks from the top down to it. | A team and a weekend spike need different answers; one risky subtask can ask for more than its feature does. | [`model/00`](model/00-one-rule.md) §7 |
| **D19** | **Every "no" is a `sent-back` record with a line.** It is the first part of the task's brief; with the hooks (TK19), the agent's next write on that task is refused until it has read it. | A no without words is the worst handoff. | [`model/05`](model/05-situations-and-settings.md) §5 |
| **D20** | **The agent is reached by the hooks and the inbox they deliver, built together (TK19); then `wait`; then `run`.** Before them, what concerns a leaf is in its brief. | One way in, built once and not as a stopgap first; each later way works without the next. | [`agents/01`](agents/01-reaching-the-agent.md) |
| **D21** | **Which agent and which model are two fields on a task,** `[run] agent` and `model`. V-NOC never calls a model itself. | No provider integration. | [`agents/03`](agents/03-agent-and-model.md) |
| **D22** | **Your verbs are commands too, and they are not on the agent's allow list.** An agent that tries one makes its own tool ask you: that prompt is your click. | A guard rail, not a wall. | [`agents/02`](agents/02-commands.md) §2 |
| **D23** | **A claim is written under the store's lock;** who an agent is, is kept in a file of its worktree's own git folder. | One write wins, without a ref. | [`storage/02`](storage/02-the-files.md) §6 |
| **D24** | **Quiet is "no beat".** A beat is any `vnoc task` command, or a hook. The worktree's changed files are the fallback. | An agent running a long test is not dead. | [`agents/01`](agents/01-reaching-the-agent.md) |
| **D25** | **As built is two outlines compared:** the changed files at the base and on the branch, a hash per function. | The pieces exist: `outline_text`, `tours/hash.rs`, `git show` in `tours/pin.rs`. It is the known method of reflexion models ([`research/02`](research/02-methods.md)). | [`model/04`](model/04-drift-and-as-built.md) §4 |
| **D26** | **Built by increments: a thing is built with its screen, and used by hand before the next is started.** | Whether the screens are good for managing tasks, and whether a big plan stays readable, is what must be known first. The screens draw what the core gives them, so the files may still change under them. | [`build/01`](build/01-order.md) §1 |
| **D27** | **A third skill, `vnoc-task`,** and `vnoc guide task`. Written last, from failures seen twice. | Rules the tool can check are refusals, not words. | [`agents/04`](agents/04-the-skill.md) |
| **D28** | **A role `adds`: a write that takes nothing away. Two units that add to one node are parked, not ordered: *both, at the merge*.** The second to land gets a merge leaf made by the core, and the merge is checked: nothing lost, nothing doubled. | Each branch is right by itself; the meeting is at the merge, so that is where it gets an owner, a brief, a check and a review. | [`model/03`](model/03-needs-flags-experiments.md) §4 |
| **D29** | **One landing, one message.** An open unit that must bring main in gets its merge leaf and nothing else: what it gains from main, where the two meet, and *now or at the end* are lines of that leaf's brief. | One `git merge` is one act, however many rules notice it. | [`model/03`](model/03-needs-flags-experiments.md) §4 |
| **D30** | **Nothing depends on the agent using the command.** What the code can say is read from the code. Work with no task is read from its worktree and can be adopted. `[tasks] guard`: watch · remind · hold. | A skill is followed most of the time, and less as a session grows. | [`agents/05`](agents/05-going-around.md) |
| **D31** | **The tree holds the whole plan. A piece of a plan is a task in the state `draft`; it is shaped into tasks in place, when work is near, and kept up to date.** No plan is kept beside the tasks, and nothing is linked. | One thing that changes is simpler than two things joined. | [`model/07`](model/07-plans-and-tasks.md) §4.1 |
| **D32** | **Closing is one act at every size.** When a task's last child is finished: its check, the net of what was built under it, its review, its commit. `step = true` means only: its leaves are taken together. `[tasks] review` is `unit` · `step` · `leaf`. Done has three levels: finished, passed, landed. | A leaf with its ripple, a step and a feature all end the same way; one function, one idea. | [`model/00`](model/00-one-rule.md) §3 |
| **D33** | **A finished leaf that turns out wrong is reopened, as a new round of the same task, and every reopen is in its log.** A new task is for new work, and for what has landed. | Appended "fix" tasks leave three tasks for one thing. | [`model/08`](model/08-done-and-wrong.md) |
| **D34** | **A commit point is a task with `commit`, and nothing else makes one.** It is committed when it closes. With no mark the agent never commits, and that is said. Nothing in tasks depends on a commit but taking code from another branch. | A check mark, not a mode. A commit per leaf fills the history. | [`model/04`](model/04-drift-and-as-built.md) §6 |
| **D35** | **A task is told things in two ways (a blocker: `needs`; a context node: `reads`, with a why and the node's notes) and from two places: rules that must last are notes on the code, tagged `rule`; rules for one job are on its task.** | The code is what is still there next year; a task is not. | [`model/09`](model/09-context-rules-skills.md) |
| **D36** | **A removal comes after everything that uses the node, by a computed order, and is checked for what still names it.** | Removing is creating, backwards. | [`model/01`](model/01-task-and-touch.md) §3 |
| **D37** | **The design is tested by stories:** a start, events, what must be true after each, and the talk counted. Written ones, and generated ones checked against the rules that always hold. One story file, run on paper, by the model, by the commands and by real agents. | A case answered alone says nothing about ten of them happening to one plan. | [`stories/01`](stories/01-stories.md) |
| **D38** | **A need is only on what is used.** It comes from a leaf's reads; no need is typed between two features. A read of what a draft will create says which draft (`from`), and the need moves down when the draft is split. **What a parent waits for is the needs under it that point outside it, added up.** | "Add comment needs add post" would hold five leaves for the sake of two. | [`model/03`](model/03-needs-flags-experiments.md) §1 |
| **D39** | **A need across two branches can be met by taking the code from their branch**, once it is committed there. Met is read from the code. The taker lands after the giver. In `balanced` the agent proposes it and you confirm. | Otherwise a need on one leaf is a need on the whole other feature. Waiting for the merge is the safer default, so taking is a choice someone makes. | [`model/03`](model/03-needs-flags-experiments.md) §1 |
| **D40** | **Who reads a planned node follows it.** A touch on a ghost keeps the task that gives it; another name or place is proposed by the agent, before building or at `finish`, and decided as a change of the plan (`renamed`); after the yes every such touch gets the new one: at once for a task in hand, when it starts for the others. | In a new project every name is a guess, and another task may hold the old one: a guess that changes costs one decision, and nobody is left with a wrong name. | [`model/02`](model/02-ghosts-and-new-code.md) §1 |
| **D41** | **A situation is a question the core asks, and one verb answers anything: `answer`.** One `answer` record. What a plan can answer in advance is `ok = { <name> = "<why>" }`. | A new situation is a name and its options, not a command. | [`model/00`](model/00-one-rule.md) §6 |
| **D42** | **The types of task: `work` · `ripple` · `merge` · `no-code`.** A leaf that writes no code is one type in three looks: a question, a finding, a thing done by hand. | They differ only in who closes them. | [`model/07`](model/07-plans-and-tasks.md) §4.2 |
| **D43** | **What is learned goes up.** *Built after the core* ([`build/05`](build/05-phases-3-to-5.md), *What is not scheduled*). When a task closes, what its finish notes call unexpected or left out is added up onto its parent, shown to the next task beside it, and marks the drafts beside it. | A parent is its children added up; so are their notes. Plans change from below as well as from above. | [`model/07`](model/07-plans-and-tasks.md) §4.5 |
| **D44** | **A touch also counts, weakly, on every node above its own.** Two weak marks never meet; a weak mark meets a touch on the whole node. | Two functions of one file do not meet; a function and its whole file do, for every pair of roles. | [`model/03`](model/03-needs-flags-experiments.md) §3 |
| **D45** | **The rules that always hold are written as one list, and tested.** Each is marked: must hold in one write, or computed. | It is what a generated story is checked against, and what a write of several tasks must not break. | [`model/00`](model/00-one-rule.md) §8 |
| **D46** | **A task points at documents, each with a why.** A `[[doc]]` is a path in the repository or a page outside it. It has a name; a task under it points at the ones it needs by that name, and one marked `always` reaches everything under it (D52). Named in the brief, never copied. | What an agent must read that is neither code nor a rule (a service's pages, an example) has one home, in the shape a read has. No tagged files on a task: what must last is a note on the code. | [`model/07`](model/07-plans-and-tasks.md) §4.4 |
| **D47** | **A review is a list of stages on a task, `[[reviewer]]`, run in order: a command, an agent, you.** No stage is no review. Set by the planner or by you; it holds for everything under the task. An agent that reviews is never the one that built it. **The first build has the stages `command` and `you`; the stage `agent` is built after stop 2 (TK20), and is read as `you` until then.** | The cheap stage first, and you are asked only about what got through the others. A spike needs none. What was passed without you is listed and can be sent back until it lands. | [`model/08`](model/08-done-and-wrong.md) §6 |
| **D48** | **A change above running tasks is passed down by one reader.** One job on the changed task; its answer is one proposal for every open task under it; only the tasks whose plan changed are told. Until then `finish` and `next` wait under it. **Built after stop 2 (TK20). In the first build a change above is the quiet mark `parent-changed`, and nothing waits.** | Many agents that each read one paragraph do not agree, and no program can tell which tasks a paragraph is about. Held at a break, never in the middle of a step. | [`model/07`](model/07-plans-and-tasks.md) §4.5 |
| **D49** | **A change only travels down.** A task that needs a change above its unit asks for it (`ask`); the answer is a change at the level that owns it, passed down like any other. An agent may object once to a change of its plan. **In the first build `ask` goes to you; the ladder and `object` are built after stop 2 (TK20).** | One unit has one owner. Nothing is started again; a finished leaf is reopened only when its own node must change. | [`model/07`](model/07-plans-and-tasks.md) §4.5 |
| **D50** | **There is always a lead above a task:** the nearest agent named above it (`[lead]`), then the project's, and you where none is named. A lead passes changes down and decides what the settings give to `lead`, the sixth answer. **A question goes up one lead at a time, as one thread, until one decides.** A decision that changes the plan comes down step by step to whoever it concerns; a no goes down only the path the question came up. **Built after stop 2 (TK20). In the first build the lead is you: `[lead]` is kept in the file, and the answer `lead` is read as `you`.** | Who decides can be a named agent or a person, set per task. Decided at the lowest level that can, by one reader at a time. What a lead decided is listed and can be opened again. | [`model/07`](model/07-plans-and-tasks.md) §4.5, [`model/05`](model/05-situations-and-settings.md) §1 |
| **D51** | **Where a unit is worked is a choice:** a worktree of its own · a branch in this checkout · this checkout as it is. `[tasks] place`, set for the project, the clone or any task; `ask` asks you, `agent` lets the agent pick and say why. In every place: one checkout works one unit at a time. | A weekend project needs no worktree; two agents at once need two. Nothing is forced that the work does not need. | [`model/03`](model/03-needs-flags-experiments.md) §2 |
| **D52** | **A task may have a home folder in the repository, and that is a plan as you keep one:** its documents, research and pages are files there, each with a name. A task under it points at the ones it needs; the top shows all of them. `export` writes the tree into that folder as one file. | A plan is shared by git as its documents are, and a sub-task is shown what it needs and no more. A plan is a task with a folder: no second kind of thing. | [`model/07`](model/07-plans-and-tasks.md) §4.4 |
| **D53** | **A task may have a due date, typed by you or in the plan you approve. The nearest one above a task holds for it. It never makes anything wait.** *Late* and *due soon* are computed, never stored. No estimates, no points, no priority field. | You know when a thing must be done; nobody knows how long it takes, and the backlog's order already is the priority. | [`storage/02`](storage/02-the-files.md) §2 |

## 3. Open questions

Yours to call. None of them stops TK0 or TK1; the step that needs each is named.

| # | Question | My pick | The other choice | Needed by |
|---|---|---|---|---|
| **Q3** | May an agent build on a leaf of its own branch that you have not reviewed? | **Yes** (the name `unreviewed-need`: shown) | no | TK12 |
| **Q5** | Which open edge cases go into the first build? | **Four**: a mass change (C4) · files that never flag (B6) · what `drop` says of the code that stays (E4) · the same plan twice (E11) ([`model/06`](model/06-edge-cases.md) §G) | none yet; or more | TK5, TK6, TK12, TK16 |
| **Q8** | Trial merges between open branches (`git merge-tree`), to find conflicts no touch declared | **Measure first**: once, by hand, at the second trial (TK20); build it only if flags missed real conflicts | build it in phase 2 | TK20 |

## 4. Where the code stands

Read on 2026-12-01, and again at `0ad74dc` on 2026-12-09: every file and function of the first table is there. Nothing about tasks exists in `crates/`, `extension/`,
`webview/` or `shared/`.

| The core has | Used for |
|---|---|
| `userdata/atomic.rs` (`write_atomic`, `create_new`), `userdata/lock.rs` (a lock held by an open file, a wait loop) | every write to the store |
| `tours/record.rs`, `tours/fold.rs`, `tours/store.rs` (`append`): a log of JSON lines, replayed | the shape of `log.jsonl` and its reading. Not shared code at first: the same pattern, written for tasks |
| `node_ref.rs` (`NodeRef::Location { path, rest }`, `Id`), `Index::resolve_ref` | a touch's address, and "does this node exist here" |
| `tours/hash.rs` (`of(lines, marker_ids)`: a hash that leaves ID lines out) | a touch's `seen` hash |
| `driver_host.rs` `outline_text(file, text)` (an outline of text, not of a file on disk) | as built: the outline of a file as it was at a commit |
| `tours/pin.rs` (`git show`, `status`, `rev-parse`, each call built in one file) | the pattern for `tasks/git.rs` |
| `search.rs`, `crates/vnoc-search` (names in six tiers, doc text) | ghosts in search |
| three drivers: `drivers/python`, `drivers/bend`, `drivers/typescript` | which files have functions and classes as nodes ([`model/01`](model/01-task-and-touch.md) §3) |
| `files.skipDirs` in the scan (`node_modules`) | the files that never flag start from it ([`model/06`](model/06-edge-cases.md) B6) |
| `agents.rs` (`Texts { skill, tour_skill, rules }`), `cli/guide.rs` | the third skill |
| `cli/args.rs` (clap; `Tour(TourCommand)`), `--json` with `"schema": 1`, exit codes | `Task(TaskCommand)` |
| `Project::open` (walks up to a `.git` entry; a worktree's `.git` is a file) | finding the store ([`storage/01`](storage/01-where-it-lives.md) §2) |

| The core does not have | Step |
|---|---|
| any diff of two versions by node (`futureplan/01-graph-diff` is "idea only") | TK17 |
| a way to find git's common folder | TK2 |
| a watcher outside the opened folder | TK0 check 2, TK21 |
| anything that starts an agent | TK30 |

## 5. Open checks

All in [`build/02-phase-0-checks.md`](build/02-phase-0-checks.md). The four that could change the plan:

| # | Check | If it fails |
|---|---|---|
| 1 | a folder of ours inside `.git/` survives `gc`, `worktree prune`, `worktree remove`, and is shared by a linked worktree | the store moves to the main checkout's `.vnoc/local/`, found through `git worktree list`. **Run, macOS: it holds** (50 comparisons, 0 differ; [`storage/01`](storage/01-where-it-lives.md) §2). One thing open: a bare repository opened on its own folder |
| 2 | the extension can watch one file outside the opened folder | the core polls the store's `rev` file (one `stat`). **By hand, not done** |
| 4 | as built for 20 changed files in under a second **[measure]**, in Python and in TypeScript, with no TypeScript program opened | it is computed on `finish` and kept, not on every look. **Run: 117 ms (Python), 178 ms (TypeScript); no program opened. Computed on every look** ([`model/04`](model/04-drift-and-as-built.md) §4) |
| 4 | a TypeScript def's hash is the same before and after an ID is written into the JSDoc block above it | the hash leaves that block out, as it leaves an ID line out. **Run: yes for the def itself (16 of 18), no for a def that contains defs whose one-line comment is reshaped (2 of 18). Open, yours** |
