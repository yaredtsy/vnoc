# The prompt for the mends of S7c

Paste it into the session that built S7c, or a new one.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. S7c is accepted. Three small mends, one commit each; the design is `docs/38-standalone/07-the-look.md` §2, points 6 and 7, and the sentence about `…`.

1. `canvas: the last crumb ends in … when it is cut`: your `side-8` shows `reserve_s`. The earlier names give way first, as today; then the last one is cut with `…`, and its tooltip has all of it. In the sidebar and on the canvas, in VS Code too.
2. `sidebar: the headers of the panels look like Tours`: `side-8` has `MAIN` and `◇ EXPLORE: …` in the old type. In the browser they are *Main* and *Explore: …*, with the sizes of the section variables; bold and italic mean what they mean today. In VS Code nothing may look different. The names in the header keep their own letters: only the word before them changes.
3. `ide: Needs Attention stands under Tours`: in `side-10` the word is 2 px further right, the number is nearer to it and the dots stand higher than those of Tours.

With the first: one check in the browser test that a long name ends before the first button of its row, when it is pointed at.

**Pictures**, both themes: `side-6`, `side-8`, `side-10` and `side-11` again, beside the old ones.

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `webview` and `ide`; `pnpm -r build`; the browser test once; the window suite once, under `caffeinate`. Tell me before it opens windows. One suite at a time, and no run with all cores busy. Stage files by path. Do not push. Leave nothing running.

**Report:** the commits, the numbers, the pictures by path, and what VS Code's users will see change.
