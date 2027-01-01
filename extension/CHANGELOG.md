# Changelog

## 0.7.2

Linux on ARM64.

- **V-NOC runs on Linux ARM64**: the extension, also when VS Code is connected to an ARM64 Linux machine in remote mode, and the `vnoc` command, which `install.sh` now installs there.
  It needs glibc 2.34 or newer (Ubuntu 22.04, Debian 12).

## 0.7.1

A security fix. Everyone should update.

### Security

- **V-NOC starts git only in a folder you trust.** The `vnoc` command counts the folder as trusted.
- **In Restricted Mode** a tour has no offer to commit or pin, and does not show the code of its commit.

## 0.7.0

Rust, as a fourth language.

### Rust

- **V-NOC reads Rust projects** (`.rs`): the tree, the canvas, search, docs, IDs and call trees. Structs, enums, unions, traits, type aliases, modules and `impl` blocks show as boxes;
  functions, methods, `const` and `static` show as functions.
- **A doc's ID lives in the doc comment**: a line `/// ID: …` (rustdoc publishes it). A file's ID is a `// FileID: …` comment at its top. A doc follows its code through renames and moves.
- **Call trees** need Rust installed, with its source (`rustup component add rust-src`), and run `cargo` in your project. The first one loads the project: seconds, and minutes when
  `cargo` must download dependencies first. A card shows a chevron until then; click it. At most two projects stay loaded, each takes about 0.5 to 2 GB, and one is given back after
  10 minutes without a call tree. `vnoc calls` loads the project every time.
- **A tree says when it is not complete**: a missing Rust source, dependencies that could not be fetched, a file that is not part of what was compiled. The warning is on the card, under
  `vnoc calls` and in its `--json`.
- **Trust:** because loading a project runs `cargo` and `rustc`, which can run programs the folder names, there are no Rust call trees in Restricted Mode. The rest works there.
  The `vnoc` command counts the folder as trusted.

### All languages

- **A pasted `Session::open` finds the method**, without its file, in search, `vnoc show` and a tour stop. When several match, all are listed.
- **Search takes a location that has spaces in it**, such as `src/a.rs::<S as Display>::fmt`.
- **A location a shell would misread is printed in quotes** (`<`, `>` or spaces in it), in the command line's text and in the `fix` of `vnoc check --json`. Python's nested
  functions (`f.<locals>.g`) are among them.
- **A nearly right name is suggested first**: a name a few letters away comes before a longer name that only contains what you typed.
- **The tree grows when you open a card**: the cards below glide to their rows, then each call's line draws from its caller to its card. Focus on a function connects its calls the same way. Reduced motion, a refresh, going back to a drawing you saw, Focus on a file and big drawings show none of it.
- **A cache folder is skipped**: one that holds a `CACHEDIR.TAG` file, such as Cargo's `target/`.
- **A build no longer makes V-NOC read the whole project again.** What a build writes in a folder V-NOC does not read is not counted any more.
- **A file V-NOC does not read** is refused with the kinds of files it does read, not with "Python files".
- The agent's skill changed: run `vnoc agent install` again in a project that has it.

### Known limits

- A Rust call tree stops at the trait for a call through a trait object or a generic (`Box<dyn Writer>`, `W: Writer`): which `impl` runs is not known, and a default
  body of the trait's method is what the tree follows.
- A `macro_rules!` macro has no card; a call its body makes to your code is shown under the function that uses it. A function that a macro writes has no card either.
- Proc macros (derives, attribute macros) and build scripts are not run, so what they generate is not seen.
- Operators, `?`, `for` and `Drop` that run your code are not shown, and code a `#[cfg]` turns off on your machine has a card and no calls.
- A path of modules, such as `index::build::refresh`, is not looked up as a name: `vnoc show` suggests by the last part.

## 0.6.0

TypeScript: wrapped functions and deeper call trees. Tours: planned from your question.

### TypeScript and JavaScript

