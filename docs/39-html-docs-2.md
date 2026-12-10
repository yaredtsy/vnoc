# 39. HTML docs, the follow-up (0.5.2)

Three things that HTML docs ([`36-html-docs.md`](36-html-docs.md), released in 0.5.1) still lack: a title that says `.html` makes a page,
an agent reads a page as Markdown, and a tour can point to a doc. Branch `html-docs-2`, from `main` 21b4ae2, released as **0.5.2** (a
patch).

```
html docs 2
├── 1. a title that ends in .html
├── 2. doc read: Markdown, or the page's source
├── 3. a tour links to a doc
├── 3b. a step's text, large
├── 4. the release
├── 5. steps D1 – D4
└── 6. known, not in 0.5.2
```

## 1. A title that ends in `.html`

Today the kind of a new doc is chosen only by the button on the **Add doc** box, or by `--html` / a `.html` body file in the CLI. A
person who types `flow.html` gets a Markdown note `flow.html.md`.

**The rule, one place in the core, used by `vnoc/attach` and `vnoc doc new`:** the title is trimmed, then

| the title ends in (any case) | the doc is | its title |
|---|---|---|
| `.html` | an HTML page | without the ending: `flow.html` → `flow` |
| `.md` | a Markdown note | without the ending: `flow.md` → `flow` |
| anything else | as the box's button, `--html` or the body file says | as typed |

- Only one ending is taken off (`a.md.html` is a page titled `a.md`). What is left is trimmed again. `. md` (a space after the dot) is
  not an ending: it is a title.
- A title that is only the ending (`.html`, ` .md `) is refused as an empty title is: `a doc needs a title`.
- An ending that disagrees with what else was asked is refused, never guessed: `doc new --title flow.md --html`, `--title flow.md
  --body-file page.html`, `--title flow.html --body-file notes.md`, and `vnoc/attach` with `format: "html"` and a title ending in `.md`.
  The message names both: `the title ends in .md but --html asks for an HTML page`. `doc new` exits 2; `vnoc/attach` answers
  `INVALID_PARAMS`.
- What counts as asked: `--html` (a page), a body file ending in `.html` (a page) or in `.md` (a note); `--html` with a `.md` body file
  makes a page, as in 0.5.1. In `vnoc/attach` only `format: "html"` is an ask: `format: "md"` is the same as no format, since an older
  client sends none.
- The title rule of 36 §3 (a title the node already has is refused, of either kind) is checked on the title without its ending.

**The Add doc box** (`extension/src/addDocBox.ts`, `addDoc.ts`):

