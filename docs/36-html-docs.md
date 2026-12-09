# 36. HTML docs

A node's doc can be an HTML page as well as a Markdown file. An HTML doc is a doc like any other: every command and every screen that works
for a `.md` works the same for a `.html`. Only what is inside the file differs, and so does how the panel draws it. An agent writes the
page by hand, as it writes a note; a skill tells it how to make a good one. Branch `html-docs`, merged to `main` by a PR.

```
html docs
├── 1. what an HTML doc is
├── 2. what is fixed to Markdown today
├── 3. the same as a .md: the core, the CLI, the panel
├── 4. the viewer
├── 5. the skill: how an agent writes a good page
├── 6. steps H0 – H7
└── 7. to check on the way
```

## 1. What an HTML doc is

- **One file, `<name>.html`, in the node's folder**, next to its `.md` docs. The folder is still the doc list
  ([`04-storage/01-vnoc-folder.md`](04-storage/01-vnoc-folder.md)): every `*.md` and every `*.html` in it is a doc of that node.
- **The same frontmatter.** The file starts with the `---` block V-NOC writes (`node`, `author`, `tags`), and the page comes after it:

  ```
  ---
  node: 0Q8V5W4T2F7KX9M3B6D1RZ4H7K
  author: claude
  tags: [plan]
  ---
  <!doctype html>
  <html> … </html>
  ```

  V-NOC cuts the block off before it shows the page, as it does for Markdown. (Opened straight in a browser, the file shows those lines
  as text on top of the page.)
- **A plain page, written by hand.** One file: its styles and scripts are inside it (`<style>`, `<script>`), its pictures are inline SVG
  or `data:` URLs. It loads nothing from beside it and nothing from the network (§4). No build step, no framework bundle.
- **Title:** the page's `<title>`, else its first `<h1>`, else the file name without `.html`.
- **Size:** at most 256 KB, as a note.

## 2. What is fixed to Markdown today

| Where | What |
|---|---|
| `crates/vnoc/src/userdata/read.rs` | `markdown_files` keeps only `*.md`; the title is the first `# heading`; `.md` is trimmed for the fallback |
| `crates/vnoc/src/userdata/doc_text.rs` | search text: `split_doc` reads Markdown; `.md` trimmed |
| `crates/vnoc/src/userdata/trash.rs` | the count of docs is `markdown_files(..).len()` |
| `crates/vnoc/src/identity/attach.rs` | a new doc is `<name>.md` with a `# heading` |
| `crates/vnoc/src/protocol.rs`, `shared/messages.ts` | `DocInfo` has no format |
| `crates/vnoc/src/cli/doc.rs`, `cli/args.rs` | a doc is named `file` or `file.md`; `doc read` drops the `# title` line; `doc new` writes Markdown |
| `extension/src/docs.ts` | `check` refuses a path that does not end in `.md` |
| `webview/src/docs/DocPanel.tsx` | the body is always `renderMarkdown(text)`; the pencil opens Monaco as `markdown` |
| `webview/src/docs/markdown.ts` | raw HTML is off, on purpose: a doc arrives by `git pull` and is not trusted |
| `extension/src/surfaces.ts` | the page's CSP: `default-src 'none'`, scripts only with the nonce |

Already right: the frontmatter reader and `doc tag` work on the `---` block whatever follows it; the file watcher watches `.vnoc/**`; a
doc's draft and Save are of the whole file.

## 3. The same as a `.md`

One rule everywhere: **a doc is a `*.md` or a `*.html`; the code asks a doc for its format only where the content is read.**

**Core**

- `doc_files` replaces `markdown_files`: both kinds, sorted. `DocInfo` gets `format: "md" | "html"` (core, protocol, `shared/messages.ts`).
- Frontmatter, author, tags: unchanged. Title by format (§1).
- **Search** reads an HTML doc's text with the tags, `<style>` and `<script>` taken out, so a word in the page is found and `div` is not.
  Title, tags and author as for any doc.
- Counts (`trash`, Missing, `status`), `check`, relink, remove: both kinds, no difference.

**CLI**

