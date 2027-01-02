---
id: p-7uz4wzn62h
title: The safe restore proof fails now and then on macOS CI with an empty list of foreign lock holders
status: proposed
area: git
workType: bug
created: 2026-12-26
createdBy: agent:claude-z3j3@fg-server2
---

# Why

The test safe_restore::every_durable_snapshot_wal_and_effect_boundary_preserves_bytes_and_allows_fresh_restore failed on several CI runs on 2026-12-25 and passed on a later head, so a red run cannot be trusted to mean a real fault.

# Done when

The cause is proven and the test passes on macOS repeatedly without being weakened.

# Notes

Suspected, not proven: the macOS process listing does not find the test own process before the deadline. Near p-f2bllhvhxm.
