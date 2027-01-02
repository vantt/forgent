---
id: p-ot55kyrcmv
title: A plan drafted on one machine wakes the supervisor of another machine although its planner holds the claim on origin
status: proposed
area: supervision
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-xhwr@fg-server
---

# Why

The keeper closes a plan-drafted event when a planner for the plan, its discussion or its row is live (planner-live, supervision spec), but the planner it finds is a local one. On 2026-12-29 the supervisor on fg-server was woken twice for drafts whose planner had claimed the source on fg-server2 minutes earlier: 261229-1144-on-demand-observer (discussion ds-avdi52hegu, event 3710b3bb9120fb8d) and 261229-1405-verify-ignores-echoed-tap-lines (row p-ytwruswjbk, claimed 07:03:44Z, draft landed 07:06:40Z, event a7239c1b67582be3). Each wake is a full session that finds nothing to do.

# Done when

A draft whose source discussion or row is claimed on origin by a planner of another machine raises no supervisor wake on this machine. The machine that holds the claim still raises the event when its own planner is gone, so a draft nobody works on is still found.

# Notes

The claim was read from refs/fgos/claims/discussion/<id> on origin; fgos backlog show of the row answered claimed false for the same claim. The code of the keeper was not read, so the cause (a local-only liveness check) is inferred from the spec text and the two wakes.
