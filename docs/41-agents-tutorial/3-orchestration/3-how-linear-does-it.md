# 3.3 How Linear does it

```
how Linear does it
├── the idea             an agent is a member of the workspace, and a person stays responsible
├── a session            one run of an agent on one issue, with a state Linear works out
├── activities           five things an agent can say
├── the clock            ten seconds, thirty minutes
└── what to take         for a task manager of your own
```

Linear is a task manager for teams of people. In 2025 it let agents in, and wrote down how an agent must behave there. It is
the nearest thing to a standard for "an agent inside a task manager". (Their agent API is a developer preview: it may change.)

## The idea

| Rule | How it shows |
|---|---|
| **an agent is a member, not a feature** | it is installed as an "app user" with its own name and icon. You mention it and assign to it like a colleague. It is not a paid seat, cannot sign in, cannot be a project lead |
| **a person stays responsible** | an issue has an **assignee**, always a person, and a **delegate**, the agent doing the work. In their words: "An agent cannot be held accountable" |
| **an agent always says it is an agent** | and it shows what it is doing, at once |
| **the workspace decides what an agent may reach** | an admin picks the teams; the agent asks for rights (to be assigned, to be mentioned) one by one |

Delegated issues still show under the person's *My issues*. A view can be filtered by delegate.

## A session

When you mention an agent or delegate an issue to it, Linear makes an **agent session**: one run of that agent on that issue.

| State | Means |
|---|---|
| `pending` | made, the agent has not answered yet |
| `active` | working |
| `awaitingInput` | it asked you something |
| `error` | it failed, and said so |
| `complete` | it gave its result |
| `stale` | it went quiet |

**The agent never sets the state.** Linear works it out from the last thing the agent said. An agent cannot say "I am done"
while its last message is a question.

What the agent is given at the start is one text, `promptContext`: the issue (title, description, team, labels, parent issue,
project), the comment thread that called it, other threads, and **guidance**. Guidance is written by people in the settings,
for the whole workspace and per team, and the team's wins.

## Activities

An agent speaks only in **activities**. There are five:

| Activity | Is | Example |
|---|---|---|
| `thought` | a note on what it is thinking. Also the first "I have this" | "Looking at the failing test" |
| `action` | a tool it used, with what on, and the result | "Searched: 4 files" |
| `elicitation` | a question to the person | "Which repository?" |
| `response` | the work is done: the result | "Opened a pull request" |
| `error` | it failed | |

A person's answer is a sixth kind, `prompt`, which only a person makes. A `thought` or an `action` can be marked passing
(`ephemeral`): shown until the next one replaces it.

An agent may also keep a **plan** on the session: a list of steps, each `pending`, `inProgress`, `completed` or `canceled`.
It sends the whole list each time.

Activities cannot be edited afterwards, and comments can. So Linear tells agent builders: rebuild the conversation from the
activities, never from the comments.

## The clock

| Limit | Or |
|---|---|
| the agent must show a sign of life within **10 seconds** of being called | the session is shown as not responding |
| it must keep saying something at least every **30 minutes** | the session is `stale`. Saying something brings it back |

## What to take

| Linear | The idea | In V-NOC |
|---|---|---|
| assignee and delegate | who answers for it, and who does it, are two things | `assigned` (who is meant to do it) and the claim (who has it now) |
| the state comes from the last activity | **state is read, never declared** | done is read from the code; ready, waiting and quiet are computed |
| five activities, no free form | few, fixed things an agent can say | the verbs: note · ask · finish · hand back |
| `elicitation`, and the session waits | a question is a first-class thing, and it has a state | `ask`, with options and a pick, shown in *Your turn* |
| 10 seconds, 30 minutes | **quiet is a state you can see** | no beat for a while: *quiet* |
| guidance by workspace and team | instructions set above reach what is under them | a document marked `always`; a kind's instruction |
| an agent is a member with rights | the manager decides what the agent may touch | later, with hooks: a guard |

The largest difference: **Linear does not know the code.** An issue is words. It cannot say that two delegated issues will
change the same function, or that an agent did what the issue said. That is the part V-NOC adds.

Next: [4. How Vercel does it](4-how-vercel-does-it.md)

Sources: [Linear: getting started with agents](https://linear.app/developers/agents) · [Developing the agent interaction](https://linear.app/developers/agent-interaction) · [Agent best practices](https://linear.app/developers/agent-best-practices) · [AI agents in Linear](https://linear.app/docs/agents-in-linear) · [Our approach to building the Agent Interaction SDK](https://linear.app/blog/our-approach-to-building-the-agent-interaction-sdk)
