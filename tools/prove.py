#!/usr/bin/env python3
"""Shows that each test means something (RULES.md, "Proving tests, the lighter way").

For every break in breaks/breaks.txt: put the break into the code, run the
one test it names, and put the code back. A test that goes red is proven.

  RED       the test caught the break
  SURVIVED  the test passed with the break in: the test means nothing yet
  BROKEN    the break did not compile, or its test did not run: fix the break
"""

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
KEYS = ("file", "find", "put", "test")
# The longest one test may take with its break in, in seconds.
LONGEST = 180


def read_breaks():
    breaks = []
    for number, block in enumerate((ROOT / "breaks/breaks.txt").read_text().split("\n\n")):
        lines = [line for line in block.splitlines() if line and not line.startswith("#")]
        if not lines:
            continue
        entry = {}
        for line in lines:
            key, _, value = line.partition(": ")
            if key not in KEYS or key in entry:
                sys.exit(f"breaks.txt, block {number + 1}: cannot read the line {line!r}")
            entry[key] = value.replace("<NL>", "\n")
        if set(entry) != set(KEYS):
            sys.exit(f"breaks.txt, block {number + 1}: needs file, find, put and test")
        breaks.append(entry)
    return breaks


def clean():
    changed = subprocess.run(
        ["git", "status", "--porcelain"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout
    return not changed.strip()


def outcome(entry):
    path = ROOT / entry["file"]
    before = path.read_text()
    if before.count(entry["find"]) != 1:
        return "BROKEN", f"the text to find occurs {before.count(entry['find'])} times"
    package, binary, name = entry["test"].split(" ")
    command = ["cargo", "test", "-p", package, "--test", binary, name, "--", "--exact"]
    lock = (ROOT / "Cargo.lock").read_text()
    path.write_text(before.replace(entry["find"], entry["put"]))
    try:
        # The wall tests read the source without building it, so a break
        # for one of them is built first: it must be code that could ship.
        built = None
        if package == "sss-walls":
            check = ["cargo", "check", "--workspace", "--all-targets"]
            built = subprocess.run(check, cwd=ROOT, capture_output=True, text=True)
        if built is not None and built.returncode != 0:
            return "BROKEN", "did not compile"
        run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=LONGEST)
    except subprocess.TimeoutExpired:
        return "BROKEN", f"the test did not finish in {LONGEST} seconds"
    finally:
        path.write_text(before)
        (ROOT / "Cargo.lock").write_text(lock)
    said = run.stdout + run.stderr
    if "could not compile" in said:
        return "BROKEN", "did not compile"
    if f"test {name} ... FAILED" in said:
        return "RED", ""
    if f"test {name} ... ok" in said:
        return "SURVIVED", ""
    return "BROKEN", "the test did not run"


def main():
    words = sys.argv[1:]
    if not clean():
        sys.exit("prove: there are uncommitted changes. Commit first, so nothing can be lost.")
    breaks = [b for b in read_breaks() if all(w in b["test"] + b["file"] for w in words)]
    if not breaks:
        sys.exit(f"prove: no break matches {' '.join(words)!r}")
    counts = {"RED": 0, "SURVIVED": 0, "BROKEN": 0}
    for number, entry in enumerate(breaks, 1):
        result, note = outcome(entry)
        counts[result] += 1
        name = entry["test"].split(" ")[2]
        print(f"{number:3}/{len(breaks)} {result:8} {name}  [{entry['find'][:40]}] {note}", flush=True)
    if not clean():
        sys.exit("prove: a file was not put back. Run: git checkout -- .")
    print(f"\n{counts['RED']} red, {counts['SURVIVED']} survived, {counts['BROKEN']} broken")
    sys.exit(0 if counts["RED"] == len(breaks) else 1)


main()
