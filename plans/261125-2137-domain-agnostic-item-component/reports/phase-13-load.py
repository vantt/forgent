#!/usr/bin/env python3
"""Phase 13 initial load of the work item record (plan 261125-2137, phase-13-initial-load-and-frozen-import.md).

Run from the main checkout of forgent, from a shell whose identity may call `fgos backlog import|set|claim|add`
(heads hold only `add` until phase 11 lands its grant row):

    python3 plans/261125-2137-domain-agnostic-item-component/reports/phase-13-load.py rows
    python3 plans/261125-2137-domain-agnostic-item-component/reports/phase-13-load.py artifacts

`rows` runs steps 1, 4 and 5 (backlog rows only); `artifacts` runs steps 2 and 3 (plan and discussion facts and
claims). Run `artifacts` only on a release whose land reverse load ignores claim fields a land did not change
(branch domain-agnostic-item-component/p09b): before it, a plan the record knows without a claim makes every
branch land carrying a plans/ path refuse claim-not-held.

Steps, in order:
  1. import every plans/backlog/*.md row file;
  2. set the status of every plan (plan:<dir>) and discussion (discussion:<ds-id>) from its frontmatter;
  3. claim every running plan, and every discussion a planner holds that no plan cites yet, whose host is this
     machine, for its recorded holder (others are listed for their own machine);
  4. add every open frozen Work item (reports/frozen-work-open.json) as a row, origin and tsk id in its notes;
  5. set each added row: `wontfix` with the triage reason for the close list, `parked` for keep and uncertain
     (reports/frozen-work-triage.md).

Every call is recorded in reports/phase-13-load.log.jsonl. A rerun skips each step whose key the log already holds
as done, so the script is safe to run again after a fix. A refusal is logged with its code and the run goes on;
the summary at the end counts results per step and code. Nothing is committed: the new row files are pending
files that ride the next portfolio land.
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
PLAN = os.path.join(ROOT, "plans", "261125-2137-domain-agnostic-item-component")
LOG = os.path.join(PLAN, "reports", "phase-13-load.log.jsonl")
FGOS = os.environ.get("FGOS_BIN", "fgos")
MACHINE = os.environ.get("FGOS_MACHINE", "fg-server2-jdp2bv")
SECTION_CAP = 8000  # bytes; the door caps each section at 8 KiB


def done_keys():
    keys = set()
    if os.path.exists(LOG):
        with open(LOG, encoding="utf-8") as f:
            for line in f:
                try:
                    rec = json.loads(line)
                except ValueError:
                    continue
                if rec.get("ok"):
                    keys.add(rec["key"])
    return keys


def added_ids():
    ids = {}
    if os.path.exists(LOG):
        with open(LOG, encoding="utf-8") as f:
            for line in f:
                try:
                    rec = json.loads(line)
                except ValueError:
                    continue
                if rec.get("ok") and rec["key"].startswith("add:") and rec.get("id"):
                    ids[rec["key"][4:]] = rec["id"]
    return ids


def call(key, argv, stdin=None):
    proc = subprocess.run(
        [FGOS] + argv + ["--json"], input=stdin, capture_output=True, text=True, cwd=ROOT
    )
    out = proc.stdout.strip()
    code = None
    data = None
    try:
        doc = json.loads(out) if out else {}
        data = doc.get("data", doc)
        code = doc.get("code") or (data.get("code") if isinstance(data, dict) else None)
    except ValueError:
        doc = None
    ok = proc.returncode == 0
    rec = {"key": key, "argv": argv, "ok": ok, "exit": proc.returncode}
    if not ok:
        rec["code"] = code or "exit-%d" % proc.returncode
        rec["detail"] = (proc.stderr.strip() or out)[-400:]
    if ok and isinstance(data, dict) and data.get("id"):
        rec["id"] = data["id"]
    with open(LOG, "a", encoding="utf-8") as f:
        f.write(json.dumps(rec, ensure_ascii=False) + "\n")
    return rec


def frontmatter(path):
    with open(path, encoding="utf-8") as f:
        text = f.read()
    if not text.startswith("---\n"):
        return {}
    end = text.find("\n---", 4)
    fields = {}
    for line in text[4:end].splitlines():
        m = re.match(r"^([A-Za-z][\w-]*):\s*(.*)$", line)
        if m:
            fields[m.group(1)] = m.group(2).strip().strip('"').strip("'")
    return fields


def cap(text):
    raw = text.encode("utf-8")
    if len(raw) <= SECTION_CAP:
        return text
    return raw[: SECTION_CAP - 40].decode("utf-8", "ignore") + "\n\n(truncated at import)"


def triage():
    verdicts = {}
    section = None
    with open(os.path.join(PLAN, "reports", "frozen-work-triage.md"), encoding="utf-8") as f:
        for line in f:
            h = re.match(r"^## (Close|Keep|Uncertain)\b", line)
            if h:
                section = h.group(1).lower()
                continue
            if line.startswith("## "):
                section = None
            if section and line.startswith("| ") and not line.startswith("| tsk id") and not line.startswith("|---"):
                cells = [c.strip() for c in line.strip().strip("|").split("|")]
                if len(cells) >= 4:
                    verdicts[cells[0]] = (section, cells[-1])
    return verdicts


def main():
    part = sys.argv[1] if len(sys.argv) > 1 else ""
    if part not in ("rows", "artifacts"):
        print("usage: phase-13-load.py rows|artifacts", file=sys.stderr)
        return 2
    done = done_keys()
    results = []
    others = []

    def step(key, argv, stdin=None):
        if key in done:
            return
        results.append(call(key, argv, stdin))

    if part == "rows":
        rows(step, results)
    else:
        artifacts(step, others)

    # summary
    counts = {}
    for r in results:
        k = (r["key"].split(":")[0], "ok" if r.get("ok") else r.get("code"))
        counts[k] = counts.get(k, 0) + 1
    for (kind, outcome), n in sorted(counts.items(), key=lambda x: (x[0][0], str(x[0][1]))):
        print("%-10s %-40s %d" % (kind, outcome, n))
    for addr, holder, host in others:
        print("claim on its own machine: %s holder=%s host=%s" % (addr, holder, host))
    print("log:", LOG)
    return 0 if all(r.get("ok") for r in results) else 1


def artifacts(step, others):
    # 2 and 3. plans and discussions
    plans_dir = os.path.join(ROOT, "plans")
    for name in sorted(os.listdir(plans_dir)):
        path = os.path.join(plans_dir, name, "plan.md")
        if not os.path.isfile(path):
            continue
        fm = frontmatter(path)
        if fm.get("status"):
            step("plan:" + name, ["backlog", "set", "plan:" + name, "--status", fm["status"]])
        if fm.get("status") == "running" and fm.get("lead"):
            if fm.get("host") in (None, "", MACHINE):
                step("claim:plan:" + name, ["backlog", "claim", "plan:" + name, "--holder", fm["lead"]])
            else:
                others.append(("plan:" + name, fm.get("lead"), fm.get("host")))
    # A planner claim is live only while no plan cites the discussion yet; an older `planner:` field is history.
    cited = set()
    for name in os.listdir(plans_dir):
        path = os.path.join(plans_dir, name, "plan.md")
        if os.path.isfile(path):
            with open(path, encoding="utf-8") as f:
                cited.update(re.findall(r"ds-[a-z0-9]{10}", f.read(4000)))
    disc_dir = os.path.join(plans_dir, "discussions")
    for name in sorted(os.listdir(disc_dir)):
        path = os.path.join(disc_dir, name, "DISCUSSION.md")
        if not os.path.isfile(path):
            continue
        fm = frontmatter(path)
        ds = fm.get("id") or name.split("-", 2)[0] + "-" + name.split("-", 2)[1]
        if fm.get("status"):
            step("discussion:" + ds, ["backlog", "set", "discussion:" + ds, "--status", fm["status"]])
        if fm.get("planner") and ds not in cited and fm.get("status") not in ("planned", "withdrawn", "done"):
            if fm.get("host") in (None, "", MACHINE):
                step("claim:discussion:" + ds, ["backlog", "claim", "discussion:" + ds, "--holder", fm["planner"]])
            else:
                others.append(("discussion:" + ds, fm.get("planner"), fm.get("host")))


def rows(step, results):
    # 1. row files
    backlog = os.path.join(ROOT, "plans", "backlog")
    for name in sorted(os.listdir(backlog)):
        if name.endswith(".md"):
            step("import:" + name, ["backlog", "import", os.path.join("plans", "backlog", name)])

    # 4. frozen items
    with open(os.path.join(PLAN, "reports", "frozen-work-open.json"), encoding="utf-8") as f:
        frozen = json.load(f)
    for item in frozen:
        tsk = item["id"]
        notes = "origin: work-store\ntsk: %s\nold status: %s\nkind: %s\ndeps: %s\nrefs: %s" % (
            tsk, item.get("status"), item.get("kind"), ", ".join(item.get("deps") or []) or "none",
            ", ".join(str(r) for r in (item.get("refs") or [])) or "none")
        row = {
            "title": item["title"].replace("\n", " ")[:200],
            "why": cap((item.get("description") or item["title"]).strip()),
            "doneWhen": "Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).",
            "notes": notes,
            "area": "unplaced",
            "priority": "P3",
        }
        step("add:" + tsk, ["backlog", "add", "--input", "-"], json.dumps(row, ensure_ascii=False))

    # 5. triage verdicts
    ids = added_ids()
    verdicts = triage()
    for tsk, (verdict, reason) in sorted(verdicts.items()):
        pid = ids.get(tsk)
        if not pid:
            results.append({"key": "verdict:" + tsk, "ok": False, "code": "not-added"})
            continue
        if verdict == "close":
            step("verdict:" + tsk, ["backlog", "set", pid, "--status", "wontfix", "--reason", reason[:500]])
        else:
            step("verdict:" + tsk, ["backlog", "set", pid, "--status", "parked",
                                    "--reason", "frozen Work item, triage: %s" % verdict])


if __name__ == "__main__":
    sys.exit(main())
