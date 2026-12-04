# fable_plan: review of V-NOC and the fastest road to an MVP

Written 2026-11-10, after reading `plan_vs/`, `report/`, and all the product code (`crates/`, `drivers/python/`, `extension/`, `webview/`).

This folder does **not** replace `plan_vs/`. It is a second opinion: what I think of the current state, what I would cut to ship sooner, and how to
grow from that first release to a stable 1.0 without breaking anything users have committed. Where it disagrees with `plan_vs/`, the difference is listed in
[`08-decisions-to-log.md`](08-decisions-to-log.md) as draft rows for your decision log. I did not edit your log.

## The short version

1. **Your foundations are good.** The domain crate, the driver protocol, the sidecar and the file formats are careful work. Nothing needs to be thrown away.
2. **The plan is much bigger than the product.** About 5,000 lines of plan against about 2,800 lines of code, with three sources of truth that disagree
   (`report/12-contradictions.md`). The risk is no longer "wrong design". The risk is never shipping.
3. **Ship one loop first:** *browse the code → attach a doc → the doc is still there after a rename*. That is release 0.1. Call trees are 0.2. Editing code in
   the canvas is 0.3.
4. **Only one thing has to be right on day one: the files users commit** (`.vnoc/`, the ID text, the markers in code). Everything else runs on one machine
   inside one VSIX and can change in any release.
5. **Do the packaging first.** A VSIX that installs on your own machine will show more real problems than any more design. I found four that block it today
   ([`01-review.md`](01-review.md) §3).

## What you decided today (2026-11-10)

| # | Question | Your answer |
|---|---|---|
| F1 | Where does a function/class ID live? | **Docstring `ID:` line**, as now. A "comment above the def" style comes later as an option. |
| F2 | Folder tracking | A hidden **`.vnoc-id`** file inside the folder, created **only when you attach** something to that folder. |
| F3 | Storage for the MVP | **In memory first.** SQLite comes later behind the same interface. |
| F4 | What is in 0.1 | **The docs loop only.** Call trees → 0.2, canvas editing → 0.3. |

## The product, top-down

Read this tree from the root. Each branch has a file (or a folder) in this plan.

