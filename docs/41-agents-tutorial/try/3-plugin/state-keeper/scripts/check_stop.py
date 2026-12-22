#!/usr/bin/env python3
"""Stop: Claude may not stop on a task in hand without leaving a handoff note.
Exit code 2 on a Stop hook keeps Claude working, and what is printed to stderr is the reason."""
import json, sys
from state_common import read_state

event = json.load(sys.stdin)
if event.get("stop_hook_active"):                  # we already sent it back once: let it stop
    sys.exit(0)

text, status, _, note = read_state()
if text and status == "doing" and not note:
    print(
        "Before you stop: write the handoff note in STATE.md (three lines: done, next, watch out). "
        "If the check passes, also set `status: done`.",
        file=sys.stderr,
    )
    sys.exit(2)
sys.exit(0)
