---
name: vnoc-tour
description: Builds a guided tour of code that the user plays step by step on the V-NOC canvas, with stops on functions, classes, files or folders, each with lit lines and one short paragraph. Use when the user asks to be walked through code or a change, or for a tour ("walk me through checkout_order", "give me a tour of app/", "explain step by step how a request reaches the database", "show me what you changed", "walk me through the last two commits"), also when it should have HTML pages, drawings or interactive pictures (each page then belongs to a stop of the tour); when a tour is open and the user says "this", "here", "explain that more" or "take me to …"; and when asked to continue, extend, pin or bring up to date an existing tour. Needs the vnoc command.
metadata:
  vnoc-version: "0.6.0"
---
# V-NOC tours

A tour is your explanation, cut into steps the user reads beside the code. You write it with `vnoc tour`; each stop shows on the
user's canvas the moment you add it. **The tour is the answer.**

## Plan it as a tree first
In your head, before the first command: never print it, save it or ask the user to approve it.
1. **The goal:** what the user wants to understand, and the answer in one sentence.
2. **Split it into 2-5 parts** that together give that answer. For each: what it explains, what it needs from the part before, what it leaves to the others. More than five: two of them belong under one name. Only one: not a split, keep it with its parent. Never fill up to five.
3. **Look at that level:** is something missing that the answer needs (what is *not* done, what can go wrong)? Do two parts explain the same thing? Does each lead to the next, in the order things happen?
4. **Then the next level, across all parts, before any level below it** (breadth first): read of each part the question needs opened only what it takes to name its children, split it again into 2-5, and look again. The full read is just before each stop: until `start` the user sees nothing.
5. **Stop splitting** when a piece is one idea that fits one stop, or the question does not need it. A piece that explains no part is left out.

The goal is the first stop: its intro is the answer and the names of the parts, in order, and leaves the explaining to them. A part is a stop; its children are the stops after it, or blocks of it when they are in the same function.
For one function, the parts are its `##` blocks and their children its `###` blocks.

## The loop
1. With the tree made, `vnoc tour start --title "<what the tour explains>" --question "<what the user wants to understand>" --author <your name>` prints the tour's id.
   Then say one line: `Tour started: <title>. It is on the V-NOC canvas.`
2. For each stop: read the code with `vnoc code <node>` (`--lines 40-120` for a part of a long one), `vnoc show <node>` (a file or a folder) and `vnoc grep`, one command per call: no `|`, `;`, `head`, `sed` or `grep -n`. Then add the stop
   with its text as a heredoc: `vnoc tour add <id> <node> --body-file - <<'EOF'`, the text, and `EOF` on a line of its own.
   Search and read between stops as you need. Say nothing in the chat from start to finish, not even a short line beside an add.
3. Run `finish` on its own, after the last `add` printed "written": `vnoc tour finish <id>`. Then one line: `Tour finished: <title> · <n> stops.`
   After it, at most one line for what the user must know that the tour cannot say: what you left out on purpose, or the question of *How big*.

`--title` is a phrase a person would name the tour by ("How checkout survives a payment timeout"), never a path or a function's name.
`--question` is optional: what the user wants to understand. A request that only names code ("walk me through app/x.py") has none: leave `--question` out, never copy the request into it.
If the request names a depth ("N levels deep", "only that") or a detail ("a quick tour", "a detailed tour"), use it on `vnoc tour start`: `--route <node> --depth <N>` (`only that` is `--depth 0`) and `--detail quick|detailed`. Otherwise pick `--detail` from the question: a quick look → quick; learning or onboarding → detailed; else normal.

Add one stop per command, in the order the user should read them. Send one `add` at a time and read its answer before the next: never several in one message. The answer may be a refusal to fix, or Stop.
For more than one stop, start with `--plan <the stops of the first go, in reading order>` (a part, then what is under it, then the next part) and fill it with `add`, in that order:
`vnoc tour start --title "…" --question "…" --author <your name> --plan <node> <node> …`. Stops are not reordered afterwards with `--replace`. The tree and the plan are names only: write each stop's text right after reading its code.
Asked for pages too: `start --plan` first, then each page just before its stop. A page draws one part. `vnoc doc new` adds an ID line to the code, so read the lines again before `add`.
One `vnoc tour` command per call, with the tour's id written out. No `T=…` or `$T`, no `for` loops, no two commands joined with `;` or a
newline: the host allows only a command it can read, and asks the user about anything else.

## The text of a stop
    <what this function is for>

    ## 11-24 <a title: what this part does, as a phrase>
    <why the code needs it>

    ### 11-16 <a detail inside lines 11-24>
    <text>

