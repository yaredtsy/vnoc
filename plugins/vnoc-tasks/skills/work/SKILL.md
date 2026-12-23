---
name: work
description: Works the tasks of a V-NOC plan. Use when the user says "go", "next task", "work on the plan" or "continue", when the brief of a task is in your context, and when the user asks for a change to the code that has no task yet. Needs the vnoc command.
allowed-tools:
  - Bash(vnoc task show *)
  - Bash(vnoc task list *)
  - Bash(vnoc task outline *)
  - Bash(vnoc task path *)
  - Bash(vnoc task turn *)
  - Bash(vnoc task plan *)
  - Bash(vnoc task add *)
  - Bash(vnoc task edit *)
  - Bash(vnoc task need *)
  - Bash(vnoc task next *)
  - Bash(vnoc task take *)
  - Bash(vnoc task note *)
  - Bash(vnoc task finish *)
  - Bash(vnoc task hand-back *)
---
# Work a task

A task says which node to write, what to read first and what holds there: that is its **brief**. It comes by itself when a session
starts, and `take` and `next` print it.

## Start

- A brief in front of you with a task `doing`: go on with it.
- "go", "next task", "work on the plan": `vnoc task next`.
- A task the user names: `vnoc task take <id>`. To find it: `vnoc task list`, `vnoc task list --all`, `vnoc task show <id>`.
- Nothing is ready: tell the user why, as the answer says it. What waits for them is in `vnoc task turn`.

## Work it

1. **Read the brief.** WRITE is the node this task changes, CHECK is how it is judged, LEAVE is what stays as it is. HANDOFF is
   what the one before you left.
2. **Open only what you need.** CONTEXT names each node and why. MORE names the commands for the rest:
   `vnoc task show <id> --docs`, `vnoc task path <id> --to <node>`.
3. **Write a note** when you learn something the next session cannot see in the code: `vnoc task note "<what you learned>"`.
   For a command worth knowing, add `--ran "<command>" --got "<result>"`. A small change needs no note.
4. **Finish** with what changed, what you left out and what was unexpected:
   `vnoc task finish --changed "<what changed>" --left-out "<what>" --unexpected "<what>"`
   When there was nothing to change: `vnoc task finish --nothing "<why>"`.
5. **Commit when `finish` says so**, with its message as it is, the `Task:` line too. A commit that reverts a task's work ends with
   the same `Task:` line.

## Or hand it back

When you cannot finish, say why and what is next, so that whoever comes after starts there:

`vnoc task hand-back --why stopped --next "<what is next>"`

`--why` is `out-of-context`, `out-of-time`, `stopped`, `waiting` or `too-big`. With the id of a task you hold,
`vnoc task hand-back <id> --why stopped --next "<what is next>"` lets go of all of it.

## Asked for something that has no task

Make one, then take it. Look first, in `vnoc task list --all`: a task may be there.

- One node: `vnoc task add "<title>" --description "<what it does>" --changes <node>`.
  Part of a task that is there: add `--under <id>`. New code: `--creates <node> --node-kind function` (or class, file, folder).
- Several nodes: a plan file, whose form is in `vnoc guide task`. `vnoc task plan --file <file> --dry-run` shows what it would
  make, `vnoc task plan --file <file>` makes it.

It comes out *proposed*. Run `vnoc task approve <id>`: your program asks the user, and their yes is the approval. Then
`vnoc task take <id>`. `take` refuses while you hold another task: finish that one or hand it back first.

## What is the user's

- `approve`, `drop` and `answer` are the user's. Run one when they ask for it, and `approve` for a task you made for what they
  asked. Your program asks them.
- Never write `--as you`: it says that you are the user.
- `vnoc task take <id> --over` takes a task from another session. Use it only when the user says to go on with that session's work.
