#!/usr/bin/env python3
"""Checks that one timed-out land names its step and Git command in its answer, its friction record and its metric.

Usage: check-refusal-evidence.py <record directory> <answer text>. Called by induce-land-timeout.sh.
"""
import glob
import json
import re
import sys

STEPS = "sync|fast-forward|commit|push|publish"
CALL = r"git \S.* ran out of time: prepare \d+ ms, spawn \d+ ms, run \d+ ms"
FRICTION = re.compile(rf"land refused at step ({STEPS})( \([^)]*\))? with git-timeout after \d+ ms .*; {CALL}")

records, answer = sys.argv[1], sys.argv[2]
rows = {}
for path in sorted(glob.glob(records + "/**/*.jsonl", recursive=True)):
    with open(path) as lines:
        for line in lines:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            rows[row.get("id") or line] = row

friction = [r for r in rows.values() if r.get("kind") != "fgos.land.refusal" and FRICTION.search(json.dumps(r, ensure_ascii=False))]
metric = [
    r
    for r in rows.values()
    if r.get("kind") == "fgos.land.refusal"
    and r["attrs"].get("fgos.land.refusal.code") == "git-timeout"
    and re.fullmatch(STEPS, r["attrs"].get("fgos.land.refusal.step", ""))
]
for title, found in (("Friction record", friction), ("Metric fgos.land.refusal", metric)):
    print(f"== {title}")
    print("\n".join(json.dumps(r, ensure_ascii=False) for r in found) or "none")
    print()

missing = []
if not (re.search(CALL, answer) and "[git-timeout]" in answer):
    missing.append("the answer does not name the Git command and its times")
if not re.search(r"\b(fetch|fast-forward \S+): ", answer):
    missing.append("the answer does not name the step's Git action")
if not re.search(r"^steps reached: .*\bsync\b", answer, re.M):
    missing.append("the answer has no `steps reached:` line naming the step")
if len(friction) != 1:
    missing.append(f"{len(friction)} friction records name the step and the Git command, not 1")
if len(metric) != 1:
    missing.append(f"{len(metric)} metrics name the step, not 1")
print("RESULT: not proven: " + "; ".join(missing) if missing else "RESULT: proven")
sys.exit(1 if missing else 0)
