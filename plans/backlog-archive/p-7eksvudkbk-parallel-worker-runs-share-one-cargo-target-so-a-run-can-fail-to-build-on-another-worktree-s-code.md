---
id: p-7eksvudkbk
title: Parallel worker runs share one Cargo target, so a run can fail to build on another worktree's code
status: done
statusC: done
area: run-supervisor
workType: task
ceiling: execute
created: 2026-12-23
createdBy: supervisor:fgos-d4jd@fg-server2
---

# Why

On 2026-12-23 on fg-server2 phases 1 and 2 of plan 261223-0703 were built at the same time in two worktrees. The verify step of phase 2 failed with E0063, missing field `reads` in apps/fgos/src/pack_exec.rs. That field exists only in the worktree of phase 1 (packages/session-host/rust/src/permissions.rs, `pub reads`). Both run envelopes name the same target, .fgos/runtime/seat/cargo-target. The false red cost a second producer round and a second review round that changed no file. The danger also runs the other way: a check could pass on code that is not in its own worktree.

# Done when

Two worker runs that build different versions of the same crate at the same time each compile and test only the source of their own worktree. A test shows that the build of one never links an artifact built from the other. Warm build time and disk use are measured before and after.

# Notes

The exact Cargo step that let the other artifact through was not reproduced; the field, the two worktrees and the shared target path were checked. Evidence: runs unit-run-1797991304432-4c99bcd6 (phase 1) and unit-run-1797991315419-92d67916 (phase 2, producer round 2). Related: p-tcoqmfrcsw (one test helper that builds into a shared target).