- **A function written inside a wrapper is a function on the canvas.** `const save = useCallback(() => { … }, [])`, `const Row = memo((props) => …)`,
  `const record = Effect.fn("record")(function* () { … })`: each is a node with its own code, docs, ID and call tree. Before, these were missing, and in a project
  written with Effect or React hooks that was a large part of the code (T3 Code's server and packages: 38,256 functions, 27,229 before).
- **Functions in an object that a function returns** are nodes too: `return { load: () => { … } }`.
- **Call trees go through wrappers:** a call of `save()`, `record("x")` or `<Row />` reaches the function inside. V-NOC reads this from the wrapper's types, and knows React's
  `memo` and `forwardRef`.
- **Call trees follow what a call returns:** `makeStore().load()`, `const { save } = useSaver(); save()`.
- **A function declared inside a wrapped function has a longer name**, with the wrapper's name in it (`Panel.<locals>.save.<locals>.format`). A doc with an `ID:` line follows by itself.
  A doc attached without one (`--no-marker`) shows as Missing: point it at the function again with Relink or `vnoc relink`.

### Tours

- **A tour starts from your question.** The agent first works out the answer and splits it into a few parts, then writes the stops: the whole idea, every part, and only then the details.
- **The question sets the size.** A small function gets one to three stops. A big subject pauses between 10 and 20, and the agent says what is left and asks if you want all of it,
  one part, or a change. A size you give ("three stops", "all of it", "no limit") is followed, without a question.
- **A walkthrough with pages or drawings is still a tour:** "walk me through this, with interactive pages" gives a tour whose stops link to the pages.
- **A tour can hold 200 stops** (40 before), and a stop the agent planned keeps its place in the order.
- A folder that is a stop is written with one slash (`src/`, not `src//`).
- The agent's skills changed: run `vnoc agent install` again in a project that has them.

### Known limits

- A call tree that starts at an inner function does not follow a value its outer function made (`const store = makeStore()` outside, `store.load()` inside).
  Start at the outer function to see those calls.

## 0.5.2

HTML docs, the follow-up.

### HTML docs and tours

- **A title that ends in `.html` makes an HTML page** (`flow.html` is the page `flow`), in Add doc and in `vnoc doc new`; `.md` makes a note.
- **Agents read an HTML doc as Markdown:** `vnoc doc read` prints the page's text, and `--source` prints its HTML.
- **A tour's step can link to a doc**, by its path from `vnoc doc path`; a click opens the doc in the docs tab.
- **A step's text opens large,** in a dialog with Prev and Next; a diagram there fits the dialog.

## 0.5.1

HTML docs.

### HTML docs

- **A doc can be an HTML page** as well as a Markdown note. It is a doc like any other (list, search, tags, `check`, Missing and relink), and the doc panel shows it in a sandboxed frame:
  it runs its own script and loads nothing from the network, and it takes the editor's colours and the Geist fonts.
- **Add doc has a page button:** the title box switches between a Markdown note and an HTML page. The doc picker marks a page.
- **`vnoc doc new --html`** makes a page from a starter page; `vnoc doc read` prints a page's source.
- **`vnoc guide page`** tells an agent when a page is better than a note and how to draw one. A doc about code that the user asks an agent for is a V-NOC note, not a loose file.
- **Page warnings:** `doc new` and `vnoc check` say when a page loads something from a file or the network, or has an inline handler, `eval` or `new Function`: those do not run in the panel.

## 0.5.0

TypeScript and JavaScript, as a third language.

### TypeScript and JavaScript

- **V-NOC reads TypeScript and JavaScript projects** (`.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`, `.cjs`): the tree, the canvas, IDs and docs, and call trees.
- **A function's ID lives in its JSDoc**: `ID: …` is added as a line of the block above it, or as a new `/** ID: … */` when it has none. A file's ID is a `// FileID: …` comment at the
  end of its opening comments, below a licence.
- **Call trees follow your `tsconfig.json`** (or `jsconfig.json`): calls across files, through `this`, and through functions passed as values. A file no config includes is read with what it imports.
- Classes, interfaces, enums, namespaces and type aliases show as boxes; functions, methods, and arrow functions held by a `const` show as functions.
- **`node_modules` is never scanned**, even in a folder without a `.gitignore`.
- A call tree reads saved files: save a file to see its changes in a tree.

### Fixes

- Opening a cut call on the canvas could draw a cycle one lap too many (`ping → pong → ping → pong`). A function already on the path is now shown as recursive (↻), in every language.

## 0.4.0

Tours: your coding agent explains code to you, step by step, on the canvas.

### Tours

- **A tour is a walk through code that an agent writes for you.** Ask "walk me through `checkout_order`": the agent reads the code with `vnoc` and writes a tour, a route of
  **stops** (a function, a class, a file, a folder) with a few sentences on what each is for, and lit lines in the code that say why they are there. You read it while the agent is still writing.
- **The stage** under the canvas shows one step at a time: the code with its real line numbers and the step's lines lit, and the words beside it, in Markdown, with a Mermaid diagram when one helps.
  **→ / Space** go on, **←** back, **↓ / ↑** by stop, **Esc** closes, **.** folds the stage to a one-line bar. The canvas shows the route as a map of cards.
- **The TOURS section** in the side bar lists your tours: **All**, or only those **on the selected node**, and `▶ N` on a node says it has tours. It tells which tour is being written
  (`● writing 6/10`, with **Stop**) and which one is playing (**Stop Playing**); the place is kept, so a tour opens where you left it.
- **Ask for a Tour…** opens a small dialog (from the `＋`, a node's menu, or an empty list): what to explain, how far (a number of levels, or the agent decides), and how much detail. It gives you
  the request to paste to your agent.
- **A tour knows when the code moved on.** A step whose code changed says so; a step whose code is gone says that. **Check All Tours** tells you how many changed.
- **Pin a tour to a commit** and its changed steps show the code **as written**, with a switch to the code as it is now. **Commit and Pin…** commits the tour's files first when you ask it to.
- **IDs for a tour's stops** (**Write IDs**), so a tour follows its functions through renames and moves.
- **Share with the Project** moves a finished tour to `.vnoc/tours/`, where `git` shares it with the team; **Make Private Again** takes it back. **Rename…**, and **Delete** with **Undo**.
- **Export as JSON…, Open as JSON, Import a Tour from JSON…**: a tour as one nested document you can read and edit, and **Import into This Tour** to take your edits back.
- **For agents and scripts, `vnoc tour`**: `start`, `add`, `plan`, `route`, `finish` write a tour; `list`, `show`, `check`, `where` read one; `go` moves the reader. The output is laid out and
  coloured in a terminal, and plain in a pipe; `--json` is there for scripts. `vnoc guide tour` prints the how-to, and **`vnoc agent`** installs the new **`vnoc-tour`** skill beside V-NOC's own.
- A narrow canvas (under 640 px) stacks the stage; **Reduce motion** is kept; screen readers get each step, and each row of the route, in words.

### Fixes

- **The core could stop answering for good.** When more requests waited than it had slots for (one per CPU), it stopped reading its input, never answered again, and was left running
  after the window closed. It now takes any number of waiting requests.
- A request that waits for the first build of a large project longer than a few seconds is asked again until it is answered, instead of showing an error.

## 0.3.1

Bend, as a second language, and fixes to the canvas.

### Bend

- **V-NOC reads Bend (`.bend`) projects as well as Python**: the tree, the canvas, IDs and docs, and call trees.
- A project can hold **several languages**. Each language is its own driver program, found beside `vnoc`, and `vnoc status` lists each driver.

### Fixes

- A call card finds its function in the whole project, not only in the code you are looking at.
- A pick from the search ends on the picked card, every time.
- A reveal moves the camera only when it has to.
- Show Docs from the editor shows the function at the cursor, also when a call card is selected on the canvas.
- The right-click menus are there as soon as a folder with Python or Bend files is opened; the V-NOC view does not have to be opened first.
- Markdown tables in the docs panel have borders and padding.
- A file that is not UTF-8 is read now (the bad bytes show as �), instead of failing.
- The Marketplace badge on the README page is fixed.

## 0.3.0

Editing on the canvas, search, and a command line for people and coding agents.

### Edit on the canvas

- **Edit in Card**: type in a function's or class's code on its card, press **⌘S / Ctrl+S**, and the function in the file has the new text. Typing starts a
  *draft* in the card; nothing leaves the card until you save. The tree, the doc badges and the call trees follow the save, as they do after a save in a normal editor.
- Save **checks before it writes**: a function you changed in the editor in the meantime is never overwritten (the card tells you, and you choose). It finds
  a function that moved, puts the indentation back, and asks before it removes a function's `ID:` line.
- A file with unsaved changes cannot be edited from a card, and the card says so first, with a **Save** button.
- Drafts survive hiding the canvas and reloading the window, and closing the canvas with drafts asks right after, so nothing is lost. The bar counts the
  drafts; **Save All** and **Discard** act on them.
- **Edit a doc in the docs panel and the docs tab**, by the same rule: a draft, saved with ⌘S.
- **Write ID** in Needs Attention: a function whose `ID:` line was lost can have it written back from the tree.

### Search

- The search box finds a node by **a few letters of its name** (`chor` finds `checkout_order`), its **qualified name** (`OrderService.par`), or a **pasted
  reference**: `src/orders.py:142`, `file.py#L12`, a traceback line, an ID.
- **Filters** in the query: `kind:fn`, `has:doc`, `no:doc`, `in:billing/`, and `-` in front of one to leave it out.
- **Docs are found by the words in them** (`retry`, `"retry policy"`), with a snippet around the match.
- While the box has text, the **canvas dims every card that is not a hit**. **V-NOC: Search…** opens the box.

### The command line (experimental)

**New, and experimental until 1.0:** the command names and the `--json` output are a new public surface, and can still change; the release notes will say when.

- **`vnoc` is a command as well as the editor's core.** `vnoc status`, `show`, `code`, `tree`, `find`, `grep`, `calls`, `missing`, `check`, `tags`, `doc
  list | read | new | tag`, `tag`, `relink`, `repair`, `init`, `guide`, `skill`, `agent`. Text for people (one fact per line, colour on a terminal), `--json` for
  programs, `--quiet`, and the exit codes `0` / `1` (`check` found problems) / `2` (the request cannot be met) / `3` (the environment). `vnoc guide` and `vnoc <command> --help` say the rest.
- **Search from the shell**: `vnoc find` and `vnoc tree --where` use the same query language as the box.
- **Notes from the shell**: `vnoc doc new` attaches a note to a node, `vnoc doc tag` tags it, `vnoc tags` lists the tags and `vnoc tag describe` writes what one means.
  `vnoc relink` and `vnoc repair` fix a Missing node and a lost `ID:` line.
- **Coding agents**: `vnoc agent install` writes the V-NOC **skill** and a short **rules block** where the agents the user names look for them (Claude Code, Codex,
  Cursor, Copilot, Gemini CLI and others: `vnoc agent list`). In a terminal it is a menu; it never overwrites a file of yours, and `vnoc agent remove` takes back
  only what it wrote. It also offers to let Claude Code and Codex run V-NOC's *read* commands without asking (the question is yes by default; a write still asks).
- **Two VS Code commands**: **Install `vnoc` Command in PATH** (a link in `~/.local/bin`, as VS Code does for `code`) and **Set Up Coding Agents**, which lists the
  agents, shows the files it will write, and writes them. The extension offers the second once, in a project where an agent is in use. **Uninstall `vnoc` Command from PATH**
  takes back only what the first made.
- **The command in every release**: each release now has `vnoc-cli-<system>.tar.gz` (`.zip` on Windows) holding `vnoc` and the Python driver, and an
  `install.sh` that installs the one for your system after checking its sum: `curl -fsSL https://github.com/yaredtsy/vnoc/releases/download/v0.3.0/install.sh | sh`.
  One `SHA256SUMS` covers every file of the release, and the archives and the script carry build provenance like the VSIX files.
- Text from your files (a note, a code line, a file name) is **shown, not obeyed** on a terminal: control characters such as `ESC` print as `^[`. A pipe and
  `--json` get the bytes as they are.
- **`vnoc doc read` starts with the node's header** (the same line `show` prints), so a note is never read without knowing what it is attached to. A filter typed as a
  flag (`vnoc find retry --kind fn`) is still a usage error, now with a line that says where filters go: `filters go in the query: vnoc find 'retry kind:fn'`.
- **Tested with agents**: Claude Code (Sonnet) and Codex (`gpt-reserve`), six scenarios on a sample project, run from a fresh session each
  (`docs/21-agent-cli/06-skill.md` §8).
- **What was run**: the macOS Apple-silicon files (the extension and the `vnoc` archive) were run before the release. The files for the other three systems are built
  and packaged by CI, and have not been run.

## 0.2.0

Calls, and a new side bar.

- **Show Calls**: open a function on the canvas to see what it calls, one level at a time, as call cards joined by dashed lines. A chevron
  shows only when there is something to open.
- **Explore** a call (double-click its card): it opens in a panel of its own in the side bar, focused where the function lives, and the canvas
  follows. Each context has a chip on the canvas and a panel in the side bar; **Close** and **Close Others**.
- **Go to Call Site…**: every place a function is called, with a preview.
- **The side bar is new**: a search box, the focus bar, context panels you can resize. Keyboard and screen reader support as before.
- **Cards** show their code (Show Code in Card) and their docs count, and follow your theme (checked in Dark, Light and both High Contrast themes).
- Closing what you opened stops its request; the Python driver keeps the project open, so the next Show Calls is fast.
- **Report Issue…** and **Help and Feedback…**.
- The canvas and docs tabs show the V-NOC logo.
- New **Show Selected Node** in the canvas's **…** menu: it centres the selected card.
- Press **F** on the canvas to **Fit View**, like the **…** menu's entry.
- A new EXPLORE context opens at 100 % at most; it used to open zoomed in to 200 %.
- Fixed: the docs tab kept showing the previous node's docs when you moved to a node that has none.

### Commands and menus

**A key binding of your own on a removed command stops working.**

- **Removed `V-NOC: Show on Canvas`** (`vnoc.showOnCanvas`). It focused a node *and* opened the canvas. Use **Focus** (`vnoc.focus`) and **Open in Canvas** (`vnoc.openInCanvas`).
- **Removed `V-NOC: Open Canvas to the Side`** (`vnoc.openCanvasBeside`). **Open in Canvas** from an editor or a tab now opens the canvas beside it.
- **`V-NOC: Open Canvas` takes no node any more**: it brings the canvas up as it was. On a node, use **Open in Canvas**.
- **Removed `Drop This Focus Step`** (`vnoc.focusDrop`) and **`Focus Selection`** (`vnoc.focusSelection`): the sidebar handles `Ctrl/Cmd+Enter` and `Alt+←` itself.
- New: **Open in Canvas**, **Explore**, **Go to Call Site…**, **Close** and **Close Others** (the sidebar's panels and the canvas's contexts).
- The right-click menu of a card and of a sidebar row is one list; a call card has its own menu; the editor's and the Explorer's **V-NOC** submenus are shorter.

## 0.1.0

The docs loop, as a pre-release.

- The tree and the canvas of a Python project: folders, files, classes and functions.
- Add Doc on a function, class, file or folder. The doc is found again after a rename or a move, in the editor, in the Explorer and with `git mv`.
- Needs Attention: docs whose code is gone can be relinked, removed and restored.
- macOS (Apple silicon and Intel), Linux x64 and Windows x64.

## 0.0.1

The first pre-release, for macOS on Apple silicon only.
