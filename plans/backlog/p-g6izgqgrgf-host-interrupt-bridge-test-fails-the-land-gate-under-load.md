---
id: p-g6izgqgrgf
title: Host-interrupt bridge test fails the land gate under load
status: proposed
priority: P2
area: host-surface
created: 2026-12-09
createdBy: supervisor:fgos-sxwm@fg-server2
---

# Why

an_interrupt_of_the_host_ends_the_bridge_child_and_everything_it_started (apps/fgos/tests/cli_tests.rs:3811) fails the land gate with 'the host did not end after the interrupt' (30 s) at load about 10. Run alone it passes in 2.4 s, twice.

# Done when

The 30 s wait is derived from the load or the test no longer depends on doctor speed, and the gate stops failing on it.

# Notes

Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab).
