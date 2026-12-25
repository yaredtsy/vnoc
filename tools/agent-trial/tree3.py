#!/usr/bin/env python3
"""TREE4 (docs/26-tours/prompts/TREE4.md §6, 07 §7 third round): tree2.py's machinery, r1 to r6; kept in `runs/tree3/`.

    tree3.py run r1 new opus 1      r1 = o3's question · r3 = o1's · r5 = q2's + "Explain all of it, no limit on the stops." (40 minutes) · r6 = the sample's `t1`
    tree3.py follow r1-new-opus-n1  r2: "only the first one", in the session and the project of that r1 run (it must have asked)
    tree3.py follow r3-new-opus-n1  r4: "stop 3 is not clear to me, make it simpler", in r3's session and project
    tree3.py compare                runs/tree3/compare.md and outlines.md

The sample for r6 is made once: `tree3.py sample` (the sample's files, a git repo and tests/test_charge.py, as trial.py's `setup` makes it, before `agent install`).
"""
import shutil
import subprocess
import sys

import trial
import tree1
import tree2

tree2.OUT = tree1.HERE / "runs" / "tree3"
tree2.TITLE = "Third round (07 §7): r1 to r6"
tree2.PROJECT.update({"r1": "q1", "r3": "q1", "r5": "q2", "r6": "sample"})
tree2.QUESTIONS.update({
    "r1": tree2.QUESTIONS["o3"],
    "r3": tree2.QUESTIONS["o1"],
    "r5": tree2.QUESTIONS["o2"] + " Explain all of it, no limit on the stops.",
    "r6": trial.TOUR_PROMPTS["t1"],
})
FOLLOWS = {"r1": ("r2", "only the first one"), "r3": ("r4", "stop 3 is not clear to me, make it simpler")}
tree2.SESSIONED = {"r1", "r3"}
tree2.CAPS = {"r5": 40 * 60}
tree2.PATTERN = "r[1-6]-*"
tree1.PROJECTS["sample"] = tree1.WORK / "work/r6proj"


def make_sample():
    dest = tree1.PROJECTS["sample"]
    if dest.exists():
        return
    shutil.copytree(trial.SAMPLE, dest)
    env = trial.base_env(tree1.WORK)
    for cmd in (["git", "init", "-q", "-b", "main"], ["git", "add", "-A"], ["git", "commit", "-q", "-m", "the sample"]):
        trial.sh(cmd, dest, env)
    (dest / "tests").mkdir()
    (dest / "tests/test_charge.py").write_text(trial.TEST_CHARGE)
    for cmd in (["git", "add", "-A"], ["git", "commit", "-q", "-m", "tests"]):
        trial.sh(cmd, dest, env)


def main():
    a = sys.argv[1:]
    if a[:1] == ["sample"]:
        make_sample()
        return
    if a[:1] == ["follow"] and len(a) == 2:
        kind = a[1].split("-")[0]
        tag, text = FOLLOWS[kind]
        tree2.FOLLOW_TAG = tag
        tree2.follow(a[1], text)
        return
    if a[:1] == ["run"]:
        make_sample()
    sys.argv[0] = "tree2.py"
    tree2.main()


if __name__ == "__main__":
    main()
