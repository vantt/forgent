---
id: p-bjxsvxtrhk
title: "Event store: rewrite or retire spec §23.2 items 6 and 7 now that migrate and the rollback export are gone"
status: proposed
priority: P3
area: event-store
created: 2026-12-03
createdBy: lead:fgos-xao4@fg-server2
---

# Why

Items 6 (legacy import parity) and 7 (rollback export) name mechanisms that b6927cce91 removed, so neither gate item can run as written. The spec still lists them as open gates that block acceptance. Found by tier-3 plan 261203-0930 phase 10 while rechecking event-store spec §23.2 on main (docs/platform/event-store/spec.md §23.2 status table).

# Done when

The spec says what proves items 6 and 7 now that those mechanisms are gone, or retires them with the reason and a decision-history entry, and the Implementation line no longer names them as open.

# Notes

Retiring an acceptance gate of a spec the owner signed (D-ADR0055: event truth is sealed changesets on per-machine git refs, which adopted the event-store spec) may need an owner decision.