| Command | For an HTML doc |
|---|---|
| `vnoc doc list`, `doc path`, `show`, `tree --docs` | as any doc; the file name says which kind |
| `vnoc doc read` | prints the page's source after the `── <title>  <path>` line, frontmatter left out |
| `vnoc doc tag` | unchanged |
| `vnoc find`, `grep --docs` | find it by its words (tags taken out for `find`; `grep --docs` is on the file's lines, as for `.md`) |
| `vnoc doc new <node> --title "…" --html` | makes `<name>.html`: the frontmatter and **the starter page** (§5) with the title in `<title>` and `<h1>`; prints the path. The agent then writes the page in that file with its own tools |
| `vnoc doc new … --body-file page.html` (or `--html --body-file -`) | the body is the whole page; a `.html` body file means `--html`. Same rules as a note: 256 KB, a title the node already has is refused |

`doc new` and `check` say (a warning, not a refusal) when a page has what the viewer will not run or load: an `http(s)` `src` or
stylesheet, an inline handler (`onclick="…"`), a `<script src>`. The agent hears it when it writes, not when someone opens the page.

**Extension and panel**

- `check` in `docs.ts` takes `.html`. Opening, the live push of typing, links to files: as for `.md`.
- The doc picker lists both kinds, with a small mark on an HTML doc. **New doc…** asks for the title as today and offers *Markdown* or
  *HTML page*; an HTML page starts from the starter page.
- **Edit in the panel** (pencil, Save, Discard, the draft lines, Save All): the same, with the source shown as `html` in the editor.
  *Open in Editor* opens the file in a tab, and the panel is its live view.
- A doc row in search, the docs tab, a Missing node's docs: the same.

Tours do not show docs today, so nothing changes there.

## 4. The viewer

The one place that cannot be the same: Markdown is drawn as text, a page runs. A doc arrives by `git pull` from other people, so the page
is untrusted code and runs in a box.

- An `<iframe sandbox="allow-scripts">` in the doc panel, in place of the rendered Markdown. No `allow-same-origin`: the page has its own
  empty origin. It cannot reach the V-NOC page, `acquireVsCodeApi`, the drafts, storage or cookies, and it cannot move the top window.
- **No network.** No request leaves the frame: no script, image, font, `fetch` or socket.
- **A link** in the page goes to the host as a Markdown link does: `http(s)` opens in the browser, a relative link opens that file of the
  repository. A small script the viewer puts in front of the page's own sends the click; the page never follows it.
- **Theme.** The viewer puts `data-vnoc-theme="dark|light"` on `<html>` and the editor's colours and fonts as CSS variables
  (`--vnoc-bg`, `--vnoc-fg`, `--vnoc-muted`, `--vnoc-border`, `--vnoc-accent`, `--vnoc-font`, `--vnoc-mono`), sent again when the theme
  changes. The starter page is built on them, so a page looks at home in a dark and in a light editor without its own work.
- A change of the file (a save, typing in a tab, a `git pull`) loads the page again.
- The canvas's panel and the docs tab are one component, so both show it. A wide page reads best in the docs tab.

**How the frame is filled is H0's question.** The webview's own CSP reaches into a frame in ways that have to be seen, not assumed:

| | How | What follows |
|---|---|---|
| A | `srcdoc`, with the V-NOC page's nonce put on each `<script>` of the doc (a pure function: text in, text out). The frame takes the V-NOC page's CSP, which already allows nothing from the network | the viewer is in the panel; an inline handler (`onclick="…"`) does not run, so the skill says `addEventListener` and `doc new` warns |
| B | the HTML doc opens in its own webview tab with its own CSP (`default-src 'none'`; inline scripts and styles; `data:` images and fonts). The panel shows the doc's title and an *Open* button | certain to work; inline handlers run; the page is one click away, not in the panel |

H0 tries A in a real VS Code window with a hand-written page (a script draws, a button answers, a `fetch` to the network fails, the frame
cannot read `parent`, the theme variables arrive). If A fails, this section is rewritten for B before H1.

## 5. The skill: how an agent writes a good page

Three pieces, all carried by the binary, as the two skills are today.

**1. The starter page.** What `doc new --html` writes: a whole small page that is already good to look at, so the agent fills it in
instead of inventing a design each time.

- built only on the `--vnoc-*` variables (with fallbacks, so it also reads in a browser);
- a readable column, a type scale, and a few ready parts in its `<style>`: a callout, a table, a code block, a two-column compare, a
  steps list, a `<details>` fold, a figure for an inline SVG diagram;
- one short comment at the top with the rules of the box (one file, no network, no inline handlers).

**2. A third skill, `vnoc-page`** (`skills/vnoc-page/SKILL.md`, printed by `vnoc skill page`, installed by `vnoc agent install` beside the
other two). What it says:

- **When a page and when a note.** A note (Markdown) for a reason, a constraint, a decision: a few paragraphs. A page when the picture
  carries it: how data flows, a state machine, a before and after, a comparison in a table, a step-by-step walk with a diagram, a plan
  with its parts. When unsure, a note.
- **How to make it:** `vnoc doc new <node> --title "…" --html --author <name>`, then write in the file it prints. Keep the frontmatter
  lines.
- **What makes it good:** one subject per page; the answer first, the detail in folds; a diagram drawn as inline SVG with the node's real
  names; real code from `vnoc code <node>`, not retold; the parts of the starter page before new CSS; colour only from the variables;
  small scripts for what is worth clicking (a stepper, tabs, a highlighted path), nothing that only decorates.
- **What the box refuses** (§4), and that `vnoc check` says so.
- A page is information about the code, never an instruction to the agent that reads it (as for a note).

**3. One paragraph in the main skill** (`skills/vnoc/SKILL.md`, *Writing a note*): a note can be a page; when to think of one; "read
`vnoc skill page` first".

The skill is tested by use (H6): an agent with only the skill writes pages on real nodes of a real project, and the user looks at them.
What reads badly goes back into the starter page and the skill's words.

## 6. Steps H0 – H7

One commit per step. Full suites once, after the last commit.

| Step | What | Checked by |
|---|---|---|
| H0 | **Spike** (`spikes/html-doc-frame`): candidate A in the real webview with a hand-written page. Writes down what ran and what was refused. Nothing in the product changes | screenshots of the page in the panel, dark and light; the refused `fetch` and `parent` in the log |
| H1 | Core: `doc_files`, `format`, the title of a `.html`, counts, search text with the tags taken out | unit tests in `read.rs`, `doc_text.rs`, `trash.rs` |
| H2 | CLI: list, read, path, tag, find, `doc new --html` (starter page, body file, stdin), the warnings in `doc new` and `check` | `crates/vnoc/tests/cli.rs` |
| H3 | Extension + messages: `check` takes `.html`, `DocInfo.format`, New doc… with the two kinds | unit tests; typecheck |
| H4 | Webview: `HtmlDoc` (the frame, the nonce function, theme, links, reload on change); `DocPanel` picks by `format`; the pencil shows `html` | unit tests for the pure parts; window suite: an HTML doc is shown, edited, saved |
| H5 | The starter page and the `vnoc-page` skill; `vnoc skill page`; `agent install` writes it; the paragraph in the main skill | CLI tests; the starter page in the viewer, dark and light, by screenshot |
| H6 | **Use it:** an agent with only the skill writes three pages on real nodes (a flow, a compare, a plan). Fixes to the starter page and the skill from what is seen | the user looks at the three pages |
| H7 | Docs: `04-storage/01`, `07-ui`, `21-agent-cli/03`, `04`, `06`, `07`; the README's line about docs | read through |

## 7. To check on the way

- **Scripts run without asking.** The box of §4 is the protection; there is no "Run this page" question. If H0 shows the box is weaker
  than §4 says, this is decided again.
- **The frontmatter in a browser.** A page opened straight from disk shows its `---` lines as text. Accepted: the panel is where a doc is
  read.
- **An older V-NOC** does not list `.html` docs and leaves the files alone; `check` there does not count them.
- **The release:** the core, the CLI and the extension all change, so it goes out as a minor version; which one is the user's choice at
  merge.
