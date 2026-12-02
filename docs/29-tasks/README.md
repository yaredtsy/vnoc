# 29. Tasks: a plan that knows which code it touches

Written 2026-12-01 from the code at `d4fc836` (`main`, release 0.4.0), from the brainstorm in `vnoc_playground/tasks/` (2026-11-15 to
2026-11-27: the model, three mockups, Vercel Board, Linear), and from your questions of 2026-12-01. **Revised the same day, three times:** after
your four answers (§4); after your two edge cases (§2, rows 19 and 20); after your third round (rows 21 to 26: side effects as
a task, the second root when the first lands, the edge cases, the skill, an agent going around the command, and how a top-down
plan and tasks go together); after your fourth (row 27: a task that was done and then wrong); and after your fifth (rows 28 to 30: your yes to reopening and
to the merge, how a step works, and new folders and files); and after your sixth, where you replaced my layout and skeleton with
creation tasks, said yes to steps, and gave the whole plan its model: a draft task; and after your seventh (rows 31 to 33: commits at commit points, a plan turned into tasks in place, and the project task); and after your eighth and ninth (rows 34 and 35: a base task proposed and taken out again; rules and skills on the code). **On 2026-12-02** a way to test the design was added: stories ([`stories/`](stories/01-stories.md)); the first one, run on paper, had six findings. Your answers of the same day settled five (rows 37 to 41, D39 to D42); one was open (A18). **Then, the same day,** you accepted the check for doubles: one rule that repeats ([`model/00`](model/00-one-rule.md)), with six merges, commits as a mark on a task, and one message for a landing (rows 42 to 44, D43 to D50). It changes words in every file after it: a root is a *unit*, a situation is answered with `answer`, and about fifty settings rows are fourteen families. The playground says what tasks
**look like** and what the idea is. This folder says what gets **built first**, where it is kept, how an agent is reached, and in what
order. **Nothing here was run.** Every `[check]` is a claim to verify before depending on it; every `[measure]` is a number to write
here once a test gives it. It is not tied to a release number.

The playground is not replaced. Where this folder and the playground differ, this folder wins, and [`01-review.md`](01-review.md) §4
lists every difference with its reason. The playground's decisions are called **K1 – K29** here, as there; this folder's are **D1 – D50**.

