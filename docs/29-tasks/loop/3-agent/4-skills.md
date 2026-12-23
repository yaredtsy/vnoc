# 29 · loop 3.4. Skills

```
skills
├── 1. what a skill is for     how to do it well. Never what must happen
├── 2. three skills            work a task · split a level · draw a page
├── 3. how each is written     short, with the state injected
├── 4. how a skill is reached  the brief names it
└── 5. a skill of yours        named by a kind
```

## 1. What a skill is for

| | A hook | A skill |
|---|---|---|
| runs | always, at its moment | when the model opens it |
| holds | what must reach the agent: its task, its inbox | how to do a job well: the steps, the judgement, an example |
| costs | its words, each time it speaks | its name and description on every turn; its body once opened |

The division is the rule of [`3-hooks.md`](3-hooks.md) §1. A skill that the work depends on is a mistake: move that part to
the brief.

## 2. Three skills

All in the plugin, under its name.

| Skill | For | Opened | Slice |
|---|---|---|---|
| **`work`** | working a task that is in hand: when asked for something that has no task, add one and take it · read the brief · answer what is in FOR YOU first · open only what you need · a note when you learn something the next session cannot see in the code, passed on when others must know · finish with the three lines, or hand back and say why | by the model, when a brief is in its context; or `/vnoc-tasks:work` | L1 |
| **`split`** | turning a draft into the next level: two to five children · a title and a description for each · a leaf is one write · what others expect from this draft · stop at one level | named by a draft's brief; or `/vnoc-tasks:split <id>` | L2 |
| **`explain`** | drawing a level as a page for people: one self-contained HTML file · the children as blocks, built up one at a time · a line under each · links up and down · only what the plan says | `vnoc task explain <id>`; or `/vnoc-tasks:explain <id>` | L2 |

Not skills: the rules of the project (a document marked `always`, or a rule note on the code), and the instruction of a kind.
They come in the brief.

## 3. How each is written

```markdown
---
name: split
description: Turn a V-NOC draft task into its next level of tasks. Use when a brief says "split it", or when asked to plan or break down a task.
when_to_use: plan this task, break this down, split the draft, what are the parts of
argument-hint: [task id]
allowed-tools: Bash(vnoc task show *), Bash(vnoc task plan *)
---

## The draft

!`vnoc task show $0 --for-split`

## How to split it
…
```

| Rule | Why |
|---|---|
| **the description says when to use it, key case first, in words a person would type** | it is the one thing that decides whether the skill is opened. It is cut at 1,536 characters, and all descriptions together share about 1% of the window |
| **under 100 lines** (Claude Code's limit of advice is 500) | once opened, a skill's body stays in the conversation |
| **the state is injected, not asked for**: `` !`vnoc task show $0 --for-split` `` runs before the model reads the skill, and its output takes its place | the skill starts with the draft in front of the model: no turn is spent fetching it |
| **`allowed-tools` names the verbs the skill uses**, never `vnoc task *` | the commands of the loop need no yes from you, and the star would take in `approve`, `drop` and `answer`, which are yours (D22). `work` names the agent's: `show`, `list`, `outline`, `path`, `turn`, `plan`, `add`, `edit`, `need`, `next`, `take`, `note`, `finish`, `hand-back`. **The skill itself may need a yes**: in L0 a skill with an injected command was refused in a run with no person until `Skill` was allowed. `vnoc agent install` adds the rule for the plugin's skill, and says so |
| a long example is a file beside `SKILL.md`, named from it | read only when wanted |
| a skill teaches at most ten rules, each one a thing an agent got wrong twice in a trial | [`../../agents/04`](../../agents/04-the-skill.md): written last, from failures. A rule the tool can check is a refusal, not a sentence |

## 4. How a skill is reached

Left alone, a skill is opened sometimes. Three things raise it:

| | |
|---|---|
| **the brief names the skill for the job in front of the agent** | a draft's brief ends with one plain line: *use the skill `vnoc-tasks:split` for it*. The words matter. Measured in L0 (Haiku, ten runs each): that line, the skill was opened in 10 of 10; no line, 9; *read the draft, then use the skill*, 4: the agent went looking for a draft to read, and did the work without the skill. Ten runs is few: measured again with the real skill in L2 |
| **a command can call it for you** | `/vnoc-tasks:split k2a1`, and the buttons **Split it ▶** and **Explain ▶** on screen send the same |
| **the essentials are not in the skill** | the brief already carries what the work cannot do without. An agent that never opens `work` still has its task, its files and its check |

Whether a skill was opened is counted (Claude Code reports it as an event, `skill_activated`), and the benchmark has it as a
number for each run ([`../4-measure/2-report-and-benchmark.md`](../4-measure/2-report-and-benchmark.md) §3).

## 5. A skill of yours

A project has ways of its own: how a migration is written, how a release is cut. They are skills in the project
(`.claude/skills/`), and **a kind names them**:

```toml
[tasks.kind.migration]
icon        = "database"
description = "a change of the schema, with its way back"
instruction = "Write the down migration first."
skills      = ["db-migrations"]
review      = true
```

A task of that kind, and everything under it, has in its brief: *use the skill `db-migrations`*. The core checks that the
skill is installed for the agent the task is assigned to, and says so when it is not
([`../../model/09`](../../model/09-context-rules-skills.md) §5).

Next: [`5-agents-and-roles.md`](5-agents-and-roles.md)

Sources: [Extend Claude with skills](https://code.claude.com/docs/en/skills) · [AGENTS.md outperforms skills in our agent evals](https://vercel.com/blog/agents-md-outperforms-skills-in-our-agent-evals)
