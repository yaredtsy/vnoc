#!/usr/bin/env python3
"""TREE1 (docs/26-tours/prompts/TREE1.md §3): the same question with the old skill (the 0.6.0 program) and the new one (this tree's build),
one Claude Code headless run at a time, and a row of numbers each. Standard library only; by hand, not in CI. Nothing here judges a tour.

    tree1.py run q1 new 1        one run: question q1|q2, program old|new, its number; prints a line as it goes
    tree1.py adopt t1            q3: `trial.py run claude t1 --model sonnet`'s run copied in as q3-t1-new-n1 (its seconds only: that harness stamps no times)
    tree1.py compare             compare.md (the table) and outlines.md (each tour's outline and first intro) from runs/tree1/*/summary.json

A run is `runs/tree1/<q>-<old|new>-n<n>/` (git-ignored): transcript.jsonl (+ events.t, the second each line arrived), tour.json, tour.txt,
last.txt, summary.json, meta.json, and `.vnoc`/`.claude` of the project as the run left them. The project's other files are deleted at the end (the disk).
Caps: 15 minutes a run; a run whose transcript and tour file do not grow for 4 minutes is killed (`stalled`); a login or usage-limit message stops
the run and exits 3 (the caller stops everything). The project is a fresh copy of an export made by the film's own tools (`prep.mjs`, kept outside this tree).
"""
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import threading
import time
from collections import Counter
from pathlib import Path

import trial  # this folder: the sample's set-up, the clean PATH and environment, the Claude command

HERE = Path(__file__).resolve().parent
OUT = HERE / "runs" / "tree1"
WORK = Path(os.environ.get("TREE1_WORK", "/tmp/tree1"))
OLD_BIN = WORK / "old-bin"  # a copy of the 0.6.0 program and drivers, made before anything else (other work rebuilds /tmp/vnoc-film10)
PROJECTS = {"q1": WORK / "work/q1proj", "q2": WORK / "work/q2proj"}
QUESTIONS = {
    "q1": "Walk me through what the last two commits did to make T3 Code's database smaller.",
    "q2": "Walk me through how a run pauses for a tool approval and picks up again.",
}
CAP = 15 * 60  # seconds a run may last
STALL = 4 * 60  # seconds without a new transcript line or tour-file byte
MAX_TURNS = "150"  # the trial's 30 is too few for a tour of 8 stops and the reading before it
TOOLS = trial.CLAUDE_TOOLS_TOUR + ["Bash(git show *)", "Bash(git log *)"]
LIMIT = re.compile(r"usage limit|limit reached|hit your limit|/login|invalid api key|credit balance|not logged in|authentication_error|rate_limit_error|overloaded_error", re.I)


def say(text):
    print(f"[{time.strftime('%H:%M:%S')}] {text}", flush=True)


def limit_event(line):
    """A login or usage-limit message of the agent itself (a final error result, an API retry, an errored assistant event), never a tool's output."""
    try:
        ev = json.loads(line)
    except ValueError:
        return False
    kind = ev.get("type")
    if kind == "result" and ev.get("is_error"):
        return bool(LIMIT.search(json.dumps(ev)))
    if kind == "system" and ev.get("subtype") == "api_retry":
        return bool(LIMIT.search(json.dumps(ev)))
    if kind == "assistant" and ev.get("error"):
        return bool(LIMIT.search(json.dumps(ev)))
    return False


def make_bin(run_dir, which):
    bin_dir = run_dir / "bin"
    bin_dir.mkdir(parents=True)
    # the program is the old copy or this tree's build; the drivers are the same built ones in both (they are not built here)
    shutil.copy2(OLD_BIN / "vnoc" if which == "old" else trial.REPO / "target/debug/vnoc", bin_dir / "vnoc")
    for name in ("vnoc-driver-python", "vnoc-driver-typescript"):
        shutil.copy2(OLD_BIN / name, bin_dir / name)
    return bin_dir


