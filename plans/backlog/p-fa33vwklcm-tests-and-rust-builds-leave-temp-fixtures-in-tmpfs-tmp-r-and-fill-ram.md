---
id: p-fa33vwklcm
title: Tests and Rust builds leave temp fixtures in tmpfs /tmp/r and fill RAM
status: proposed
priority: P1
area: unplaced
created: 2026-12-05
createdBy: supervisor:fgos-4rmi@fg-server2
---

# Why

At 01:48 on 2026-12-06 available RAM fell to 1.9G with swap full. /tmp is tmpfs (RAM) and /tmp/r held 63854 leftover test fixture entries (6.6G): fgos_test_dev_manifest_* 3415, fgos-identity-signing-* 1840, fgos-identity-shared-* 1794, fgos-gateway-control-* 1776, fgos-settlement-settle-* 1728, fgos-transport-run-* 1242, plus gcc cc*.o temp files. Tests and Rust builds create these and never remove them. lead:SUPERVISOR deleted entries older than 6h; RAM went back to 17G available.

# Done when

Every test that makes a temp dir removes it (or uses one per-run root that the runner removes), and a full npm test plus cargo test leaves /tmp/r no larger than before.

# Notes

Raised as coordination-help 18b8915a7b9c6165 (stability, memory). Fits plan A2.
