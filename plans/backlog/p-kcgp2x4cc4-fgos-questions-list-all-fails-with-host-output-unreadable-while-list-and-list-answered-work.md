---
id: p-kcgp2x4cc4
title: fgos questions list --all fails with host-output-unreadable while list and list --answered work
status: proposed
priority: P2
area: questions
workType: task
discoveredFrom: p-u6geosaqa2
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-19
createdBy: planner:fgos-bbfq@fg-server
---

# Why

On 2026-12-20 `fgos questions list --all` and `fgos questions list --all --json` both answer `host-output-unreadable: the host verb printed no JSON document`, while `fgos questions list` and `fgos questions list --answered` print their JSON. A head or the owner cannot read the full question history (cancelled and acked questions) through the door, which is how a renamed head's or a misfiled question is found. Likely the full list exceeds a host reply size or one stored record fails to serialize; not confirmed.

# Done when

`fgos questions list --all --json` prints the whole list on this machine's store, or refuses with a named code that says why; the owning test in apps/fgos/tests/questions_verb.rs covers the case that failed.

# Notes

Found by the planner of p-u6geosaqa2 while checking the split-out rows. Not part of that plan.
