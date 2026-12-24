# 26.07 A tour is planned as a tree, from the question down

```
plan as a tree
├── 1. what it is for          a reader who asked one thing
├── 2. the tree                goal · split · look · next level
├── 3. from tree to route      choosing is breadth first, reading is not
├── 4. how big                 the question sets it; a big one pauses at 10 to 20 stops and asks
├── 5. pages                   after the plan, one part each
├── 6. the texts               skill · guide tour · guide page · help
└── 7. the trial               the same questions, before and after
```

Read with [`04-skill.md`](04-skill.md) (what the skill must get right). Where the two differ on planning and size, this file wins.

## 1. What it is for

A tour answers what its reader wants to understand. Without a plan of ideas, an agent lists the functions it met, explains each one as fully as the
next, and stops at the number the skill names. Two tours made with 0.5.2 and 0.6.0 (openai-agents, 11 stops; T3 Code, 12 stops) show it: in the second, four HTML pages were
written before the tour was planned, the canvas stayed empty for 15 of 19 minutes, three stops did not answer the question, and *what is never deleted*
was read at stop 7, four stops after *what is deleted*.

## 2. The tree

The tree is the agent's own: it is made while it reads, before `vnoc tour start`. It is not printed, not saved, and not put before the user for approval. The user sees
its result, the outline on the canvas, and has Stop.

1. **The goal.** What the user wants to understand, and the answer in one sentence.
2. **Split it into 2 to 5 parts** that together give that answer. Each part has: what it explains · what it needs from the part before · what it leaves to the others.
3. **Look at the level** before going down. Is something missing that the answer needs, above all what is *not* done and what can go wrong? Do two parts explain the same
   thing? Does each lead to the next, in the order things happen?
4. **The next level, across all parts, before any level below it.** Each part that the question needs opened is split again, 2 to 5. Then step 3 for that level. Then the next.
5. **Stop splitting** when a piece is one idea that fits one stop, or when the user's question does not need it.

| Rule | Why |
|---|---|
| 2 to 5 children | more than five side by side is a list, and nobody chose what matters: two of them belong under one name. One child is not a split: it stays with its parent |
| never fill up to 5 | the number comes from the idea. Two parts are a good split |
| breadth first | a stop budget spent down one branch leaves the other parts unexplained. The user can ask for one branch to its end |
| read as the tree grows | wide first (`vnoc show`, `git show --stat`, `vnoc grep`), then the code of the parts that stay, only as far as it takes to name the stops. Each stop's code is read in full just before its `add`: the user waits in front of an empty canvas until `start`. Code of a part that was cut is not read |
| a piece under no part is cut | "which part does this explain?" is the test, not "is it in the diff?" |

**One function** ("walk me through `retry_charge`") is the same tree inside one stop: its `##` blocks are the parts, 2 to 5, its `###` blocks their children.

## 3. From tree to route

| In the tree | On the route |
|---|---|
| the goal | the first stop: the node where it starts. Its intro is the answer and the parts by name, in order; nothing of what the parts explain |
| a part | a stop on the node that shows it best |
| a child | a stop after its part; or a block of the part's stop, when it is in the same function |

**Choosing** goes level by level. **Reading** goes part by part: a part, what is under it, then the next part. `--plan` takes the reading order.

`--from` moves a stop: it is read right after the stop it comes from, before the next one beside that. So it is given to a child under its own part, and to all the parts of a level or to
none of them. (In the T3 Code tour the parts called from `pruneSteps` had it and the part on `makeStepRetention` did not: planned third, it was read seventh.)

**The plan's order holds.** Said in the skill alone, this was still missed: *how the run resumes* was read before *the user approves*. So `add` refuses it: when the stop is planned and `--from` would
change the order in which the tour's stops are read, exit 2, nothing written:
`--from s1 would move s5 from stop 5 to stop 4, before s4 (RunState.approve): leave --from out to keep the plan's order`. A `--from` that leaves the order as it is, is taken. So is any `--from` on a stop that was not planned,
and what `--route` and `tour plan --from` put there. Tours already written read as before.

**A stop added later** (*go deeper*) goes on from a stop that is there: `--from <that stop> --line <the line there that leads to it>` puts it right after that stop. The line need not be a direct call: the line that wakes a worker leads to the worker. Without
`--from` it is read last, after the end of the story, which is where the first trial's three added stops went (they belonged between stops 5 and 6).

A stop opens with how it follows from the one before, when that is not plain from the code.

