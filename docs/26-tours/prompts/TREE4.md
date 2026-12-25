# TREE4: the question sets the size; a big tour pauses at 10 to 20 stops and asks; the user is never argued with

TREE3's items 1 to 3 are accepted; its runs are replaced by the ones here. Same worktree and rules. Read `07-plan-as-a-tree.md` §4 (all new), §6.1 *How big* and the third round at the end of §7.

1. **The texts.** The skill's *How big* is §6.1's, word for word. The guide says §4 in its own words; its example of adding to a finished tour stays. Nothing in the skill, the guide or a help text still says 8 stops, `first go is at most`, or 40 stops. `tests/guide.rs` pins the new sentences and that the old ones are gone.
   The skill stays under 120 lines.
2. **`finish`'s line** is §4's text, from 10 written stops. The JSON field stays.
3. **`MAX_STOPS` is 200.** Every text and test that says 40 follows the constant or the new number: `add`, `plan`, `start --plan`, `import`, `route` (its cut), the help, `02-commands.md`, `04-skill.md` where it states the limit. Measured numbers in the docs that were taken on 40 stops stay as they are.
   Look for a second limit that a tour of 200 stops meets first (`store::MAX_BYTES`, a list or a message size in `serve.rs`, `shared/`, `extension/` or `webview/`): report it with the numbers of a generated tour of 200 stops with 3 blocks each; change none.
4. **The canvas with a long tour.** A generated tour of 60 stops and one of 200 on any project of ours, written as a `.jsonl` in its `.vnoc/local/tours/`: open each through `tools/media` (`launch({dev: true})`) and take pictures with `page.screenshot`, never macOS `screencapture`: the sidebar's route, the tour's first stop, a stop in the middle, the
   whole map. `../vnoc-ts-060` has the built extension with the same webview code; use it as the host, with this branch's `vnoc` through its setting or environment. If a file there must change, put it back. Note the time from the click on Next to the new stop, at stops 2, 30 and 150. Look at every picture yourself. Report what is wrong, fix nothing. Cap: 30 minutes in all, each wait with a
   limit, a log line per action, and close the window at the end, also after an error.
5. Checks as in TREE1, once, after the last change to code or texts; `CARGO_INCREMENTAL=0`. Another session builds in `../vnoc-tasks-plan`: never touch its files or processes.
6. **The runs of §7's third round,** r1 first (Opus and Sonnet in turn, each r2 right after its r1), then r3 with r4, r5, r6. r1 to r4 and r6: 20 minutes at most each; r5: 40. One at a time, a log line as things happen. Kept in `runs/tree3/`, TREE2's columns, plus the seconds to the first stop and the full question at the end. Commit `tree3.py` and the change to `tree2.py`.
7. Under 1.5 GB of free disk: stop. Delete the project copies as you go. A usage limit or login: stop everything and report.

Never change the wording because of a result. Report: commits; what is not true of the tool; item 3's limits; item 4's pictures (paths) and times; checks; the table in full; for each run the outline and the last message in full. Do not judge.
