---
id: p-3k2y4ommph
title: Measure live, 24 hours after the release that carries it, that the keeper raises nothing for driven or failed case steps
status: proposed
area: supervision
workType: task
discoveredFrom: p-7ow6cecyge
notBefore: 2026-12-29T02:00:00Z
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

Measured 2026-12-25 13:05 on fg-server by the supervisor. The first release carrying 0ae6985637 there (commit 57a9e31af3, artifact 11b53618d376) was active by 2026-12-23 22:43 +07; the window is the 24 hours after that.
- Raises for a wf-run-* subject: 0 needs-missing and 0 round-cap found. Source: the supervisor's wake verdicts, not the event store itself. The last ones, at 21:20 and 22:44, came from the release before it. Round-cap raises in the window were for discovery items and shapers, not wf-run-* subjects.
- runs.log: 607 playbook-case-admits-via-proposer-only lines in all, the last at line 609 of 2954. The next line was written after 2026-12-24 00:51 +07. The log has no timestamps, so a refusal between 22:43 and 00:51 is not excluded.
- fg-server2: not measured; asked of lead:SUPERVISOR there. The row stays open for it.
Read again 2026-12-27 13:02 +07 on fg-server: runs.log has 17924 lines and still 607 playbook-case-admits-via-proposer-only lines, the last at line 609, so none was added since the 2026-12-25 reading. fg-server2 is still not measured.
