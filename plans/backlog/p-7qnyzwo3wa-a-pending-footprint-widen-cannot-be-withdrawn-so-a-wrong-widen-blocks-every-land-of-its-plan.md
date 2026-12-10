---
id: p-7qnyzwo3wa
title: A pending footprint widen cannot be withdrawn, so a wrong widen blocks every land of its plan
status: proposed
priority: P1
area: supervision
created: 2026-12-09
createdBy: supervisor:fgos-jayv@fg-server2
---

# Why

On 2026-12-09 plan 261125-2137 widened phases 1, 2 and 3 for the same file (mutation-census.v1.json). Every land writes all pending widens into plan.md, and plan-contract-check refuses the result (exclusion-in-one-layer), so no phase of wave 1 can land. No verb removes a pending widen under .fgos/runtime/pending-widens/; the only fix is a hand delete, which needed an owner question (q-6z5u5hxwcn).

# Done when

A lead (for its own plan) or the supervisor can withdraw one pending widen through a door, and a test pins that a withdrawn widen no longer enters the effective footprint or the next land.

# Notes

Found at supervisor wake 2026-12-09 12:35 on fg-server2. Related: p-emk3d4batf (the regenerate overflow that led to the widens). A widen could also be refused up front when it would put one path into two phases of the same wave.