```
tasks
├── README (this file)      what ships first · your questions, answered · decisions · asks · where the code stands
├── 00-outline.md           the whole plan as one tree, from the promise down to the steps
├── 01-review.md            the playground plan: what holds, eight cracks, what is cut from the first build
├── model/                  WHAT A TASK IS
│   ├── 00-one-rule.md              THE RULE, said once: five lines · the same at every size · three marks · two relations · one answer · one walk
│   ├── 01-task-and-touch.md        task · states · the touch and its "why" · adds · the ripple: a task for the side effects
│   ├── 02-ghosts-and-new-code.md   ghosts · a file that is not there · imports · search and duplicates · a new codebase
│   │                               a new file or folder is a small task of its own · the ghost tree · why new code is harder
│   ├── 03-needs-flags-experiments.md   needs · order inside a root · flags between roots · both, at the merge · experiments
│   ├── 04-drift-and-as-built.md    code that changed outside the task · planned and as built
│   ├── 05-situations-and-settings.md   one table for "who decides": presets, three levels · saying no with a note
│   ├── 06-edge-cases.md            59 cases: what the plan does, what it should do, which are still open
│   ├── 07-plans-and-tasks.md       a top-down plan held as tasks: is the tree enough · five things it needs · the challenges
│   ├── 08-done-and-wrong.md        done, and then wrong: reopen, change the plan, or a new task · rounds · the review at the end
│   └── 09-context-rules-skills.md  blockers and context nodes · rules and skills as notes on the code · rules for one job on its task
├── storage/                WHERE IT IS KEPT
│   ├── 01-where-it-lives.md        a plain folder shared by every worktree · the ref later · why no SQLite
│   └── 02-the-files.md             task.toml · plan.md · log.jsonl · answers · this worktree's file · rules
├── agents/                 HOW AN AGENT WORKS WITH IT
│   ├── 01-reaching-the-agent.md    four ways, in the order they are built · the inbox · hooks
│   ├── 02-commands.md              vnoc task …: the agent's verbs, yours, the brief, the plan file
│   ├── 03-agent-and-model.md       which agent and which model, per task · starting one
│   ├── 04-the-skill.md             how the skill is made: five places for words · the order of work · ten rules
│   └── 05-going-around.md          when an agent goes around the command: three layers · work with no task · the guard
├── screens/
│   └── 01-first-screens.md         what of the playground's screens is built first, and what waits
├── build/                  THE ORDER OF WORK
│   ├── 01-order.md                 five phases, the stop points, the rules for every step
│   ├── 02-phase-0-checks.md        TK0: eight checks before any product code
│   ├── 03-phase-1-files-and-commands.md   TK1 – TK11, each with files, tests, commit message · stop 1
│   ├── 04-phase-2-two-worktrees.md  TK12 – TK20, TK17a, TK17b: settings · git · flags · experiments · drift · as built · at the merge · no task · hooks · stop 2
│   └── 05-phases-3-to-5.md         TK21 – TK37 as tables: the screens · starting agents · the page
├── research/
│   └── 01-other-tools.md           Beads, git-bug, Agent Mail, Claim Plane, Clash, the agents' own flags: what to take
└── stories/                HOW THE DESIGN IS TESTED
    ├── 01-stories.md               a start, events, what must be true after each · on paper, the model, the commands, real agents · the talk, counted
    ├── 02-the-project.md           Miniblog, from an empty repository · the traps built into it · twelve stories and the cases each has
    └── 03-story-1-post-and-comment.md   the first story, on paper: ten events, six findings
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
| tasks in a tree, a leaf on a node, touches with a role and a **why**; a leaf's side effects as its **ripple** | the Tasks page: board, backlog, timeline, insights (playground 07) |
| ghosts: planned code in the tree, the canvas and **in search** | boards generated from fields, saved views (K16) |
| needs computed from ghosts; ready and waiting | *one task for both* and *Split Again* (K7's third answer) |
| the agent's verbs: plan · next · show · note · touch · ask · finish · hand back | two agents talking on a flag (K7's fifth answer) |
| your verbs: approve · send back · pass · answer · drop | other machines: the ref, push and fetch (D3) |
| two roots in two worktrees: flags, **experiments**, **drift**, and **both, at the merge** | starting an agent from V-NOC (`run`), the Agents view: phase 4 |
| **one settings table** for who decides what, with three presets | estimates, dates, sprints, limits (playground 03 §5: still out) |
| planned and as built, and review | Linear's eight (playground 10): none is in the first build |
| the sidebar tree, the task panel, *Your turn*, ghosts on the canvas | |

## 2. Your questions (2026-12-01), answered

Short answers. Each has its reasoning in the file named.

| # | You asked | Answer | Where |
|---|---|---|---|
| 1 | Does each task have a TOML file for its metadata? | **Yes.** A task is a folder: `task.toml` (fields, touches), `plan.md` (words), `log.jsonl` (what happened). TOML and not frontmatter: it is what `node.toml` and `play.toml` are, and the core already keeps unknown keys | [`storage/02`](storage/02-the-files.md) §2 |
| 2 | When a task touches a node, a short description of why? | **Yes, and required on every write.** `why` is one line. It is what a flag shows, what a ghost is found by, and the first thing in the brief | [`model/01`](model/01-task-and-touch.md) §3 |
| 3 | Can the user pick the model per task? | **Yes, without any provider integration.** A task has `[run] agent` and `model`: two texts, inherited from its parent, handed to the agent's own command (`claude --model …`, `codex exec -m …`). V-NOC never calls a model itself | [`agents/03`](agents/03-agent-and-model.md) |
| 4 | Tasks in `.vnoc/` first, moving to the ref when something runs? | **Files first, the ref later: yes. In `.vnoc/`: no.** Every worktree has its own `.vnoc/`, so agent B would not see agent A's plan. The one folder all worktrees of a clone share is git's common folder: `<.git>/vnoc/tasks/`. The ref becomes the way to *send* that folder to another machine, later | [`storage/01`](storage/01-where-it-lives.md) |
| 5 | SQLite, or is the folder enough? | **The folder is enough.** Files are the truth, read into memory. Beads kept SQLite beside its files and left that design because keeping the two equal was fragile. A cache is added only if a measure says so | [`storage/01`](storage/01-where-it-lives.md) §4 |
| 6 | An experimental task should not force checks on others | **A root can be an experiment.** Its flags against other roots are computed but asleep; nobody can need its ghosts; it ends by **Keep** (the flags wake up) or **Drop** | [`model/03`](model/03-needs-flags-experiments.md) §5 |
| 7 | …but conflicts inside the same task should be registered | **Yes, as an order.** Two leaves of one root that write one node (or create things in one new file) get a computed need: the later waits for the earlier | [`model/03`](model/03-needs-flags-experiments.md) §2 |
| 8 | Should the agent decide a flag, or decide and wait for you? | **You set it, per situation.** Five answers on one ladder: `off` · `show` · `agent` · `confirm` · `you`. Three presets (hands-on, balanced, hands-off), and you change single rows | [`model/05`](model/05-situations-and-settings.md) |
| 9 | How does a rejection with a note work? | **One record for every "no"**: `sent-back`, with your line. The task goes back one state. The agent sees it at the top of its next command, and its next write is refused until it has read it | [`model/05`](model/05-situations-and-settings.md) §5 |
| 10 | A new codebase, or an existing one | **Both.** In a new one everything is a ghost, folders and files too. With no git there is one checkout and no branch: needs and ghosts work, flags and as built wait for git | [`model/02`](model/02-ghosts-and-new-code.md) §6 |
| 11 | A ghost in a file that does not exist: who creates the file? | **A leaf alone in a new file creates it with its own write. A new file or folder that more than one leaf needs has a creation leaf** (row 29, which replaced the first answer here: *nobody is given it*) | [`model/02`](model/02-ghosts-and-new-code.md) §2 |
| 12 | Sequence or parallel after the file exists? | **Inside a root: sequence** (one root, one branch, one agent at a time). **Between roots: parallel.** Two agents inside one root is later | [`model/03`](model/03-needs-flags-experiments.md) §2 |
| 13 | Who handles imports? | **The leaf that needs them.** A write on a function includes the lines outside any function that it needs (an import, a constant). That part is called *rest of file*, and it is never "not in the plan" for a leaf that writes in that file | [`model/02`](model/02-ghosts-and-new-code.md) §3 |
| 14 | How are ghosts in search, to avoid creating twice? By the plan's text or the node's? | **By the node's first**: its name, its kind, its `why`, its spec doc. The leaf's plan is weaker text. And the check is made for the agent: `plan` answers every `+` with what exists or is planned under that name | [`model/02`](model/02-ghosts-and-new-code.md) §4, §5 |
| 15 | The task that creates a needed node is at the bottom | **`next` takes first what others wait for.** Pulling a leaf out of a root that has not started is later | [`model/02`](model/02-ghosts-and-new-code.md) §5 |
| 16 | How do we talk to the agent? | **Four ways, built in this order:** every command it runs carries its inbox · hooks (alive, told at once, cannot stop in silence) · `wait` · V-NOC starts it. MCP stays postponed (21.08) | [`agents/01`](agents/01-reaching-the-agent.md) |
| 17 | A file changes without the task knowing: by hand, by a pull | **Drift.** Every touch keeps a hash of its node; every claim keeps the commit it started from. Seven situations are told apart, each with a setting for who is told | [`model/04`](model/04-drift-and-as-built.md) |
| 18 | How does the user configure all of this to their need? | **A preset, then rows.** Built in → the project (`vnoc.toml`) → this clone → one root. `vnoc task config` prints the table and where each row comes from | [`model/05`](model/05-situations-and-settings.md) §3 |
| 19 | A task that updates many nodes: how is an agent kept from putting everything into one task? What is a side effect? How are they grouped? | **A leaf writes one node. Its side effects are one task of their own kind, the ripple** (row 21). Four nets against abuse: each node's tie is checked (it must name the leaf's node) · a wide ripple must say why it cannot be done in steps · the widest are on top of the proposal · a side effect bigger than the work opens the review | [`model/01`](model/01-task-and-touch.md) §4 |
| 20 | Two features on two branches each add a function and must both register it in the same file (or the same function). A conflict at planning time cannot be resolved: each is on its own branch | **A new role, `adds`** (a write that takes nothing away), **and a new answer, *both, at the merge*.** Two `adds` on one node are a mild flag that parks itself: nobody waits. When the first root lands, the second gets a **merge leaf**, with both sides' whys, the root's check and a review; and the core checks that **the merge lost nothing** | [`model/03`](model/03-needs-flags-experiments.md) §4 |
| 21 | Side effects as a task of their own kind: a main task with its node, and a "crippled" task that holds the nodes to update, each with a check mark | **Yes: your design, and better than mine.** It is called a **ripple** here. One per leaf (not one per node), a list of nodes each with a tie, taken `with` its leaf (the code does not run between) or `after` it (it does). It cannot stand alone, have children, or hold a node that does not hang on its leaf's. **The check marks are read from the code**; only *not needed, because…* is typed | [`model/01`](model/01-task-and-touch.md) §4 |
| 22 | Two agents on one node, and one is merged: is the second told to bring the change in, or to go on? | **A decision, with three answers: now · at the end · not now.** Picked by where the second root is: the node not yet written → now; already written → at the end. Who decides is the row `main-moved`. Merge is the default way; rebase is a setting, because it costs the per-leaf view | [`model/03`](model/03-needs-flags-experiments.md) §4 |
| 23 | List the edge cases like these | **59, in six groups** (54 on 2026-12-01; five more on 2026-12-02). 49 the plan handles; 10 are open, each with a suggestion and a step, ranked: four for the first build | [`model/06`](model/06-edge-cases.md) |
| 24 | The best way to make the skill | **Fix everything else first.** Words reach an agent in five places, and what a command prints is the strongest. Rules the tool can check become refusals. The skill is written last, from failures seen twice, and kept under 90 lines | [`agents/04`](agents/04-the-skill.md) |
| 25 | An agent might go around our command | **It will, so nothing may depend on it.** The plan is the early warning; the code is the truth. Three layers: the command is the easiest path · everything that can be read from the code is, and never taken from what the agent says · the tool reminds or holds (`guard`). Work with no task at all is read from the worktree and shown, with **Adopt** | [`agents/05`](agents/05-going-around.md) |
| 26 | Your plans are top-down trees. Can tasks hold one, for a new project, a change, a feature? Is the structure enough? | **The shape is right, and it is too narrow.** It holds only code work that is planned down to its nodes. Five things make it hold a plan: **a draft** at any level (your word, and your model: a plan is a draft task, turned into tasks in place, and kept up to date) · leaves that write no code (a question, a finding, a thing done by hand) · **the step** (one commit, one check, one review, and its brief is the prompt) · where the words live · a change at the top marks what is under it. Eleven challenges, the first being that a plan is ordered by purpose and code by place | [`model/07`](model/07-plans-and-tasks.md) |
| 27 | A task was done and it was wrong: a new task, or reopen? Mark done only at the end of the root? The agent goes on to a sibling, something breaks, and the first node must change again: update the original task, or append one? And a task an agent updates must be checked against the others | **The same intent is the same task.** The code was wrong → **reopen** the leaf (a new *round*). The plan was wrong → **change the leaf's plan and reopen it**; the log keeps the old why. A new task only for new work, and for anything that has **landed** (linked: `fixes`). *Finished* comes at once; **final comes with the root**, which has a closing review of the net change. Going back to an earlier leaf's node is a round of **that** leaf, said (`reopen`) or noticed from the code: until today the plan blamed the leaf in hand. And every change to a task runs the same checks as a new plan. Fourteen situations of this kind | [`model/08`](model/08-done-and-wrong.md) |
| 28 | Steps: how do they work? Should the subtask be a step? | **Yes: a step is a subtask with one mark on it, not a new kind of task.** The mark says: the leaves under me are done in one go. The agent takes the subtask, works its leaves in order, finishes **once**; one check, one review, and by default one commit. A leaf stays the smallest thing that touches one node; a step is the smallest thing handed over and reviewed as one | [`model/07`](model/07-plans-and-tasks.md) §4.3 |
| 29 | A new folder or file: how is it shown; several tasks may need it; does it need its own task with a short description? Your answer to my first proposal: it should be a task thing, the tasks under it blocked by it, the missing ones appended, and no complexity that is not needed | **Yours, and it is simpler than what I proposed.** A new folder or file is created by **a leaf of its own**; its why is the description. Everything planned inside it waits for it, by the ghost rule we have. Where more than one leaf needs a new file or folder and none creates it, **the core appends the leaf**, marked, with a made-up line to be replaced. They go first, as a step. One leaf alone in a new file creates it itself. No separate list, no new kind | [`model/02`](model/02-ghosts-and-new-code.md) §2 |
| 30 | New projects and new features look harder than changing code. Do we have to work out every ghost's path and build the folder tree in memory, and link it? | **Yes to both.** The ghost tree is built in memory each time the plan is read, laid over the real tree, never stored; it is also what finds the creation leaves a plan left out. And new code **is** harder: a node there is a guess, not a fact. What keeps it simple: the new folders and files first, as one step · a leaf is a file for new code and a function for a change · a branch is planned when its files exist | [`model/02`](model/02-ghosts-and-new-code.md) §7, §8 |
| 31 | A commit for every task is too many commits. A field on a task, "commit here when done"; or the user sets where and the message, for a root or as they choose. Warn about tasks that will not be committed | **Yes, and nothing depends on commits any more.** A **commit point** is a task with `commit` (the message). Where the points are when the plan does not say is a setting: every step (default) · the root · every leaf · only marked tasks · never. `finish` tells the agent *commit now, with this message* or *not yet*. What no point covers is said when the plan is written, at the closing review, and when you pass. A leaf's as built no longer needs a commit: it is told by hashes kept at each finish | [`model/04`](model/04-drift-and-as-built.md) §6 |
| 32 | Keep the plan and link the tasks made from it, or turn the plan into tasks? Then: *convert is best. The plan is a draft task, a rough sketch; when an agent is about to start it turns it into tasks and updates it. No point holding a first draft that may be wrong; my plans are updated all the time* | **Yours: convert, and keep it current.** A draft is turned into a task **in place**: the same task gets subtasks or its write, and its words are brought up to date in the same act. There is no "original plan" beside the tasks, and no link (I proposed one, `serves`; it is taken out). It happens when work is about to start: `next` on a draft gives that job. A change is compared node by node, and what was built is never removed | [`model/07`](model/07-plans-and-tasks.md) §4.1 |
| 33 | We need a root task: for a new project, something that says what the project is and how the subtasks organise what belongs together. For an existing project the feature is the root | **Yes.** An existing project: the top task is the feature, as before. A new project: **one project task** on top. It holds the plan of the whole and the rules of organisation (printed in every brief under it), it is never taken by an agent, and its direct subtasks are the features: each worked on its own branch by its own agent. Optional for an existing project | [`model/07`](model/07-plans-and-tasks.md) §4.6 |
| 34 | A base task that others inherit from. Then: *it collides with a blocker and a context node; and when I add a new model the base class may have no task. So it is bad. Just blockers and context nodes; a read is a tag with a description of why the context is needed, and the node's attached doc gives the rest* | **Yours: no base task.** A **blocker** is `needs` (mostly computed); a **context node** is a `reads` touch, which now **must say why**, and its V-NOC notes come with it in the brief. A base class is a context node; if it does not exist yet, the task that creates it is the blocker, by the ghost rule | [`model/09`](model/09-context-rules-skills.md) §1, §2 |
| 35 | The user's own rules and skills. Then: *a skill on a parent is not found when a new feature is added later; link it some other way: attach to nodes, or pick when planning; check it against several cases* | **On the code, where it lasts.** A rule is a V-NOC note on a node with the tag `rule`; it may name skills. A task gets the rules of every node it writes and of every folder above it. So next year's new model finds the rules of `app/models/` with no old task to look for, and a renamed folder keeps them. Rules for one job stay on its task and add up down the plan; at the closing review each is offered to be kept on a node. The planner may add skills; `plan` lists what each leaf will be told. **Nine cases checked** | [`model/09`](model/09-context-rules-skills.md) §3 – §7 |
| 36 | Deleting a function, a file, a folder, any node: is it addressed? Is it its own task, like a side effect? Before or after? | **After, always: removing is creating, backwards.** What uses the node stops first, then the node goes, then the file or folder it leaves empty; the core works the order out. **Its own leaf** when the removal is the point; **a node of a ripple** (role `removes`) when it is clean-up after another change, such as a helper nothing else used. Every `removes` is checked for what still names the node (`still-used`), at planning and again when taken. A removed file or folder takes what is in it. Its notes, a rule note above all, are named so they are not lost | [`model/01`](model/01-task-and-touch.md) §3 |
| 37 | How do we test that the design handles every case, above all a new project, where a plan is changed many times and every change makes updates and messages? By hand or automated? On which project? | **Stories.** A start, events, what must be true after each, and the talk counted. The same story is run four ways as more is built: on paper (now: nothing to build), by the model, by the commands, by real agents. One project, Miniblog, from an empty repository; twelve stories that between them have every case of the three lists | [`stories/01`](stories/01-stories.md), [`02`](stories/02-the-project.md) |
| 38 | Blocking: *only the needed tasks are tracked. Comment does not add post as a blocker; a subtask of comment adds "create a post", something it will use.* And a computed picture of what comment waits for | **Yours.** A need is on the task that gives what is used, and it comes from the reads: nobody types a need between two features. When the giver is still a draft the read says so (`from`), and the need moves down when the draft is split. **A parent's needs are the needs under it that point outside it, added up:** `add comment · waits on add post › 1.1, 1.3 · 1 ready` | [`model/03`](model/03-needs-flags-experiments.md) §1 |
| 39 | *Meet them half way: branch from the post branch, or something* | **Yes: taken from their branch.** A leaf that needs a finished leaf of another feature does not wait for all of that feature to land. Its brief has the command that brings the code in, or its unit starts from that branch. *Met* is read from the code. The taker lands after the giver | [`model/03`](model/03-needs-flags-experiments.md) §1 |
| 40 | Is there a way to control what runs at the same time and what runs in sequence? | **Two things, and both are there.** At the same time: two units, each with its own branch and agent. In sequence: the plan's order inside a unit; across units, the reads say it. A limit on how many agents run at once is not in the plan: you start them | [`model/03`](model/03-needs-flags-experiments.md) §2 |
| 41 | *If the node others depend on is changed, it must be registered with the task manager; then all that depend on it are updated, or they are updated when their task starts* | **Both, by where the dependent task is.** A change is registered when it is said in the plan, or noticed at `finish`. Every touch that reads the node follows it. A task not started is updated when it starts; one in hand gets one line at once; you are told nothing | [`model/02`](model/02-ghosts-and-new-code.md) §1 |
| 42 | *Check the plan for double work and complexity that is not needed. I want it like a fractal: when tasks grow, it repeats the same simple rule* | **One rule, in five lines**: a task has a why and its nodes · it is split or worked · a parent is its children added up · what is set on a task holds under it · when its last child is finished it closes. Six places said one thing in several ways, and each is now said once: closing · the unit as a mark · flags and drift as one table · one `answer` · one walk up the tree · one type for leaves that write no code | [`model/00`](model/00-one-rule.md) |
| 43 | *A commit is like a check mark: commit here. A message set on the task; it decides the commit when its children and the task are done.* And what are `step = true` and `commit = step \| leaf \| root`? | **Yours: the mark is the only rule.** A task with `commit` is a commit point; it is committed when it closes. The setting that placed commit points is gone. `step` is left with one meaning: its leaves are taken together | [`model/00`](model/00-one-rule.md) §4, [`model/04`](model/04-drift-and-as-built.md) §6 |
| 44 | Why are there four events for one thing: `behind-main`, `main-moved`, and so on? | **Because each was added for another question, and nobody joined them.** Each is right alone. At a landing all four are true at once. Now a landing gives an open unit one thing, its merge leaf, and the other three are lines in its brief | [`model/03`](model/03-needs-flags-experiments.md) §4 |

## 3. Decisions

**ask** = still yours to call; §4 has each with my pick.

| # | Decision | Why |
|---|---|---|
| **D1** | **The words stay: task · touch · ghost · need · flag.** The command is `vnoc task`. | K1 – K8 hold ([`01-review.md`](01-review.md) §1). |
| **D2** | **The first build is one loop: plan, approve, take, note, finish, review.** With two roots in two worktrees. | The playground has 29 decisions, five views and ten states before a line of code. `docs/README` said the same of `plan_vs/`: the risk is never shipping. |
| **D3** *(yours, 2026-12-01)* | **Tasks live in a plain folder that every worktree of the clone shares: `<git common folder>/vnoc/tasks/`.** With no git: `.vnoc/local/tasks/`. **`refs/vnoc/tasks` becomes the way to send the folder to another machine, later.** Changes K10's mechanism, keeps its aim. | Plain files are read, watched and locked with what the core has (`userdata/atomic.rs`, `lock.rs`). A ref costs five git processes for every note an agent writes. And tasks then write **nothing into your working tree**. |
| **D4** | **A task is a folder: `task.toml`, `plan.md`, `log.jsonl`.** Flat, the parent written on the child (K9, and tours D18). | Moving a task changes one file. |
| **D5** | **No SQLite.** The files are read into memory. | Beads' lesson; and F3 of `docs/README`. |
| **D6** | **The log is the history.** Every change the core makes is a line in a task's `log.jsonl`. The timeline is read from the logs. Replaces K20's "the history of the ref". | The same rule (time is read, never typed) without git as the clock. |
| **D7** | **Every touch has a `why`, one line.** On a write it says what the leaf does to the node; on a read, why the node's context is needed. | Your point, twice (2026-12-01). It is the cheapest text in the system and it is used four times. |
| **D8** *(changed, yours, 2026-12-01)* | **A leaf writes one node (K2, strict again). What else must change because of it is the leaf's ripple.** For a few hours this was "one main write and `also` writes"; your design replaced it. | A leaf that cannot be green alone is not a leaf ([`01-review.md`](01-review.md) §2, crack 2), and a list of side effects is not thirteen leaves. |
| **D9** | **A check runs where it is written.** A leaf with its own check runs it at `finish`. A leaf without one finishes *not checked*, and its parent's check runs when the last leaf under it finishes. | Changes K26's "a child uses its parent's": the parent's check cannot pass half way. |
| **D10** *(changed by D34)* | **A file or folder that a `+` needs and that does not exist is created by a leaf: its own creation leaf when more than one leaf needs it, the one leaf that needs it otherwise.** At first: an implied ghost, and no leaf for it. | Your questions 11 and 29. |
| **D11** | **Rest of file goes with the write.** Imports, constants and top-level lines are not nodes; a leaf that writes a node may change them as far as that node needs. | Your question 13; the word is `futureplan/01-graph-diff`'s. |
| **D12** | **One root is worked on one branch, in one worktree, by one agent at a time.** Its leaves run in the plan's order. Parallel work is between roots. Sharpens K27. | It is what makes "who creates the file" and "who adds the import" have an answer. |
| **D13** | **Inside a root, two writes that meet are an order, computed.** Between roots they are a flag. | Your question 7. |
| **D14** | **Ghosts are in search**, marked, found by name, kind, `why` and spec. **`plan` checks every `+`** against real and planned code and says what it found. | Your question 14. No other tool has planned code as nodes ([`research/01`](research/01-other-tools.md) §E): this is ours to get right. |
| **D15** | **A root can be an experiment.** Flags asleep, ghosts not needable, ended by Keep or Drop. | Your question 6. |
| **D16** | **Drift is computed from two things kept on purpose:** a hash on every touch (`seen`), and the commit a claim started from (`base`). | Your question 17. A hash works with uncommitted edits and with no git (tours D7). |
| **D17** | **One table decides who decides.** Every situation (five flags, seven kinds of drift, a quiet claim, a missing check, and those added since: about fifty names in fourteen families, D47) has one of five answers: `off` · `show` · `agent` · `confirm` · `you`. *(Changed by D47: the rows are families. And by D48: every answer is one command.)* | Your questions 8 and 18. One thing to learn, one place to look. |
| **D18** | **Three presets and three levels.** `hands-on`, `balanced` (the default), `hands-off`; set for the project, for this clone, for one root. *(Changed by D49: the levels go on into the tree, down to the task.)* | A team and a weekend spike need different answers. |
| **D19** | **Every "no" is a `sent-back` record with a line.** The agent's next write on that task is refused until it has read it (tours D10's Stop, again). | Your question 9. |
| **D20** | **The agent is reached four ways, built in this order: the inbox on every command · hooks · `wait` · `run`.** | 27 §3's order, for the same reasons. |
| **D21** | **Which agent and which model are two fields on a task,** `[run] agent` and `model`, inherited downward. | Your question 3. |
| **D22** *(yours, 2026-12-01)* | **Your verbs are commands too, and they are not on the agent's allow list.** An agent that tries one makes its own tool ask you: that prompt is your click. | Tours D14 ("every command is the user's") and K26 ("only your click") in one rule. It is a guard rail, not a wall. |
| **D23** | **A claim is written under the store's lock;** who an agent is, is kept in a file of its worktree's own git folder. | One write wins (K21) without a ref. |
| **D24** | **Quiet is "no beat".** A beat is any `vnoc task` command, or a hook. The worktree's changed files are the fallback. | An agent running a long test is not dead (crack 6). |
| **D25** | **As built is two outlines compared:** the changed files at the base and on the branch, a hash per function. | The pieces exist (`outline_text`, `tours/hash.rs`, `git show` in `tours/pin.rs`); the playground assumed the core already had it. |
| **D26** | **Files and commands first, a trial with real agents, then the screens.** | Tours' order, for tours' reason: the files are what cannot change later. |
| **D27** | **A third skill, `vnoc-task`,** and `vnoc guide task`. | As tours D13. |
| **D28** *(yours, 2026-12-01)* | **The ripple: one task of its own kind, hanging on a leaf, holding a list of nodes with a tie each, `with` its leaf or `after` it. Its check marks are read from the code.** The tie is checked by text; a wide `with` ripple says why it cannot be done in steps; as built counts lines, so a side effect that outgrew its leaf is seen. | It has an id, a log and a row like a task, and it can be handed over half done. It cannot stand alone, which is what a side effect is. |
| **D29** *(yours, 2026-12-01)* | **A fifth role, `adds`: a write that takes nothing away. Two roots that add to one node are parked, not ordered: *both, at the merge*.** The second to land gets a merge leaf made by the core; `merge-lost` checks that no line of the first was dropped. A read against an `adds` is no flag. | Your second edge case. Each branch is right by itself; the meeting is at the merge, so that is where it is given an owner, a brief, a check and a review. And it removes the noisiest flag. The one that lands late merges and resolves, or rebases, or you are asked: `[tasks] bring-in`. |
| **D30** | **When a root lands on a node an open root writes, it is one decision, `main-moved`: bring main in now, at the end, or not now.** The pick follows where the open root is; merge is the default way. | Your question 22. Writing on the old version of a changed node makes the merge worse with every line; stopping a finished leaf to merge gains nothing. |
| **D31** | **Nothing depends on the agent using the command.** What the code can say is read from the code. Work with no task is read from its worktree and can be adopted. `[tasks] guard`: watch · remind · hold, with git's own hook as the one place that works for every agent. A task file that disagrees with its log is shown. | Your question 25. A skill is followed most of the time, and less as a session grows. |
| **D32** *(yours, 2026-12-01)* | **The tree holds the whole plan, with the task model and no new one. A piece of a plan is a task in the state `draft`; it is turned into a task with subtasks, or a leaf, in place (D36).** Types of task: work · ripple · merge · question · finding · by-hand. A subtask can be marked a **step**: its leaves are taken, checked, committed and reviewed as one, and its brief is the prompt. A stable `key`; a task points at a document; `parent-changed`. A split is checked against the draft's scope and compared node by node with the split before. *(Changed by D45, D50: a step means taken together; the three types that write no code are one.)* | Your answer to question 26: "as a tree, but no new model; the plan is like a draft task". And your worry, that a big change is hard to recognise or check, is what the last sentence is for. |
| **D33** *(yours, 2026-12-01)* | **Done has four levels, and only *landed* is final. A finished leaf that turns out wrong is reopened, as a new round of the same task; its plan is edited when the plan was the mistake, and the log keeps what it said. A new task is for new work, and for what has landed.** A change to a node an earlier leaf of the root wrote is a round of that leaf. A root has a closing review. Every change to a task is checked like a plan. **Every reopen is a record in the leaf's log** (your condition). | Your question 27, and what you see agents do most. Appended "fix" tasks leave three tasks for one thing; a reopened landed task would say it never landed. |
| **D34** *(yours, 2026-12-01)* | **A new folder or file is created by a leaf of its own, whose why is its description; what is planned inside it waits for it; the core appends the creation leaves a plan left out; they come first, as a step.** No layout, no skeleton, no stub as things of their own: I proposed them and you replaced them. | Your answer to question 29. It uses the task and the ghost we have, and adds one small act of the core. |
| **D35** *(yours, 2026-12-01)* | **Commits are made at commit points, not at every task.** A task's `commit` field, or the setting `[tasks] commit`: step (default) · root · leaf · marked · never. The agent commits when `finish` says so; what is left uncommitted is said. **Nothing in tasks depends on a commit:** a leaf's as built is told by the hashes kept at each finish. *(Changed by D43: the setting is gone; the mark is the only rule.)* | Your question 31. A commit per leaf fills the history; and a design that needed it would break whenever an agent did not. |
| **D36** *(yours, 2026-12-01)* | **A plan is turned into tasks in place and kept up to date; nothing is linked, and no first draft is held. A new project has one project task on top: the plan of the whole and its rules of organisation, never worked itself; its direct subtasks are the units of work.** *(Changed by D46: the project task needs no type; the units are where the mark is.)* | Your answers to questions 32 and 33. One thing that changes is simpler than two things joined; and a project needs one place that says what it is. |
| **D37** *(yours, 2026-12-01, changed the same day)* | **No base task. A task is told things in two ways the model has (a blocker: `needs`; a context node: `reads`, with a why and the node's notes) and from two places: rules and skills that must last are notes on the code, tagged `rule`, adding up down the folders; rules for one job are on its task, adding up down the plan.** | Your questions 34 and 35, and your own correction: a base task says again what `needs` and `reads` say, and it can only be inherited while it exists. The code is what is still there next year. |
| **D38** | **A removal comes after everything that uses the node, by a computed order, and is checked for what still names it.** A leaf of its own when it is the point; a ripple node when it is clean-up. Its ripple is `with`, never `after`. A removed file or folder removes what is in it. Two roots that both remove one node do not flag. | Your question 36. The pieces were there (`removes`, *used while removed*, `gone`); the order and the still-used check were not said. |
| **D39** *(yours, 2026-12-02)* | **The design is tested by stories:** a start, events, what must be true after each, and the talk counted. One story file, run on paper, by the model, by the commands and by real agents. The project is Miniblog. | Your question 37. 82 cases were each answered alone; a story shows ten of them happening to one plan. The first one found six gaps in an afternoon, before any code. |
| **D40** *(yours, 2026-12-02)* | **A need is only on what is used.** It comes from a leaf's reads; no need is typed between two features. A read of what a draft will create says which draft (`from`), and the need moves down when the draft is split. **What a parent waits for is the needs under it that point outside it, added up.** | Your answer 38. "Add comment needs add post" held five leaves for two; and the parent rule already says how to show the rest. |
| **D41** *(yours, 2026-12-02)* | **A need across two branches can be met by taking the code from their branch**, or by starting from it. Met is read from the code. The taker lands after the giver; `unreviewed-need` says who may. | Your answer 39. Otherwise a need on one leaf is a need on the whole other feature, and the features of a new project run one after another. |
| **D42** *(yours, 2026-12-02)* | **Who reads a planned node follows it.** A touch on a ghost keeps the task that gives it. A changed address is registered when said, or noticed at `finish`; the dependent touches get it in the same write: at once for a task in hand, when it starts for the others. | Your answer 41. In a new project every name is a guess; a guess that changes must cost one line, not a proposal and a click. It answers the open cases D2 and D3 with the same rule. |
| **D43** *(yours, 2026-12-02; changes D35)* | **A commit point is a task with `commit`, and nothing else makes one. It is committed when it closes.** No setting places commit points. With no mark the agent never commits, and that is said. | Your answer 43: a check mark, not a mode. A setting and a field said the same thing twice. |
| **D44** *(yours, 2026-12-02)* | **One landing, one message.** An open unit that must bring main in gets its merge leaf; what it needs from main, where the two meet, and *now or at the end* are lines of that leaf's brief. | Ask A18, story 1's finding 6: four rules each sent their own message for one `git merge`. |
| **D45** *(yours, 2026-12-02)* | **Closing is one act at every size.** When a task's last child is finished: its check, the net of what was built under it, its review, its commit. A leaf with a `with` ripple, a step and a unit all close this way. `[tasks] review` is `unit` · `step` · `leaf`. Done has three levels. `step` means: taken together. | Ask A19, merge 1. The same thing was written three times with three sets of words. |
| **D46** *(yours, 2026-12-02; changes D36's type, not its task)* | **A unit of work is a task with the mark `unit`, at any depth.** With no mark, the top task. A task above units holds words and rules and is never taken; the project task is that, and needs no type. A unit that grows gives its mark to its parts. | Ask A19, merge 2. "The top task, unless…" is a rule that changes with the depth; a mark repeats. |
| **D47** *(yours, 2026-12-02; changes D17)* | **A flag and a drift are one meeting, planned or happened: one table, five families. The settings table has fourteen families; a name follows its family unless it has a row of its own.** No name is renamed. | Ask A19, merge 3. One row for each of fifty names is fifty things to learn. |
| **D48** *(yours, 2026-12-02)* | **A situation is a question the core asks, and there is one verb to answer anything: `answer`.** One `answer` record. What a plan can answer in advance is `ok = { <name> = "<why>" }`. `settle`, `drift`, `confirm`, `undo`, `done` and the four `-ok` keys are gone. | Ask A19, merge 4. A new situation is then a name and its options, not a command. |
| **D49** *(yours, 2026-12-02; changes D18)* | **One walk says what holds for a task:** built in → the project → this clone → the tasks from the top down to it. Rules and skills add up; `[run]`, `[when]`, `experiment` and the other settings: the nearest wins. All of them may be on any task. | Ask A19, merge 5. Four fields each had their own rule for the same thing. |
| **D50** *(yours, 2026-12-02; changes D32's types)* | **A leaf that writes no code has one type, `no-code`.** A question (it has options), a finding (an agent closes it), a thing done by hand: three looks of it. The types are `work` · `ripple` · `merge` · `no-code`. A task's type is `type`; `kind` is a unit's own word; a planned node's kind is in its touch. | Ask A19, merge 6, and the word `kind` that meant three things. |

## 4. What you decided (2026-12-01), and what is still open

| # | Question | Your answer |
|---|---|---|
| **A1** | Where do tasks live in the first build? | **The shared folder in `.git/`** (D3). The ref later, to send it to another machine |
| **A2** | May a leaf write more than one node? | **No: one write, and its side effects are a ripple** (D8, D28). First answered *one main write and `also`*; changed the same day by your own design |
| **A3** | How are your verbs guarded? | **Commands, outside the agent's allow list** (D22) |
| **A4** | The default for who decides | **balanced** ([`model/05`](model/05-situations-and-settings.md) §2) |
| **A9** | The role `adds`, and *both, at the merge*? | **Yes** (D29). The one that lands late merges and resolves, rebases, or you are asked |
| — | Reopen a finished task, instead of a new one? | **Yes, and it must be logged** (D33) |
| **A10** | Should the tree hold a whole top-down plan? | **Yes: as a tree, with the task model, types of task, and a plan as a draft task** (D32) |
| **A11** | The step | **Yes** (D32) |
| **A13** | A new folder or file | **A task of its own with a short why; what is under it waits; the missing ones are appended** (D34). It replaced my layout and skeleton |
| **A14** | Keep the plan and link tasks to it, or turn it into tasks? | **Turn it into tasks, kept up to date; no link.** And one project task on top of a new project (D36) |
| — | A commit for every task? | **No: at commit points** (D35) |
| — | How is the design tested? *(2026-12-02)* | **Stories, on Miniblog** (D39) |
| — | A need between two features *(2026-12-02)* | **Only on what is used; what a parent waits for is computed** (D40) |
| — | A need across two branches *(2026-12-02)* | **Taken from their branch** (D41) |
| — | A node that others depend on changes *(2026-12-02)* | **Registered, and the dependents follow: at once when in hand, when they start otherwise** (D42) |
| — | Commits *(2026-12-02)* | **A mark on a task, `commit`, and nothing else** (D43) |
| **A18** | One landing, one message? *(2026-12-02)* | **Yes** (D44) |
| **A19** | The six merges of the check for doubles *(2026-12-02)* | **All six** (D45 to D50) |

Still yours to call. None of them stops TK0 or TK1; the step that needs each is named.

| # | Question | My pick | The other choice | Needed by |
|---|---|---|---|---|
| **A8** | The name **ripple** for the side-effect task | **ripple** | *follow-up* · *side effect* | TK1 (it is a word in the file) |
| **A5** | The plan file an agent writes: flat TOML with keys, or nested JSON? | **Flat TOML**; TK0 check 6 measures both | nested JSON, as a tour's `import` | TK5 |
| **A6** | K18 / C3: may an agent build on a leaf you have not reviewed? | **Yes, on its own branch** (the playground's default). It is one row of the table: `unreviewed-need` | no | TK12 |
| **A7** | The first screens: sidebar tree, panel, *Your turn*, ghosts. The Tasks page after | **Yes** ([`screens/01`](screens/01-first-screens.md)) | the page first (K13) | TK21 |
| **A12** | Which open edge cases go into the first build? | **Four**: a mass change (C4) · files that never flag (B6) · what `drop` says of the code that stays (E4) · the same plan twice (E11). Built under another name (D2) and a dropped creator (D3) are in since D42 ([`model/06`](model/06-edge-cases.md) §G) | none yet; or more | TK5, TK6, TK12, TK16, TK17 |
| **A15** | Rules and skills that must last are notes on the code tagged `rule`; rules for one job are on its task? | **Yes** ([`model/09`](model/09-context-rules-skills.md) §9) | on tasks only | TK3, TK4 |
| **A16** | The tag: `rule`, with a setting to rename it? | **`rule`** | another word | TK4 |
| **A17** | Project-wide rules as notes on the project's root need `.vnoc/root/` (21.10, planned, not built). Build it first, or keep project-wide rules on the project task until then? | **On the project task until then** | build 21.10 before TK4 | TK4 |

## 5. Where the code stands

**Cross-checked on 2026-12-02 against the TypeScript driver** (`../30-typescript-driver.md` on the branch `typescript-driver`, release
0.5.0 at `22ecc96`; not in `main` yet, and this folder's branch merges with it cleanly). What it changed here:

| The driver brought | In this folder |
|---|---|
| a third language: TypeScript and JavaScript have functions and classes as nodes | [`model/01`](model/01-task-and-touch.md) §3 said two drivers and gave TypeScript as the example of a file-only language |
| names with `#`, quotes and brackets; a second def of a name is `#2` | the rule for a ghost's address was "letters, digits, `_`": [`model/02`](model/02-ghosts-and-new-code.md) §6 |
| `outline_text(file, text)`: a text is outlined as its file | as built outlines a file as it was at a commit: it must pass the file ([`model/04`](model/04-drift-and-as-built.md) §4, TK0 check 4, TK17) |
| a def's ID is a line in the JSDoc block **above** the def, not inside it | **[check]** TK0 check 4: a touch's `seen` hash must not change when an ID is written there |
| `files.skipDirs` (`node_modules`) in the scan | the files that never flag start from it ([`model/06`](model/06-edge-cases.md) B6) |
| a call tree that costs a whole program | a rule said aloud: tasks ask a driver for outlines and text only ([`model/01`](model/01-task-and-touch.md) §3) |
| V-NOC's own `extension/` and `webview/` have nodes now | the story on V-NOC itself has leaves of two sizes; Miniblog gets a small TypeScript part ([`stories/02`](stories/02-the-project.md)) |


