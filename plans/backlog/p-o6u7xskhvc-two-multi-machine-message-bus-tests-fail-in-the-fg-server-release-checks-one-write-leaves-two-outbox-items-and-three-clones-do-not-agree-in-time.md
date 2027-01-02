---
id: p-o6u7xskhvc
title: "Two multi-machine message-bus tests fail in the fg-server release checks: one write leaves two outbox items, and three clones do not agree in time"
status: proposed
area: verification
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-4tft@fg-server
---

# Why

Release run keeper-release-1798541189668 (fg-server, 2026-12-29 10:46Z to 12:19Z, commit 9ec6dba928) ended checks-failed with two red tests that no backlog row names, so every later release and closing gate has to explain them again. The first may be a real defect rather than load: it is a count, not a time limit.

# Done when

The cause of each failure is named with evidence. Both tests pass repeatedly on a loaded machine, and each still asserts the same behaviour as today.

# Notes

(1) apps/fgos/tests/store_link.rs:254, three_machines_hold_the_same_events_in_one_order_through_the_middle_one: assertion 'one write, one item' got 2, expected 1. The check runs after every bus is killed and the outbox was emptied once; what wrote the second item is not known. World kept at /var/tmp/r/mb-chain-2597794-0. (2) apps/fgos/tests/message_bus_world/mod.rs:120, a_second_project_stays_off_the_third_machine_and_two_clones_of_one_never_mix_numbers: 'waited too long for three clones alike'. World kept at /var/tmp/r/mb-two-518283-1. Seen once each; nobody has rerun them alone. The log is .fgos/runtime/head-tickets/keeper/keeper-release-1798541189668.log on fg-server. Other red tests of the same run have rows: p-mg74o2g2lf (ten-terms scan, 32.2 s against 30 s) and p-hmx2bqbepf (E3 census and the two dev-host tests). test/rust-host/fgctl-store-conversion.test.mjs was also killed at 601 s in the full node run.
