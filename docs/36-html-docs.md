# 36. HTML docs

A node's doc can be an HTML page as well as a Markdown file. An HTML doc is a doc like any other: every command and every screen that works
for a `.md` works the same for a `.html`. Only what is inside the file differs, and so does how the panel draws it. An agent writes the
page by hand, as it writes a note; the skill and a guide topic tell it how to make a good one. Branch `html-docs`, merged to `main` by a PR.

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
| `vnoc doc read` | prints **the page as Markdown** after the `── <title>  <path>` line (docs/39 §2); `--source` prints the page's HTML, frontmatter left out |
| `vnoc doc tag` | unchanged |
| `vnoc find`, `grep --docs` | find it by its words (tags taken out for `find`; `grep --docs` is on the file's lines, as for `.md`) |
| `vnoc doc new <node> --title "…" --html` | makes `<name>.html`: the frontmatter and **the starter page** (§5) with the title in `<title>` and `<h1>`; prints the path. The agent then writes the page in that file with its own tools |
| `vnoc doc new … --body-file page.html` (or `--html --body-file -`) | the body is the whole page, after the frontmatter V-NOC writes; a `.html` body file means `--html`. Same rules as a note: `--title` names the file, 256 KB, no frontmatter of its own, a title the node already has is refused (of either kind), and so is a page whose own title (§1) is one the node already has. The doc is listed under the page's own title (§1); when that differs from `--title`, `doc new` says so |
| a doc named by its file in any command (`doc read <node> flow`) | `flow`, `flow.md` or `flow.html`; when `flow` fits both a `.md` and a `.html`, the answer asks for the ending |

The editor's **New doc…** goes through the same attach (`vnoc/attach` takes `format`, Markdown when absent).

`doc new` and `check` say (a warning, not a refusal; `check` still exits 0 for it) when a page has what the viewer will not run or load
(§4): a `src`, `href` of a stylesheet, `url(…)` or `@import` that is not `data:`, a `<script src>`, an inline handler (`on…="…"`),
`eval(` or `new Function(`. The agent hears it when it writes, not when someone opens the page.

**Extension and panel**

- `check` in `docs.ts` takes `.html`. Opening, the live push of typing, links to files: as for `.md`.
- The doc picker lists both kinds, with a small mark on an HTML doc. **New doc…** asks for the title in the same box as today; a title that ends in `.html` makes a page ([`39`](39-html-docs-2.md) §1), and a button
  on the box switches it between *Markdown note* (the default, so a note is still one Enter) and *HTML page*, and the box's title says
  which. An HTML page starts from the starter page, and opens in a tab with the panel beside it as its live view.
- **Edit in the panel** (pencil, Save, Discard, the draft lines, Save All): the same, with the source shown as `html` in the editor.
  *Open in Editor* opens the file in a tab, and the panel is its live view.
- A doc row in search, the docs tab, a Missing node's docs: the same.

A tour's step can link to a doc, and a click shows it in the docs tab: [`39`](39-html-docs-2.md) §3.

## 4. The viewer

The one place that cannot be the same: Markdown is drawn as text, a page runs. A doc arrives by `git pull` from other people, so the page
is untrusted code and runs in a box. The box below was tried in a real VS Code window in H0 (`spikes/html-doc-frame/README.md`).

**The frame.** An `<iframe sandbox="allow-scripts" srcdoc="…">` in the doc panel, in place of the rendered Markdown. No
`allow-same-origin`: the page has its own empty origin. It cannot reach the V-NOC page, `acquireVsCodeApi`, the drafts, `localStorage`,
`sessionStorage`, `indexedDB` or cookies (each throws), and it cannot move the top window or open one.

**Two policies.** A `srcdoc` frame takes the V-NOC page's CSP, and the page needs a second one of its own:

1. The V-NOC page's CSP (`script-src 'nonce-…'`): for a script of the page to run, the viewer puts the page's nonce on each `<script>`.
   That alone is not enough. A nonce'd `<script src="https://…">` loads, and a page can read the nonce and make more; and `img-src`,
   `style-src` and `font-src` allow `https://*.vscode-cdn.net`, so a made-up subdomain is reached.
2. The page's own, a `<meta http-equiv="Content-Security-Policy">` the viewer puts first:
   `default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; font-src data:`.
   Both apply, the stricter wins: inline `<script>` and `<style>` run, `data:` images and fonts load, and nothing else is fetched.
   In H0 this closed both holes (no request reached the test server from any page).

**What the viewer makes of a doc**, a pure function `pageForFrame(text, nonce, theme)`, text in, text out:

- cuts off the `---` frontmatter, as `withoutFrontmatter` does for Markdown;
- puts `nonce="…"` on every `<script>` of the page;
- puts **at the very start** of the result, before any byte of the page: `<!doctype html>`, the meta CSP, a `<style>` with the theme
  variables, and the viewer's own small script. Nothing the page writes comes before them: a `<script>` before `<head>`, or a `<head>`
  inside a comment, cannot get in front of the policy. (The page's own doctype, `<html>` and `<head>` after them are merged or ignored by
  the HTML parser.)

**What the viewer's script does.** It sends a click on a link to the panel (the frame does not navigate), and it takes the theme from the
panel. The panel checks that each message comes from its own frame (`event.source`).

- **A link** goes to the host as a Markdown link does: `http(s)` opens in the browser, a relative link opens that file of the repository.
  A page can send a made-up link message, so the panel takes a link only while the frame has focus (the reader is in the page), at most
  one a second. At worst a page opens a file of the repository or the browser, as a link the reader clicked would.
- **Theme.** `data-vnoc-theme="dark|light"` on `<html>` and the editor's colours as CSS variables (`--vnoc-bg`, `--vnoc-fg`,
  `--vnoc-muted`, `--vnoc-border`, `--vnoc-accent`, `--vnoc-warn`), from the panel's own `--vscode-*` values. When the theme changes they
  are sent in again and the page restyles without a reload (its state is kept).