- The ending decides when there is one; the button decides when there is none. The box's title follows as the person types: `Add doc:
  HTML page` as soon as the value ends in `.html`.
- While the title has an ending, the button changes nothing; deleting the ending gives back the kind the button is on.
- The prompt line says the rule: `Title of the new doc for <name>. End it with .html for an HTML page.` For a page (button or ending):
  `Title of the new HTML page for <name>.`
- The box sends the title without its ending and the kind (`format: "html"` for a page, nothing for a note, as today). The core applies
  the same rule again, so a title from any client ends the same way.
- The rule is a pure function in `addDocBox.ts` (tested), and one in the core (tested). They must agree on the table above.

## 2. `doc read`: Markdown, or the page's source

An agent reads a doc to learn what it says, and the page's HTML is mostly not that: the starter page's `<style>` alone is about 11 KB. An
agent that edits a page uses `vnoc doc path` and its own file tools. Both are needed in different places, so both are there:

| | a Markdown note | an HTML page |
|---|---|---|
| `vnoc doc read <node> [file]` | as today | **the page as Markdown** |
| `vnoc doc read … --source` | as today (a note is its own source) | the page's HTML after the frontmatter, as 0.5.1 printed it |

- **The header** of a page in text output gets one dim line under its path: `HTML page, shown as Markdown (--source for its HTML)`.
  With `--source`: `HTML page, its source`.
- **`--json`:** `body` follows the flag; each body gets `converted: true` when it is a page turned into Markdown, else `false`.
- `--where`, the `──` lines, the order of the docs, a Missing node: unchanged.
- `grep --docs` stays on the file's lines and `find` on the page's words (36 §3). `doc read` is the only command that prints a doc's text.

**The conversion** is a pure function in the core (`crates/vnoc/src/userdata/page_markdown.rs`), text in, text out, by the crate
**`htmd`** (Apache-2.0, default features only: it brings `html5ever`). Chosen 2026-12-10 against `html2md` (GPL-3.0+: refused, V-NOC is
Apache-2.0), `html-to-markdown-rs` (MIT, much larger), `html2text` (gives text, not Markdown). It goes into `THIRD_PARTY_NOTICES` with
`scripts/notices.mjs`.

What a page becomes:

| In the page | In the Markdown |
|---|---|
| `<head>`, `<style>`, `<script>`, `<template>`, `<noscript>` | nothing (the `<title>` is already in the `──` line) |
| headings, paragraphs, lists, `<strong>`, `<em>`, `<code>`, links, quotes | the same in Markdown; a link keeps its `href` |
| `<pre>` (with `class="language-x"` on it or its `<code>`) | a fenced block, with `x` when given |
| `<table>` | a pipe table; a cell's line breaks become spaces |
| `<details>` | its `<summary>` in bold, then everything in it (a fold is printed open) |
| a part hidden on screen (`hidden`, a stepper's other steps, a tab not shown) | printed: the reader of Markdown cannot click |
| `<svg>` | one line: `Diagram: ` then its `<title>` or `aria-label` if any, then the text of its `<text>` elements in the page's order, collapsed white space, each once, joined by ` · `, at most 20 (then ` · …`). No text at all: `Diagram (no labels)` |
| `<img>` | `[image: <alt>]`, or `[image]`; never the `data:` URL |
| an element with `class="label"` (the starter's mono tag: `NOTE`, `CAREFUL`, `BEFORE`) | its text in bold and a space: `**Note** The one thing…` |
| `<button>` | nothing: a control is not content |
| anything else | its text |

Lists are `- item` and `1. item` (one space); table cells are not padded. Outside code fences, no more than one blank line in a row
and no line ends in spaces; inside a fence every line is kept as the page has it. The same page always gives the same text.

**Size.** The release binary of `vnoc` grows by what `html5ever` costs. D2 measures it (`cargo build --release -p vnoc`, before and after)
and says the number in its report; more than 1.5 MB stops D2 before its commit, and this section is decided again.

## 3. A tour links to a doc

A tour's step is Markdown the agent writes (`docs/26-tours/05-on-screen.md` §7); it never shows a node's docs. Today a link in a step
opens only when it is `http(s)` (`linkTarget` in `webview/src/tour/text.ts`). In 0.5.2 a step can **link to a doc**, and a click shows
that doc in the docs tab beside the tour, drawn as the doc panel draws it: a note as Markdown, a page in the sandboxed viewer of 36 §4.
Nothing about the page or the frame is new.

**The link** is the doc's path as `vnoc doc path <node>` prints it, from the project root:

```markdown
The retry rule is drawn in [the charge flow](.vnoc/nodes/PS/01J9Z…K/charge-flow.html).
```

- A **doc link** is a link whose target (a leading `./` or `/` allowed, a `#…` dropped) is `.vnoc/nodes/<xx>/<ID>/<file>.md|.html`.
  Every other link is as today: `http(s)` opens in the browser, anything else is shown and does nothing.
- **`vnoc tour add` (and `import`) refuse a doc link that names no doc** of the project, as they refuse what else is wrong with a text
  (`rules.rs`): `block 2: a link to a doc that does not exist: .vnoc/nodes/PS/…/flow.html (vnoc doc path <node> prints a node's docs)`.
  The check is on the files on disk at that moment. Tours already written are not checked again; a doc removed later is a link that
  says so when clicked (below).
- **The stage** (`Rich.tsx`): a click on a doc link asks the host to show the doc (a new request, `showDocLink { path }`), instead of
  `openLink`. Its tooltip is `Open the doc`. The text of the link is drawn as any link.
- **The host** checks the path as `Docs.check` checks any doc path (inside `.vnoc/nodes/`, `.md` or `.html`), takes the node's ID from
  the folder, and shows it the way a doc row of the search does (`Commands.showDoc`): a node in the tree → the docs tab pinned to it with
  that doc chosen; a Missing node → the tab pinned the way *Needs attention* does; neither → the file in an editor tab. A doc that is no
  longer there: a warning `V-NOC: the doc this tour links to is gone: <path>`, nothing opens.
- **The agent learns it** from the tour guide (`crates/vnoc/guide/tour.md`, the line that lists what a text may hold): links may go to a
  doc of a node, by its path from `vnoc doc path`, when a step needs what that doc says (a page's diagram, a note's reason); a step
  never repeats a doc. `skills/vnoc-tour/SKILL.md` is not changed.

## 3b. A step's text, large

The stage's text pane is small: a long step, a table or a diagram is cramped in the dock under the map. A button opens **only the step's
content** in a dialog over the page, and the reader can go through the tour there.

- **The button:** `⤢` in the text pane's top-right corner, tooltip `Open the text large`. It is there on every step the text pane shows
  (written or not), never on the cover or the end card.
- **The dialog** (`webview/src/tour/stage/TextLarge.tsx`, a portal over the canvas page, drawn as the diagram's large view is: Esc, `✕` or
  a click outside closes it):
  - **the content:** the step's title and its text, drawn by `Rich` in a readable column (at most about 760 px wide), scrolling inside the
    dialog. Links, doc links and diagrams work as in the pane; a click on a diagram opens it large, above the dialog. A diagram is not
    held to the text column: it may use the dialog's whole inner width, and it is shrunk to fit that width (the pane's rule of at
    least 80% of its natural width is for the small pane), so it never scrolls sideways in the dialog. A step that is not written: the grey bars and their sentence, as in the pane.
  - **not in it:** the code, the header, the parent line, `⇢ Explained at stop N`, the changed-code note and its switch.
  - **the bottom bar:** where the step is, in the header's words (`positionWords`), then the stage's own foot (`Foot`: a segment per stop,
    `‹ Prev`, `Next ›`), doing what it does in the stage. The keys of the stage (← →, and the rest of `keyMove`) work while the dialog is open.