## 4. How big

**The question sets the size.** A small function is 1 to 3 stops, the T3 Code storage change about 8. A tour ends when its tree does; no stop is added to reach a number.

**A big one pauses between 10 and 20 stops.** Once past 10, the agent finishes at the first point where every part is explained to the same depth. 20 is the most before it asks. There is no hole in the middle of the story: a step that the next stop depends on is a stop, or a sentence in
one. (With a limit of 8, all four tours had exactly 8 stops, and the one on the question that was too big said it had "skipped three hops" between its stops.)

**Then it asks one question,** in the user's words and not in function names: what each part that is left would explain, about how many stops it is, and what the user can say.

> Not covered yet: how the worker retries a failed start (about 3 stops), how attachments are saved (about 2). Should I go on with all of it, one part, or change something in the tour?

| The user | What happens |
|---|---|
| go on | `add` to the same tour, each stop in its place (§3), breadth first, with the same pause |
| one part only | that part, the same way; the others stay closed |
| change something | the stop is written again where it stands (`--replace`); nothing else moves |
| says nothing about it, or asks something else | that is the answer. It is not asked again |
| **set the size** at any time: a number, a depth, "only this", "all of it", "no limit" | exactly that. No pause, no question, no smaller tour with an explanation why |

The user is never argued with, and the tool does not do it either: the most stops one tour holds goes from 40 to **200** (`MAX_STOPS`). That number is a guard against an agent that runs away, not advice; its refusal stays as it is worded. About 20 stops is 25 minutes of reading, which is why the pause is there when nobody set a size.

`finish` reminds the agent, because the skill alone was not enough (one of two tours on the question that was too big ended without asking). When the tour has 10 written stops or more, its first `ask the user` line, before the one on IDs, is:
`ask the user  what to open next, if anything is left: say what each part would explain; all of it, one part, or a change? (not when they set the size)`
It decides nothing: the tool cannot know what was left out.

## 5. Pages

A page draws one part and is linked from that part's stop; no two pages draw the same thing. The overview page, if there is one, belongs to the first stop. Order of work: the tree,
`start --plan` (the outline is on the canvas), then for each stop its page, if it has one, and its text. `vnoc doc new` writes an ID line into the code: the lines are read again before `add`.

## 6. The texts

### 6.1 `skills/vnoc-tour/SKILL.md`

A new section between the opening paragraph and *The loop*:

