#!/usr/bin/env python3
"""Counts the `fgos coding verify` records and the friction made since plan 261218-1525's fixes landed.

Usage: measure-land-gate-causes.py <main checkout>. Reads only; takes a few seconds.
"""
import collections, datetime, glob, json, os, platform, re, subprocess, sys

MAIN = os.path.abspath(sys.argv[1])
RUNTIME = os.path.join(MAIN, ".fgos/runtime")
LAST_FIX = "90c20c1c6e"                  # the last commit that carried one of the fixes
SINCE = "2026-12-18T21:25:24"            # its commit time in UTC: 2026-12-19 04:25 local (D2)
CLASSES = ("test-flake-under-load", "verify-addon-digest-race")
NEAR = re.compile(r"flak|under-load|digest|addon")
CAUSES = {                                # what a log line of each fixed cause looks like
    "text file busy": re.compile(r"Text file busy|ExecutableFileBusy|ETXTBSY"),
    "mailbox_body state root": re.compile(r"mailbox_body::\S+ \.\.\. FAILED"),
    "addon digest race": re.compile(r"git-addon-unavailable: digest mismatch"),
}


def git(*args):
    return subprocess.run(["git", "-C", MAIN, *args], capture_output=True, text=True)


def has_fix(head):
    return {0: "yes", 1: "NO"}.get(git("merge-base", "--is-ancestor", LAST_FIX, head).returncode, "unknown")


def load(path):
    try:
        with open(path) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


records = [r for r in map(load, glob.glob(f"{RUNTIME}/coding/verify/*/*.json")) if r and r["at"] >= SINCE]
records.sort(key=lambda r: r["at"])

runs = collections.defaultdict(list)      # one line per `fgos coding test run`, by commit
if os.path.exists(f"{RUNTIME}/test-affected-runs.jsonl"):
    with open(f"{RUNTIME}/test-affected-runs.jsonl") as f:
        for line in f:
            try:
                run = json.loads(line)
                runs[run["sha"]].append(run)
            except (ValueError, KeyError):
                pass

tickets = set()                           # the commits whose verify call left a ticket
logs = set()                              # the logs of the verify calls in the window, refused ones included
for path in glob.glob(f"{RUNTIME}/head-tickets/*/*.json"):
    ticket = load(path)
    if ticket and ticket.get("verb") == "coding verify" and ticket["startedAt"] >= SINCE:
        log = path[:-5] + ".log"
        if os.path.exists(log):
            logs.add(log)
            tickets.add((ticket.get("result") or {}).get("head"))


def run_of(record):
    before = [r for r in runs[record["head"]] if r["at"] <= record["at"]]
    return max(before, key=lambda r: r["at"]) if before else None


def judge(record):
    """Did the failing tests fail again when the test run ran them once more, alone?

    A side whose rerun passed counts as green, so a record is red only through a side that failed again or was not rerun.
    """
    run = run_of(record)
    if not run:
        return "cannot tell: no test-run line", []
    sides = [(run.get("nodeStatus"), run.get("rerun")), (run.get("cargoStatus"), run.get("cargoRerun"))]
    reruns = [again for _, again in sides if again]
    flaky = {n for x in reruns for n in x.get("flaky", [])}
    names = [n for x in reruns for n in x.get("files", x.get("targets", []))]
    label = [n + (" (passed alone)" if n in flaky else "") for n in names]
    label += [n + " (not rerun)" for n in run.get("cargoFailedTargets") or [] if n not in names]
    if any(status and again and again["status"] for status, again in sides):
        return "fails alone too", label
    return "cannot tell: nothing that stayed red was rerun", label

print(f"machine: {platform.node()}")
print(f"run at: {datetime.datetime.now(datetime.timezone.utc):%Y-%m-%dT%H:%M:%SZ}; window opens: {SINCE}Z")
red = [(r, [c["name"] for c in r["checks"] if c["exit"] != 0]) for r in records if not r["passed"]]
at_tests = [r for r, names in red if "tests" in names]
total = len(records)
ratio = f"{100 * len(at_tests) / total:.0f}%" if total else "none"
print(f"verify records: {total}, green {total - len(red)}, red at tests {len(at_tests)} ({ratio}), "
      f"red elsewhere {len(red) - len(at_tests)}   [baseline: 8, green 2, red at tests 5 (62%), red elsewhere 1]")

print("\nred at tests, one line each:")
verdicts = collections.Counter()
for r in at_tests:
    verdict, names = judge(r)
    verdicts[verdict.split(":")[0]] += 1
    log = "yes" if r["head"] in tickets else "no"
    print(f"- {r['at'][:16]} {r['head'][:10]} has the fixes: {has_fix(r['head'])}; log kept: {log}; {verdict}")
    for name in names:
        print(f"    {name}")
print("alone: " + ", ".join(f"{k} {verdicts[k]}" for k in ("fails alone too", "cannot tell")))

saved = [(r, run_of(r)) for r in records if r["passed"]]
saved = [r for r, run in saved if run and any((run.get(k) or {}).get("flaky") for k in ("rerun", "cargoRerun"))]
print(f"green only because of the rerun alone: {len(saved)} " + " ".join(r["head"][:10] for r in saved))

print("\nthe three fixed causes, in the logs of verify calls in the window:")
hits = collections.defaultdict(list)
for log in sorted(logs):
    with open(log, errors="replace") as f:
        text = f.read()
    for cause, pattern in CAUSES.items():
        if pattern.search(text):
            hits[cause].append(os.path.relpath(log, RUNTIME))
print(f"logs read: {len(logs)}")
for cause in CAUSES:
    print(f"cause {cause}: {len(hits[cause])} {' '.join(hits[cause])}")

answer = subprocess.run(["fgos", "friction", "list", "--json"], cwd=MAIN, capture_output=True, text=True)
friction = json.loads(answer.stdout)["data"]
before = collections.Counter(e["errorClass"] for e in friction if e["ts"] < SINCE)
since = collections.Counter(e["errorClass"] for e in friction if e["ts"] >= SINCE)
print("\nfriction by errorClass:")
for name, baseline in zip(CLASSES, (2, 1)):
    known = "" if before[name] or since[name] else "; this machine has never recorded this class, so 0 shows nothing"
    print(f"friction {name}: {since[name]} since the window opened, {before[name]} before   [baseline {baseline}]{known}")
near = {k: v for k, v in sorted(since.items()) if NEAR.search(k) and k not in CLASSES}
print("near signatures: " + (", ".join(f"{k} {v}" for k, v in near.items()) or "none"))
