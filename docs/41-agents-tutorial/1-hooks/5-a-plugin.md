# 1.5 A plugin ▶

```
a plugin
├── what it is        a folder that carries hooks, skills and helpers to any project
├── do                run the toy project with the plugin, and no settings file
├── the folder        five places, one manifest
└── what it costs, and what V-NOC's will be
```

## What it is

In step 3 the hooks lived in the project's own `.claude/settings.json`. That works for one project. **A plugin is the same
things in a folder of their own**, so that any project can switch them on, and a team installs them in one step.

A plugin can carry: **hooks** · **skills** (instructions Claude loads when it needs them) · **agents** (subagents,
[part 2](../2-context/3-subagents.md)) · **commands** · MCP servers.

## Do

`try/3-plugin/state-keeper` is the three hooks of step 3 as a plugin, with one skill and one helper. `try/3-plugin/project` is
the toy project **with no `.claude` folder at all**.

```bash
cd docs/41-agents-tutorial/try/3-plugin
claude plugin validate ./state-keeper          # should end with: ✔ Validation passed
cd project
claude --plugin-dir ../state-keeper
```

In the session: type `/hooks` and find the three hooks, each marked as coming from the plugin. Then type `go`.

*You should see:* the same three behaviours as in step 3: it knows the task, it is refused outside it, it writes the note.
*Why:* the project has nothing; the plugin brought everything. `--plugin-dir` loads a plugin for this one session, which is how
you develop one. After you change a file of the plugin, `/reload-plugins` picks it up.

Put the toy back with `sh ../../reset.sh`.

## The folder

```
state-keeper/
├── .claude-plugin/
│   └── plugin.json            the manifest. Only this file goes in this folder
├── hooks/
│   └── hooks.json             the hooks: the same shape as in settings.json, under one "hooks" key
├── scripts/                   the programs the hooks run (any name)
├── skills/
│   └── handoff/SKILL.md       a skill: how to write the note
└── agents/
    └── reviewer.md            a subagent: reads, cannot edit
```

The manifest needs one thing, a name:

```json
{
  "name": "state-keeper",
  "description": "Keeps one task in STATE.md: loads it at the start, guards its files, asks for a handoff note at the end",
  "version": "0.1.0",
  "author": { "name": "V-NOC tutorial" }
}
```

A hook inside a plugin finds its own files with `${CLAUDE_PLUGIN_ROOT}`:

```json
{ "type": "command", "command": "python3 \"${CLAUDE_PLUGIN_ROOT}\"/scripts/load_state.py" }
```

| Rule | Why |
|---|---|
| everything a plugin brings is named after it: the skill is `state-keeper:handoff` | two plugins can both have a `handoff` |
| `${CLAUDE_PLUGIN_ROOT}` is the plugin's folder. `${CLAUDE_PLUGIN_DATA}` is a folder that survives an update | keep nothing you need in the plugin's own folder |
| `$CLAUDE_PROJECT_DIR` is still the project | the scripts read `STATE.md` from there |
| a `CLAUDE.md` inside a plugin is not read | instructions go in a skill |

## A skill, in one minute

`skills/handoff/SKILL.md` is a text with a small header: a `name` and a `description`. **Only the name and the description
are in Claude's context.** The body is read when Claude decides the description fits what it is doing. So a skill is cheap to
have, and it is a *maybe*: Claude can fail to open it ([Vercel measured this](../3-orchestration/4-how-vercel-does-it.md)).
A hook is an *always*. Use a skill for how to do something well, a hook for what must happen.

## What it costs

| | |
|---|---|
| **context** | the name and description of every skill, agent and command of every switched-on plugin are sent on every turn. `claude plugin details <name>` shows a plugin's parts and their size |
| **trust** | a plugin's hooks run as you. Install only what you would run yourself |
| **installing** | from a marketplace, in the session: `/plugin`. A marketplace is a git repository with a list of plugins |

## What V-NOC's plugin will be

Thin. The same folder, and every hook is one line:

```json
{ "type": "command", "command": "vnoc task hook session-start" }
```

`vnoc task hook <event>` reads the event's JSON, and answers as the three scripts here do. Everything it knows comes from the
task store, so it is tested like any command of the core, with no agent running. The plugin itself has nothing to get wrong.

Next: [part 2, context](../2-context/1-why-less-is-more.md)

Sources: [Create plugins](https://code.claude.com/docs/en/plugins) · [Plugins reference](https://code.claude.com/docs/en/plugins-reference)