def tour_bytes(work):
    return sum(f.stat().st_size for f in trial.tour_files(work))


def stops_written(work):
    n = 0
    for f in trial.tour_files(work):
        n += sum(1 for line in f.read_text().splitlines() if '"type":"stop"' in line)
    return n


def run(q, which, n):
    name = f"{q}-{which}-n{n}"
    run_dir = OUT / name
    if run_dir.exists():
        sys.exit(f"{run_dir} exists: a run is never overwritten")
    work = run_dir / "work"
    run_dir.mkdir(parents=True)
    usage = shutil.disk_usage("/")
    if usage.free < 2e9:
        sys.exit(f"disk: {usage.free / 1e9:.2f} GB free, under the 2 GB limit: stopped")
    bin_dir = make_bin(run_dir, which)
    env = trial.base_env(bin_dir)
    say(f"{name}: copying the project")
    subprocess.run(["cp", "-R", str(PROJECTS[q]), str(work)], check=True)
    trial.sh([str(bin_dir / "vnoc"), "init"], work, env)
    trial.sh([str(bin_dir / "vnoc"), "agent", "install", "--agent", "claude", "--permissions"], work, env)
    head = trial.sh(["git", "rev-parse", "--short", "HEAD"], work, env).strip()
    prompt = QUESTIONS[q]
    cmd, version = trial.agent_command("claude", prompt, work, "sonnet", TOOLS)
    cmd[cmd.index("--max-turns") + 1] = MAX_TURNS
    version_vnoc = trial.sh([str(bin_dir / "vnoc"), "--version"], work, env).strip()
    skill_text = (work / ".claude/skills/vnoc-tour/SKILL.md").read_text()
    tree_skill = "Plan it as a tree first" in skill_text
    say(f"{name}: start · {version_vnoc} · skill has the tree section: {tree_skill} · project HEAD {head}")

    t0 = time.time()
    times, lines = [], []
    stop_event = threading.Event()
    proc = subprocess.Popen(cmd, cwd=work, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=open(run_dir / "stderr.txt", "w"),
                            text=True, start_new_session=True)

    def read():
        with open(run_dir / "transcript.jsonl", "w") as out:
            for line in proc.stdout:
                times.append(round(time.time() - t0, 2))
                lines.append(line)
                out.write(line)
                out.flush()
        stop_event.set()

    threading.Thread(target=read, daemon=True).start()
    verdict, last_progress, last_sig, last_say = "ok", time.time(), (0, 0), 0
    while not stop_event.wait(5):
        now = time.time()
        sig = (len(lines), tour_bytes(work))
        if sig != last_sig:
            last_sig, last_progress = sig, now
        for line in lines[-6:]:
            if limit_event(line):
                verdict = "limit"
        if verdict == "limit":
            os.killpg(proc.pid, signal.SIGKILL)
            break
        if now - t0 > CAP:
            verdict = "capped"
            os.killpg(proc.pid, signal.SIGKILL)
            break
        if now - last_progress > STALL:
            verdict = "stalled"
            os.killpg(proc.pid, signal.SIGKILL)
            break
        if now - last_say >= 30:
            last_say = now
            say(f"{name}: {int(now - t0)} s · {len(lines)} events · {stops_written(work)} stops written")
    proc.wait()
    time.sleep(0.5)
    seconds = round(time.time() - t0, 1)
    (run_dir / "events.t").write_text("\n".join(map(str, times)) + "\n")
    meta = {"q": q, "which": which, "n": n, "prompt": prompt, "seconds": seconds, "verdict": verdict, "exit": proc.returncode, "agent_version": version,
            "vnoc": version_vnoc, "skill_has_tree_section": tree_skill, "project_head": head, "allowed_tools": TOOLS, "max_turns": MAX_TURNS,
            "path": env["PATH"]}
    (run_dir / "meta.json").write_text(json.dumps(meta, indent=2) + "\n")
    say(f"{name}: end · {seconds} s · {verdict} · exit {proc.returncode} · {stops_written(work)} stops written")
    if verdict == "limit":
        say("a login or usage-limit message: STOP EVERYTHING")
        harvest(run_dir, bin_dir, work, env, meta)
        sys.exit(3)
    harvest(run_dir, bin_dir, work, env, meta)
    return run_dir