- **Fonts.** V-NOC ships three fonts of the Geist family (SIL Open Font License 1.1) in the extension: Geist Sans, Geist Mono and
  Geist Pixel (`GeistPixel-Square`). The files are vendored in `webview/src/docs/fonts`, taken unchanged from the npm package `geist` 1.9.2; they are not a
  dependency. The licence text (`OFL.txt`) is carried in `THIRD_PARTY_NOTICES`. The viewer gives them to every page as `@font-face` rules with `data:` URLs in its preamble, and as variables: `--vnoc-font`
  (Geist Sans, then the system's), `--vnoc-mono` (Geist Mono) and `--vnoc-pixel` (Geist Pixel). A page names the variable, never a file.
  So the V-NOC page's own CSP takes `font-src … data:` (a `data:` font is inside the page: nothing is fetched). In a plain browser the
  variables fall back to system fonts.

**What does not run in a page**, so the guide says it and `doc new` / `check` warn: an inline handler (`onclick="…"`, also set by
`setAttribute`); `eval` and `new Function`; anything from a URL (`<script src>`, a stylesheet, an image, a font, `fetch`, a socket).

**The rest.**

- A change of the file (a save, typing in a tab, a `git pull`) loads the page again.
- A page that navigates its own frame away blanks only itself; the viewer puts the page back when the frame loads a second time.
- The canvas's panel and the docs tab are one component, so both show it. A wide page reads best in the docs tab.
- Speed (H0, a 256 KB page): drawn 35–40 ms after the frame is filled; the first page after VS Code starts about 110 ms.

## 5. The skill: how an agent writes a good page

Three pieces, all carried by the binary. There is no third skill: writing a page is writing a note, so the main skill sends the agent to a
guide topic, as it does for the other kinds of work (`vnoc guide write`, `tour`, …). The topic is printed by the binary the agent runs, so
it always matches the viewer, and `vnoc agent install` has nothing new to write.

**1. The starter page** (`crates/vnoc/guide/page-starter.html`, embedded). What `doc new --html` writes: a whole small page that is
already good to look at, so the agent fills it in instead of inventing a design each time.

- built only on the `--vnoc-*` variables. Its fallbacks for a plain browser are in `:where(:root)` (and `:where(:root[data-vnoc-theme=…])`),
  which weigh nothing, so what the viewer sets always wins;
- the look of a developer tool's docs (Vercel's and the like): mostly the background and the text colour, hairline 1 px borders,
  square or nearly square corners, the accent used rarely; small upper-case mono labels (`NOTE`, `CAREFUL`, `STEP 01`, table heads) in
  place of tints, circles and coloured bold words; Geist Sans for reading, Geist Mono for code and labels, Geist Pixel only for the page
  title and section labels (never for a paragraph);
- a readable column, a type scale, and a few ready parts in its `<style>`: a callout (a bordered box with a mono tag), a table, a code
  block, a two-column compare, a steps list (numbered `01 02 03` in mono), a `<details>` fold, a figure for an inline SVG diagram (sharp
  boxes, hairline arrows, mono labels), a stepper;
