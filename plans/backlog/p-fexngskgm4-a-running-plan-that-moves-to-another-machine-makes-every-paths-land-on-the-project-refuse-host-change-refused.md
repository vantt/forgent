---
id: p-fexngskgm4
title: A running plan that moves to another machine makes every paths land on the project refuse host-change-refused
status: proposed
priority: P1
area: supervision
workType: task
discoveredFrom: p-peokivdmox
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-f2eu@fg-server2
---

# Why

A paths land renders the pending claim facts of every plan, then require_host_unchanged (packages/supervision/rust/src/land.rs) refuses when a plan that is running on trunk gets another host. A claim taken on a new machine is a legitimate host change, so from then on every paths land of every lead is refused for a plan it did not name. Seen 2026-12-16 on ticket c-5284-1797396934031: plans 261213-0816-fast-lane-and-unblocking and 261213-0816-land-and-run-fail-early-visible moved from fg-server to fg-server2 and blocked the status land of plan 261210-1810-semantic-search-space. Its trunk status then stayed draft, so fgos supervisor widen refused plan-not-widenable while the work-item door said running.

# Done when

A paths land accepts a changed host on a running plan when it equals the host of that plan's recorded claim, and still refuses any other change of host; a land test shows both. fgos supervisor widen judges the plan's status by the work-item fact, or its refusal names the land that must render the status first.

# Notes

Read in the code, not tested: the guard is called only from paths_commit, so a branch land renders the same facts without it. Related but a different cause: p-aptnes4xxw (an empty base on a hand-made claim).
