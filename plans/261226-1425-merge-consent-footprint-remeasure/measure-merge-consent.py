"""Count the high commits of the 80 non-merge commits that reached main after the first activation of a release
carrying 777fcb15b7, and say for each whether its land asked the owner or ran under the approved scope.

Usage: python3 measure-merge-consent.py <main checkout>
Reads Git, `fgos gate risk`, `fgos gate show` and this machine's land records. Writes nothing.
"""

import json
import pathlib
import re
import socket
import subprocess
import sys
from collections import Counter
from datetime import datetime, timezone

root = pathlib.Path(sys.argv[1])
START = "2026-12-18T20:44:00Z"  # the first activation, on fg-server2, of a release carrying the change
END = "2026-12-19T15:20:00Z"  # just after the 80th commit reached main
BASE = "36251d562305c5d6f70df8eae234a7f2edb5faa9"  # main at START, from the reflog of origin/main on fg-server2
TIP = "141a149aadddfcd730955c3bf47e5687a3dd82cc"  # main once the 80th commit had arrived
BEFORE = "5fa6b5adef"  # main when the before-measure was taken; its last 80 commits replay that measure


def run(*argv, stdin=None):
    return subprocess.run(argv, cwd=root, input=stdin, capture_output=True, text=True, check=True).stdout


def commits(*revs):
    """Each non-merge commit in arrival order: its subject, the paths it writes, whether it deletes a file."""
    found, current = {}, None
    shas = run("git", "rev-list", "--no-merges", "--reverse", "--topo-order", *revs).split()
    for line in run("git", "show", "--no-renames", "--name-status", "--format=@%H %s", *shas).splitlines():
        if line.startswith("@"):
            sha, subject = line[1:].split(" ", 1)
            current = found[sha] = {"subject": subject, "paths": [], "deletes": False}
        elif line:
            status, path = line.split("\t", 1)
            current["paths"].append(path)
            current["deletes"] |= status == "D"
    return found


def high_paths(found):
    """The paths of a high class, by the gate's own rule."""
    paths = sorted({p for c in found.values() for p in c["paths"]})
    answer = json.loads(run("fgos", "gate", "risk", "--paths", "-", "--json", stdin=json.dumps(paths)))
    classes = answer["data"]["matched"]
    return {m["path"]: m["class"] for m in classes}


def instant(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


def summary(name, found, high):
    hot = [c for c in found.values() if any(p in high for p in c["paths"])]
    files = {p for c in hot for p in c["paths"] if p in high}
    only_deletes = sum(c["deletes"] and not any(p in high for p in c["paths"]) for c in found.values())
    print(f"{name}: {len(hot)} of {len(found)} non-merge commits high, {len(files)} high files; "
          f"{only_deletes} more only delete a file (not counted, as before)")


summary("before", *(lambda c: (c, high_paths(c)))(commits("-80", BEFORE)))
window = commits(f"{BASE}..{TIP}")
high = high_paths(window)
summary("window", window, high)

grants = [
    {"ref": s["ref"], "at": g["at"], "source": g["source"], "ask": g.get("askId"),
     "scope": next((r for r in g.get("reasons") or [] if r.startswith("approved-scope:")), None)}
    for s in json.loads(run("fgos", "gate", "show", "--json"))["data"]["subjects"] if s["kind"] == "merge"
    for g in s["grants"] if g["frame"]["riskClass"] == "high" and g["at"] >= START
]
merges = Counter()  # every branch land of the window, high or not
lands = {}  # commit -> (branch, instant of the land merge) of the first land merge that brought it to main
for line in run("git", "log", "--merges", "--reverse", "--format=%H %ct %s", f"{BASE}..{TIP}").splitlines():
    sha, at, subject = line.split(" ", 2)
    if subject.startswith("land "):
        merges[subject[len("land "):]] += 1
        for commit in run("git", "rev-list", f"{sha}^1..{sha}^2").split():
            lands.setdefault(commit, (subject[len("land "):], int(at)))

print("\n| # | commit | classes | land | consent |\n|---|---|---|---|---|")
asked, scoped, unknown = set(), set(), 0
for number, (sha, commit) in enumerate(window.items(), 1):
    classes = sorted({high[p] for p in commit["paths"] if p in high})
    if not classes:
        continue
    branch, at = lands.get(sha, (None, 0))
    ref = "work:" + re.sub(r"[^A-Za-z0-9._-]", "-", branch or "")
    grant = next((g for g in reversed(sorted(grants, key=lambda g: g["at"]))
                  if branch and g["ref"] == ref and at - 86400 < instant(g["at"]) <= at), None)
    if grant is None:
        consent, unknown = "no record", unknown + 1
    elif grant["scope"]:
        consent = grant["scope"]
        scoped.add(branch)
    else:
        consent = f"asked, {grant['ask']}"
        asked.add(branch)
    print(f"| {number} | {sha[:10]} | {', '.join(classes)} | {branch or 'no land merge'} | {consent} |")
print(f"\nwindow lands: {len(asked)} asked, {len(scoped)} ran under approved-scope; "
      f"{unknown} high commits have no consent record")

print(f"all branch lands in the window: {sum(merges.values())}, so {len(asked)} of {sum(merges.values())} asked; "
      + ", ".join(f"{branch} x{n}" for branch, n in merges.items()))

print(f"\nbranch land attempts recorded on {socket.gethostname()} in the window:")
seen = {}
for path in (root / ".fgos/observe/records").glob("*.jsonl"):
    for line in path.read_text(errors="replace").splitlines():
        if '"fgos.land.attempt"' in line:
            try:
                record = json.loads(line)
            except ValueError:
                continue
            if record.get("kind") == "fgos.land.attempt" and START <= record["ts"] < END:
                seen[record["id"]] = record
for record in sorted(seen.values(), key=lambda r: r["ts"]):
    if record["subject"]["id"] != "paths":
        print(record["ts"], record["subject"]["id"], record["attrs"]["fgos.land.outcome"])

now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%MZ")
by = Counter("approved-scope" if g["scope"] else "asked" for g in grants)
branches = {k: len({g["ref"] for g in grants if bool(g["scope"]) == (k == "approved-scope")}) for k in by}
first = min((g["at"] for g in grants if g["scope"]), default="never")
print(f"\nhigh merge consents granted since the activation, to {now}: {by['asked']} by the owner ({branches.get('asked', 0)} branches), "
      f"{by['approved-scope']} by approved-scope ({branches.get('approved-scope', 0)} branches), the first at {first}")