# ----------------------------------------------------------------------------------------------------------------- reading a run


def result_text(content):
    if isinstance(content, str):
        return content
    return "".join(c.get("text", "") for c in content if isinstance(c, dict))


def calls_of(run_dir):
    """[(tool_use id, command, t_call, result_text, t_result, is_error)] and the assistant's texts [(t, text)]."""
    events = [json.loads(line) for line in (run_dir / "transcript.jsonl").read_text().splitlines() if line.strip().startswith("{")]
    times = [float(x) for x in (run_dir / "events.t").read_text().split()] if (run_dir / "events.t").exists() else [None] * len(events)
    calls, texts, by_id, final = [], [], {}, None
    for ev, t in zip(events, times):
        if ev.get("type") == "assistant":
            for block in ev["message"]["content"]:
                if block.get("type") == "tool_use":
                    inp = block.get("input", {})
                    cmd = inp.get("command") or inp.get("file_path") or inp.get("pattern") or json.dumps(inp)
                    row = {"id": block["id"], "tool": block["name"], "command": cmd, "t_call": t, "result": None, "t_result": None, "error": False}
                    calls.append(row)
                    by_id[block["id"]] = row
                elif block.get("type") == "text" and block["text"].strip():
                    texts.append((t, block["text"]))
        elif ev.get("type") == "user":
            content = ev["message"]["content"]
            if isinstance(content, list):
                for block in content:
                    if block.get("type") == "tool_result" and block.get("tool_use_id") in by_id:
                        row = by_id[block["tool_use_id"]]
                        row["result"], row["t_result"], row["error"] = result_text(block.get("content", "")), t, bool(block.get("is_error"))
        elif ev.get("type") == "result":
            final = ev
    return calls, texts, final


def reason_of(problem):
    problem = re.sub(r"\d+", "N", problem.strip())
    return problem[:80]


def refusals(calls):
    """Counter of reasons: a refused `vnoc tour` command by the problems it lists, a host refusal by its words."""
    reasons = Counter()
    for c in calls:
        res = c["result"] or ""
        if c["tool"] == "Bash" and re.search(r"(^|\s)vnoc\s+tour\s", c["command"]) and ("not written" in res or re.search(r"^error:", res, re.M)):
            problems = [l for l in res.splitlines() if l.startswith("    ")]
            if problems:
                for p in problems:
                    reasons[reason_of(p)] += 1
            else:
                first = next((l for l in res.splitlines() if l.startswith("error")), res[:60])
                reasons[reason_of(first)] += 1
        elif c["error"] and c["tool"] == "Bash" and re.search(r"(^|\s)vnoc\s+tour\s", c["command"]):
            reasons["host/other: " + reason_of((res.splitlines() or [""])[0])[:60]] += 1
        elif c["error"] and re.search(r"requires approval|require approval|haven't granted|requested permissions|was blocked|not allowed to use|permission", res, re.I):
            reasons["host: " + reason_of(c["command"])[:50]] += 1
    return reasons


def planned_vs_read(work_tour_file, outline):
    """The nodes planned (the plan records, in order) that were written, and where each was read; the ones read in another place than planned."""
    plan = []
    for line in Path(work_tour_file).read_text().splitlines():
        rec = json.loads(line)
        if rec.get("type") == "plan":
            plan += [s["id"] for s in rec["stops"]]
    written = [s["id"] for s in outline["stops"]]
    plan = [i for i in plan if i in written]
    read_order = [i for i in written if i in plan]  # reading order, only the planned
    moved = [f"{i} planned {plan.index(i) + 1}, read {read_order.index(i) + 1}" for i in plan if plan.index(i) != read_order.index(i)]
    return len(plan), moved


