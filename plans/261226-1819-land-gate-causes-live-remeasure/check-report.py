#!/usr/bin/env python3
"""Checks that the re-measure report is complete. Usage: check-report.py <report>. Exit 0 when nothing is missing."""
import re, sys

text = open(sys.argv[1]).read()
parts = re.split(r"^## (.+)$", text, flags=re.M)
sections = dict(zip(parts[1::2], parts[2::2]))
missing = [f"section {n}" for n in ("Output", "Conditions", "Red records", "Fixed causes", "What is left")
           if len(sections.get(n, "").strip()) < 40]
blocks = re.findall(r"^```\w*\n(.*?)^```", sections.get("Output", ""), flags=re.M | re.S)
first, second = (blocks + ["", ""])[:2]
for name, block in (("fg-server", first), ("fg-server2", second)):
    for line in (f"machine: {name}\n", "verify records: ", "alone: ", "logs read: ", "cause text file busy: ",
                 "cause mailbox_body state root: ", "cause addon digest race: ", "friction test-flake-under-load: ",
                 "friction verify-addon-digest-race: ", "near signatures: "):
        if not re.search("^" + re.escape(line), block, flags=re.M):
            missing.append(f"{name} output line {line.strip()!r}")
RECORD = re.compile(r"^- (20\S+ [0-9a-f]{10}) .*(?:fails alone too|cannot tell)", re.M)
unclassed = set(RECORD.findall(first)) - set(RECORD.findall(sections.get("Red records", "")))
missing += [f"class of red record {r}" for r in sorted(unclassed)]
for name in ("red at tests", "test-flake-under-load", "verify-addon-digest-race"):
    if not re.search(rf"^(?:- )?{name}: .*(?:below the baseline|not below)", sections.get("Conditions", ""), flags=re.M):
        missing.append(f"condition {name}")
print("\n".join(f"missing: {m}" for m in missing) or "report complete")
sys.exit(1 if missing else 0)
