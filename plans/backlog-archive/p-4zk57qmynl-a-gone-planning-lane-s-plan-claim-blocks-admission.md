---
id: p-4zk57qmynl
title: A gone planning lane's plan claim blocks admission
status: done
statusC: done
priority: P2
area: supervision
workType: task
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-18
createdBy: supervisor:fgos-qbkc@fg-server2
---

# Why

Planners started as hand lanes (lead:S6A, lead:S6B) claim the plan they write. When the lane is gone, the claim stays on origin and the admission door refuses the ready plan with admission-claim-refused:held-claimed:lead:S6x until the supervisor releases the claim by hand. This happened twice on 2026-12-19 (plans 261219-0124-macos-holder-lock-driver and 261219-0244-macos-event-store-writes).

# Done when

A plan whose claim holder has no live session on its own machine is admitted without a manual release, or the planner releases or advances its claim when it hands the plan to ready.

# Notes

Evidence: .fgos/observe/records supervisor.wake rows with admission-claim-refused:held-claimed:lead:S6A at 2026-12-18T19:35Z and 19:39Z; released by the supervisor with fgos backlog claim --release.
