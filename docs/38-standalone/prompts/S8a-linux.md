# The prompt for the watcher on Linux

Paste it into the session that mended the scroll, or a new one, when nothing else runs in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. The scroll is accepted. CI ran on this branch for the first time (PR #72, run 53309801764), and both Linux jobs stop at one test, which passes on macOS and Windows:

`ide/test/watch.test.ts`, "a file and a folder that are made, changed, renamed and deleted are heard": `timed out waiting for a doc`. `.vnoc/nodes/n/note.md` is written with three new folders above it, and nothing is said of the file.

**The cause is in `@parcel/watcher` 2.6.0, `src/linux/InotifyBackend.cc`,** `handleSubscription`: for a new folder it says that it was made and listens in it from then on. It does not look at what the folder holds already. So:
- files made in the first moments are not said;
- **folders made in the first moments are never listened in, so a later change in them is not seen either.** I read this in the code. No Linux was here to try it on.

For a person on Linux: the first doc of a project does not show, and after a `git checkout` or an unzip that brings folders in folders, later edits there are not seen until V-NOC starts again. 2.6.0 is the newest version.

**The design** is the new point in `docs/38-standalone/03-the-server.md` §5. Read that section, `ide/server/watch.ts`, `host/watchRules.ts`, `ide/server/project.ts` where it makes the watcher, and in the package `src/Watcher.cc` (`getShared`), `src/Backend.cc` (`watch`), `src/DirTree.cc` (`getCached`). Check what I say of them: if it is wrong, stop and tell me.

**To do**, in `watch.ts`, one commit: `ide: on Linux, a new folder is looked through`
1. On Linux only; the platform is an option, so that a test can say it. On macOS and Windows nothing changes.
2. A path that was made and is a folder (not a link) is read, all the way down. What is ignored is not entered: `.git`, the skipped folders, a tagged cache. Each file in it goes through the rules as one that was made.
3. When it holds a folder, the watcher is ended and then started, once for a burst, and then `lost()`. A new folder that holds only files starts nothing: each new doc makes one of those.
4. Folders can appear while this runs, and the new watcher must not miss them or go round for ever. `stop()` in the middle of it ends everything.
5. The order for a changed list of skipped folders is "the new one first" today. Say whether that is still right on Linux, and why.

**Tests.** With the pretended watcher, as Linux: each point above. With the system's watcher, in the test that failed: after the doc is seen, it is changed, and the change is seen; a second doc beside it in a folder of its own; a folder tree that is moved in from outside, and then a file deep in it is changed. Each time it must be heard. These run on macOS too, and only CI says whether Linux is right.
Do not make a test wait longer, and do not skip it on Linux.

**CI had not reached the later steps** on Linux: the core, the drivers, the window suite and the browser test run after this one. Look at `.github/workflows/ci.yml`: would the browser test find everything it needs there? Say what you see. Change the workflow only if something is plainly wrong.

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `host` and `ide`; the browser test once. No window suite. One suite at a time, no run with all cores busy. Do not start Docker: the disk is small. Stage files by path. Do not push. Leave nothing running but what ran before.

**Report:** the commit, the numbers, what you checked of the package's code, and what only Linux can show.
