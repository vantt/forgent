---
id: p-ym7iigm6yp
title: A confined supervisor cannot run fgos land --catch-up; the request socket does not forward it
status: done
priority: P2
area: supervision
created: 2026-12-04
createdBy: supervisor:fgos-db7p@fg-server2
---

# Why

Every time main moves ahead of the main checkout, a confined supervisor head has to mail lead:SUPERVISOR for the catch-up, which is a round-trip and stalls when that session cannot be woken. The tier-9 lead raised it again on 2026-12-04.

# Done when

Either the request socket forwards fgos land --catch-up for the supervisor (still under the merge slot), or the owner decides it stays host-only and the supervisor skill says why.

# Notes

Seen in the supervisor skill's Never section and in the tier-9 lead's report (plan 261204-0915-tier-9-surface, 2026-12-04 21:44). Adding forwarding widens a trust boundary, so it needs the owner's pick before any plan.
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land 9016ef72be.
