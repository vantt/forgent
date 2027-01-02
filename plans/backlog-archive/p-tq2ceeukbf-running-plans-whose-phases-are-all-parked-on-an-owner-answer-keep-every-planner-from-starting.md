---
id: p-tq2ceeukbf
title: Running plans whose phases are all parked on an owner answer keep every planner from starting
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-szzm@fg-server
---

# Why

The keeper starts a planner only while the running plans on the machine plus the live planners are below min(supervisor.maxLeads, 2). lead_load (packages/supervision/rust/src/supervisor.rs) counts every plan with status running, also one whose remaining phases are all parked. On fg-server on 2026-12-25 at 08:42, three running plans (261224-0737, 261224-0746, 261224-0813) were each parked on an owner answer about the number of agent runs, no planner was live, and the keeper held 156 planner records at-cap while one of four worker lanes was in use. The owner questions say that no other work waits on them, so the owner cannot see this cost.

# Done when

Either a running plan whose remaining phases are all parked no longer takes a place in the planner cap, or the owner question that parks such a plan states that it holds planner starts; the choice is recorded in the supervision spec and its owning proof covers a machine with only parked running plans.

# Notes

Found by the supervisor wake of 2026-12-25 08:40. A planner that waits for the owner already leaves this cap (supervision spec, Planner cap and seats). Related archived row: p-pv7ha3l5ss.
