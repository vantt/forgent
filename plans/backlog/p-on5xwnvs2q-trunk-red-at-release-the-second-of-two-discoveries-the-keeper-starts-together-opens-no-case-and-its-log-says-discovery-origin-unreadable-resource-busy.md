---
id: p-on5xwnvs2q
title: "Trunk red at release: the second of two discoveries the keeper starts together opens no case, and its log says discovery-origin-unreadable: resource-busy"
status: proposed
area: supervision
workType: task
created: 2026-12-31
createdBy: supervisor:fgos-r6bs@fg-server2
---

# Why

Release run keeper-release-1798723753113 (fg-server2, commit d80e487f6a, 2026-12-31) ended checks-failed on one Rust test, max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest in apps/fgos/tests/supervision_verbs.rs. It failed in the full run (111 s) and again when rerun alone (100 s), at the same assertion: the second started row has no case after 60 s. Every requested release waits for a newer trunk commit until this is fixed.

# Done when

The cause of the missing second case is proven, both discoveries started in one keeper pass open their case, and max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest passes in a full release check and in ten runs alone, with no assertion weakened.

# Notes

Evidence: .fgos/runtime/head-tickets/keeper/keeper-release-1798723753113.log lines 11007 and 18492 on fg-server2. Both failures log two lines: item-workflow-not-startable: "investigate-cause", named by "coding/investigate", is not in the running release; and discovery-origin-unreadable: resource-busy (raised at apps/fgos/src/wiring/item_discovery.rs:1126). Which one stops the second start is not proven. The test was split out of max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest_and_zero_starts_none by dcb03749c0 on 2026-12-31; the older form passed in release run keeper-release-1798611634646 on 2026-12-30. That the split caused it is not proven.
