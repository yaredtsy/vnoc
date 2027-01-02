# 38.01 What a person does and sees

## The commands

| Command | What it does |
|---|---|
| `vnoc ui` | Opens this project in the browser. Starts the server if none runs |
| `vnoc ui <folder>` | The same for another folder |
| `vnoc ui --no-open` | Prints the address and opens nothing (SSH, a script) |
| `vnoc ui status` | The address, the version, the projects that are open. Exit 1 when it does not run. (A folder with this name: `vnoc ui ./status`) |
| `vnoc ui stop` | Stops the server and every core |
| `npx @v-noc/ide` | The same as `vnoc ui`, with nothing installed |
| `vnoc`, `vnoc status`, `vnoc show …` | As today. Bare `vnoc` prints the help: agents use it |

**Which folder is the project?** The one the command line finds (`find_root`: the nearest `.git`, else the nearest `.vnoc/`, else this folder).
So `vnoc ui` in `src/` opens the project, not `src/`.

The server runs in the background, so closing the terminal closes nothing. It stops by itself when it has not been used for 30 minutes.

**`npx @v-noc/ide`.** npm sets `npm_command=exec` for what `npx` starts (checked with npm 11). The command opens the UI when it is started that way
with no words. With words it is the command line, as ever.

## The window

```
┌───────────────┬──────────────────────────────────────────┬────────────────────┐
│ minicart    ▾ │  ← project › src › orders.py      ◎ ⓘ ⋯  │ Docs │ Code      ✕ │
│ Search nodes… │                                          │                    │
│ ▸ src         │     ┌──────────┐      ┌──────────┐       │  Why the retry     │
│ ▾ orders.py   │     │ checkout │──────│ reserve  │       │  waits 2 seconds   │
│    checkout   │     └──────────┘      └──────────┘       │                    │
│               │                                          │                    │
│ TOURS       2 │                                          │                    │
│ NEEDS ATTN  1 │                                          │                    │
├───────────────┴──────────────────────────────────────────┴────────────────────┤
│ ▶ Tour 3/10                                             ◐ theme   ? help      │
└───────────────────────────────────────────────────────────────────────────────┘
```

- **Left:** the sidebar page, as in VS Code. Above it V-NOC's mark and name, which open the list of projects, and the project's name with the buttons of the view. Below it Needs Attention, when it has rows.
- **Middle:** the canvas page.
- **Right:** the docs page, or the code editor. The editor is like VS Code's, but holds only the selected function or class. You can type in it, with VS Code's keys (04 §5). Closed until something opens it.
- **Foot:** the tour's item, the theme, help.

The two dividers move, and the window remembers them.

## The list of projects: `/`

![the list of projects](pictures/look-home-dark.png)

- V-NOC's mark is the root, and each project is a node on a line from it, the one opened last first. Pointing at one, or going to it with `Tab`, lights its line.
- A click on a node opens the project in this tab.
- *Not found* is for a folder that was moved or deleted. It stays until the user removes it: the drive may just not be connected.
- *Remove* is only on a project that is *not found*. It takes it off the list with what its window remembered.
- The last node says how to add a project: run `vnoc ui` in its folder. *Copy Command* copies it. With no project it is the only node, and says *Open your first project*.

## When something is wrong

Each has one sentence that says what to do. None shows a blank page.

| When | What the person sees |
|---|---|
| the address is typed by hand, with no right to it | "Run `vnoc ui` in your project to open this page." |
| the project is open in another tab | "This project is open in another tab." *Use Here* |
| the server stopped | "V-NOC stopped. Run `vnoc ui` to start it again." The page tries to connect by itself for a while first |
| the core stopped and does not come back | the reason, with *Try Again* and *Show Log* |
| Rust calls in a folder that is not trusted | the core's sentence, with *Trust This Folder* |
| no build for this computer | "V-NOC has no build for linux-arm. The builds are: …" |
| `vnoc ui` typed with the `vnoc` that VS Code or `install.sh` installed | "This copy of vnoc has no UI. Run `npx @v-noc/ide`, or install it: `npm i -g @v-noc/ide`" |

The last one is there because a computer can have both. Which one runs depends on the order of the PATH, and neither can know of the other.