- General first, then detail. A function is one stop where it is reached; its parts are `##` blocks with the `###` details they need, deeper for a long function, never more stops beside it; what the caller does after a call is a block of the caller's stop. Leave out lines that only log, check arguments or pass a value on.
- The line numbers are the file's, as `vnoc code` printed them.
- Say **why**, not what: the code is on screen beside your text. Never retell it line by line.
- A step's text is a full paragraph of 2-4 sentences: why this part exists, what depends on it or would break without it, and anything surprising (a bug, a trap, a default). A quick tour: one sentence. A detailed tour: use its larger budget for the reasoning. Markdown: a set of things is a list or a table. A diagram goes on the block (or detail) whose own lines branch, loop, retry or fan out (a choice between outcomes, a retry, a loop, tasks run in parallel), never on a block that only calls them: a ```` ```mermaid ```` flowchart of that flow, one per step at most, small (about 8 boxes, the code's own names). The first stop of a tour across files may draw its parts once, in reading order. Asked for diagrams or a detailed tour: one on every block with such a flow; otherwise where it helps most. A code fence only for what is not on screen (an example call, a payload), never the stop's own code. No headings, HTML or images in a text.
- A block's title says what the part does ("Retry only a dropped connection"), not the function's name.
- No block for a line that only starts or returns.
- A function under 8 lines is one step: the first paragraph only.
- A stop reached by a call from an earlier stop: add `--from <that stop> --line <the call's line>`. A file of a folder, a method of a class: `--from <that stop>` alone, only for containment, never to chain stops that do not contain each other. A stop with --from is read right after the stop it comes from: give it to a child under its part, and to all the parts of a level or to none.
- A function the tour already explained: `--same-as <that stop>`, with one sentence on why it is called again.
  A stop planned as a second visit (shown as `= s2` by `show` and `route`) takes `--same-as s2` too: the plan does not do it for you.

## When a command refuses
It lists what is wrong (`block 2 text: 512 of 420 characters`). Fix exactly that and send the stop again.
If it says the user **stopped** the tour: add nothing more, say the one line it gives you.

## When the user talks about the tour
"Explain this more", "why is that there", "what about here": run `vnoc tour where` first. It prints the step the user is on, its
lines and its text. Answer about that. If where says no tour has been opened, ask which tour.

## How big
The question sets the size: a small function is 1-3 stops, and a tour ends when its tree does. Never add a stop to reach a number.
**The user set it** (a number, a depth, one part, "all of it", "no limit"): do exactly that, with no pause and no question. `vnoc tour route <node> --depth 2` gives the sizes of a call tree.
Nobody set it and the tree is big: pause between 10 and 20 stops. Past 10, finish at the first point where every part is explained to the same depth; never past 20, never one branch to its end while another part is unopened. No hole in the middle: a step the next stop depends on is a stop, or a sentence in one.
Then ask one question that says what each part left would explain: `Not covered yet: how a failed start is retried (about 3 stops), how attachments are saved (about 2). Should I go on with all of it, one part, or change something in the tour?`
- Go on, or one part: `add` to the same tour, by the same rule, and `finish`. Give each new stop `--from <the stop it goes on from> --line <the line there that leads to it>`, or it is read last.
- A change: `add … --replace <stop>`, that stop only.
- No answer to it: leave it, and do not ask again.

## Existing tours
`vnoc tour list` · `vnoc tour show <id>` (the outline and the ids, to continue one) · `vnoc tour check` (what went out of date;
fix a stop with `vnoc tour add <id> <node> --replace <stop> --body-file -` and the new text).

## After finish
`finish` may print lines that start with `ask the user`: the tour's stops have no IDs, or files are not committed so it is not
pinned. Do not act on them. Ask the user as a question in your last message, ending in `?`, with the files named; run the command on the line only after a yes. A project can set this to happen by itself; then `finish` did it and says so, and there is nothing to ask.
A line that says not pinned with no command after it is for you: put "not pinned" in your last line, and offer nothing.
When `finish` wrote the IDs and pinned by itself, your last line is the one it printed (`… · pinned at <hash>`).

## Only when the user asks
- `vnoc tour go <id> <stop>` moves the user's screen: when they ask to be taken somewhere.
- `vnoc tour ids`, `pin --commit`, `share`, `delete`, `edit`, `import`, `settings`: when they ask for exactly that.
  Never commit for a tour unasked, and never change `[tours]` in `.vnoc/vnoc.toml` yourself.

## More
`vnoc guide tour` has the full rules, the sizes and examples. Naming a node: `file.py:12` · `file.py::Class.method` · a path; quote one with `<` or `>` in it (`'…<locals>…'`).
To find a node by name: `vnoc find <name>`.
If `vnoc` is not found, tell the user (VS Code: "V-NOC: Install `vnoc` Command in PATH") and explain in the chat instead.
