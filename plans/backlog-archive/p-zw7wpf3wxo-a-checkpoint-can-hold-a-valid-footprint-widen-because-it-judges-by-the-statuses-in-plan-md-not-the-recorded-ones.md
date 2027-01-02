---
id: p-zw7wpf3wxo
title: A checkpoint can hold a valid footprint widen because it judges by the statuses in plan.md, not the recorded ones
status: done
statusC: done
priority: P3
area: supervision
workType: task
discoveredFrom: p-7qnyzwo3wa
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-gloi@fg-server2
---

# Why

The widen door judges a widen with the plan and phase statuses of the work-item record (plan_on_record in run_widen). fgos backlog checkpoint calls the same judge, widen_refusal, with the statuses written in plan.md. When a phase is recorded done but not yet rendered, the door accepts a path that phase also lists in the same wave, and the next checkpoint holds the widen as widen-breaks-plan and tells the lead to withdraw it, although it is valid. The checkpoint after that applies it, so nothing is lost, but the warning gives wrong advice.

# Done when

The checkpoint judges a pending widen with the same recorded phase statuses as the widen door, and a test in apps/fgos/tests/backlog_checkpoint.rs shows a widen that shares a path with a phase recorded done but still unfinished in plan.md landing in the first checkpoint. The limit sentence in section 4.2 of docs/platform/supervision/spec.md is removed.

# Notes

Found by reading the code while leading plan 261216-1927-withdraw-a-pending-footprint-widen; not seen live. The checkpoint reaches the record only through CheckpointPort, which has no phase statuses today.