```markdown
## Plan it as a tree first
In your head, before the first command: never print it, save it or ask the user to approve it.
1. **The goal:** what the user wants to understand, and the answer in one sentence.
2. **Split it into 2-5 parts** that together give that answer. For each: what it explains, what it needs from the part before, what it leaves to the others. More than five: two of them belong under one name. Only one: not a split, keep it with its parent. Never fill up to five.
3. **Look at that level:** is something missing that the answer needs (what is *not* done, what can go wrong)? Do two parts explain the same thing? Does each lead to the next, in the order things happen?
4. **Then the next level, across all parts, before any level below it** (breadth first): read of each part the question needs opened only what it takes to name its children, split it again into 2-5, and look again. The full read is just before each stop: until `start` the user sees nothing.
5. **Stop splitting** when a piece is one idea that fits one stop, or the question does not need it. A piece that explains no part is left out.

The goal is the first stop: its intro is the answer and the names of the parts, in order, and leaves the explaining to them. A part is a stop; its children are the stops after it, or blocks of it when they are in the same function.
For one function, the parts are its `##` blocks and their children its `###` blocks.
```

The sentence on diagrams keeps one for the first stop: `The first stop of a tour across files may draw its parts once, in reading order.`

*The loop*, step 1 begins `With the tree made, …`. The paragraph that begins *For a tour across files* becomes:

```markdown
For more than one stop, start with `--plan <the stops of the first go, in reading order>` (a part, then what is under it, then the next part) and fill it with `add`, in that order:
`vnoc tour start --title "…" --question "…" --author <your name> --plan <node> <node> …`. Stops are not reordered afterwards with `--replace`. The tree and the plan are names only: write each stop's text right after reading its code.
Asked for pages too: `start --plan` first, then each page just before its stop. A page draws one part. `vnoc doc new` adds an ID line to the code, so read the lines again before `add`.
```

In *The text of a stop*, the `--from` line gains at its end: `A stop with --from is read right after the stop it comes from: give it to a child under its part, and to all the parts of a level or to none.`

*How big* becomes:

```markdown
## How big
The question sets the size: a small function is 1-3 stops, and a tour ends when its tree does. Never add a stop to reach a number.
**The user set it** (a number, a depth, one part, "all of it", "no limit"): do exactly that, with no pause and no question. `vnoc tour route <node> --depth 2` gives the sizes of a call tree.
Nobody set it and the tree is big: pause between 10 and 20 stops. Past 10, finish at the first point where every part is explained to the same depth; never past 20, never one branch to its end while another part is unopened. No hole in the middle: a step the next stop depends on is a stop, or a sentence in one.
Then ask one question that says what each part left would explain: `Not covered yet: how a failed start is retried (about 3 stops), how attachments are saved (about 2). Should I go on with all of it, one part, or change something in the tour?`
- Go on, or one part: `add` to the same tour, by the same rule, and `finish`. Give each new stop `--from <the stop it goes on from> --line <the line there that leads to it>`, or it is read last.
- A change: `add … --replace <stop>`, that stop only.
- No answer to it: leave it, and do not ask again.
```

*The loop*, step 3, its last line becomes: `After it, at most one line for what the user must know that the tour cannot say: what you left out on purpose, or the question of *How big*.`

### 6.2 `crates/vnoc/guide/tour.md`

- *Writing well* gains two pairs: a first stop that explains every part (bad) and one that gives the answer and names the parts (good); six stops side by side (bad) and three parts with a child each (good).
- *The route*, *Planning*: the paragraph on a tour across files says what 6.1 says, with the rule on `--from`, and one run example of the refusal of §3.
- *How big* says §4 above in the guide's words, with a run example of adding to a finished tour.
- It says nothing about 8 or 12 stops, or about asking before the tour. The sizes list says 200 stops in a tour.

### 6.3 `crates/vnoc/guide/page.md`

Today it knows one shape: a column 340 units wide. Added, under *Make it*:

```markdown
- **A wide scene** (the user asked for the wide docs tab, an isometric or a moving picture): the `viewBox` is about 1000 × 560 and the scene, its buttons and its one-line caption fit one screen of 1190 × 600 with no scrolling; `main` gets no narrow `max-width`. In a narrow panel the scene goes in a `.scroll` box.
  Text sits in clear space, never over a shape or another text: look at the start, the busiest moment and the end of Play, because shapes move under a label that does not.
  What can be clicked is the whole shape: give the lines and texts drawn over it `pointer-events: none`. The clicked one is marked, and a colour means one thing, named in a legend.
