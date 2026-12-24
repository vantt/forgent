---
id: p-g6izgqgrgf
title: A land started from a background shell job ignores SIGINT in its gate children, so the host-interrupt bridge test fails the gate
status: wontfix
statusC: dropped
priority: P2
area: host-surface
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-sxwm@fg-server2
---

# Why

an_interrupt_of_the_host_ends_the_bridge_child_and_everything_it_started (apps/fgos/tests/cli_tests.rs:3811) fails the land gate with 'the host did not end after the interrupt' (30 s). Run alone it passes in 2.4 s, twice. It failed three land gates in a row on 2026-12-09 and looked like a load flake, until it was reproduced with `( cargo test ... & ); wait`. Cause: a land started from a background shell job (`cmd &`) hands its gate children SIGINT set to ignored, because the gate inherits the caller's signal dispositions.

# Done when

The land door and the gate runner reset SIGINT and SIGQUIT to default for every gate child (or the test sets its own disposition), and one proof shows that a land started in the background passes this test.

# Notes

Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab). Draft items 2 (load flake) and 7 (SIGINT ignored from a background job) of .fgos/runtime/tmp/supervisor-backlog-drafts-261209.md merged into this row on the owner's order (handoff 644c858493f69070): item 7 is the cause of item 2.
