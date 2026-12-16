---
id: p-e5mc27lmev
title: The shared-target-under-a-lock option for land candidate isolation was never timed against the per-candidate target the land now uses
status: done
statusC: done
priority: P3
area: supervision
created: 2026-12-10
createdBy: lead:fgos-6lar@fg-server2
---

# Why

Plan 261209-0854-land-and-disk-reliability chose a private cargo target per land candidate (about 25 s and 1.7 GB cold for fgos-supervision against 7 s warm, reports/target-isolation-measure.md). The alternative it named, the shared land target with every workspace member's sources freshened under an exclusive target lock, was not measured: the measuring unit's shell refused the find/xargs touch it needs. Without that number the choice rests on the cold cost being far under the 5-minute bound, not on a comparison.

# Done when

The shared-target-under-lock option is timed on the land machine for the same crate and two concurrent candidates, the result is added to the measure report, and the choice is either confirmed or a change is proposed to the owner.

# Notes

Named debt of acceptance criterion 3 ([debt-ok]) of plan 261209-0854-land-and-disk-reliability. Low urgency: the per-candidate target already removed the false E0463 and stale-binary failures.
