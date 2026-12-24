---
id: p-phiba5v2o4
title: A land whose gate failed leaves a pending Land operation that blocks the next land
status: done
statusC: done
priority: P1
area: git
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-sxwm@fg-server2
---

# Why

Seen 2026-12-09 14:13: after a failed gate the pending Land operation keeps a dead writer, and the next land is refused 'fast-forward main: resource-recovery-required' until someone runs fgos git recover by hand (recover freed land-3030192-1796800371202485387-11). Related: p-fkbm6ao62y (six pending operations with dead writers).

# Done when

A failed land releases its own operation, or the next land recovers a dead writer's operation itself.

# Notes

Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab).

Checked 2026-12-24 before planning: the second half of "Done when" looks already delivered, so verify first and change no code unless a gap is shown. The land catch-up settles a dead writer's pending Land chain (docs/platform/git/spec.md, "A dead writer's chain is settled by the door that meets it"; own-writer case added by commit 142e3b9045, in the release of 2026-12-23). Tests: `catch_up_settles_a_pending_land_of_a_writer_proven_dead_and_lands` and `catch_up_keeps_refusing_a_pending_land_of_a_writer_not_proven_dead` in packages/git/rust/tests/land_push_catch_up.rs. A land no longer runs a gate (plan 261215-1220), so the "after a failed gate" trigger is gone. To confirm: a land that fails for any other reason leaves nothing the next land cannot settle.
