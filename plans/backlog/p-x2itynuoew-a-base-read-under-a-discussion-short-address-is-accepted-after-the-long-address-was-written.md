---
id: p-x2itynuoew
title: A --base read under a discussion short address is accepted after the long address was written
status: proposed
area: work-item
workType: bug
created: 2026-12-29
createdBy: lead:fgos-nvvb@fg-server2
---

# Why

A discussion has a short address (discussion:ds-<id>) and a long one with its topic; the record keeps one version chain per address. A claim call resolves the short address to the long one, and serve_call (apps/fgos/src/wiring/backlog_host.rs, comment: The base a caller read under the given form stands for the same version of the resolved one) replaces a base equal to the short form version by the PRESENT version of the long form. A write under the long form after the read is therefore invisible, and a stale base passes. Shown on 2026-12-29 by a host test in plan 261226-1826-allocator-ledger-and-board: a release on a base read before a reopening deleted the new claim. The same lines are on main.

# Done when

A --base read under either address of a discussion is refused stale-base-version once either address was written after the read, and a version answered by one write is accepted as the base of the next when nothing was written between. Both are held by a test in apps/fgos/tests/backlog_door.rs, with equal replay keys under the two addresses among the cases.

# Notes

Two attempts at a combined version were refuted in review: a bare key can be used once under each address, and a form <key>@<address> can equal a key a caller chose. One version chain per artifact in the record, instead of one per address, looks like the direct way; not checked against old events. The keeper no longer depends on this: that plan makes it compare the claim itself.