def adopt(scenario):
    src = HERE / "runs" / f"claude-{scenario}-n1"
    run_dir = OUT / f"q3-{scenario}-new-n1"
    run_dir.mkdir(parents=True)
    for name in ("transcript.jsonl", "meta.json"):
        shutil.copy2(src / name, run_dir / name)
    seconds = json.loads((src / "meta.json").read_text())["seconds"]
    bin_dir, work = src / "bin", src / "work"
    meta = {"verdict": "ok", "seconds": seconds}
    harvest(run_dir, bin_dir, work, trial.base_env(bin_dir), meta, delete=False)


def harvest(run_dir, bin_dir, work, env, meta, delete=True):
    calls, texts, final = calls_of(run_dir)
    last = (final or {}).get("result") or (texts[-1][1] if texts else "")
    (run_dir / "last.txt").write_text(last + "\n")
    files = trial.tour_files(work)
    row = {"run": run_dir.name, "verdict": meta["verdict"], "seconds": meta["seconds"], "tool_calls": len(calls), "tours": len(files)}
    outline = None
    if files:
        best = max(files, key=lambda f: f.stat().st_size)
        tid = best.stem
        shown = subprocess.run([str(bin_dir / "vnoc"), "tour", "show", tid, "--json"], cwd=work, env=env, text=True, capture_output=True)
        txt = subprocess.run([str(bin_dir / "vnoc"), "tour", "show", tid, "--text"], cwd=work, env=env, text=True, capture_output=True)
        (run_dir / "tour.json").write_text(shown.stdout)
        (run_dir / "tour.txt").write_text(txt.stdout)
        try:
            outline = json.loads(shown.stdout)
        except ValueError:
            outline = None
        row["tour"] = tid
        if outline:
            stops = outline["stops"]
            kids = Counter(s["from"] for s in stops if s.get("from"))
            planned, moved = planned_vs_read(best, outline)
            row.update({"state": outline["state"], "title": outline["title"], "stops": len(stops), "top": sum(1 for s in stops if not s.get("from")),
                        "most_children": max(kids.values()) if kids else 0, "depth": max(s["depth"] for s in stops) + 1 if stops else 0,
                        "steps": outline["steps"], "planned_written": planned, "moved": moved, "planned_left": outline.get("planned")})
    start = next((c for c in calls if c["tool"] == "Bash" and re.search(r"vnoc\s+tour\s+start", c["command"])), None)
    first = next((c for c in calls if c["tool"] == "Bash" and re.search(r"vnoc\s+tour\s+add", c["command"]) and " written" in (c["result"] or "")), None)
    row["to_start"] = start["t_result"] if start and start["t_result"] is not None else None
    row["to_first_stop"] = first["t_result"] if first else None
    row["refusals"] = dict(refusals(calls))
    row["refusal_count"] = sum(row["refusals"].values())
    row["chat_texts"] = len(texts)
    row["last_message"] = last
    row["plan_arg"] = bool(start and "--plan" in start["command"])
    # the transcript's vnoc commands, in order, for the reviewer
    (run_dir / "commands.txt").write_text("\n".join(f"{(c['t_call'] if c['t_call'] is not None else 0):7.1f}  {c['tool']}: {c['command'].splitlines()[0][:200] if c['command'] else ''}" for c in calls) + "\n")
    (run_dir / "summary.json").write_text(json.dumps(row, indent=2, ensure_ascii=False) + "\n")
    # the disk: the project's files go; what the run wrote in `.vnoc` and `.claude` stays
    for entry in (work.iterdir() if delete else []):
        if entry.name in (".vnoc", ".claude"):
            continue
        shutil.rmtree(entry) if entry.is_dir() and not entry.is_symlink() else entry.unlink()


# ----------------------------------------------------------------------------------------------------------------- the table


