---
id: p-c2cvmtguog
title: A fresh land candidate rebuilds all 40 workspace crates in a warm pool slot, so the pool saves 28% and not 40%
status: wontfix
statusC: dropped
priority: P3
area: supervision
workType: task
discoveredFrom: p-e5mc27lmev
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-p77u@fg-server2
---

# Why

Criterion 15 (debt-ok) of plan 261213-0816-land-and-run-fail-early-visible was measured on 2026-12-16: median 39 s warm against 54 s cold, 72% where 60% was the target. Every source of a fresh checkout is newer than the slot's outputs, so cargo reuses only the dependencies.

# Done when

The same measure (reports/target-pool-measure.md there) shows at most 60%, or the owner accepts 72% as enough.

# Notes

The fresh checkout is also what keeps a slot from holding output newer than its sources; a faster way must keep that guarantee.
