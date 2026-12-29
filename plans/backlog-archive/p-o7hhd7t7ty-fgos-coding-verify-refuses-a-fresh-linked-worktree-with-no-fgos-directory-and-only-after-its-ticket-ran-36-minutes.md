---
id: p-o7hhd7t7ty
title: fgos coding verify refuses a fresh linked worktree with no .fgos directory, and only after its ticket ran 36 minutes
status: done
statusC: done
area: verification
workType: task
created: 2026-12-26
createdBy: lead:fgos-w2ar@fg-server2
---

# Why

On 2026-12-26 on fg-server2 a lead's `fgos coding verify --base main --worktree <path>` (ticket c-11296-1798260656315) ended failed `host-output-unreadable` after 36 min 17 s with `no project here: no .fgos directory above <worktree>`. No check ran. `fgos worktree create` leaves the worktree without `.fgos`; the directory appears only when a unit runs the regenerate chain there. A worktree whose only run is `fgos run --sync` with no conflict starts no worker, so it cannot be verified.

# Done when

`fgos coding verify --worktree <path>` runs its checks in a registered linked worktree of the project that has no `.fgos` directory, with an owning test; a request that cannot find its project is refused before it waits for a run seat.

# Notes

The refusal text comes from packages/git/rust/src/invocation_root.rs. That the 36 minutes were a wait for a run seat is not proven: the ticket log holds only the start line and the refusal. Way around: run `verify.regenerate.run` in the worktree through a unit first.
