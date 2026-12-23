# task: the plan as tasks

A plan is a tree of tasks, and each leaf writes one node. A task that has a write is a leaf; a task with tasks under it has none.
What an agent plans is *proposed* until the user approves it. All of a plan file becomes tasks, or none of it: a refusal lists
every reason and what would work. `--dry-run` shows what would be made and writes nothing.

## The plan file

Flat TOML: one `[[task]]` table for each task. `key` is a name you make up, and `under` names the key (or the id) it hangs on.
```
vnoc task plan --file - --dry-run <<'EOF'
[[task]]
key         = "unit"
title       = "Load the rates from a file"
description = "the rates come from billing/rates.toml, and a missing country stops the start"
check       = "pytest"
commit      = "tax: load the rates from a file"
plan        = '''
Finance owns billing/rates.toml. It is read once, at the start.
'''

[[task.doc]]
name   = "rules.md"
always = true
text   = "What apply_tax returns for a listed country does not change."

[[task]]
key         = "load"
under       = "unit"
creates     = "billing/rates.py::load_rates"
node-kind   = "function"
description = "read billing/rates.toml into a dictionary"

[[task]]
under       = "unit"
changes     = "billing/tax.py::rate_for"
description = "refuse a country that the file does not list"

[[task.reads]]
node = "billing/rates.py::load_rates"
why  = "what it returns"
EOF
```

## Its keys

A key V-NOC does not know is refused.

- **any task**: `key` · `under` · `title` · `description` (one line, at most 120 characters; a top task must have one) · `plan` (the
  text of its `plan.md`) · `check` (a command) · `kind` · `commit` (a message) · `review` · `branch` · `needs` (keys it waits for) ·
  `assigned` · `due` (a day, only one the user gave) · `children` · `ok` (answers a warning: `ok = { wide = "<why>" }`) · `skills` ·
  `labels` · `home`
- **a leaf's one write**: `creates` with `node-kind` (function, class, file, folder) · `changes` · `adds` · `removes`. Each other
  node that must change is a leaf of its own
- **no code**: `no-code = true`, with `options` when it is a question. A task with no write, no tasks under it and no `no-code` is a
  draft
- **`[[task.reads]]`**, after its task: `node` and `why`, both required · `from` (the draft that will make the node)
- **`[[task.doc]]`**: `name` and `text` (a file of the task), or `path` (a file of the repository), or `url` · `why` · `always`
  (everything under the task gets it)
- **`docs`**: the names of documents of the tasks above that this one needs
- **splitting a draft**: `about` · `gives` · `not-given`

## Your verbs

```
vnoc task list --all
vnoc task show <id>                               # the brief of a task
vnoc task outline <id> --nodes                    # the tree, with each leaf's node
vnoc task path <id> --to <node>                   # the way to another task, or to a node
vnoc task turn                                    # what waits for the user
vnoc task plan --file <file>                      # --replace <id> or --under <id> to plan again
vnoc task add "<title>" --under <id> --changes <node>
vnoc task edit <id> --description "<line>"
vnoc task need <id> --on <id> --why "<why>"
vnoc task next [<id>]                             # the next leaf that is ready, and its brief
vnoc task take <id>
vnoc task note "<what you learned>"
vnoc task finish --changed "<what changed>"
vnoc task hand-back --why stopped --next "<what is next>"
```

`vnoc task approve <id>`, `drop` and `answer` are the user's: your program asks them.
