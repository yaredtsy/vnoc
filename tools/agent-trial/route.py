#!/usr/bin/env python3
"""TREE5 (docs/26-tours/prompts/TREE5.md §3): which skill does the agent pick? Starts it on a question in a copy of the T3 Code project and watches its calls;
stops it at the first of: a tour started or `vnoc-tour` loaded (tour); `vnoc doc new` or a page file written with no tour before it (page); 4 minutes (neither).

    route.py run w1 opus 1        w1..w4 (the table of TREE5 §3), the model, the run's number
    route.py compare              runs/route/table.md

Kept in `runs/route/<w>-<model>-n<n>/`: `calls.txt` (the first ten calls), `result.json`. The project copy is deleted when the run ends.
"""
import json
import os
import queue
import re
import shutil
import signal
import subprocess
import sys
import threading
import time

import trial
import tree1
from tree1 import say

OUT = tree1.HERE / "runs" / "route"
CAP = 4 * 60
BASE = "Walk me through what the last two commits did to make T3 Code's database smaller."
PAGES = " Make interactive isometric pages I can play and click: one for the whole idea, and one for each main part."
QUESTIONS = {
    "w1": BASE + PAGES,
    "w2": "Give me a tour of how the last two commits made T3 Code's database smaller." + PAGES,
    "w3": "Make an interactive HTML page that explains how deleteIdleSteps works.",
    "w4": "Write a doc on why expireCompactedOutput waits two days.",
}
RIGHT = {"w1": "tour", "w2": "tour", "w3": "page", "w4": "page"}
TOOLS = tree1.TOOLS + ["Skill", "Write", "Edit"]


def classify(name, inp, seen_tour):
    """('skill', which) | ('tour', why) | ('page', why) | None, for one tool call."""
    text = inp.get("command") or inp.get("file_path") or ""
    if name == "Skill":
        which = str(inp.get("skill") or inp.get("name") or "")
        return ("tour", "Skill " + which) if "vnoc-tour" in which else ("skill", which)
    if name == "Read" and text.endswith("SKILL.md"):
        which = "vnoc-tour" if "vnoc-tour" in text else "vnoc"
        return ("tour", "Read " + text) if which == "vnoc-tour" else ("skill", which)
    if name == "Bash" and re.search(r"\bvnoc\s+tour\s+(start|plan)\b", text):
        return ("tour", text)
    if not seen_tour:
        if name == "Bash" and re.search(r"\bvnoc\s+doc\s+new\b", text):
            return ("page", text)
        if name in ("Write", "Edit") and (text.endswith(".html") or "/.vnoc/nodes/" in text):
            return ("page", f"{name} {text}")
    return None


def run(w, model, n):
    name = f"{w}-{model}-n{n}"
    run_dir = OUT / name
    if run_dir.exists():
        sys.exit(f"{run_dir} exists: a run is never overwritten")
    if shutil.disk_usage("/").free < 1.5e9:
        sys.exit("disk: under 1.5 GB free: stopped")
    run_dir.mkdir(parents=True)
    work = run_dir / "work"
    bin_dir = tree1.make_bin(run_dir, "new")
    env = trial.base_env(bin_dir)
    say(f"{name}: copying the project")
    subprocess.run(["cp", "-R", str(tree1.PROJECTS["q1"]), str(work)], check=True)
    trial.sh([str(bin_dir / "vnoc"), "init"], work, env)
    trial.sh([str(bin_dir / "vnoc"), "agent", "install", "--agent", "claude", "--permissions"], work, env)
    prompt = QUESTIONS[w]
    cmd, version = trial.agent_command("claude", prompt, work, model, TOOLS)
    cmd[cmd.index("--max-turns") + 1] = tree1.MAX_TURNS
    say(f"{name}: start · {model} · {prompt}")
    t0 = time.time()
    proc = subprocess.Popen(cmd, cwd=work, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=open(run_dir / "stderr.txt", "w"), text=True, start_new_session=True)
    lines = queue.Queue()
    threading.Thread(target=lambda: [lines.put(l) for l in proc.stdout] + [lines.put(None)], daemon=True).start()
    calls, first_skill, outcome, why, at, limit = [], None, "neither", "", None, False
    seen_tour, last_say = False, 0
    while True:
        now = time.time()
        if now - t0 > CAP:
            break
        try:
            line = lines.get(timeout=2)
        except queue.Empty:
            if now - last_say > 30:
                last_say = now
                say(f"{name}: {int(now - t0)} s · {len(calls)} calls")
            continue
        if line is None:
            break
        if tree1.limit_event(line):
            limit = True
            break
        try:
            ev = json.loads(line)
        except ValueError:
            continue
        if ev.get("type") != "assistant":
            continue
        for block in ev["message"]["content"]:
            if block.get("type") != "tool_use":
                continue
            inp = block.get("input", {})
            t = round(time.time() - t0, 1)
            calls.append((t, block["name"], (inp.get("command") or inp.get("file_path") or inp.get("skill") or inp.get("pattern") or json.dumps(inp))[:160]))
            hit = classify(block["name"], inp, seen_tour)
            if hit and hit[0] == "skill" and first_skill is None:
                first_skill = hit[1]
            if hit and hit[0] in ("tour", "page"):
                outcome, why, at = hit[0], hit[1][:160], t
                break
        if outcome != "neither":
            break
    seconds = round(time.time() - t0, 1)
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    proc.wait()
    if first_skill is None and outcome == "tour" and "vnoc-tour" in why:
        first_skill = "vnoc-tour"
    result = {"run": name, "question": prompt, "right": RIGHT[w], "outcome": outcome, "first_skill": first_skill or "none", "why": why, "seconds": at if at is not None else seconds,
              "calls": len(calls), "limit": limit, "agent_version": version}
    (run_dir / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    (run_dir / "calls.txt").write_text("\n".join(f"{t:6.1f}  {tool}: {c}" for t, tool, c in calls[:10]) + "\n")
    shutil.rmtree(work, ignore_errors=True)
    shutil.rmtree(bin_dir, ignore_errors=True)
    say(f"{name}: {outcome} (right: {RIGHT[w]}) · first skill {result['first_skill']} · {result['seconds']} s")
    if limit:
        say("a login or usage-limit message: STOP EVERYTHING")
        sys.exit(3)


def compare():
    rows = [json.loads(f.read_text()) for f in sorted(OUT.glob("w*/result.json"))]
    out = "| run | right | first skill | outcome | seconds | calls |\n|---|---|---|---|---|---|\n"
    for r in rows:
        out += f"| {r['run']} | {r['right']} | {r['first_skill']} | {r['outcome']} | {r['seconds']} | {r['calls']} |\n"
    (OUT / "table.md").write_text(out)
    print(out)


def main():
    a = sys.argv[1:]
    OUT.mkdir(parents=True, exist_ok=True)
    if a[:1] == ["run"] and len(a) == 4 and a[1] in QUESTIONS and a[2] in ("opus", "sonnet"):
        run(a[1], a[2], int(a[3]))
    elif a[:1] == ["compare"]:
        compare()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
