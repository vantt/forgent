---
id: p-47pu2chrur
title: 84 of 103 judged supervisor wakes were false in 24 hours, led by question-answered (31), needs-judgement (15) and session-no-result (12)
status: proposed
area: supervision
workType: task
discoveredFrom: p-kaukxf2xwf
created: 2026-12-23
createdBy: lead:fgos-6l7b@fg-server
---

# Why

Measured 2026-12-22T03:25:48Z to 2026-12-23T03:25:48Z on fg-server, on a release that carries fix e5833f6a2e: 236 wakes, 84 false, 19 true, 133 unjudged. False causes with no row of their own: question-answered (31), the asker already had the answer or had no session to resume; session-no-result (12), the live lead was already handling the settled or replaced run; main-notes-outrun-code (4), a commit count with nothing to act on. The needs-judgement cause already has row p-7ow6cecyge. The 133 unjudged wakes have no verdict written after the wake. All reasons: plans/261219-2355-measure-supervisor-wakes-true-false/reports/wake-measure.md.

# Done when

The three causes above are fixed, or the row records why such a wake must stay. Each handled wake gets a verdict that can be matched to it. A 24-hour re-measure through the door in core/watcher/README.md (Measuring wakes) reports true, false and unjudged wakes per trigger.

# Notes

Follow-up of p-kaukxf2xwf. No cause is fixed in that plan.
