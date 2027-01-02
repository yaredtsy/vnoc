# 38.04 The shell

The shell is the page that holds our pages. It draws what VS Code drew for us, and decides nothing. It is a small React app that uses the names of
`webview/src/tokens.css`, so it looks like the pages.

## 1. A page in a frame

```
shell  /p/<id>/
├── frame  sidebar   assets/sidebar.js     as VS Code loads it
├── frame  canvas    assets/index.js       data-mode="canvas"
├── frame  docs      assets/index.js       data-mode="docs"     made when it is first opened
└── frame  code      assets/code.js        our code editor      made when *Go to Code* first asks for it
```

Frames, and not one large app, because each page is written as the only one in its window: it takes the whole height, listens to the window's keys, and
calls `acquireVsCodeApi()` once.

**`bridge.ts`** is the only new thing inside a frame. It runs before the page's own script:

| What | How |
|---|---|
| `acquireVsCodeApi()` | `postMessage` goes to the shell; the state goes to `sessionStorage`, by project and page |
| right-click | collects `data-vscode-context` from the element and up, the nearest wins, as VS Code does. Sends it to the shell with the place |
| colours | puts `vscode-dark` or `vscode-light` on `<body>`, which the pages read already |
| keys of the window | passes `⌘⌥N` (Search) to the shell. Stops the browser's own Save |

## 2. What VS Code did, and what does it now

| VS Code | Here | Step |
|---|---|---|
| webview panels and the side bar | frames | S3 |
| the right-click menu, by `when` | `menu.tsx`, from the same entries | S5 |
| messages with buttons | a small box at the bottom right. An error stays until it is closed | S5 |
| a modal question | a dialog | S5 |
| QuickPick, InputBox | one dialog at the top: a box, and a list under it | S5 |
| the Needs Attention tree | rows under the sidebar, from `host/attention.ts`, with the same buttons and menu | S5 |
| the progress line | the same thin line, above the sidebar. With a title: a message that stays until it is done | S5 |
| the status bar item of a tour, *Restricted Mode* | the foot | S5 |
| the clipboard | the browser's. If it refuses, the box shows the text with a *Copy* button | S5 |
| Go to Code, the editor | our code editor (§5), with *Open in …* | S6b, S7b |
| the theme | `theme.css` | S6a |
| the output channel, Show Log | the project's last 200 lines, in a dialog with *Copy* | S6a |
| a file with unsaved changes in a tab | there is none: the files on disk are the only copy | |
| a menu of the editor, the cursor's node, the Explorer | nothing. These are VS Code's | |
| Show Diff, a file against the last commit | a dialog with Monaco's diff | S7a, S10 |
| save and open dialogs (a tour as JSON) | a download, a file chooser | S10 |
| JSON tab of a tour with its marks | the file chooser, and the refusals as a list | S10 |

## 3. The menu

`extension/package.json` has 59 entries under `webview/context`, each with a `when`. The build of `ide/` writes them, with their titles, into
`menus.json`. The part that reads a `when` exists already, in `extension/src/menus.test.ts` (`evalWhen`). It moves to `shared/when.ts`, and the test and
the shell both use it.

**What an entry does is one table in `host/menu.ts`:** the command's name → a function that takes what the page said of the thing that was clicked. VS Code registers the table as its commands. A menu of its own (the
Explorer, the editor, the palette) gives a `Uri` or nothing: `extension/src/arguments.ts` turns that into the same argument first.

An entry is shown when its `when` is true **and the table has its name**. So an entry for something VS Code alone can do (*Reveal in Explorer*) is not in the browser's menu. What the browser cannot do yet is one
short list, `ide/server/notYet.ts`, which S6 to S10 empty.

