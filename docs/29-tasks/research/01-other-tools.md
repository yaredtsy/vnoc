# 29 · research 01. Other tools: what to take

```
other tools
├── 0. how this was read
├── A. where tasks are stored
├── B. the file's form and the ids
├── C. starting and talking to local agents · model per task · knowing an agent's state
├── D. declaring what will be written; conflicts between parallel agents
├── E. code that is planned and not written
└── F. what is taken, and where it went
```

## 0. How this was read

On 2026-12-01, by a research pass that fetched each project's own README or documentation. Vercel Board and Linear are not here:
the playground has them (06, 10). The pages were read through a tool that summarises, so a name or a flag here may be a little off.
**Read** = it was on the page. **Not found** = the page did not load or did not say. Anything this plan builds on is checked again
by hand in TK0 (check 5) before code depends on it.

## A. Where tasks are stored

| Tool | What it does | Read from |
|---|---|---|
| **Beads** | *Read.* Today a Dolt database is the truth (`.beads/`), and `issues.jsonl` is only an export. **Before, it was JSONL files in git with SQLite beside them as a cache**, and its author left that: "the sqlite+jsonl backend is clearly me reaching for Dolt without knowing about it"; the write-up calls the sync between the two "potentially finicky" | github.com/steveyegge/beads · dolthub.com/blog/2026-01-15-a-day-in-gas-town |
| **git-bug** | *Read.* Every change is an operation; operations are packed into git objects under their own refs, which can be pushed and fetched. Two sides merge by clocks kept in the data. **It keeps an index of its own inside the git folder, `.git/git-bug`**, and a lock file for the repository | git-bug's `doc/design/data-model.md`, `architecture.md` |
| **git-appraise** | *Read.* Reviews as git notes under `refs/notes/devtools/…`, one JSON object per line so that two sides merge by taking every line once | github.com/google/git-appraise |
| git's own rules | *Read.* All `refs/*` are shared by every worktree (but `refs/bisect`, `refs/worktree`, `refs/rewritten`). Notes refs are not pushed or fetched unless you set it up | git-scm.com/docs/git-worktree, git-notes |
| **Backlog.md** | *Read.* One markdown file per task with a header, in `backlog/` in the working tree; folders for drafts and archive. It tells agents to use its command or its MCP server and not to edit the files, "to keep field types consistent" | github.com/MrLesk/Backlog.md |
| **Task Master** | *Read.* One `tasks.json` in the working tree; tags on top, a list of tasks in each; ids are numbers | github.com/eyaltoledano/claude-task-master |
| **Emdash**, apps of its kind | *Read.* A local SQLite database of the app's own, outside the repository | github.com/generalaction/emdash |
| **Claude Code's own task list** | *Read.* Files under `~/.claude/tasks/<id>`; a list can be shared by sessions through a setting; claiming uses a file lock | code.claude.com/docs (interactive mode, agent teams) |

**What it says to us.** The shape everyone ends at: **the mergeable form is the truth** (a file per task, or lines only added), and
an index is only a cache. Beads is the warning against two stores. git-bug is the precedent for a folder of ours inside `.git/`.
Tools that keep tasks in the working tree are seen by one branch at a time, which is the thing K10 set out to avoid.
→ D3, D4, D5.

## B. The file's form and the ids

| Tool | |
|---|---|
| Beads | *Read.* Short ids from a hash (`bd-a1b2`), "to prevent merge collisions"; children as `bd-a3f8.1`, `bd-a3f8.1.1` |
| git-bug | *Read.* The id is a hash; you type a start of it, seven characters or more |
| Backlog.md | *Read.* `TASK-1`, a prefix you set; read commands have `--json` with a versioned shape |
| Task Master | *Read.* `id, title, description, status, dependencies, priority, details, testStrategy, subtasks` |
| a version in the data | *Read.* git-bug in every commit; Beads refuses a database newer than the program |

→ short ids that can be typed by their start; `format = 1` in the store; `--json` with `"schema": 1`
([`../storage/02`](../storage/02-the-files.md)).

## C. Agents: starting, talking, the model, the state

| Tool | What it does |
|---|---|
| **Vibe Kanban** (its Claude Code runner) | *Read.* Starts `claude` with `-p`, `--output-format=stream-json`, `--input-format=stream-json`, and optionally `--model`, `--effort`; takes the session's id from the first line of output that has one; continues with `--resume <id>`. A hook before each tool use carries approvals; a hook at stop can add a reminder to commit. (It can also pass a flag that skips permission questions. We do not: [`../agents/03`](../agents/03-agent-and-model.md) §3.) Its README says the project is being wound down |
| **Claude Squad** | *Read.* One tmux session and one worktree per agent. **It knows an agent's state by reading the terminal's text**: a hash of the screen to see movement, fixed sentences to see a prompt. Brittle |
| **Emdash** | *Read.* Adds marked hook lines to the agent's own settings to follow status; they do nothing in a session started elsewhere |
| **Claude Code** | *Read.* Without a window: `-p`, `--output-format text\|json\|stream-json`, `--resume <session>`, `--continue`, `--model`, `--allowedTools`, `--permission-mode`, `--append-system-prompt`. Hooks get JSON on standard input with `session_id`, `transcript_path`, `cwd`, the event's name; tool events add the tool and its input; the stop event adds the last message. A hook before a tool can refuse it; a hook at stop can make the agent go on. A notification event tells of a permission prompt and of idleness. Only the session-start event is said to carry the model. Hooks run under `-p`. It can make its own worktree (`--worktree <name>`), and a run without a window leaves it locked |
| **Claude Code agent teams** | *Read.* Experimental. A shared task list with states and dependencies, a mailbox per teammate, a file lock for claiming. Its own page: **"Two teammates editing the same file leads to overwrites. Break the work so each teammate owns a different set of files."** A known limit: teammates sometimes do not mark a task done, and the ones that wait on it stay blocked |
| **Codex CLI** | *Read.* `codex exec "<task>"`; `--json` for events as lines; `-m` for the model; `codex exec resume <id>`. *Not found:* hooks |
| **Gemini CLI** | *Read.* `-p`, `-m`, `--output-format text\|json`. *Not found:* continuing a session |
| **Task Master** | *Read.* Three roles of model: main, research, fallback |
| telling an agent the tool exists | *Read.* Beads writes `AGENTS.md` and has a command that prints its workflow at the start of a session; Backlog.md writes a stub that sends the agent to its own instructions command |

