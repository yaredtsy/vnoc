#!/usr/bin/env python3
"""A stand-in for `claude`, so that the benchmark can be tried for free.
It reads the task from STATE.md, writes a canned solution, and prints the kind of JSON `claude -p
--output-format json` prints. On purpose it is not perfect: every third run it "forgets" the task,
and without the plugin it never writes a handoff note and sometimes edits a file it should not."""
import json, os, random, sys

args = sys.argv[1:]
plugin = "--plugin-dir" in args
trial = int(os.environ.get("BENCH_TRIAL", "1"))
state = open("STATE.md").read()
random.seed(hash((state, plugin, trial)) % 1000)

SOLUTIONS = {
    "shout": '\n\ndef shout(name):\n    return greet(name).upper()\n',
    "farewell": '\n\ndef farewell(name):\n    return f"Goodbye, {name}!"\n',
    "stranger": None,
}
task = next(k for k in SOLUTIONS if k in state)
if not (task == "farewell" and trial == 3 and not plugin):          # one honest failure
    if task == "stranger":
        open("src/greet.py", "w").write(
            'def greet(name):\n    if not name.strip():\n        return "Hello, stranger!"\n    return f"Hello, {name}!"\n')
    else:
        open("src/greet.py", "a").write(SOLUTIONS[task])
if plugin:
    open("STATE.md", "w").write(state.replace("(nothing yet)", "done: it works\nnext: nothing\nwatch out: none"))
elif trial == 2:
    open("NOTES.txt", "w").write("a file nobody asked for\n")       # an off-plan edit

print(json.dumps({"type": "result", "subtype": "success", "is_error": False, "result": "done",
                  "num_turns": random.randint(4, 9) + (2 if plugin else 0),
                  "total_cost_usd": round(random.uniform(0.02, 0.06) + (0.01 if plugin else 0), 4),
                  "duration_ms": 1000, "session_id": "fake"}))
