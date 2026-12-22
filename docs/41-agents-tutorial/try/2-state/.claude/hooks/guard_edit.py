#!/usr/bin/env python3
"""PreToolUse on Edit|Write: refuse an edit to a file that is not in the task, and say why.
The reason goes to Claude, so it can change course instead of trying again."""
import json, os, sys
from state_common import ROOT, read_state

event = json.load(sys.stdin)
path = (event.get("tool_input") or {}).get("file_path", "")
_, status, allowed, _ = read_state()
rel = os.path.relpath(path, ROOT) if path else ""

if not allowed or status == "done" or rel == "STATE.md" or rel in allowed:
    sys.exit(0)                                    # nothing to say: the edit goes ahead

print(json.dumps({
    "hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": "deny",
        "permissionDecisionReason": (
            f"{rel} is not in this task. The task may change: {', '.join(allowed)}. "
            "If the task really needs this file, say so in the handoff note of STATE.md and ask the user."
        ),
    }
}))
