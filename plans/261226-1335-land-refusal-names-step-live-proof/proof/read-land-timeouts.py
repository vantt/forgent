#!/usr/bin/env python3
"""Lists every land that Git's time limit refused on this machine since the refusal learned to name its step.

Usage: read-land-timeouts.py <main checkout>. Reads the machine's own records and writes nothing.
"""
import datetime
import glob
import json
import os
import re
import subprocess
import sys

COMMIT = "8cbcd567ea"  # a refusal names its step and Git command
CHAIN = "checkpoint-git-timeout-leaves-pending-chain"
NEW = re.compile(
    r"land refused at step (?!prepare\b)\S+( \([^)]*\))? with git-timeout after \d+ ms .*; git .* ran out of time"
)
SUB_STEP = re.compile(r"land refused at step \S+ \([^)]*\) with ")  # only a release with the commit prints a sub-step

main = sys.argv[1]


def git(*args):
    return subprocess.run(["git", "-C", main, *args], capture_output=True, text=True)


def when(text):
    return datetime.datetime.fromisoformat(text.replace("Z", "+00:00")).astimezone(datetime.timezone.utc)


def show(at):
    return at.isoformat(timespec="seconds")


since = when(git("log", "-1", "--format=%cI", COMMIT).stdout.strip())
print("machine:", os.uname().nodename)
print("read at:", show(datetime.datetime.now(datetime.timezone.utc)))
print("commit: ", COMMIT, show(since))

state = os.path.expanduser(os.environ.get("FGOS_STATE_ROOT") or "~/.local/state/fgos")
with open(f"{main}/.fgos/installation/activation.json") as f:
    workspace = json.load(f)["workspaceId"]
activations = []
for path in glob.glob(f"{state}/installs/*.json"):
    try:
        with open(path) as f:
            record = json.load(f)
        done = [h["timestamp"] for h in record["history"] if h["status"] == "complete"]
        if record["workspaceId"] == workspace and done:
            activations.append((when(done[0]), record["artifactDigest"]))
    except (ValueError, KeyError, OSError):
        continue
activations.sort()


def holds(digest):
    """Whether the release's own binary carries the text the commit added; older manifests name no source revision."""
    try:
        with open(f"{state}/releases/{digest}/bin/fgos", "rb") as f:
            return "names step and command" if b" ran out of time: prepare " in f.read() else "old refusal"
    except OSError:
        return "release no longer on disk"


verdicts = [(at, digest, holds(digest)) for at, digest in activations if at >= since]
print(f"\nactivations here: {len(activations)}; the last before the commit and every one after it:")
for at, digest, verdict in [(a, d, holds(d)) for a, d in activations if a < since][-1:] + verdicts:
    print(" ", show(at), digest[:19], verdict)
start = next((at for at, _, verdict in verdicts if verdict == "names step and command"), None)
if start:
    days = (datetime.datetime.now(datetime.timezone.utc) - start).total_seconds() / 86400
    other = len([v for v in verdicts if v[0] >= start and v[2] != "names step and command"])
    print(f"covered: {days:.1f} days since {show(start)}; other activations since then: {other}")

rows, files, unreadable = {}, 0, 0
for path in glob.glob(f"{main}/.fgos/observe/**/*.jsonl", recursive=True):
    files += 1
    with open(path, errors="replace") as lines:
        for line in lines:
            if "land refused at step" not in line and CHAIN not in line and '"fgos.land.' not in line:
                continue
            try:
                row = json.loads(line)
                rows[row.get("id") or line] = (when(row["ts"]), row, line.strip())
            except (ValueError, KeyError, TypeError):
                unreadable += 1
ordered = sorted(rows.values(), key=lambda r: r[0])
print(f"\nrecord files: {files}; land records kept: {len(ordered)}; unreadable lines: {unreadable}")
if ordered:
    print("land records from", show(ordered[0][0]), "to", show(ordered[-1][0]))
first = next((at for at, _, line in ordered if SUB_STEP.search(line)), None)
print("first refusal in the new form (any code):", show(first) if first else "none")

after = [r for r in ordered if r[0] >= since]
timeouts = [r for r in ordered if "land refused at step" in r[2] and "with git-timeout" in r[2]]
new = [r for r in timeouts if r[0] >= since and NEW.search(r[2])]
old = [r for r in timeouts if r[0] >= since and not NEW.search(r[2])]
metrics = [
    r
    for r in after
    if r[1].get("kind") == "fgos.land.refusal" and r[1]["attrs"].get("fgos.land.refusal.code") == "git-timeout"
]
chains = [r for r in after if CHAIN in r[2]]
for title, group in (
    ("time-limit frictions of a land since the commit", new + old),
    ("time-limit metrics of a land since the commit", metrics),
    (f"{CHAIN} records since the commit", chains),
):
    print(f"\n{title}: {len(group)}")
    for at, _, line in group:
        print(" ", show(at), line[:900])

print(f"\nland attempts since the commit: {len([r for r in after if r[1].get('kind') == 'fgos.land.attempt'])}")
print(f"time-limit frictions before the commit: {len(timeouts) - len(new) - len(old)}")
print(f"time-limit frictions since: {len(new)} name a step and a Git command, {len(old)} do not")
print(f"pending-chain records since: {len(chains)}")
