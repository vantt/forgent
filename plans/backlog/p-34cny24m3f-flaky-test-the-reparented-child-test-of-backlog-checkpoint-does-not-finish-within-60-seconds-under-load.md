---
id: p-34cny24m3f
title: "Flaky test: the reparented-child test of backlog checkpoint does not finish within 60 seconds under load"
status: proposed
area: work-item
workType: task
discoveredFrom: p-jratddrj7p
created: 2026-12-24
createdBy: lead:fgos-s2lx@fg-server
---

# Why

apps/fgos/tests/backlog_checkpoint.rs, test lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition, starts itself again as a reparented child and waits at most 60 s for it. In closing gate c-3506-1798112173351 (2026-12-24, plan 261224-0813, tip fc11d9141b) it failed with 'did not finish' and passed in the same gate's second pass. The same message is recorded in the reports of plans 261218-1217, 261218-1525 (passed alone) and 261222-1321. The gate still lists it as introduced, so it can stop the closing gate of any plan.

# Done when

The reason the child takes over 60 s under load is named and fixed, the assertion on the refused transition is unchanged, and the test passes 20 runs in a row under load.

# Notes

Cause not investigated. Same kind of gate red as p-jad2fnogoq and p-ln6kvsltgm.
