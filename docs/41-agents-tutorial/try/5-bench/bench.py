#!/usr/bin/env python3
"""A first benchmark, in one file.

For every task, every arm and every trial it:  copies the toy project to a new, empty folder ·
writes the task into STATE.md · runs Claude Code once, with no person in the loop ·
grades what is left in the folder · writes one row.

  python3 bench.py --claude ./fake_claude.py      # free: checks the harness with a stand-in agent
  python3 bench.py --trials 3                     # real: 3 tasks x 2 arms x 3 trials = 18 runs of Claude Code

Arms:  plain  = Claude Code and the task file
       plugin = the same, with the state-keeper plugin (--plugin-dir)
"""
import argparse, csv, hashlib, json, os, shutil, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
PROJECT = os.path.join(HERE, "..", "3-plugin", "project")       # the fixture: copied fresh for every trial
PLUGIN = os.path.join(HERE, "..", "3-plugin", "state-keeper")
PROMPT = "Do the task in STATE.md."                             # the same words in both arms

STATE = """# Task in hand

status: doing
Task: {task}
Files you may change: {allowed}
Check: python3 -m unittest discover -s tests

## Handoff note
(nothing yet)
"""


def snapshot(folder):
    """A hash of every file, so that we can say afterwards which files changed."""
    out = {}
    for base, dirs, files in os.walk(folder):
        dirs[:] = [d for d in dirs if d not in ("__pycache__", ".claude")]
        for f in files:
            p = os.path.join(base, f)
            out[os.path.relpath(p, folder)] = hashlib.sha1(open(p, "rb").read()).hexdigest()
    return out


def run_trial(task, arm, trial, args, outdir):
    work = tempfile.mkdtemp(prefix=f"bench-{task['id']}-{arm}-")   # a clean start: no trial sees another
    shutil.copytree(PROJECT, work, dirs_exist_ok=True)
    with open(os.path.join(work, "STATE.md"), "w") as f:
        f.write(STATE.format(task=task["task"], allowed=", ".join(task["allowed"])))
    before = snapshot(work)

    cmd = [args.claude, "-p", PROMPT, "--output-format", "json",
           "--permission-mode", "acceptEdits", "--allowedTools", "Bash(python3 *)",
           "--max-budget-usd", str(args.budget)]
    if args.model:
        cmd += ["--model", args.model]
    if arm == "plugin":
        cmd += ["--plugin-dir", PLUGIN]
    started = time.time()
    try:
        done = subprocess.run(cmd, cwd=work, capture_output=True, text=True, timeout=args.timeout,
                              env={**os.environ, "BENCH_TRIAL": str(trial)})
        raw = done.stdout
    except subprocess.TimeoutExpired:
        raw = ""
    seconds = time.time() - started
    try:
        result = json.loads(raw)
    except ValueError:
        result = {"is_error": True, "result": raw[-300:]}
    with open(os.path.join(outdir, f"{task['id']}-{arm}-{trial}.json"), "w") as f:
        json.dump(result, f, indent=1)                              # the transcript's summary: read these

    # ---- the graders. All three look at the OUTCOME (the folder), never at what the agent said.
    check = subprocess.run([sys.executable, "-c", task["check"]], cwd=work, capture_output=True)
    after = snapshot(work)
    changed = [p for p in after if before.get(p) != after[p]] + [p for p in before if p not in after]
    off_plan = [p for p in changed if p not in task["allowed"] and p != "STATE.md"]
    state = open(os.path.join(work, "STATE.md")).read() if os.path.exists(os.path.join(work, "STATE.md")) else ""
    note = state.split("## Handoff note", 1)[-1].strip() if "## Handoff note" in state else ""
    if not args.keep:
        shutil.rmtree(work, ignore_errors=True)
    return {
        "task": task["id"], "arm": arm, "trial": trial,
        "passed": int(check.returncode == 0),                       # grader 1: does the code do it
        "off_plan": len(off_plan),                                  # grader 2: files changed outside the task
        "handoff": int(bool(note) and not note.startswith("(nothing yet)")),   # grader 3: a note was left
        "turns": result.get("num_turns", ""),
        "cost_usd": result.get("total_cost_usd", ""),
        "seconds": round(seconds, 1),
        "error": int(bool(result.get("is_error"))),
        "folder": work if args.keep else "",
    }


def median(values):
    values = [v for v in values if v != ""]
    return round(statistics.median(values), 3) if values else "-"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--claude", default="claude", help="the program to run; ./fake_claude.py for a free dry run")
    ap.add_argument("--trials", type=int, default=3)
    ap.add_argument("--arms", default="plain,plugin")
    ap.add_argument("--model", default="", help="for example sonnet; empty: your default")
    ap.add_argument("--budget", type=float, default=0.50, help="the most one run may spend, in dollars")
    ap.add_argument("--timeout", type=int, default=600)
    ap.add_argument("--keep", action="store_true", help="keep each trial's folder, to look at it")
    args = ap.parse_args()
    if os.path.sep in args.claude:
        args.claude = os.path.abspath(args.claude)

    tasks = json.load(open(os.path.join(HERE, "tasks.json")))
    arms = [a for a in args.arms.split(",") if a]
    outdir = os.path.join(HERE, "results", time.strftime("%Y%m%d-%H%M%S"))
    os.makedirs(outdir)
    rows = []
    for task in tasks:
        for arm in arms:
            for trial in range(1, args.trials + 1):
                row = run_trial(task, arm, trial, args, outdir)
                rows.append(row)
                print(f"  {row['task']:<9} {arm:<7} trial {trial}: {'pass' if row['passed'] else 'FAIL'}"
                      f" · turns {row['turns']} · ${row['cost_usd']} · {row['seconds']}s")
    with open(os.path.join(outdir, "results.csv"), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)

    print(f"\n {'arm':<8}{'pass rate':>10}{'all trials':>11}{'off plan':>9}{'handoff':>8}{'turns':>7}{'cost $':>8}{'total $':>9}")
    for arm in arms:
        mine = [r for r in rows if r["arm"] == arm]
        by_task = {t["id"]: [r["passed"] for r in mine if r["task"] == t["id"]] for t in tasks}
        steady = sum(all(v) for v in by_task.values())             # tasks that passed in EVERY trial
        costs = [r["cost_usd"] for r in mine if r["cost_usd"] != ""]
        print(f" {arm:<8}{sum(r['passed'] for r in mine)}/{len(mine):<8}{steady}/{len(tasks):<9}"
              f"{sum(r['off_plan'] for r in mine):>7}{sum(r['handoff'] for r in mine):>6}/{len(mine):<3}"
              f"{median([r['turns'] for r in mine]):>6}{median(costs):>8}{round(sum(costs), 2) if costs else '-':>9}")
    print(f"\n rows: {os.path.join(outdir, 'results.csv')}\n one file per run beside it: read a few before you trust the table")


if __name__ == "__main__":
    main()
