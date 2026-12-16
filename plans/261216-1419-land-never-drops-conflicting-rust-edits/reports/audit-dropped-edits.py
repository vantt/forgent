#!/usr/bin/env python3
"""Replay every two-parent merge in a range and list hand-written files that conflicted and what the result kept.

Run it on a scratch clone (merge-tree writes objects): git clone --shared --no-checkout . <scratch>
Usage: audit-dropped-edits.py <clone> <git rev-list args...>     Output: JSON on stdout.
result_equals: the parent whose bytes the merge result has (Rust compared after rustfmt).
lost_p1 / lost_p2: non-blank lines that parent added over the merge base and the result lacks.
"""
import json, subprocess, sys

repo, rng = sys.argv[1], sys.argv[2:]
PARTIAL = {  # in land.regenerate.files, but only a block of each is generated
    "AGENTS.md", "docs/platform/component-boundary.md", "docs/platform/README.md", "docs/platform/governance.md",
    "docs/platform/system-overview/spec.md", "docs/platform/observe/spec.md", "docs/platform/workflow/spec.md",
    "docs/platform/architecture-map.md"}

def run(*a, ok=(0,)):
    p = subprocess.run(["git", "-C", repo, *a], capture_output=True)
    if p.returncode not in ok:
        raise SystemExit(f"git {a}: {p.stderr.decode()}")
    return p.stdout

def blob(commit, path):
    p = subprocess.run(["git", "-C", repo, "cat-file", "blob", f"{commit}:{path}"], capture_output=True)
    return p.stdout if p.returncode == 0 else None

def norm(data, path):
    if data is None or not path.endswith(".rs"):
        return data
    p = subprocess.run(["rustfmt", "--edition", "2021", "--emit", "stdout"], input=data, capture_output=True)
    return p.stdout if p.returncode == 0 else data

def lost(side, base, result):
    b, r = set((base or b"").splitlines()), set((result or b"").splitlines())
    return sum(1 for l in (side or b"").splitlines() if l.strip() and l not in b and l not in r)

first = set(run("rev-list", "--first-parent", "--merges", *rng).decode().split())
out, seen = [], 0
for m in run("rev-list", "--merges", "--reverse", *rng).decode().split():
    parents = run("show", "-s", "--format=%P", m).decode().split()
    if len(parents) != 2:
        print("skipped, not two parents:", m, file=sys.stderr)
        continue
    seen += 1
    fields = run("merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", *parents, ok=(0, 1)).decode("utf8", "replace").split("\0")
    paths = sorted({p for p in fields[1:] if p.endswith(".rs") or p in PARTIAL})
    if not paths:
        continue
    base = run("merge-base", *parents).decode().split()[0]
    date, subject = run("show", "-s", "--format=%cI%x00%s", m).decode().strip().split("\0")
    for p in paths:
        b, o, t, r = (norm(blob(c, p), p) for c in (base, *parents, m))
        out.append({"merge": m[:10], "trunk": m in first, "date": date, "subject": subject, "p1": parents[0][:10],
                    "p2": parents[1][:10], "path": p, "result_equals": [k for k, v in (("p1", o), ("p2", t)) if v == r],
                    "lost_p1": lost(o, b, r), "lost_p2": lost(t, b, r)})
print(json.dumps({"merges": seen, "trunk_merges": len(first), "conflicts": out}, indent=1))
