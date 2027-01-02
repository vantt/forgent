---
id: p-dii7rycmes
title: An origin whose store is permanently lost needs an explicit, event-recorded way to be declared abandoned
status: done
statusC: done
priority: P2
area: event-store
workType: task
discoveredFrom: p-kwhf2xc2mi
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

order.rs dependencies() treats every seen entry as a causal predecessor and sort_nodes puts an unsupplied one into missing, deferring that event and everything after it. The spec (docs/platform/event-store/spec.md ~358-362, 206, 460) says a deferred event is cured by a later sync and has no abandon operation, so when an origin's store is gone for good (the 2026-12-04 forge-probe origin 65fdc62a...) 5225 events stay deferred and only a manual git update-ref cleared it. Declaring an origin abandoned must never be automatic, because it would mask a real peer's lost data.

# Done when

A lost origin can be declared abandoned with an audited event (for example fgos events forget-origin <origin>) that order.rs treats as satisfying that origin's dependencies, and the deferred events then apply after the next sync; a test proves a deferred chain applies only after the declaration.

# Notes

Discovered 2026-12-11. Related: p-kwhf2xc2mi, p-r2x5lpgkpv.
