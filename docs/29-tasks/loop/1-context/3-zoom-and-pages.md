# 29 · loop 1.3. Zoom, and a page for people

```
zoom and pages
├── 1. four levels            the map · the brief · the detail · the code
├── 2. one level at a time    for the agent that works, and for the one that plans
└── 3. a page for people      the same unfolding, drawn: a person learns the plan as it grows
```

## 1. Four levels

Each is one command, and each has a limit, so that opening one more thing never fills a context.

| Level | Shows | Command | Limit |
|---|---|---|---|
| **0 the map** | tasks as one line each: number, title, description, state | `vnoc task outline [<id>] --depth 1` | one level under the task named, unless a depth is asked |
| **1 the brief** | one task: all an agent needs to work it | `vnoc task show <id>` | none: its size is printed with it ([`1-the-brief.md`](1-the-brief.md) §3) |
| **2 the detail** | one thing of it, whole: a document, the log, what holds from above | `show <id> --doc <name>` · `--log` · `--from-above` | asked for one at a time |
| **3 the code** | a node: its text, its notes | `vnoc show <node>` · `vnoc code <node>` | one node |

## 2. One level at a time

| Rule | Why |
|---|---|
| **an agent is given level 1 for its own task. Everything else it opens itself** | *just in time*: a path costs a line, the thing at its end costs a page. The agent loads what it chooses ([Anthropic](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents)) |
| **what a leaf surely needs is not left to zoom**: its path, its context nodes and where each is, what holds from above | agents are poor at noticing what they miss |
| **`outline` unfolds one level by default** | a plan is read as it was written: the top, then one branch. An agent that asks for the whole tree of a big project has filled its window with tasks that are not its own |
| **every answer ends with the next step**: the brief's MORE; under an outline, *`vnoc task outline k8c2` opens add comment* | reveal on demand needs a visible door |
| a planner that splits a draft is given: the draft's brief, its level (BESIDE), and what others expect from it. Not the levels below its siblings | a split is made with the level in view, and nothing further ([`../3-agent/2-writing-a-plan.md`](../3-agent/2-writing-a-plan.md)) |

## 3. A page for people

An agent learns the plan by unfolding it one level at a time. **A person can learn it the same way, from a page drawn for each
level.** FR9 built the place for it: an `.html` file in a task's folder is a document, opened in the editor in a sandboxed
viewer.

```
 ▣ Miniblog            learn.html     three boxes: add post · add comment · add follows; arrows where one waits for another
 ├ ◇ add post          learn.html     the store, the api, the page: how a post travels through them
 └ ◇ add comment       learn.html     …
```

| Rule | Why |
|---|---|
| **a page is about one level**: this task, its children, and how they join (the needs and the meetings between them, [`2-the-graph.md`](2-the-graph.md) §3). It links to its children's pages, and to the page above | one screen, one idea. The reader goes down a level by a click, as the agent does by a command |
| **an agent writes it**, with the skill for it ([`../3-agent/4-skills.md`](../3-agent/4-skills.md)): one self-contained file, no network, its own script and style. The skill says how to draw it: the parts as blocks in an isometric view, built up one at a time, a line of words under each | the model draws well in HTML; the core draws nothing. An animation that builds the picture piece by piece is the same slow unfolding, for the eye |
| **it is made on request**: `vnoc task explain <id>` gives an agent the job, with the level as data (`outline <id> --depth 1 --json`, with needs and meetings). A kind or a setting can ask for it at every split: `explain = true` | a page costs an agent's turn, so it is asked for, never assumed |
| **the page is made *from* the level, and its row says when the level has moved on**: an edit, or a message kept, on the task or on a child, later than the page was written. Read from the logs; nothing is kept for it | when the level changes, the page is not rewritten. Its row says *drawn before the last change · Draw again ▶* ([`../2-change/1-messages.md`](../2-change/1-messages.md)) |
| the brief of an agent names a page and never prints it | a page is for people (FR9) |
| the facts on a page are the store's: titles, descriptions, states, edges. The agent adds the picture, not the content | a page that explains what the plan does not say is a second plan |

**What it is for.** The plan of a real project is larger than anyone reads. A reader who opens the top page, then one branch,
then one more, has read fifteen lines and three pictures and knows where a leaf sits. It is how the user's own dendrogram of
LightRAG is read, with the plan in place of the documentation.

Next: [`../2-change/1-messages.md`](../2-change/1-messages.md)
