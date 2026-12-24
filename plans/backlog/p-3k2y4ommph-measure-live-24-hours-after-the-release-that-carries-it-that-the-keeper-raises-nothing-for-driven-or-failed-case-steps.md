---
id: p-3k2y4ommph
title: Measure live, 24 hours after the release that carries it, that the keeper raises nothing for driven or failed case steps
status: proposed
area: supervision
workType: task
discoveredFrom: p-7ow6cecyge
notBefore: 2026-12-25T06:00:00Z
waitingOn: owner:supervisor
created: 2026-12-23
createdBy: lead:fgos-loy5@fg-server2
---

# Why

Plan 261222-1351-keeper-holds-driven-and-failed-cases landed on 2026-12-23 as 0ae6985637. Its criterion 7 is a live proof owned by the supervisor: it can only be measured on an activated release, and a live proof never holds the plan open.

# Done when

In the 24 hours after a release carrying 0ae6985637 is activated, the keeper raises no needs-missing and no round-cap for a wf-run-* subject other than a waiting gate, and .fgos/runtime/keeper/runs.log gains no playbook-case-admits-via-proposer-only line. Measured on fg-server and on fg-server2, with the counts written here.

# Notes

The due instant assumes a release soon after the land. If the release carrying 0ae6985637 was activated later, move it to 24 hours after that activation. Baseline, 2026-12-22 on fg-server: 96 refused starts over 8 failed Playbook runs in runs.log; on fg-server2: 34 records with none of needs, hold, waitingOn, outcome.