- **It follows the step:** a move from the dialog, a key, or the host (the agent adding a stop) shows the new step in it. A move to the
  cover or the end card closes the dialog; the stage shows them.
- The dialog's state is not kept: a tour opened again starts with it closed.

## 4. The release

0.5.2 is a patch: the version goes up in the same 16 files as the 0.5.1 release commit `adcc46e` (the workspace `Cargo.toml` and
`Cargo.lock`, `crates/vnoc-domain`, `vnoc-driver-protocol`, `vnoc-search`, `vnoc`, the three drivers' `Cargo.toml` and `Cargo.lock`,
`extension/package.json`, `extension/CHANGELOG.md`, `skills/vnoc/SKILL.md`, `skills/vnoc-tour/SKILL.md`). The CHANGELOG's `## 0.5.2` says the
three changes in the user's words. Merge, tag `v0.5.2` and publish only on the user's go.

## 5. Steps D1 – D4

One commit per step (D4 two: docs, then the release). Filtered tests between commits; the full suites once, in D4, after the last commit.

| Step | What | Checked by |
|---|---|---|
| D1 | **Done** (a740afd). The title rule (§1): the core function, `vnoc/attach`, `doc new`; the box's live kind and prompt line | unit tests of both functions on the table of §1; `--test cli` tests for `doc new --title flow.html`, `flow.md`, `.html`, the conflicts; `addDocBox.test.ts` |
| D2 | **Done** (f8e0ce9, +0.95 MB to the release binary; fixes D2b 4e92ce5). `doc read` as Markdown and `--source` (§2): `htmd`, `page_markdown.rs`, the header line, `converted` in JSON, notices; the size measured | unit tests on a page with every row of §2's table, and on `crates/vnoc/guide/page-starter.html`; `--test cli` for both forms and `--json`; the Markdown of the starter page pasted in the report |
| D3 | **Done** (8c29437). A tour links to a doc (§3): the doc-link check in `tour add`/`import`, `showDocLink` in the stage and the host, the guide line | unit tests in `rules.rs` (or where the check lives) and of the stage's link function; `--test cli` for the refusal; the `tour` window suite with a step that links to an HTML doc: the docs tab shows it, chosen; a Playwright screenshot of it |
| D3b | **Done** (bb48d8f; D3c 4a39c77: the diagram fits). A step's text, large (§3b): the button, `TextLarge`, the bottom bar, following the step | a webview unit test of when the button shows and when the dialog closes (a pure function in `layout.ts` or beside it); the `tour` window suite: open it, the text is there, Next moves it, Esc closes; Playwright screenshots |
| D4 | **Done** (docs 47d268b, `release: 0.5.2` c3b96a7; full suites green). Docs (`docs/26-tours/05-on-screen.md` §7 and the stage's part for §3b, `docs/21-agent-cli/` where `doc read` is told, `docs/36` §3's line "tours do not show docs" and its `doc read` row), then `release: 0.5.2`; the full suites | read through; `cargo test -p vnoc --lib --tests`, clippy, fmt, `pnpm -r test` (its window run: all suites, once) |

## 6. Known, not in 0.5.2

Not fixed here unless the user says so:

- With the cursor on a TypeScript `ID:` line above an overload, the docs tab showed the class's docs (seen once, not reproduced).
- `docs/07-ui/02-design.md` still says the panel never writes (stale since edit-in-canvas); `docs/21-agent-cli/06-skill.md`'s SKILL sample
  may be stale.
- CI on Windows downloads VS Code "latest": 1.150 broke the cli test, 1.149 passed. Pinning a version is not decided.
- The publish workflow makes a pre-release; v0.5.1 ended up not one, and v0.4.0 was set Latest by hand. Not decided.
- A standalone UI without VS Code (`vnoc ui`: a local server on 127.0.0.1 with a token, the same React webview in the browser). A plan
  `docs/38-standalone-ui.md` is offered, not agreed.
- macOS: a curl-installed CLI is not stopped by Gatekeeper (no quarantine flag; ad-hoc signed); a browser-downloaded archive would be.
  Never tried on a clean Mac.
- A link from one doc to another doc opens the file in an editor tab (36 §4), not in the docs tab as a tour's doc link does.
- In the `tour` window suite, a test that attached a doc to `has_stock` passing a copy of `shop.py` as the document made two later tests
  ("a tour that no longer matches the code") fail; attached to the folder with no document text, all pass (D3). Suspected: the core keeps
  the document text it was given. Not proven; not looked into.