```
V-NOC
├── WHY      browse code as a graph, attach docs that survive refactors
│
├── WHAT SHIPS WHEN ─────────────────────────────── 02-mvp-and-releases.md
│   ├── 0.1  docs loop        tree · canvas · attach · find again · Missing
│   ├── 0.2  call trees       (+ SQLite if startup is slow)
│   ├── 0.3  edit in canvas, search, agents   a draft per card, written on ⌘S · names, filters, doc text in the core · the `vnoc` command + the agent skill
│   ├── 0.4  no-ID matching   docs survive without markers
│   ├── 0.5+ polish           CodeLens, hover (as LSP), freshness, playground
│   └── 1.0  hardened, protocol frozen, all platforms
│
├── HOW IT IS BUILT
│   ├── the repo ────────────────────────────────── 03-repo-structure.md
│   │   ├── crates/      Rust core (domain · protocol · the core program)
│   │   ├── drivers/     one program per language
│   │   ├── extension/   the VS Code side (TypeScript)
│   │   ├── webview/     the canvas (React)
│   │   └── shared/      message types both TypeScript sides use
│   │
│   ├── storage ─────────────────────────────────── 04-storage/
│   │   ├── A. the user's code        truth, plus small ID markers
│   │   ├── B. .vnoc/ files           what a person wrote (committed)
│   │   ├── C. the index              recomputable (memory now, SQLite later)
│   │   └── D. view state             per machine (VS Code keeps it)
│   │
│   ├── identity ────────────────────────────────── 05-identity/
│   │   ├── the ID                    26 characters, made once, never changes
│   │   ├── markers (all optional)
│   │   │   ├── function / class      ID: line in the docstring
│   │   │   ├── file                  # FileID: comment at the top
│   │   │   └── folder                .vnoc-id hidden file
│   │   └── finding a node again      marker → anchor → Missing
│   │
│   ├── language drivers ────────────────────────── 06-drivers.md
│   │   ├── the wire                  JSON-RPC over stdin / stdout
│   │   ├── what a driver must do     outline · plan IDs · (call trees)
│   │   └── adding a language         checklist + conformance test
│   │
│   └── UI ──────────────────────────────────────── 07-ui/
│       ├── state                     who owns what, how it flows
│       ├── design                    sidebar · canvas · node card · doc panel
│       └── selection and menus       (replaced by 10-ui-rework/, and that by 16-ui-redesign/)
│
├── UI REWORK (partly replaced by 16-ui-redesign/ below; wins over 07-ui where they differ) ── 10-ui-rework/
│   ├── state                     one session in the extension · intents up, state down · typed messages
│   ├── sidebar                   the native tree: focus bar row · FOCUS view · click rule · search   (replaced by 16: a webview)
│   ├── focus and contexts        one focus stack on both surfaces · MAIN now, EXPLORE in 0.2
│   ├── menus                     the same node menu on row and card · the V-NOC submenus   (replaced by 16)
│   ├── build order               where the files go · nine steps · the webview sidebar later
│   └── how it looks              selected · highlighted · cursor · revealed · focused
│
├── STEP 5: MISSING, RELINK, REMOVE ─────────────── 11-missing-relink-remove.md
│   └── kind in node.toml · Needs Attention view · Relink both ways · trash order · messages · build order
│
├── FIX: THE TREE AND THE SESSION CHASE EACH OTHER ─ 12-tree-selection-mirror.md
│   └── the echo of a reveal · the mirror rule · treeMirror · tests
│
├── STEP 6: HARDEN AND PUBLISH ──────────────────── 13-harden-and-publish.md
│   └── accounts and keys · refactor suite · CI on three systems · the listing · the release workflow · exit checks
│
├── RELEASE 0.2: CALL TREES ─────────────────────── 14-call-trees.md
│   └── the wire · driver callTree · the host · the merge · command and canvas · order of work
│
├── THE PYTHON DRIVER LEAVES pylspt ─────────────── 15-leave-pylspt.md
│   └── what blocks it · the switch in one commit · file by file · tests · disk rules
│
├── UI REDESIGN (wins over 10 and 14 §7) ───────── 16-ui-redesign/
│   ├── layout · jobs · verbs        what each surface is for; Focus never opens anything
│   ├── top bar · canvas · cards     one bar; calls are cards, one level at a time; focus is a path
│   ├── calls as nodes               call ids · the host fetches what is open · the optimistic chevron
│   ├── sidebar · rows               a webview view: search, EXPLORE panels, keyboard, the click rule
│   ├── menus · states               one list for card and row; eight editor entries; every state's look
│   └── build order                  steps 8.0 – 8.8
│
├── PUBLISHING 0.2 ───────────────────────────────── 18-release-0.2/
│   └── version · help and report · 0.1 fixture · notices · pictures (capture tool, httpx) · pages · merge · tag (steps R0 – R7)
│
├── CI AND RELEASES ───────────────────────────────── 19-ci-cd.md
│   └── test every PR once · package.yml · publish.yml (CHANGELOG notes, checksums) · Dependabot
│
├── EDIT IN THE CANVAS ───────────────────────────── 17-edit-in-canvas.md
│   └── a draft, not a live view · save checks first · the index follows saves · the doc panel the same way · steps 9.0 – 9.6
│
├── SEARCH (0.3) ──────────────────────────────────── 20-search/
│   ├── query · names · doc text       words, phrases, filters, a pasted reference · six tiers, fuzzy by word · BM25, a snippet
│   ├── the core                       the vnoc-search crate (pure) · a kept corpus · vnoc/search · vnoc/searchCards · node_ref
│   ├── on screen                      the sidebar's two groups · the palette · the canvas dims
│   └── build order                    steps S0 – S8
│
├── THE VNOC COMMAND AND THE AGENT SKILL (0.3) ───── 21-agent-cli/
│   ├── what agents get                the freedoms and the guard rails
│   ├── read · write                   show · code · doc · tree · find · grep · calls · check │ init · doc new · relink · repair
│   ├── how it runs                    one binary · the root · one shot, measured · exit codes
│   ├── skill · install                rules in AGENTS.md + one skill · vnoc guide · vnoc agent install (you pick the agents) · PATH · releases
│   ├── MCP, plugins, callers          postponed, and what brings each back
│   ├── root docs                      .vnoc/root/, no ID (planned, not urgent)
│   └── build order                    steps A0 – A17 in four phases
│
├── PLAYGROUNDS (not tied to a release) ───────────── 22-playground/
│   ├── what it is · on disk           a script kept on a node, like a doc · play/<slug>/ = play.toml + the script
│   ├── running · languages            copy into the chosen folder, run, delete · a language is a preset: Python, TS/JS, Rust, custom
│   ├── safety · the core              not a sandbox; Workspace Trust · the play module, plan separate from run
│   ├── on screen · agents             the panel's second tab, Run, the output · vnoc play list / show / path / new / run
│   └── build order · later            steps PG0 – PG12 · what is not built and why the format has room
│
├── TOURS, STATIC (not tied to a release) ─────────── 26-tours/
│   ├── on disk                        one file per tour, a log · private in .vnoc/local/tours/, shared in .vnoc/tours/ · stops in stops, blocks in blocks
│   │                                  ids · names and IDs · hashes · the pin to a commit · this machine's state file (the place, the last check)
│   ├── commands                       vnoc tour start · add (one stop per call) · finish · where · go · check · pin · ids · share · delete · export · import (a nested document; flat inside)
│   ├── the core                       replay · find by ID or name · out of date: lazy, and recorded · the place · as written · tours on a node · the requests
│   ├── skill · on screen              a second skill, vnoc-tour, and vnoc guide tour · how to read design/ now
│   ├── build order                    steps TR0 – TR24 in five phases
│   └── design/                        the mock design: route, map, stage, states, the list, mockup.html
│
├── TOURS, INTERACTIVE (after 26; a first plan) ───── 27-tours-interactive.md
│   └── a side trip · reaching the agent (the chat, then it listens, then the extension starts it) · the reader's own file · answer, wait · TI0 – TI10
│
├── TASKS (not tied to a release; a plan, nothing built) ── 29-tasks/
│   ├── model/                         one rule, repeated: a task is split or worked, a parent is its children added up, it closes
│   │                                  task · touch with a why · ghosts · needs, flags, experiments · drift · one table for who decides
│   ├── storage/                       a plain folder every worktree shares (`.git/vnoc/tasks/`), the ref later · task.toml, plan.md, log.jsonl
│   ├── agents/                        reaching the agent: the inbox, hooks, wait, run · vnoc task … · which agent, which model
│   ├── screens/ · research/           which of the brainstorm's screens come first · other tools · the ideas the design is an instance of
│   ├── stories/                       how the design is tested: stories on one project (Miniblog), written and generated
│   └── build/                         steps TK0 – TK37 in five phases; phases 0 – 2 step by step
│
├── WHAT I FOUND ────────────────────────────────── 01-review.md
│
└── LATER (ideas, not scheduled) ────────────────── futureplan/
    ├── graph diff        changes as functions and as a graph; fixing them per function
    └── agent access      CLI + skill · MCP · native plugins for coding agents  (layers 0, 1a, 1b, 1c, 2c scheduled: 21)
```

## Reading order

| If you want… | Read |
|---|---|
| my honest opinion of where things stand | [`01-review.md`](01-review.md) |
| the work list for the first release | [`02-mvp-and-releases.md`](02-mvp-and-releases.md) |
| the storage design (you asked for extra care here) | [`04-storage/`](04-storage/README.md), all five files |
| how IDs, files and folders are tracked | [`05-identity/`](05-identity/README.md) |
| what to paste into your decision log | [`08-decisions-to-log.md`](08-decisions-to-log.md) |

## Conventions in these files

- Every file starts with a small tree of what is inside it, then goes branch by branch.
- **🦀 Rust note** and **🧩 VS Code note** boxes explain a concept the first time it matters. `report/02-vscode-extension-basics.md` and
  `report/11-glossary.md` already cover the basics, so I link to them instead of repeating.
- **[check]** means I believe it but did not run it. Verify before you depend on it.
- "0.1", "0.2"… are release numbers from [`02-mvp-and-releases.md`](02-mvp-and-releases.md). They replace M0–M6 in this plan.
