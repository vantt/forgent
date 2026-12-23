---
id: p-4aufio7fom
title: "2 of 4 lead-turn-ended wakes were false in 24 hours: the lead was waiting on its own tests or on an owner answer"
status: proposed
area: supervision
workType: task
discoveredFrom: p-ib5ar6pqxj
created: 2026-12-23
createdBy: lead:fgos-6l7b@fg-server
---

# Why

Plan 261219-2355-measure-supervisor-wakes-true-false measured 2026-12-22T03:25:48Z to 2026-12-23T03:25:48Z on fg-server, release digest sha256:eb6435b1..., at watcher.sessionIdleLimit 2. lead-turn-ended raised 4 wakes: 1 true, 2 false, 1 unjudged. False reasons: (1) the lead was waiting on its own background tests, whose process was still running in its target directory; (2) the lead was parked on owner question q-ldv7r454ff, which was answered in the same second, and it went on by itself. The sample is small. session-idle raised no wake. Report: plans/261219-2355-measure-supervisor-wakes-true-false/reports/wake-measure.md.

# Done when

A lead whose turn ended while its own background process still runs, or while it is parked on an owner question, raises no lead-turn-ended wake, or the row records why such a wake must stay. A re-measure over 24 hours through the door in core/watcher/README.md (Measuring wakes) reports the true, false and unjudged lead-turn-ended wakes on the release that carries the fix.

# Notes

Follow-up of p-ib5ar6pqxj, criterion 6 of the plan. No cause is fixed in that plan.