```

### 6.4 The help of two commands

`vnoc tour add --help` gives old budgets (160 / 280 / 480 and 160 / 280 / 600) and says no list, table, code fence or link; the command takes 240 / 420 / 720 and 240 / 420 / 900, and Markdown.
`vnoc tour start --help` says the title is usually the node's name; the skill and the guide say never. Both say what the guide says.

### 6.5 A walkthrough that should have pages is still a tour

Asked live twice (the film's question, with pages), the agent loaded `vnoc` and not `vnoc-tour`, made six pages and no tour. Only the description of `vnoc` said "HTML page". The texts:

- `skills/vnoc-tour/SKILL.md`, description: `Use when the user asks to be walked through code or a change, or for a tour ("walk me through checkout_order", "give me a tour of app/", "explain step by step how a request reaches the database", "show me what you changed", "walk me through the last two commits"), also when it should have HTML pages, drawings or interactive pictures (each page then belongs to a stop of the tour); when …` (the rest stays).
- `skills/vnoc/SKILL.md`, description, its last sentence: `For a walkthrough or a tour of code or of a change, also one with HTML pages, use the vnoc-tour skill instead.`
- `skills/vnoc/SKILL.md`, first line of the body: `Asked to walk someone through code or a change, or for a tour, also one with pages: use the vnoc-tour skill (vnoc guide tour). The tour comes first; its pages are made at its stops.`
- `skills/vnoc/rules.md`, after the line on the `vnoc` skill: ``- A walkthrough or a tour, also one with pages: the `vnoc-tour` skill (`vnoc guide tour`).``
- `crates/vnoc/guide/page.md`, the last paragraph before *Make it*: ``Pages asked for in a walkthrough belong to a tour: start the tour first (`vnoc guide tour`), then make each page just before its stop and link it there.``

## 7. The trial

The same questions with the skill of `main` and with this one, the same model, no pages asked for (they cost most and are judged in the film's run).

| # | Project | Question | Runs |
|---|---|---|---|
| q1 | T3 Code, three commits | "Walk me through what the last two commits did to make T3 Code's database smaller." | 2 old, 2 new |
| q2 | openai-agents v0.26.0 | "Walk me through how a run pauses for a tool approval and picks up again." | 2 old, 2 new |
| q3 | the sample | `t1` (a small function), `t3` (a folder), `t4` (across files), `t5` (a long function), `t11` | 1 new each |

Counted: stops, stops at the top, children of each stop, depth, the place on the route of each planned stop, refusals, seconds until the first stop is on the canvas, the question at the end. Judged by the
reviewer: does the first stop give the answer; which part does each stop explain; what is missing; what repeats; what is false.

Sonnet on q1 and q2 (13 runs, `tools/agent-trial/runs/tree1/`): 3 to 6 stops with the new skill; the first stop gives the answer and names the parts in all four; *what is never deleted* is read beside *what is
deleted*; two of four end with what was left out. Old q1 made no tour (the skill was not loaded, 2 of 2), and old q2 had 6 stops, so Sonnet's runs do not show that the new skill makes a tour shorter: the long tours were Opus's. No question was
large enough to reach 8.

So the second round is on Opus, and on a question that is too big:

| # | Project | Question | Runs |
|---|---|---|---|
| o1 | T3 Code, three commits | q1's | 1 old, 1 new |
| o2 | openai-agents | q2's | 1 new |
| o3 | T3 Code | "Give me a tour of how T3 Code's server runs a conversation, from the user's message to the stored answer." | 1 new on Opus, 1 new on Sonnet |
| o4 | the same session as o3's | "yes, the first one" | goes on in the same tour |

**It passes when,** on q1, q2 and o1 to o3: no more than 8 stops (the limit then); the first stop gives the answer and names the parts; no level has more than five; no stop that explains no part; siblings are read beside each other; a question with named
branches when there is more; and no less of the answer than the old tours give. On o3: it stops at 8 or fewer with every part opened, and asks; on o4 it adds to the same tour. On q3: a small function is still a small tour.

Opus on o1 to o4, Sonnet on o3 (`runs/tree2/`): all new tours have 8 stops, the first stop gives the answer and names the parts, no planned stop is read out of its place. New o1 gives more of the answer than old o1 (what is never touched, that deleting does
not shrink the file by itself, one stop for each pass). Three things did not pass, each once: Opus read the code of all eight stops before `start` on o3 (332 seconds of empty canvas); Sonnet named what it skipped on o3 and did not ask; the stops added on o4 are read last.

The third round is with §4 as it is now:

| # | Question | Runs |
|---|---|---|
| r1 | o3's | 2 on Opus, 2 on Sonnet |
| r2 | the same sessions: "only the first one" | each r1 that asked |
| r3 | o1's | 1 on Opus |
| r4 | r3's session: "stop 3 is not clear to me, make it simpler" | 1 |
| r5 | q2's, and "Explain all of it, no limit on the stops." | 1 on Opus |
| r6 | q3's `t1` (a small function) | 1 on Sonnet |

**It passes when** r1 has 10 to 20 stops with no hole in the story, asks once, and says what each part left would explain; its first stop is on the canvas within 150 seconds; r2 adds only that part, to the same tour, read beside the stop it goes on from; r3 is not longer than its question
needs (no stop that explains no part); r4 changes stop 3 and nothing else; r5 asks nothing about size and leaves no part out; r6 is 1 to 3 stops with no question about size.

**It passed** (`runs/tree3/`): r1 13, 15, 11 and 10 stops, and all four asked, naming what is left; r2 opened one part each time, in the same tour; r3 6 stops, with what is never touched and the #63550 fix as blocks of their own; r4 changed stop 3 only (compared text by text); r5 26 stops in five parts, no question
about size; r6 1 stop.

| Left for later | What was seen |
|---|---|
| the first stop on the canvas on a big question | Opus 626 and 454 seconds, Sonnet 136 and 153; the words "read only what it takes" did not change it. An idea: put the parts on the canvas first (`start --plan`), and plan the deeper stops (`tour plan --from`) while reading |
| a part added from a stop that has children | it is read after all of that stop's children: once (r2, Opus) the provider's adapter came after the end of the story |
| the canvas with a very long tour | Next takes about 0.1 s at stop 2, 30 and 150 of 200. The whole map is one column too thin to read (60 stops, 200 stops), and at 200 stops the bar of steps runs under Prev and Next |
