"""What the three hooks share: where STATE.md is, and how to read it."""
import os, re

ROOT = os.environ.get("CLAUDE_PROJECT_DIR", os.getcwd())
STATE = os.path.join(ROOT, "STATE.md")


def read_state():
    """Returns (text, status, allowed files, handoff note). All empty when there is no STATE.md."""
    if not os.path.exists(STATE):
        return "", "", [], ""
    text = open(STATE).read()
    status = (re.search(r"^status:\s*(\S+)", text, re.M) or [None, ""])[1]
    files = (re.search(r"^Files you may change:\s*(.+)$", text, re.M) or [None, ""])[1]
    allowed = [f.strip() for f in files.split(",") if f.strip()]
    note = text.split("## Handoff note", 1)[1].strip() if "## Handoff note" in text else ""
    if note.startswith("(nothing yet)"):
        note = ""
    return text, status, allowed, note
