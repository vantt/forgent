"""Read the slot time of every Rust-touching branch land from the answers the land tickets keep.

Usage: python3 measure-land-slot.py <main checkout>
Judges one land: the newest with a ticket whose release provably carries the transaction-only land. Then counts every
Rust-touching branch land, with or without a ticket, from the `fgos.land.attempt` records. Reads only.
"""

import json
import pathlib
import subprocess
import sys
from datetime import datetime

root = pathlib.Path(sys.argv[1])
CHANGE = "8381f776ab"  # made the land a trunk transaction only
CHANGE_ACTIVE = "2026-12-16T10:10:55"  # a release with it was active before this instant (UTC)
BAR_MS = 10_000
OUTSIDE = {"sync", "slot-wait"}
TAIL = {"release-candidate", "remove-worktree", "delete-branch", "journal-scan", "free-retained-chains", "build-result"}


def source_revision(ticket):
    """The commit the landing release was built from, None when its manifest does not record one."""
    manifest = pathlib.Path(ticket["hostBin"]).parent.parent / "manifest.json"
    try:
        return json.loads(manifest.read_text())["sourceRevision"]
    except (OSError, ValueError, KeyError):
        return None


def carries_change(revision):
    call = ["git", "-C", str(root), "merge-base", "--is-ancestor", CHANGE, revision]
    return subprocess.run(call, capture_output=True).returncode == 0


def spread(held):
    held = sorted(held)
    middle = (held[(len(held) - 1) // 2] + held[len(held) // 2]) / 2
    return (f"{len(held)} lands, {sum(h < BAR_MS for h in held)} under 10 s, "
            f"min {held[0]}, median {middle:.0f}, max {held[-1]} ms")


def seconds(instant):
    return datetime.fromisoformat(instant.replace("Z", "+00:00")).timestamp()


def every_rust_hold():
    """The hold of each landed branch that touched Rust: a record names no commit, so the commit is the one
    made while the attempt ran whose subject is `land <branch>`."""
    log = subprocess.run(["git", "-C", str(root), "log", "--format=%H %ct %s", "origin/main",
                          f"--since={CHANGE_ACTIVE}Z"], capture_output=True, text=True, check=True).stdout
    commits = [(sha, int(at), subject) for sha, at, subject in (line.split(" ", 2) for line in log.splitlines())]
    records = {}
    for path in (root / ".fgos/observe/records").glob("*.jsonl"):
        for line in path.read_text(errors="replace").splitlines():
            if '"fgos.land.attempt"' not in line:
                continue
            try:
                record = json.loads(line)
            except ValueError:
                continue
            if record.get("kind") == "fgos.land.attempt" and record["ts"] >= CHANGE_ACTIVE:
                records[record["id"]] = record
    held, unmatched = [], 0
    for record in records.values():
        hold = record["measures"].get("fgos.land.slot_held")
        if record["subject"]["id"] == "paths" or hold is None or not record["attrs"]["fgos.land.outcome"].startswith("landed"):
            continue
        start, end = int(seconds(record["ts"])), seconds(record["endTs"])
        subject = "land " + record["subject"]["id"]
        during = [sha for sha, at, name in commits if start <= at <= end and name == subject]
        if len(during) != 1:
            unmatched += 1
            continue
        names = subprocess.run(["git", "-C", str(root), "diff", "--name-only", during[0] + "^1", during[0]],
                               capture_output=True, text=True, check=True).stdout.splitlines()
        if any(name.endswith(".rs") for name in names):
            held.append(hold)
    return held, unmatched


lands = []
for path in (root / ".fgos/runtime/head-tickets").glob("*/*.json"):
    try:
        ticket = json.loads(path.read_text())
    except (OSError, ValueError):
        continue
    answer = (ticket.get("result") or {}).get("data") or {}
    if ticket.get("verb") != "land" or ticket.get("exit") != 0 or "--branch" not in ticket.get("argv", []):
        continue
    if "slotHeldMs" not in answer or answer.get("landed") is False or ticket["startedAt"] < CHANGE_ACTIVE:
        continue
    rust = sum(p.endswith(".rs") for p in answer["landedPaths"])
    if not rust:
        continue
    outside = [s["name"] for s in answer["outsideSteps"]]
    tail = [s["name"] for s in answer["tailSteps"]]
    revision = source_revision(ticket)
    lands.append({
        "startedAt": ticket["startedAt"],
        "mainSha": answer["mainSha"],
        "slotHeldMs": answer["slotHeldMs"],
        "rustFiles": rust,
        "transactionStepsOnly": set(outside) <= OUTSIDE and set(tail) <= TAIL
        and "gatesRun" not in answer and "gateMs" not in answer,
        "proven": revision is not None and carries_change(revision),
        "release": pathlib.Path(ticket["hostBin"]).parent.parent.name,
        "sourceRevision": revision,
        "outsideSteps": outside,
        "tailSteps": tail,
        "ticket": str(path.relative_to(root)),
    })

lands.sort(key=lambda land: land["startedAt"])
print("startedAt mainSha slotHeldMs rustFiles transactionStepsOnly releaseProven")
for land in lands:
    print(land["startedAt"], land["mainSha"][:10], land["slotHeldMs"], land["rustFiles"],
          land["transactionStepsOnly"], land["proven"])
if lands:
    print("with a ticket:", spread(land["slotHeldMs"] for land in lands))
every, unmatched = every_rust_hold()
if every:
    print("every land:", spread(every), f"({unmatched} branch lands left out: no single commit matched)")
judged = [land for land in lands if land["proven"]]
if not judged:
    sys.exit("no land to judge: no ticket whose release provably carries the change")
print("judged:", json.dumps(judged[-1], indent=2))
print("steps:", "transaction steps only" if judged[-1]["transactionStepsOnly"] else "NOT transaction steps only")
print("AC1-live:", "met" if judged[-1]["slotHeldMs"] < BAR_MS and judged[-1]["transactionStepsOnly"] else "NOT met")
