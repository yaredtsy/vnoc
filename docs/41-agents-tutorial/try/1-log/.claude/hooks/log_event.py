#!/usr/bin/env python3
"""Write one line per hook event to .claude/hook-log.txt. It prints nothing: on some
events (SessionStart, UserPromptSubmit) whatever a hook prints is put in front of Claude."""
import json, os, sys, time

event = json.load(sys.stdin)                      # Claude Code sends the event as JSON on stdin
name = event.get("hook_event_name", "?")
tool = event.get("tool_name", "")
tin = event.get("tool_input") or {}
detail = (
    tin.get("file_path") or tin.get("command")    # which file, or which shell command
    or event.get("source")                        # SessionStart: startup, resume, clear, compact
    or (event.get("prompt") or "")[:50]           # UserPromptSubmit: the start of what you typed
    or ""
)
root = os.environ.get("CLAUDE_PROJECT_DIR", os.getcwd())
with open(os.path.join(root, ".claude", "hook-log.txt"), "a") as log:
    log.write(f"{time.strftime('%H:%M:%S')}  {name:<17} {tool:<6} {str(detail)[:70]}\n")
