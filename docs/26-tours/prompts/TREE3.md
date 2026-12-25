# TREE3: ask, add in place, start sooner

TREE2 is accepted. Same worktree and rules as `TREE1.md` and `TREE2.md`. Read `07-plan-as-a-tree.md` again: §2 (*read as the tree grows*), §3 (*A stop added later*), §4 (`finish` reminds), §6.1 (step 4, *How big*) and the third round at the end of §7.

1. **`finish`** prints the line of §4 when the tour has 8 written stops or more, first among its `ask the user` lines, on a second `finish` too if that prints the others. Its number is one constant. If the output has a JSON form that carries the other `ask the user` lines, it goes there the same way.
   It must look right in a terminal (`cli/tour/look.rs`). Tests in `tests/cli.rs`: 7 stops, no line; 8 stops, the line, before the one on IDs; planned stops that were not written do not count. `finish --help` and `docs/26-tours/02-commands.md` §5 say it in a sentence.
2. **The texts** of §6.1, word for word: step 4, and the new sentence in *How big*. The guide says both in its own words, and its run example of adding to a finished tour uses `--from … --line …` and shows the new stop read in its place, in `show`'s output. If `--from <stop> --line <n>` refuses a line that is not
   a direct call, or does not put the stop right after that stop, stop and report it: the design is then wrong.
3. Checks as in TREE1, once, after the last change.
4. **The runs of §7's third round:** `tree3.py` or an option of `tree2.py`, whichever is smaller. Kept in `runs/tree3/`, the columns of TREE2. r1 first, Opus and Sonnet in turn; each r2 right after its r1, by `--resume`. One at a time, 20 minutes at most each, a log line as things happen.
5. Under 2 GB of free disk: stop. Delete the project copies as you go. A usage limit or login: stop everything and report.

Never change the wording because of a result. Report: commits; what is not true of the tool; checks; the table in full; for each run the outline and the last message in full. Do not judge.
