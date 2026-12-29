#!/usr/bin/env python3
"""Measure the lands that followed the removal of the Iron Law refusal. Reads only; prints Markdown.

usage: python3 measure-iron-law-after.py <main checkout>
"""
import glob, json, os, re, subprocess, sys, time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
from fnmatch import fnmatch

ROOT = os.path.abspath(sys.argv[1])
HOME_STATE = os.path.expanduser("~/.local/state/fgos")
STORE = f"{HOME_STATE}/releases"
REMOVAL = "bf94bbff0a"        # the removal of the refusal, complete on main
BEFORE_REMOVAL = "f3be42cb96"  # its first-parent predecessor on main
TIP = "36251d5623"            # tip of main when fg-server2 activated the first release without the refusal
CHAIN = "ad6fed14d1^2"        # main as it stood until this merge made another branch its first parent
SIZE = 80
CODE = "iron-law-unacknowledged"
ACTIVATED = datetime.fromisoformat("2026-12-19T03:43:59+07:00").timestamp()
CLASS = ["packages/execution/rust/src/*", "packages/execution/engine/src/*", "apps/fgos/src/main.rs",
         "apps/fgos/src/wiring/backlog_door.rs", "packages/work-item/rust/src/model/transition.rs",
         "packages/workflow/rust/src/propose/classify.rs", "packages/work-item/rust/src/model/stage.rs",
         "packages/workflow/rust/src/definition/catalog.rs", "packages/distribution/rust/src/bin_cache.rs"]


def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], check=True, capture_output=True, text=True).stdout


def chain(*args):
    return git("rev-list", "--first-parent", "--reverse", *args).split()


def share(commits):
    """Commits whose first-parent diff changes a class path, and whether a test of the same crate changed too."""
    met = []
    for c in commits:
        files = git("diff", "--name-only", f"{c}^1", c).split("\n")
        hit = [f for f in files if any(fnmatch(f, p) for p in CLASS)]
        if hit:
            crates = {"/".join(f.split("/")[:2]) + "/" for f in hit}
            tested = any(f.startswith(k) and re.search(r"/tests?/|_tests?\.rs$", f) for f in files for k in crates)
            merge = len(git("rev-list", "--parents", "-1", c).split()) > 2
            met.append((c, merge, tested))
    return met


def candidates():
    skip = {"cargo-target", "git-addon", "cli-tests-addon", "doc-locate", "search-spaces", "node_modules", ".git"}
    for top in (".fgos/assignments", ".fgos/runtime"):
        for d, dirs, files in os.walk(os.path.join(ROOT, top)):
            if d == os.path.join(ROOT, ".fgos/runtime"):
                dirs[:] = [x for x in dirs if x not in ("release", "seat")]  # build trees, no transcript
            dirs[:] = [x for x in dirs if x not in skip]
            for f in files:
                if f.endswith((".jsonl", ".log", ".json", ".txt", ".md")):
                    p = os.path.join(d, f)
                    try:
                        if os.stat(p).st_mtime >= ACTIVATED:
                            yield p
                    except OSError:
                        pass


def grep(paths):
    out = subprocess.run(["grep", "-laF", "--", CODE, *paths], capture_output=True, text=True)
    return out.stdout.split("\n")[:-1], out.stderr.count("\n")


def place(path, end):
    """'inside' when the code was written before the window closed, 'after', or 'unplaced' for a person to read."""
    if os.stat(path).st_mtime <= end:
        return "inside"
    if path.endswith(".jsonl"):
        stamps = []
        for line in open(path, errors="replace"):
            if CODE in line:
                m = re.search(r'"timestamp":\s*"([^"]+)"', line)
                stamps.append(datetime.fromisoformat(m[1].replace("Z", "+00:00")).timestamp() if m else None)
        if stamps and None not in stamps:
            return "inside" if min(stamps) <= end else "after"
    m = re.search(r"unit-run-(\d{13})", path)
    return "after" if m and int(m[1]) / 1000 > end else "unplaced"


