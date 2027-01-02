---
id: p-dywwxwbbxj
title: A machine pin that stands only in a plan's own file is not shown by backlog show, and the silent-pin notice names a command that does not remove it
status: proposed
area: work-item
workType: task
discoveredFrom: p-6l2wynngvu
ceiling: plan
created: 2027-01-02
createdBy: lead:fgos-yotg@fg-server2
---

# Why

A reviewer of the allocator plan left three small faults open. A person who follows the notice runs --no-host, and the pin stays because it stands in plan.md.

# Done when

The silent-pin notice names the line in plan.md for a pin that stands there; backlog show of a bare row shows a pin that stands only in its plan's file; a render without a claim keeps a hand-written host line.

# Notes

From the review of 018c830254 (unit-run-1798714799683-d5eeeb8c), findings marked defer.
