#!/usr/bin/env python3
"""TREE2 (docs/26-tours/prompts/TREE2.md §4): the second comparison, mostly on Opus; the helpers are tree1.py's. By hand, standard library only, nothing judged.

    tree2.py run o1 new opus 1          one run: o1|o2|o3, old|new, the model, the run's number (o1 old with --tour-words: "Give me a tour of …")
    tree2.py follow o3-new-opus-n1      o4: "yes, the first one", in the session and the project of that o3 run (it must have asked a question)
    tree2.py compare                    runs/tree2/compare.md and outlines.md

Kept in `runs/tree2/<o>-<old|new>-<model>-n<n>/` (and `…-o4` for the follow-up). Caps: 20 minutes a run, 5 minutes with no growth of the transcript or the tour file
(`stalled`); a login or usage-limit message stops the run and exits 3. The project of an o3 run is kept until its o4 has run (`follow` deletes it);
every other run's project files are deleted when the run is harvested.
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
from pathlib import Path

import trial
import tree1
from tree1 import say

OUT = tree1.HERE / "runs" / "tree2"
PROJECT = {"o1": "q1", "o2": "q2", "o3": "q1"}  # o3 is T3 Code too: the same export as q1's
QUESTIONS = {
    "o1": tree1.QUESTIONS["q1"],
    "o2": tree1.QUESTIONS["q2"],
    "o3": "Give me a tour of how T3 Code's server runs a conversation, from the user's message to the stored answer.",
}
FOLLOW = "yes, the first one"
FOLLOW_TAG = "o4"  # the name a follow-up run ends in
CAPS = {}  # a run's own cap in seconds, by its o (CAP otherwise)
TITLE = "TREE2: the second comparison"
SESSIONED = {"o3"}  # runs a follow-up goes on in: their session is kept and their project too, until `follow`
PATTERN = "o[1-4]-*"
CAP = 20 * 60
STALL = 5 * 60


def session_of(run_dir):
    for line in (run_dir / "transcript.jsonl").read_text().splitlines():
        if line.startswith("{"):
            ev = json.loads(line)
            if ev.get("type") == "system" and ev.get("subtype") == "init":
                return ev.get("session_id")
    return None


def drive(name, run_dir, work, bin_dir, env, cmd, meta, cap=None):
    """The loop of tree1.run: a line each 30 s, the caps, the limit check; returns the verdict and writes transcript.jsonl and events.t."""
    t0 = time.time()
    times, lines = [], []
    done = threading.Event()
    proc = subprocess.Popen(cmd, cwd=work, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=open(run_dir / "stderr.txt", "w"),
                            text=True, start_new_session=True)

    def read():
        with open(run_dir / "transcript.jsonl", "w") as out:
            for line in proc.stdout:
                times.append(round(time.time() - t0, 2))
                lines.append(line)
                out.write(line)
                out.flush()
        done.set()

    threading.Thread(target=read, daemon=True).start()
    verdict, last_progress, last_sig, last_say = "ok", time.time(), (0, 0), 0
    while not done.wait(5):
        now = time.time()
        sig = (len(lines), tree1.tour_bytes(work))
        if sig != last_sig:
            last_sig, last_progress = sig, now
        if any(tree1.limit_event(line) for line in lines[-6:]):
            verdict = "limit"
        elif now - t0 > (cap or CAP):
            verdict = "capped"
        elif now - last_progress > STALL:
            verdict = "stalled"
        if verdict != "ok":
            os.killpg(proc.pid, signal.SIGKILL)
            break
        if now - last_say >= 30:
            last_say = now
            say(f"{name}: {int(now - t0)} s · {len(lines)} events · {tree1.stops_written(work)} stops written")
    proc.wait()
    time.sleep(0.5)
    (run_dir / "events.t").write_text("\n".join(map(str, times)) + "\n")
    meta.update({"seconds": round(time.time() - t0, 1), "verdict": verdict, "exit": proc.returncode})
    say(f"{name}: end · {meta['seconds']} s · {verdict} · exit {proc.returncode} · {tree1.stops_written(work)} stops written")
    return verdict


def run(o, which, model, n, words=None):
    name = f"{o}-{which}-{model}-n{n}" + ("-tour" if words else "")
    run_dir = OUT / name
    if run_dir.exists():
        sys.exit(f"{run_dir} exists: a run is never overwritten")
    if shutil.disk_usage("/").free < 2e9:
        sys.exit("disk: under 2 GB free: stopped")
    work = run_dir / "work"
    run_dir.mkdir(parents=True)
    bin_dir = tree1.make_bin(run_dir, which)
    env = trial.base_env(bin_dir)
    say(f"{name}: copying the project")
    subprocess.run(["cp", "-R", str(tree1.PROJECTS[PROJECT[o]]), str(work)], check=True)
    trial.sh([str(bin_dir / "vnoc"), "init"], work, env)
    trial.sh([str(bin_dir / "vnoc"), "agent", "install", "--agent", "claude", "--permissions"], work, env)
    head = trial.sh(["git", "rev-parse", "--short", "HEAD"], work, env).strip()
    prompt = QUESTIONS[o]
    if words:  # "Give me a tour of" in place of "Walk me through"
        prompt = re.sub(r"^Walk me through ", "Give me a tour of ", prompt)
    cmd, version = trial.agent_command("claude", prompt, work, model, tree1.TOOLS)
    cmd[cmd.index("--max-turns") + 1] = tree1.MAX_TURNS
    if o in SESSIONED:  # a session that can be gone on in (o4)
        cmd.remove("--no-session-persistence")
    vnoc_version = trial.sh([str(bin_dir / "vnoc"), "--version"], work, env).strip()
    tree = "Plan it as a tree first" in (work / ".claude/skills/vnoc-tour/SKILL.md").read_text()
    say(f"{name}: start · {vnoc_version} · tree section: {tree} · model {model} · HEAD {head} · {prompt}")
    meta = {"o": o, "which": which, "model": model, "n": n, "prompt": prompt, "agent_version": version, "vnoc": vnoc_version,
            "skill_has_tree_section": tree, "project_head": head, "allowed_tools": tree1.TOOLS, "max_turns": tree1.MAX_TURNS}
    verdict = drive(name, run_dir, work, bin_dir, env, cmd, meta, cap=CAPS.get(o))
    meta["session"] = session_of(run_dir)
    (run_dir / "meta.json").write_text(json.dumps(meta, indent=2) + "\n")
    if verdict == "limit":
        say("a login or usage-limit message: STOP EVERYTHING")
        tree1.harvest(run_dir, bin_dir, work, env, meta, delete=True)
        sys.exit(3)
    keep = o in SESSIONED
    tree1.harvest(run_dir, bin_dir, work, env, meta, delete=not keep)
    row = json.loads((run_dir / "summary.json").read_text())
    row["asked"] = bool(re.search(r"\?", row["last_message"]) and re.search(r"[Gg]o deeper|deeper|which|or\b.*\?", row["last_message"]))
    (run_dir / "summary.json").write_text(json.dumps(row, indent=2, ensure_ascii=False) + "\n")
    return run_dir


def follow(name, text=None):
    base = OUT / name
    meta = json.loads((base / "meta.json").read_text())
    work, bin_dir = base / "work", base / "bin"
    summary = json.loads((base / "summary.json").read_text())
    if not meta.get("session") or not work.exists():
        sys.exit(f"{name} has no session or no project left")
    text = text or FOLLOW
    run_dir = OUT / f"{name}-{FOLLOW_TAG}"
    run_dir.mkdir(parents=True)
    env = trial.base_env(bin_dir)
    before = trial.tour_files(work)
    before_ids = [f.stem for f in before]
    before_stops = tree1.stops_written(work)
    cmd, version = trial.agent_command("claude", text, work, meta["model"], tree1.TOOLS)
    cmd[cmd.index("--max-turns") + 1] = tree1.MAX_TURNS
    cmd += ["--resume", meta["session"]]
    cmd.remove("--no-session-persistence")
    say(f"{name}-{FOLLOW_TAG}: start · resuming session of {name} · {before_stops} stops before")
    m = {"o": FOLLOW_TAG, "of": name, "model": meta["model"], "prompt": text, "agent_version": version, "stops_before": before_stops, "tours_before": before_ids}
    verdict = drive(f"{name}-{FOLLOW_TAG}", run_dir, work, bin_dir, env, cmd, m, cap=CAPS.get(FOLLOW_TAG))
    after = trial.tour_files(work)
    m.update({"tours_after": [f.stem for f in after], "stops_after": tree1.stops_written(work),
              "same_tour": [f.stem for f in after] == before_ids and tree1.stops_written(work) > before_stops})
    (run_dir / "meta.json").write_text(json.dumps(m, indent=2) + "\n")
    if verdict == "limit":
        say("a login or usage-limit message: STOP EVERYTHING")
        tree1.harvest(run_dir, bin_dir, work, env, m, delete=True)
        sys.exit(3)
    tree1.harvest(run_dir, bin_dir, work, env, m, delete=True)
    row = json.loads((run_dir / "summary.json").read_text())
    row.update(diff_with(base, run_dir))
    row.update({"same_tour": m["same_tour"], "stops_before": before_stops, "stops_after": m["stops_after"], "tours_after": m["tours_after"]})
    (run_dir / "summary.json").write_text(json.dumps(row, indent=2, ensure_ascii=False) + "\n")
    # the o3 run's own project files go now
    for entry in work.iterdir() if work.exists() else []:
        if entry.name not in (".vnoc", ".claude"):
            shutil.rmtree(entry) if entry.is_dir() and not entry.is_symlink() else entry.unlink()
    return run_dir


def diff_with(base, run_dir):
    """Against the run it goes on from (its tour.json, harvested before): the stops that are new, with where each goes on from, and the stops whose text or blocks changed."""
    try:
        before = {s["id"]: s for s in json.loads((base / "tour.json").read_text())["stops"]}
        after = json.loads((run_dir / "tour.json").read_text())["stops"]
    except (OSError, ValueError, KeyError):
        return {"new_stops": [], "changed_stops": [], "order_after": []}
    new = [f"{s['id']} {s['name']} (from {s.get('from') or '-'}, line {s.get('line') or '-'}, reading position {s['number']})" for s in after if s["id"] not in before]
    changed = [s["id"] for s in after if s["id"] in before and (s.get("text") != before[s["id"]].get("text") or s.get("blocks") != before[s["id"]].get("blocks"))]
    return {"new_stops": new, "changed_stops": changed, "order_after": [s["id"] for s in after]}


def questions_of(text):
    """The sentences of the last message that end in a question mark (a sentence ends at a stop, `!` or `?` followed by a space or the end)."""
    out = []
    for para in text.splitlines():
        for sentence in re.split(r"(?<=[.!?])\s+", para.strip()):
            if sentence.endswith("?"):
                out.append(sentence)
    return " ".join(out) or "none"


def names_in(question, tour):
    """What the question names in backticks, and whether that is a stop of the tour (by its node's name) or a block (by title)."""
    found = []
    stops = tour.get("stops", [])
    for token in re.findall(r"`([^`]+)`", question):
        if token.startswith("vnoc "):
            continue
        hit = [s["id"] for s in stops if s["name"].split(".")[-1] == token.split(".")[-1]]
        found.append(f"{token} ({'the stop ' + hit[0] if hit else 'not a stop of the tour'})")
    for s in stops:
        for b in s.get("blocks", []):
            if b.get("title") and b["title"].lower() in question.lower():
                found.append(f"{b['title']} (block {b['id']})")
    return found


def compare():
    rows = []
    for d in sorted(OUT.glob(PATTERN)):
        f = d / "summary.json"
        if f.exists():
            rows.append(json.loads(f.read_text()))
    head = ("| run | stops | top | most children | depth | s to start | s to first stop | total s | tool calls | refusals | planned stop read elsewhere | "
            "full question at the end | stops the question names | follow-up: same tour | verdict |\n" + "|" + "---|" * 15 + "\n")
    body, ends = "", ""
    for r in rows:
        d = OUT / r["run"]
        try:
            tour = json.loads((d / "tour.json").read_text())
        except (OSError, ValueError):
            tour = {}
        q = questions_of(r["last_message"])
        ref = "; ".join(f"{k} ×{v}" for k, v in r["refusals"].items()) or "none"
        moved = "; ".join(r.get("moved", [])) or ("no" if r.get("planned_written") else "no plan")
        names = "; ".join(names_in(q, tour)) or "-"
        same = "-" if "same_tour" not in r else (f"{'yes' if r['same_tour'] else 'no'} ({r['stops_before']} → {r['stops_after']} stops, tours: {len(r['tours_after'])}; "
                                                    f"new: {'; '.join(r.get('new_stops', [])) or 'none'}; changed: {', '.join(r.get('changed_stops', [])) or 'none'})")
        body += (f"| {r['run']} | {tree1.fmt(r.get('stops'))} | {tree1.fmt(r.get('top'))} | {tree1.fmt(r.get('most_children'))} | {tree1.fmt(r.get('depth'))} | "
                 f"{tree1.fmt(r['to_start'], 0)} | {tree1.fmt(r['to_first_stop'], 0)} | {tree1.fmt(r['seconds'], 0)} | {r['tool_calls']} | {ref} | {moved} | {q} | {names} | {same} | "
                 f"{r['verdict']}/{r.get('state', '-')} |\n")
        ends += f"\n### {r['run']}\n\n" + "\n".join("> " + l for l in r["last_message"].strip().splitlines()) + "\n"
    (OUT / "compare.md").write_text(f"# {TITLE}\n\nOne row a run. Counted, not judged.\n\n" + head + body + "\n## The last message of each run, in full\n" + ends)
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
            where = f"{s['path']}" + (f":{s['lines'][0]}-{s['lines'][1]}" if s.get("lines") else "")
            outlines += f"{s['number']:>2} {s['id']:<4}{'  ' * s['depth']}{s['name']}  ({where})" + (f"  <- {s['from']}" if s.get("from") else "") + "\n"
            for b in s.get("blocks", []):
                outlines += f"       {'  ' * s['depth']}- {b.get('id', '')} {b.get('title', '')}\n"
        outlines += "```\n"
        if tour["stops"]:
            outlines += f"\nFirst stop's intro:\n\n> {tour['stops'][0]['text']}\n"
    (OUT / "outlines.md").write_text("# Outlines\n" + outlines)
    say(f"wrote {OUT / 'compare.md'} and outlines.md ({len(rows)} runs)")


def main():
    a = sys.argv[1:]
    OUT.mkdir(parents=True, exist_ok=True)
    if a[:1] == ["run"] and len(a) >= 5 and a[1] in QUESTIONS and a[2] in ("old", "new") and a[3] in ("opus", "sonnet"):
        run(a[1], a[2], a[3], int(a[4]), words="--tour-words" in a)
    elif a[:1] == ["follow"] and len(a) in (2, 3):
        follow(*a[1:])
    elif a[:1] == ["compare"]:
        compare()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
