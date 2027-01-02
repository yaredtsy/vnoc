# The prompt for S7c

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S7c** of `docs/38-standalone/`: the look of the list of projects and of the sidebar. S7b is accepted.

**Read first:** `docs/38-standalone/07-the-look.md`, whole: it is the design, and this prompt does not repeat it. Open its four pictures and `mockup/look.html`. Then 04 §4; `ide/shell/{list,main,attention}.tsx`, `shell.css`, `theme.css`, `theme.ts`; `ide/server/http.ts`; `ide/scripts/build.mjs`; `webview/src/tokens.css`; `webview/src/sidebar/`, all of it; `docs/16-ui-redesign/{06-sidebar,07-sidebar-rows,09-states}.md`; the tests of the theme and of the list in `ide/test/`.

**Before you start:** `git status --short` is empty. If not, stop and say so. Do not fetch, merge or rebase, and change no version number.

**The commits**, in this order. Each one typechecks and passes the unit tests of what it touches. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line.

1. `sidebar: a row's buttons do not cover its name`, with the arrows and the number at Tours: what VS Code gets too.
2. `sidebar: its sizes are variables`: nothing may look different after it, in VS Code or in the browser.
3. `ide: the browser's own look`: `look.css`, its colours and the sidebar's sizes.
4. `ide: the mark above the sidebar`.
5. `ide: the list of projects`.

**To watch:**
- The drawing shows the look, not the code. Do not copy its markup.
- The mark is an inline SVG in one component, for both places. Its path is in the drawing.
- The height of a row is used for the scroll, the keys and the page up and down too. The rows of the search results and of Tours follow it.
- A row that is pointed at must not change the width of anything but its own name, and the list must not jump.
- High Contrast in VS Code: the outlines of `rowLook.ts` stay as they are.
- `look.css` must win over `theme.css` and `tokens.css` in both themes and with *Same as the Computer*, from the first paint. `build.mjs` copies it. The theme test reads its colours too.
- The list: each project is one link, `Tab` goes through them, the focus can be seen. The lines are hidden from a screen reader. Nothing moves by itself.
- Names and paths are text from the disk. They go into the page as text only.
- No new dependency and no font.

**In the browser, a picture of each, in both themes:** the list with none, one, five and twelve projects, one *not found*, one pointed at, one reached with `Tab`; a long name and a long path; the list at 500 px; the sidebar with a selection with and without the keyboard, a long name pointed at, a focus, search results, an Explore panel, Tours with 0 and with 2, Needs Attention; the sidebar at its narrowest. A click on the mark goes to the list, and back in the project what was open is open. Look at each one beside the drawing.

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `webview`, `extension`, `host`, `ide`; `pnpm -r build`; the browser test once; the window suite once, under `caffeinate` (`env -u ELECTRON_RUN_AS_NODE caffeinate -dims pnpm --filter vnoc test`). Tell me before it opens windows. One suite at a time, and no run with all cores busy. No Rust file changes. Delete nothing of mine. Never look for processes by the name `vnoc`: my editor runs some. Every test writes only in a temporary folder of its own.

**Do not push.** Leave no server, core or browser running.

**Report:** the commits with `git show --stat`; the test numbers; the pictures, by path, after you looked at each one yourself; where the built page differs from the drawing, and why; what VS Code's users will see change; anything the plan has wrong or does not say.
