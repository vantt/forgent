---
id: p-at4duwbwe3
title: Measure and bound the tree hashing readCaseProjection does for delivery milestones
status: proposed
priority: P3
area: workflow
created: 2026-12-03
createdBy: lead:fgos-rvur@fg-server2
---

# Why

Since plan 261204-0149 phase 2, readCaseProjection digests each achieved delivery milestone's whole write tree on every read (admission readCase under the advance lock, case-close, case-inherit, runner, doctor work-questions). A broad scope such as src/** in a large repo hashes the whole tree on each read. Correctness is unaffected; cost is unmeasured.

# Done when

The per-read cost of deliverySubjectDigests is measured on a large write scope, and either it stays under an agreed bound or the hashing moves off the hot reads (for example computed only where staleness is acted on), with the stale behaviour unchanged.

# Notes

Found by the recheck review of tier-6 phase 2 (src/workflow/case-projection.mjs deliverySubjectDigests). Also: a conflicted sync widens the run's tested scope beyond reservation.writes, so the milestone reads stale at once (fails closed, rare).
