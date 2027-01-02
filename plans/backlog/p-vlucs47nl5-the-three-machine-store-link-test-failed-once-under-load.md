---
id: p-vlucs47nl5
title: The three-machine store link test failed once under load
status: proposed
area: store
workType: bug
created: 2026-12-29
createdBy: agent:claude-i7q6@fg-server2
---

# Why

store_link::three_machines_hold_the_same_events_in_one_order_through_the_middle_one failed once on 2026-12-29 at high load on fg-server2 ('one write, one item', left 2, right 1) and passed when rerun. The assertion is a count, not a time limit, so it may be a real ordering or duplication fault.

# Done when

The cause of the second item is proven and either fixed or the test is made independent of load.

# Notes

Seen while auditing plan closes.