`menus.json` has three menus: `webview/context` (a right-click in a page), `view/title` (the `⋯` beside the project's name, and that of Needs Attention) and `view/item/context` (a row of Needs Attention).

**The shell decides on a right-click by itself**, with no question to the server: the page says what was clicked, the server has sent the keys (`vnoc.focused` …) each time one changed. While a menu is open a clear sheet
lies over the whole window, so that a click in any frame closes it.

## 4. Colours

`tokens.css` names each `--vscode-*` value the pages use, and its fallbacks are the dark theme. The light theme needs a value for each one.
VS Code's theme files do not have them all: the rest are in its code. So:

- **`tools/theme/read.mjs`** opens VS Code once with each of *Dark Modern* and *Light Modern*, reads every `--vscode-*` value our pages use from a
  webview, and writes `ide/shell/theme.css`. Run by hand when VS Code's look changes;
- a test compares the names in `webview/src/**` with the names in `theme.css`, in both themes. A new token with no colour fails it;
- **`ide/shell/look.css`** is the one place where the browser differs from VS Code's look on purpose (07 §3). It comes after `theme.css`, in the shell and in each page.

**The theme follows the computer.** The button at the foot asks *Same as the Computer*, *Dark* or *Light*, and `settings.json` keeps it, for every project. The server writes the choice into the HTML of the shell
and of each page; the shell tells its frames when it changes. `tokens.css` reads the values on `<html>`, so they are set there, and `<body>` gets the class of VS Code that the pages read.

## 5. The code editor

It looks and feels like VS Code's, with one difference: **it shows the node, not the file.** Click a function in VS Code and the file scrolls to it.
Here the editor holds that function and nothing else.

```
│ Docs │ Code                                           Open in Cursor ▾  ✕ │   the shell
│ reserve_stock ● │ orders.py ✕ │ hold ✕                                  │   the page: one tab for each node
│ orders.py › OrderService › reserve_stock                      Save  ↶   │   the page
│ 138   def reserve_stock(self, order):                                   │
│ 139       """Holds the items for 15 minutes."""                         │
│ 140       for item in order.items:                                      │
│ 141           self.stock.hold(item)                                     │
```

| Selected | The editor shows |
|---|---|
| a function or a method | its code |
| a class | its code, with its methods |
| a file | the whole file. It is a node too |
| a folder | what it showed before |

- **It follows the selection** while it is open, from the tree, a card or a search. A call card is the function it calls. *Go to Code* opens it. A click never opens it by itself.
- **It can show what is not selected.** *Go to Call Site…* shows the function that makes the call, with the call marked, and a link in a doc shows its file. The selection stays. The next click is followed again.
- **The path at the top is the way out.** A click on `OrderService` or `orders.py` shows and selects that node, so the class or the whole file is one click away. That is
  how an import is added, or a new function.
- **Docs and code share the right side.** While the code is open, two tabs are above them, and *✕* closes the one in front. With the docs alone there are no tabs.
- **The line numbers are the file's**, and the definition's indent is taken off the lines below the first, as in a card.
- **The lines come from the index.** When the file changes, the core says where the node is now, and the editor reads it again. When the node is gone it says so, and offers the file.
- **A file that is not in the tree** (a README that a doc links to) is shown whole. It is read again when its tab comes to the front.

**Monaco, not CodeMirror.** Monaco is VS Code's own editor, so the keys, the cursors, the selection and the find box are the ones people know. We ship it already: a
card's code is Monaco with our colours, line numbers and drafts (`webview/src/node-card/CodeEditor.tsx`). CodeMirror is smaller, but we would have two editors.

**The keys are VS Code's.** I tried them in Monaco 0.57, in Chrome on a Mac (2026-12-31), all but *the same word marked* and *save*:

| What | Keys on a Mac | What it needs | Step |
|---|---|---|---|
| find | `⌘F` | a part | S6b |
| go to line | `⌃G` | our own box, see below | S6b |
| fold | the arrow beside the line | a part | S6b |
| the matching bracket, the same word marked | none | a part, and the language's settings | S6b |
| undo, redo | `⌘Z` `⇧⌘Z` | nothing: it is in Monaco | S7b |
| replace | `⌥⌘F` | a part | S7b |
| comment a line | `⌘/` | a part, and the language's settings | S7b |
| move, copy, delete a line | `⌥↑↓` `⇧⌥↑↓` `⇧⌘K` | a part | S7b |
| several cursors | `⌘D` `⌥⌘↑↓` | a part | S7b |
| by word: move, delete | `⌥←→` `⌥⌫` | a part | S7b |
| indent | `Tab` `⌘]` `⌘[` | a part | S7b |
| the closing bracket or quote is typed for you | none | the language's settings | S7b |
| save | `⌘S` | ours | S7b |

On Windows and Linux they are VS Code's keys there. Monaco has them; they were not tried.

- **A part** is a file under `monaco-editor/esm/vs/editor/contrib/`. A card uses Monaco without them, so none is in our bundle today. The editor is a page with a bundle of
  its own, `assets/code.js`: the parts add about 0.3 MB to it, and the canvas does not grow. It is built into a folder of its own, not into `extension/media/`, so it cannot get into the VSIX.
- **The language's settings** say what a comment and a bracket are. Monaco has them for Python, TypeScript, JavaScript and Rust (`conf` in `esm/vs/languages/definitions/`).
  Only `conf` is used: the colours stay ours. Bend has none, so we write its own.
- **Undo belongs to a node.** Each open node has its own Monaco model, so going to another node and back keeps its undo, its place and its folds. `setValue` forgets every step (tried), so
  new text from the disk goes in as an edit of the part that differs.
- **Go to line is ours.** Monaco's box counts from the top of the node ("1 to 4"). A person types the line of the file, as an error message gives it. A line outside the node
  opens the file there.
- **The browser keeps some keys.** A page cannot take `⌘W`, `⌘T` or `⌘N`, so `⌘W` closes the browser's tab, not a node's. The drafts are kept (S7a).

- **Saving is what a card does** (docs/17 §6): the draft is checked against the file, and only the node's own lines are written. The lines above the code are a card's too: conflict, *gone*, read only, away.
- **Typing never stops for a save.** A card takes no typing until the index has answered. Here a person presses `⌘S` and types on. So the answer of a save says which version was
  written and where its lines are now, and what was typed since is a new draft on top of that. Nothing is read from the disk into a text that has a draft.
- **A whole file is saved as a whole**: its range is all of it, as a doc's is, and a change anywhere in it since is a conflict. A file above 500 KB is read only, and so is one in `.vnoc/`: a doc is edited on the docs page.
- **What is saved can be more than the node**: a second function typed below the first, an import above it. It is in the file and not in the node, so the text would be shorter after the
  save, as if it was lost. The editor says so in a line, with *Show the File*.
- **A function renamed by its own save** keeps its tab: the tab goes on with the node that starts on that line now.

**The indent of a definition** is the spaces and tabs at the start of the line the definition itself is on; in Bend, of the first line of the range that is not a comment and not empty. A card and the editor
take it off the lines below the first, and a save puts it in front of each new line. It is not the text before the range: for `  return function inner() {` that is `  return `, which a save wrote in front of every new
line. A draft that an older version kept may still hold such text, so a save puts only its leading spaces and tabs in front of a line.

**Comments at the end belong to the definition.** The core ends a definition at its last statement, or at its closing bracket. A comment typed after that is saved, and was then not shown any more, in a card of VS Code
too. So the host adds to the range what a reader takes for the definition's. It is one function in `host/`, for what is shown and for what a save looks up. The core's own range stays, because docs and tours are
checked against it.

- **On the same line**, in Python, Bend, TypeScript, JavaScript and Rust: the comment behind the end of the range, when nothing but spaces is between the two and the comment ends the line. So `m = () => {}, n = …`
  and `get() {}, post…` take nothing. In Rust `///`, `//!`, `/** */` and `/*! */` are left out: they say something of what follows (for `pub fn j() {} /// doc of i` the driver already starts `i` at the `///`).
- **The lines below**, in Python and Bend only: the comment lines after it that are indented deeper than the `def`, with the empty lines between them.
- **In Bend** a block of comment lines that a line of code follows directly, with no empty line between, stays with what follows: its `ID:` line is written there, and the driver already counts the block to the next
  definition. A block with an empty line after it belongs to the definition above, if it is indented deeper than its `def`.
- So two definitions overlap only when one is inside the other. A test reads the ranges of the real drivers and checks it.
- **A known limit, not built:** a comment typed behind the last `}` of a definition that has code after it on the same line (`get() {} // note,`) comments that code out.

**One draft for the same lines.** The host tells each page which nodes the other pages have a draft of. A node that has one elsewhere takes no typing, and a line says where it is being edited; a click on it goes there.
The same holds for a node **inside** it or **around** it: with an import typed in `orders.py` and not saved, its functions wait, or the second of the two saves would be a conflict that the person made with
themselves. What is inside what, the tree says. If two drafts are there all the same (two keys in the same moment), both are kept, and the second save is a conflict. In VS Code it holds between the cards.

**Tabs** are in the page, above the path.
- A click reuses one tab, with its name in italics. Typing, or a double click on the tab or on the row in the tree, keeps it.
- A tab with a draft has a dot where the *✕* is, and cannot be closed: *Save* or *Discard* first. No question, and nothing to lose.
- A middle click closes one. When the one in front is closed, the one used before it comes. They scroll when they are too many.
- They come back after a reload, and when the project is opened again the code editor opens by itself if it has a draft, as the docs page does.
- *✕* of the whole editor closes it with its drafts kept. The canvas' count of unsaved drafts has them too, and a click on it opens the editor at that tab.

- **Not here:** completions, errors under the code, rename. They need a language server for each language.

*Open in …* is for those. It starts a program on the computer, so:

- what it can start is a list in the code (VS Code, Cursor, Zed, Sublime Text, IntelliJ IDEA). Offered are the ones that are found: on the PATH, and where each puts itself (`/Applications` on a Mac).
  The one used last is the button, the others are in its list. With none found there is no button;
- the path goes as one argument, never through a shell. On Windows that means the `.exe`, not the `.cmd` that is on the PATH;
- **only the shell's button starts it.** A page says what it shows, and can start nothing. The server takes the file from what the page said, and checks as ever that it is inside the project.

**Four messages are for this editor** (`shared/messages.ts`): `code` with `range: null` for a whole file; the event `showCode`, a file and a place in it; the note `codeDrawn`, what the editor shows now; the event
`codeChanged`, a file that was written on disk. The index says nothing of a change that moves no function, so `codeChanged` is the only word of one, for the cards too. In VS Code *Go to Code* opens VS Code's own editor.