Read on 2026-12-01. Nothing about tasks exists in `crates/`, `extension/`, `webview/` or `shared/`.

| The core has | Used for |
|---|---|
| `userdata/atomic.rs` (`write_atomic`, `create_new`), `userdata/lock.rs` (a lock held by an open file, a wait loop) | every write to the store |
| `tours/record.rs`, `tours/fold.rs`, `tours/store.rs` (`append`): a log of JSON lines, replayed | the shape of `log.jsonl` and its reading. Not shared code at first: the same pattern, written for tasks |
| `node_ref.rs` (`NodeRef::Location { path, rest }`, `Id`), `Index::resolve_ref` | a touch's address, and "does this node exist here" |
| `tours/hash.rs` (`of(lines, marker_ids)`: a hash that leaves ID lines out) | a touch's `seen` hash |
| `driver_host.rs` `outline_text(file, text)` (an outline of text, not of a file on disk; with the file's name since the TypeScript driver) | as built: the outline of a file as it was at a commit |
| `tours/pin.rs` (`git show`, `status`, `rev-parse`, each call built in one file) | the pattern for `tasks/git.rs` |
| `search.rs`, `crates/vnoc-search` (names in six tiers, doc text) | ghosts in search |
| three drivers: `drivers/python`, `drivers/bend`, `drivers/typescript` (0.5.0) | which files have functions and classes as nodes |
| `agents.rs` (`Texts { skill, tour_skill, rules }`), `cli/guide.rs` | the third skill |
| `cli/args.rs` (clap; `Tour(TourCommand)`), `--json` with `"schema": 1`, exit codes | `Task(TaskCommand)` |
| `Project::open` (walks up to a `.git` entry; a worktree's `.git` is a file) | finding the store ([`storage/01`](storage/01-where-it-lives.md) §2) |

| The core does not have | Step |
|---|---|
| any diff of two versions by node (`futureplan/01-graph-diff` is "idea only") | TK17 |
| a way to find git's common folder | TK2 |
| a watcher outside the opened folder (the known hole of tours 03 §7) | TK0 check 2, TK21 |
| anything that starts an agent | TK30 |

## 6. Open checks

All in [`build/02-phase-0-checks.md`](build/02-phase-0-checks.md). The three that could change the plan:

| # | Check | If it fails |
|---|---|---|
| 1 | a folder of ours inside `.git/` survives `gc`, `worktree prune`, `worktree remove`, and is shared by a linked worktree | the store moves to the main checkout's `.vnoc/local/`, found through `git worktree list` |
| 2 | the extension can watch one file outside the opened folder | the core polls the store's `rev` file (one `stat`) |
| 4 | as built for 20 changed files in under a second **[measure]** | it is computed on `finish` and kept, not on every look |
