# 29 · agents 01. Reaching the agent

```
reaching the agent
├── 1. two directions
├── 2. way 1: the inbox            every command the agent runs carries what it must know
├── 3. way 2: hooks                alive · told at once · cannot stop in silence · cannot leave the plan unseen
├── 4. way 3: wait                 an agent that listens
├── 5. way 4: run                  V-NOC starts the agent
├── 6. MCP                         still postponed
└── 7. what is built when
```

How do we communicate with the agent? 27 §3 answered it for tours (the chat, then a listening agent, then
the extension starting one). Tasks use the same order, with one way added in the middle: hooks.

## 1. Two directions

| Direction | Easy or hard | How |
|---|---|---|
| **agent → V-NOC** | easy: the agent has a shell | it runs `vnoc task …` ([`02`](02-commands.md)). Each command is a line in a log; the canvas follows the store's `rev` |
| **V-NOC → agent** | **hard: an agent listens to nobody.** It reads what a command prints, and what its own tool puts in front of it | the four ways below |

What has to reach it:

| Message | From | How soon it matters |
|---|---|---|
| its work: the brief | the plan | when it asks |
| an answer to its question | you | when it comes back to that leaf |
| **sent back**: a plan, a finished leaf, a proposal | you | before it builds more on it |
| **stop**: hand this back | you | now |
| a flag appeared on a node it is writing | another unit's plan | before it writes more |
| the plan or a rule above it changed, and what that means for its leaf | you: the quiet mark, one line. Once pass-down is built (after stop 2): the lead that passed it down ([`../model/07`](../model/07-plans-and-tasks.md) §4.5) | before it finishes; it is not stopped in the middle of a step |
| drift: a node it will write changed | a pull, another unit | before its first write |
| what it waited for is ready | another leaf finishing | when it has nothing else |

## 2. Way 1: the inbox

**Every `vnoc task` command an agent runs prints first what it has not read.** It works in every agent that has a shell. **It is built
with the hooks (TK19)**, which put the same messages in front of the agent between its tool uses: one inbox, two ways in. Before them,
what concerns a leaf is in its brief (`next`, `show`): a send-back's line is its first part.

```
$ vnoc task note "moved the body into the try"
 ┌ FOR YOU, since your last command ─────────────────────────────────────────────────────────────┐
 │ 10:44  you sent back 1.2 + find_discount:  "Return None for an unknown code, do not raise."   │
 │ 10:45  a flag: B.1 (claude-D) also changes app/checkout.py::checkout_order.  Yours to answer: │
 │        vnoc task answer q12 first <id> --why "…"   |   no-effect --why "…"                  │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
 noted on 2.3 (e14)
```

| Rule | Why |
|---|---|
| the inbox is computed: the records of the tasks this session's name holds, written by someone else, after the last `read` record | no second file to keep true |
| printing it writes the `read` record | it is shown once |
| **a message that must not be missed refuses the write**: after a `sent-back`, a `stop`, **a change by someone else to the plan of the leaf in hand** (its touches, its ripple, its `plan.md`: the core keeps a hash of each when the leaf is taken), or a situation set to `agent`, `confirm` or `you` on the leaf in hand, the commands that write (`note`, `touch`, `finish`) fail with the message and exit code `3`, until the agent has run `vnoc task show <id>` or answered | a tour's Stop (tours D10): the agent's next write reads it and is refused. An agent cannot say "I did not see it" |
| **a quiet mark on the leaf in hand is one line in the inbox, and refuses nothing**: the words above it changed (`parent-changed`), something was learned beside it (`learned`). The line says what changed and the command that shows it: *"the plan of Miniblog changed: + a comment has an author. `vnoc task show k2a1 --changes`. Still right, or change your plan."* `finish` says it once more while it is not answered | the holder meets it at its next command, not at its next leaf. It may not matter to this leaf at all, so it does not stop the work |
| `--json` carries the same under `"inbox"` | |
| it costs nothing when empty: one line is not printed | |

Its limit: it reaches the agent **only when the agent runs a command**. An agent deep in a step, or one that finished its turn and
sits at its prompt, hears nothing. The skill's rule (a note before starting, a step after each step) keeps the gap to one step. The
next two ways close it.

## 3. Way 2: hooks

A hook is a command the agent's own program runs at its own events, whether or not the model thinks of it (21.08 §2: "the one
thing a plugin gives that a command and a skill cannot"). Claude Code has them; `vnoc agent install` can write them, as it writes the
skill. **Everything in this section is from a reading of the documentation on 2026-12-01
([`../research/01`](../research/01-other-tools.md) §C) and is `[check]` TK0 check 5 before any of it is built.**

