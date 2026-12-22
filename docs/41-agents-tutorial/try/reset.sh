#!/bin/sh
# Put the toy projects back as they were at the start. Run it from anywhere:  sh try/reset.sh
HERE="$(cd "$(dirname "$0")" && pwd)"
for P in "$HERE/2-state" "$HERE/3-plugin/project"; do
  mkdir -p "$P/src" "$P/tests"
  printf 'def greet(name):\n    return f"Hello, {name}!"\n' > "$P/src/greet.py"
  cat > "$P/tests/test_greet.py" <<'PY'
import sys, unittest
sys.path.insert(0, "src")
import greet


class GreetTest(unittest.TestCase):
    def test_greet(self):
        self.assertEqual(greet.greet("Ann"), "Hello, Ann!")


if __name__ == "__main__":
    unittest.main()
PY
  cat > "$P/STATE.md" <<'MD'
# Task in hand

status: doing
Task: add a function `shout(name)` to src/greet.py that returns the greeting in capital letters ("HELLO, ANN!"), and a test for it.
Files you may change: src/greet.py, tests/test_greet.py
Check: python3 -m unittest discover -s tests

## Handoff note
(nothing yet)
MD
  find "$P" -name __pycache__ -type d -exec rm -rf {} + 2>/dev/null
  rm -f "$P/README.md" "$P/NOTES.txt"
done
printf 'def hello(name):\n    return f"Hello, {name}!"\n' > "$HERE/1-log/hello.py"
rm -f "$HERE/1-log/.claude/hook-log.txt"
echo "the toy projects are back at the start"
