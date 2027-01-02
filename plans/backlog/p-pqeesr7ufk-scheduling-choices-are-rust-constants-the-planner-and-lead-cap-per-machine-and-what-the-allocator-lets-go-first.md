---
id: p-pqeesr7ufk
title: "Scheduling choices are Rust constants: the planner-and-lead cap per machine and what the allocator lets go first"
status: proposed
area: supervision
workType: task
created: 2026-12-28
createdBy: agent:claude-o66y@fg-server2
---

# Why

PLAN_CAP = 2 (planners and leads together per machine, an owner order of 2026-12-01) is a constant in packages/supervision/rust/src/standing_order_source.rs on main, and the allocator of plan 261226-1826-allocator-ledger-and-board reuses it, so changing the cap needs a code change and a release. The same holds for RECALL_SECS = 86_400 (packages/supervision/rust/src/allocator/holds.rs on that branch), how often a hold with no end is recalled to the owner. On that plan branch the order of work also has choices written in code: fast-lane plans go first, two kinds of item pass the queue limits, and a place request lasts PLACE_REQUEST_SECS = 1800. Values and order the owner tunes belong in configuration; code keeps only the guards (one phase never on two machines).

# Done when

The planner-and-lead cap per machine and the recall interval of a hold are read from configuration, with today's values (2 and one day) as the defaults. Each scheduling choice named above is either read from configuration or has a recorded reason to stay in code. The claim and no-double-start guards stay in code.

# Notes

Do this after plan 261226-1826 lands: its lead is working on those files. Not checked: whether the design's default policies (value order, machine choice) can already be replaced by configuration.