One command, `vnoc task hook <event>`, reads the hook's JSON on standard input (it carries the session's id and the folder) and
answers in the hook's own form. Four uses:

| Hook | Runs | `vnoc task hook` does | It gives |
|---|---|---|---|
| **when a session starts** | once | writes nothing into a file; prints the brief of the started leaf under what the session's name holds, if any | a session that was restarted knows where it was: the same id is the same name, and the claim is in the store |
| **after a tool is used** | often | touches `beats/<leaf>`. If the inbox has a message that must not be missed, puts it in front of the model | **alive** without guessing from files (D24); **told at once**, in the middle of a step |
| **before a file is edited** | on every edit | asks: is this file one a touch of the leaf in hand names (or the rest of such a file)? If not: a line for the model, *"`app/orders.py` is not in your plan. Say so first: `vnoc task touch …`"*. If another unit's `doing` leaf writes a node in that file: says who | **leaving the plan is said first** becomes something the tool reminds, not something the skill hopes. Whether it only warns or refuses the edit is the row `left-the-plan` of the table |
| **when the agent wants to stop** | at the end of a turn | if the session's name holds a leaf that is `doing` with no `finish`, `hand-back` or `ask` since it was taken: answers "do not stop", with *"You hold 2.3. Finish it, hand it back with a note, or ask."* Once; a second stop is let through, and the core writes the handoff's read half alone | **an agent cannot go silent with a leaf in its hands** |

| Rule | Why |
|---|---|
| a hook never takes more than a few milliseconds and never fails the agent's tool: on any error of its own it prints nothing and exits `0` | a broken hook must not break someone's session |
| hooks are installed only when you say yes, as the permission rules are (21.07) | they are lines in your agent's settings file |
| an agent without hooks (Codex, Gemini CLI, others, as far as read) gets ways 1 and 3 and loses nothing but the speed | hooks make it better; they are not what it stands on |
| the file-edit hook works on files; the node is found from the line when the tool gives one, else it is the file | coarse, and that is enough for a reminder |

Its limit: it reaches an agent **that is running**. A session that ended is reached by way 4 only.

## 4. Way 3: wait

`vnoc task wait` blocks until something is in the inbox or a need of what this session's name holds is met, prints it, and exits. The
skill's loop: *nothing ready and something open → `wait` → act → `wait`*.

| Exit | Means |
|---|---|
| `0` | something was printed |
| `1` | nothing arrived in the time given: run it again, or stop |

It is 27's `vnoc tour wait`, with the same worry: every agent has a time limit for one command, so `wait` returns after a while with
"nothing yet", and each return is a turn that costs tokens. 27's TI0 measures that limit; whichever of TI0 and TK0 runs first
answers it for both.

It is for the agent that has asked a question and has no other leaf: without `wait` it ends its turn and you must wake it by hand.

## 5. Way 4: run

V-NOC starts the agent itself: `vnoc task run <id>`, behind `▶` on a task. Phase 4, [`03`](03-agent-and-model.md) §3.

It is the only way to reach an agent **that is not there**: a leaf sent back overnight, an answered question whose session is gone.
With the session's id (from the hook of §3, or from `run`'s own output) it continues that session; without, it starts cold, and the
brief is the context. That is why the brief is written for a stranger ([`02`](02-commands.md) §3).

## 6. MCP

Still postponed, for 21.08's reasons. Tasks add nothing to them: every agent on the list has a shell; `wait` is the warm channel;
hooks do what a server's notifications would. What would bring it back is unchanged (a host with no shell; one router for VS Code's
own agent). When it comes, `vnoc mcp` gets the task verbs with everything else.

## 7. What is built when

| Way | Phase | Then a message reaches the agent |
|---|---|---|
| before them: **the brief** | from TK4 | when it runs `next` or `show` |
| **1 the inbox** and **2 hooks** | together, TK19, Claude Code first | at its next command, and within one tool use; and it cannot stop holding a leaf |
| **3 wait** | 4 (TK31) | while it listens |
| **4 run** | 4 (TK30) | even when it is gone |

And toward you there is one way from the start: the store changes, `rev` moves, the tree and *Your turn* follow
([`../screens/01`](../screens/01-first-screens.md)). In phase 1, before any screen: `vnoc task turn` prints the list.

Next: [`02-commands.md`](02-commands.md)
