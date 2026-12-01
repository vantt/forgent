---
id: p-24daj7rjgg
title: "The plan admission order ranks by origin month before priority and created, so old plans no longer outrank new ones"
status: proposed
priority: P1
area: supervision
created: 2026-11-30
---

# Why

`order` in `packages/supervision/rust/src/portfolio.rs` sorts by priority, then `created` ascending, then directory name. At one priority the oldest plan is admitted first, against the owner's order of 2026-11-30 (finish November first). Lowering old plans to P3 is only a stopgap, because a November P3 plan still ranks behind an older P3 plan.

# Done when

Admission ranks a November-origin plan ahead of an older one at the same priority (or follows whatever rule the standing order names), and a test proves the order.

# Notes

Opened by the secretary, 2026-11-30, from the owner's order of 10:05 (`plans/standing-orders.md`).