→ the four ways of [`../agents/01`](../agents/01-reaching-the-agent.md); the table of agents and "no reading of the screen" in
[`../agents/03`](../agents/03-agent-and-model.md) §3; a model for planning beside the model for work (§1 there). Agent teams' own
sentence is the gap this feature fills.

## D. Declaring what will be written; conflicts

| Tool | What it does |
|---|---|
| **MCP Agent Mail** | *Read.* An agent **reserves file paths** (globs) for a time, with a reason. Reservations are advice: a call answers with what was granted and what conflicts. An optional pre-commit guard refuses a commit that crosses another agent's exclusive reservation. A reservation is stale after a time with no activity, where activity counts mail, file changes and git; releasing one by force is a deliberate act |
| **Claim Plane** (a paper and a repository, 2026) | *Read.* Before writing, a worker declares its intent: a base commit, files, and for Python **symbols**; each operation is *committed* or *contingent*. The answer is one of: parallel, ordered, serialized, denied. It checks the staged diff against what was admitted. A contingent thing is promoted at the first real change. Its own evidence is small (six pairs) |
| **Clash** | *Read.* Simulates a merge between every pair of worktrees in memory, and runs as a hook before each edit to ask the user. The agent's program does not show the reason in its prompt |
| **Grove** | *Read.* Scores each pair of branches on five layers: file, hunk, symbol, dependency, schema. The dependency layer (one branch changes what another imports) is its worst colour |
| **Jujutsu** | *Read.* A conflict is stored as a state that can travel through rebases without being resolved; its operation log merges two heads without a lock |

**What it says to us.** Everyone who declares, declares **files**, and advises instead of locking. Claim Plane is the nearest: symbols,
a base commit, and a check of what was really written against what was declared. That is touches, `base`, and as built, arrived at
separately. Nobody has needs computed from planned code, or a settings table for who decides.

| Their thing | Ours |
|---|---|
| a reservation with a reason | a touch with a `why` (D7) |
| advice, not a lock | a flag never stops anyone by itself (the playground) |
| stale by no activity, where activity is more than a timer | quiet by no beat, with the files as a fallback (D24) |
| a base commit in the intent; the diff checked against it | `base` on a claim; as built (D16, D25) |
| contingent scope | **not taken now.** A touch with the role *may change*, which flags only once it is real, would cut `read-while-changed` noise. Written here as the first thing to try if flags turn out noisy |
| a hook before an edit | the file-edit hook of [`../agents/01`](../agents/01-reaching-the-agent.md) §3, with the reason in the line the model reads |
| the dependency layer | `read-while-changed` |
| a conflict as a state that travels | an open flag does not stop work; the settings say when it does |

## E. Code that is planned and not written

Nothing found. No tool read here has planned code as nodes, draws it, searches it, or computes waiting from it. Beads has a
dependency type for work found while working, and a *ready* query; both are about tasks, not code. Ghosts are ours to get right, and
there is no one to copy for [`../model/02`](../model/02-ghosts-and-new-code.md).

## F. What is taken, and where it went

| # | Idea | From | Went to |
|---|---|---|---|
| 1 | the mergeable files are the truth; no second store | Beads' change of design | D3, D5 |
| 2 | a folder of our own inside `.git/` | git-bug | D3 |
| 3 | lines only added, merged by taking each once | git-appraise | `log.jsonl`, `answers.jsonl`; the ref later |
| 4 | ids typed by their start; a version in the store | Beads, git-bug | [`../storage/02`](../storage/02-the-files.md) §1, §5 |
| 5 | *ready* and *claim* as the two core questions, the claim atomic | Beads | `next` |
| 6 | start the agent's own program with its own flags; take the session's id from its output; never read its screen | Vibe Kanban, against Claude Squad | [`../agents/03`](../agents/03-agent-and-model.md) §3 |
| 7 | hooks for state, for a reminder at stop, for a check before an edit | Vibe Kanban, Emdash, Clash | [`../agents/01`](../agents/01-reaching-the-agent.md) §3 |
| 8 | a model for planning and a model for work | Task Master | [`../agents/03`](../agents/03-agent-and-model.md) §1 |
| 9 | a base commit in the claim; what was written checked against what was declared | Claim Plane | D16, D25 |
| 10 | stale by activity, released on purpose | Agent Mail | D24; `quiet` is always yours |

Back: [`../README.md`](../README.md)