def fmt(x, nd=0):
    return "-" if x is None else (f"{x:.{nd}f}" if isinstance(x, float) else str(x))


def question(text):
    """The sentences of the last message that end in a question mark, joined; `none` when there is none."""
    found = [m.strip().replace("|", "/") for m in re.findall(r"[^.\n]*\?", text)]
    return " ".join(found) or "none"


def compare():
    rows = []
    for d in sorted(OUT.glob("q[123]-*-n*")):
        f = d / "summary.json"
        if f.exists():
            rows.append(json.loads(f.read_text()))
    head = "| run | stops | top | most children | depth | s to start | s to first stop | total s | tool calls | refusals | planned stop read elsewhere | question at the end | verdict |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"
    body = ""
    ends = ""
    for r in rows:
        ref = "; ".join(f"{k} ×{v}" for k, v in r["refusals"].items()) or "none"
        moved = "; ".join(r.get("moved", [])) or ("no" if r.get("planned_written") else "no plan")
        body += (f"| {r['run']} | {fmt(r.get('stops'))} | {fmt(r.get('top'))} | {fmt(r.get('most_children'))} | {fmt(r.get('depth'))} | {fmt(r['to_start'], 0)} | "
                 f"{fmt(r['to_first_stop'], 0)} | {fmt(r['seconds'], 0)} | {r['tool_calls']} | {ref} | {moved} | {question(r['last_message'])} | {r['verdict']}/{r.get('state', '-')} |\n")
        ends += f"\n### {r['run']}\n\n" + "\n".join("> " + l for l in r["last_message"].strip().splitlines()) + "\n"
    (OUT / "compare.md").write_text("# TREE1: the first comparison\n\nOne row a run. Counted, not judged.\n\n" + head + body + "\n## The question at the end, in full\n" + ends)
    outlines = ""
    for r in rows:
        d = OUT / r["run"]
        outlines += f"\n## {r['run']}\n\n"
        try:
            tour = json.loads((d / "tour.json").read_text())
        except (OSError, ValueError):
            outlines += "(no tour)\n"
            continue
        outlines += f"`{tour['title']}` · {tour['state']} · {len(tour['stops'])} stops\n\n```\n"
        for s in tour["stops"]:
            outlines += f"{s['number']:>2} {s['id']:<4}{'  ' * s['depth']}{s['name']}  ({s['path']}" + (f":{s['lines'][0]}-{s['lines'][1]}" if s.get("lines") else "") + ")" + (f"  <- {s['from']}" if s.get("from") else "") + "\n"
            for b in s.get("blocks", []):
                outlines += f"       {'  ' * s['depth']}- {b.get('id', '')} {b.get('title', '')}\n"
        outlines += "```\n"
        if tour["stops"]:
            outlines += f"\nFirst stop's intro:\n\n> {tour['stops'][0]['text']}\n"
    (OUT / "outlines.md").write_text("# Outlines\n" + outlines)
    say(f"wrote {OUT / 'compare.md'} and outlines.md ({len(rows)} runs)")


def reharvest_counts():
    """Recount the refusals of every kept run from its transcript (when the way of counting changed); the rest of summary.json stays."""
    for d in sorted(OUT.glob("q[123]-*-n*")):
        f = d / "summary.json"
        calls, _, _ = calls_of(d)
        row = json.loads(f.read_text())
        row["refusals"] = dict(refusals(calls))
        row["refusal_count"] = sum(row["refusals"].values())
        f.write_text(json.dumps(row, indent=2, ensure_ascii=False) + "\n")


def main():
    args = sys.argv[1:]
    if args[:1] == ["run"] and len(args) == 4 and args[1] in QUESTIONS and args[2] in ("old", "new"):
        run(args[1], args[2], int(args[3]))
    elif args[:1] == ["adopt"] and len(args) == 2:
        adopt(args[1])
    elif args[:1] == ["recount"]:
        reharvest_counts()
    elif args[:1] == ["compare"]:
        compare()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