def stamp(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


def holds_code(release):
    with open(os.path.join(STORE, release, "bin/fgos"), "rb") as f:
        return CODE.encode() in f.read()


def activations():
    """This machine's activations from the removal to the window's end, each with whether its host holds the code."""
    first = int(git("log", "-1", "--format=%ct", REMOVAL)) - 2 * 86400
    rows = []
    for p in glob.glob(f"{HOME_STATE}/installs/act_*.json"):
        try:
            a = json.load(open(p))
            done = [h["timestamp"] for h in a["history"] if h["status"] == "complete"]
        except (OSError, ValueError, KeyError, TypeError):
            continue
        if done and first <= stamp(done[0]) <= end:
            try:
                held = "holds the code" if holds_code(a["artifactDigest"]) else "without the code"
            except OSError:
                held = "binary gone"
            rows.append((done[0], a["artifactDigest"][:19], held))
    return sorted(rows)


def attempts():
    """(time, branch, outcome) of every land attempt this machine recorded."""
    seen = {}
    for p in glob.glob(f"{ROOT}/.fgos/observe/records/*.jsonl"):
        for line in open(p, errors="replace"):
            if '"fgos.land.attempt"' in line:
                try:
                    r = json.loads(line)
                    seen[r["id"]] = (r["ts"], r["subject"]["id"], r["attrs"]["fgos.land.outcome"])
                except (ValueError, KeyError, TypeError):
                    continue
    return sorted(seen.values())


t0 = time.time()
print(f"machine: {os.uname().nodename}, run at {datetime.now(timezone.utc):%Y-%m-%dT%H:%M:%SZ}")
window = chain(f"{TIP}..{CHAIN}")[:SIZE]
end = int(git("log", "-1", "--format=%ct", window[-1]))
print(f"window: {len(window)} commits, {window[0][:10]} to {window[-1][:10]}, last committed "
      f"{datetime.fromtimestamp(end, timezone.utc):%Y-%m-%dT%H:%M:%SZ}")

today = chain(f"{REMOVAL}..main")
other = today[today.index(git("rev-parse", CHAIN.split("^")[0]).strip()):][:SIZE]
for name, commits in (("class met", window), ("class met, today's first-parent chain", other)):
    met = share(commits)
    print(f"{name}: {len(met)} of {len(commits)} ({100 * len(met) / len(commits):.1f} percent)")
    for c, merge, tested in met:
        print(f"  {c[:10]} {'merge' if merge else 'linear'}, test of the same crate: {'yes' if tested else 'no'}")

print("activations on this machine, two days before the removal to the window's end:")
for row in activations():
    print("  " + ", ".join(row))
every = attempts()
inside = [a for a in every if ACTIVATED <= stamp(a[0]) <= end]
print(f"land attempts recorded here in the window: {len(inside)}, {dict(Counter(a[2] for a in inside))}")
print("  of branches: " + (", ".join(sorted({f"{a[1]} {a[2]}" for a in inside if a[1] != "paths"})) or "none"))
print(f"attempts refused {CODE} in the window: {sum(a[2] == CODE for a in inside)}")
print(f"attempts refused {CODE} at any time: {[a for a in every if a[2] == CODE]}")

releases, codes = {}, []
tickets = os.path.join(ROOT, ".fgos/runtime/head-tickets")
for d, _, files in os.walk(tickets):
    for f in files:
        if not f.endswith(".json"):
            continue
        try:
            t = json.load(open(os.path.join(d, f)))
            at = datetime.fromisoformat(t["endedAt"].replace("Z", "+00:00")).timestamp()
        except (OSError, ValueError, KeyError, TypeError, AttributeError):
            continue
        if t.get("verb") == "land" and ACTIVATED <= at <= end:
            m = re.search(r"sha256:[0-9a-f]{64}", t.get("hostBin") or "")
            releases[m[0] if m else "unknown"] = releases.get(m[0] if m else "unknown", 0) + 1
            if t.get("exit") != 0:
                codes.append(f"{f}: exit {t.get('exit')}")
print(f"land tickets in the window: {sum(releases.values())}, not exit 0: {len(codes)} {codes}")
for r, n in sorted(releases.items()):
    try:
        held = holds_code(r)
        print(f"  {n} by release {r[:19]}: the refusal code is {'IN' if held else 'not in'} its binary")
    except OSError as e:
        print(f"  {n} by release {r[:19]}: binary not readable ({e.strerror})")

paths = list(candidates())
chunks = [paths[i:i + 400] for i in range(0, len(paths), 400)]
with ThreadPoolExecutor(4) as pool:
    found = list(pool.map(grep, chunks))
hits = [h for f, _ in found for h in f]
placed = {"inside": [], "after": [], "unplaced": []}
for h in hits:
    placed[place(h, end)].append(os.path.relpath(h, ROOT))
print(f"transcript files searched: {len(paths)}, unreadable: {sum(e for _, e in found)}")
print(f"files holding the refusal code: written inside the window {len(placed['inside'])}, "
      f"after it {len(placed['after'])}, unplaced {len(placed['unplaced'])}")
for k in ("inside", "unplaced"):
    for h in placed[k]:
        print(f"  {k}: {h}")

for rev in (BEFORE_REMOVAL, window[-1]):
    text = git("show", f"{rev}:.fgos/config.yaml").split("    iron-law:\n")[1].split("\n    cores:")[0]
    risk = re.search(r"^      risk: (\w+)", text, re.M)[1]
    globs = [g.replace("**", "*") for g in re.findall(r"^        - (\S+)", text, re.M)]
    print(f"class iron-law at {rev[:10]}: risk {risk}, patterns {'as measured' if globs == CLASS else 'DIFFERENT'}")
changed = git("diff", "--name-only", BEFORE_REMOVAL, REMOVAL, "--", "packages/human-gate/rust/src",
              "apps/fgos/src/wiring/human_gate.rs").split()
print(f"consent sources the removal changed: {changed}")

plans = re.findall(r"^\+\+\+ b/(plans/\S+)/plan\.md\n(?:(?!^\+\+\+ ).*\n)*?\+status: done$",
                   git("diff", "--unified=0", f"{TIP}", window[-1], "--", "plans/*/plan.md"), re.M)
print(f"plans that turned done in the window: {len(plans)}")
for p in plans:
    notes = [n for n in git("ls-tree", "-r", "--name-only", "main", f"{p}/reports/").split("\n") if n]
    print(f"  {p}: {len(notes)} reports")
    for n in notes:
        print(f"    {n}")
print(f"took {time.time() - t0:.0f} s", file=sys.stderr)