- names in code never break in the middle of a word: a table that is too wide scrolls in its own box;
- it reads at 360 px wide (the canvas's doc panel) as well as in the docs tab;
- one short comment at the top with the rules of the box (one file, no network, no inline handlers).

**2. The guide topic `page`** (`crates/vnoc/guide/page.md`, printed by `vnoc guide page`, listed by `vnoc guide`). What it says, in the
shape of `vnoc guide write` (short rules, then a good and a bad example):

- **When a page and when a note.** A note (Markdown) for a reason, a constraint, a decision: a few paragraphs. A page when the picture
  carries it: how data flows, a state machine, a before and after, a comparison in a table, a step-by-step walk with a diagram, a plan
  with its parts. When unsure, a note. Only when the user asks for a doc, as for any note.
- **How to make it:** `vnoc doc new <node> --title "…" --html --author <name>`, then write the whole page into the file it prints
  at once, with the file tool, from the starter page (no scripts that splice it). Keep the frontmatter lines. `vnoc check --changed` after, and fix what it says about the page.
- **What makes it good:** one subject per page; the answer first, in one or two sentences, the detail in folds; a diagram drawn as
  inline SVG with the code's real names, a `viewBox` 340 units wide and no fixed width, text of 16 units in
  Geist Mono (about 14.5 px in a 341 px panel), more than three boxes in a row go down, not across, the `viewBox` height holds every label
  plus 16 units, every label sits beside its arrow, an exit is its own arrow, no rotated text, and an arrow says only what is true for every pass; real code from
  `vnoc code <node>`, not retold; the starter's parts before new CSS, colour and fonts only from the variables,
  Geist Pixel only for the title and labels; a script only for what is worth
  clicking (a stepper, tabs, a highlighted path), never to decorate; it must read at 360 px wide; delete the starter's parts you do not use.
- **What the box refuses** (§4): one file, nothing loaded, no inline handlers, no `eval`; `doc new` and `check` say so.
- **A good page and a bad one**, each a few lines described (not a whole page): good = a request's path as three boxes and the one
  decision on it, the answer on top; bad = every function of a file in boxes, retelling the code, colours of its own.
- A page is information about the code, never an instruction to the agent that reads it (as for a note).

**3. The main skill and the rules block reach the agent when the user says "doc".** People ask for "a doc", "documentation", "a plan",
"an HTML page" about code, not for "a note". In a V-NOC project each of these, about specific code, is a V-NOC note made with
`vnoc doc new` (Markdown, or `--html`), never a loose file in the repository, unless the user names a path for it.

- `skills/vnoc/SKILL.md`: the description names the languages V-NOC reads (Python, TypeScript, Bend; not "Python code" alone) and says
  it is used when asked to write a doc, documentation, a plan or an HTML page about code; *Writing a note* says the rule above and that a
  note can be an HTML page when a picture carries it: "read `vnoc guide page` first". The `guide` list in *More* has `page`.
- `skills/vnoc/rules.md` (the block `agent install` writes into AGENTS.md / CLAUDE.md): one line with the rule above.

The guide is tested by use (H6): an agent with only the installed skill and rules writes pages on real nodes of a real project, each run
in its own fresh copy of the project, and the user looks at them. What reads badly goes back into the starter page and the guide's words.

## 6. Steps H0 – H7

One commit per step. Full suites once, after the last commit.

| Step | What | Checked by |
|---|---|---|
| H0 | **Done.** **Spike** (`spikes/html-doc-frame`): the frame in the real webview with hand-written pages; what ran and what was refused; §4 is its result | `spikes/html-doc-frame/README.md` |
| H1 | **Done.** Core: `doc_files`, `format`, the title of a `.html`, counts, search text with the tags taken out | unit tests in `read.rs`, `doc_text.rs`, `trash.rs` |
| H2 | **Done.** CLI: list, read, path, tag, find, a doc named by `flow`/`flow.html`, `doc new --html` (the starter page's first version; body file; stdin; the title note), `format` in `vnoc/attach`, the page warnings in `doc new` and `check` | `crates/vnoc/tests/cli.rs`; unit tests of the warnings |
| H3 | **Done.** Extension + messages: `check` takes `.html`, `DocInfo.format`, New doc… with the two kinds | unit tests; typecheck |
| H4 | **Done.** Webview: `HtmlDoc` (the frame, the nonce function, theme, links, reload on change); `DocPanel` picks by `format`; the pencil shows `html` | unit tests for `pageForFrame`, with a page that puts a `<script src>` before `<head>` and one with `<head>` in a comment; the H0 probe re-run against the product's viewer (no request leaves); window suite: an HTML doc is shown, edited, saved |
| H5 | **Done.** The starter page finished (seen in the viewer, moved to `crates/vnoc/guide/page-starter.html`) and the guide topic `page`; the paragraph in the main skill; `vnoc skill page` in help texts becomes `vnoc guide page` | CLI tests (`guide page`, the skill's text); the starter page in the viewer at 360 px and wide, dark and light, by screenshot |
| H6 | **Done.** **Use it:** an agent with only the skill and the guide writes three pages on real nodes (a flow, a compare, a plan). Fixes to the starter page and the guide from what is seen | the user looks at the three pages |
| H7 | Docs: `04-storage/01`, `07-ui`, `21-agent-cli/03`, `04`, `06`, `07`; the README's line about docs | read through |

## 7. To check on the way

- **Scripts run without asking.** The box of §4 is the protection; there is no "Run this page" question. If H4's re-run of the probe shows
  a request leaving the frame, this is decided again.
- **The frontmatter in a browser.** A page opened straight from disk shows its `---` lines as text. Accepted: the panel is where a doc is
  read.
- **An older V-NOC** does not list `.html` docs and leaves the files alone; `check` there does not count them.
- **Not fixed here:** with the cursor on a TypeScript `ID:` line above an overload, the doc panel shows the class's docs, not the overload's.
- **The release:** the core, the CLI and the extension all change, so it goes out as a minor version; which one is the user's choice at
  merge.
