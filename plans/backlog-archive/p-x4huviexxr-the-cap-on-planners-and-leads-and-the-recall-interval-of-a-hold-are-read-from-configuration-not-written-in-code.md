---
id: p-x4huviexxr
title: The cap on planners and leads and the recall interval of a hold are read from configuration, not written in code
status: wontfix
statusC: dropped
area: supervision
workType: task
mergedInto: p-pqeesr7ufk
created: 2027-01-01
createdBy: lead:fgos-z5e7@fg-server2
---

# Why

Two numbers the owner tunes are constants in the allocator: `PLAN_CAP = 2` (packages/supervision/rust/src/allocator/limits.rs, also read by apps/fgos/src/wiring/supervision.rs) and `RECALL_SECS = 86_400` (packages/supervision/rust/src/allocator/holds.rs). By the instruction `process-outside-code`, a value the organisation tunes belongs in configuration; today changing either one needs a code change and a release.

# Done when

Both values are config keys declared in core/config-standard and core/config-schema, with today's values (2 and one day) as defaults. The allocator core receives them as input and no constant of either is left in code. A test shows that a changed value changes the decision, for each of the two.

# Notes

Found while delivering plan 261226-1826-allocator-ledger-and-board; left out of that plan because it adds config keys. Start after that plan is on main: the allocator files are only on its branch until then.
