# The prompt for the lost scroll

Paste it into the session that built S7c, or a new one.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. The mends of S7c are accepted. One fault is left, the one behind your 98 of 99.

**What happens.** In the code editor: a long function is scrolled down, it is deleted from the file, *Show the File*, it is written back, and a click on its row. Its code comes back, right and whole, but sometimes from its first line and not where it was left. `code.test.ts` then waits for "long again" for 30 seconds.

**How to see it.** I repeated only that part. At full speed: 0 of 40. With the page slowed by `Emulation.setCPUThrottlingRate` at 1, 4 and 10 in turn, and up to 400 ms before the file is written back: 19 of 90, all at 10. So a slow computer has it, and the machines of CI are slow. The page then says `long.py › long`, no sentence, first line 1.

**To do**
1. Repeat it, and find the cause in `webview/src/code/` before you change anything. I have not: say what you saw that proves it. Places to look: when the view of a model is saved and put back (`CodeView.tsx`), while a sentence covers the editor too; and what the tab of a node that is gone does to its model (`tabStore.ts`).
2. Mend it there. Do not make the test wait longer or ask for less. A key, a draft or an undo must not be lost by it.
3. A test that fails without the mend each time it runs. If that needs the slowed page, one test with a few rounds.
4. Repeat my 90 rounds with the mend: 0.

One commit: `webview: a function that comes back is where it was left`. If you find more than one cause, one commit each.

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `webview` and `ide`; `pnpm -r build`; the browser test, twice, one after the other. No window suite, unless a file changes that the extension uses. One suite at a time, and no run with all cores busy. Stage files by path. Do not push. Leave nothing running but what ran before.

**Report:** the cause with its proof, the commit, and the numbers before and after.
