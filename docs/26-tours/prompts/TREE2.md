# TREE2: the plan's order holds; the second comparison, on Opus

TREE1 is accepted with the changes below. Same worktree, same rules as `TREE1.md`; this step may also change `crates/vnoc/src/` (the `tour add` path only) and `crates/vnoc/tests/`. Read `07-plan-as-a-tree.md` again: §2 step 3, §3 and §7 changed, and §6.1 has one new sentence.

1. **`add` keeps the plan's order** (§3). The order is the ids of the stops in reading order, planned ones included, before and after the call. Compare the two lists in one place; no second way of computing the order. The refusal names the stop, both places, the stop it would
   jump over and what to do. Tests in `tests/cli.rs`: refused, nothing written; the same `add` without `--from` is taken; a `--from` that changes nothing is taken; a stop that was not planned is free; a `--route` plan fills as before. The doc comment that says `--from` moves a planned stop,
   and `add --help`, say what is true now.
2. **The texts:** `, in the order things happen` in the skill's step 3; the sentence on the first stop's drawing; the guide's `--from` example becomes the refusal. Nothing else in the wording.
3. Checks as in TREE1, once at the end. `docs/26-tours/02-commands.md` gets the refusal in one line where it lists `add`'s.
4. **The runs of §7's second table,** in its order, new o1 first. `--model opus` for o1, o2, o3; o3 again on Sonnet. o4 goes on in o3's session (`--resume` with its id) with exactly those words, once for each of the two o3 runs that asked a question; a run that asked nothing gets no o4, and that is a result. One at a time, 20 minutes at most each, a line
   as things happen. Kept in `runs/tree2/`, the same columns, plus: which stops the question at the end names, and in o4 whether the same tour was used.
   Old = the 0.6.0 program you copied in TREE1. If old o1 makes no tour, run it once more with "Give me a tour of" in place of "Walk me through", and say so.
5. Under 2 GB of free disk: stop. Delete the project copies as you go. A usage limit or login: stop everything and report.

Never change the wording because of a result. Report as in TREE1 (commits; what is not true of the tool; checks; the table in full; for each run the outline, the first stop's intro and the last message in full). Do not judge.
