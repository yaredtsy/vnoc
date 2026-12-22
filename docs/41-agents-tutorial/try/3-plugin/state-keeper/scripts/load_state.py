#!/usr/bin/env python3
"""SessionStart: put the task in front of Claude. Plain text printed by a SessionStart
hook is added to Claude's context, so a new session starts from the state, not from memory."""
import sys
from state_common import read_state

text, status, _, _ = read_state()
if text and status != "done":
    print("You have a task in hand. This is STATE.md, the only record of it:\n")
    print(text)
    print("\nStart from the handoff note if there is one. Change only the files it lists.")
sys.exit(0)
