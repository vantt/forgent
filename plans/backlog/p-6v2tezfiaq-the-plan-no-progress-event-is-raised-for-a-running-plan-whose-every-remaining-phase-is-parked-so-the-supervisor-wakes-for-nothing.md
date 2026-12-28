---
id: p-6v2tezfiaq
title: The plan-no-progress event is raised for a running plan whose every remaining phase is parked, so the supervisor wakes for nothing
status: proposed
area: supervision
workType: task
created: 2026-12-26
createdBy: supervisor:fgos-kx2n@fg-server2
---

# Why

core/attention/definitions/plan-no-progress.query.json selects every plan whose latest status is running and that has no fgos.plan.activity or fgos.run.attempt record in the window. It does not look at the phases, so a plan whose remaining phases are all parked, each with its reason and lifter, is reported as stalled. The supervisor procedure says such a plan is not a stalled one and must not be restarted, so the wake can change nothing. Seen on fg-server2 on 2026-12-26: seven events with ts 11:43:42Z, all for plans whose only phase was parked. Four of them (261226-1233, 261226-1418, 261226-1419, 261226-1646) are led on this machine, so the host condition of p-glx6qi7n7v would not have stopped them.

# Done when

A running plan whose every unfinished phase is parked raises no plan-no-progress event, a running plan with at least one phase that is not parked or done still raises it when it stalls, and the owning test covers both cases.

# Notes

Source: supervisor wake on fg-server2, 2026-12-26. Related: p-glx6qi7n7v is the same event for a plan another machine leads; one change to the condition may answer both. The park-lifted event already covers the moment a lifter is over. Which place applies the condition (the event record, the query or the watcher) is for the plan to choose.
