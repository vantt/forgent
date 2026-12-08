---
id: p-3s3x2sjk7e
title: merge-gate no-wait test asserts a 5 s wall-clock bound and fails the release check under full-suite load
status: proposed
priority: P1
area: git
created: 2026-12-07
createdBy: supervisor:fgos-33zs@fg-server2
---

# Why

Release run c-1384952-1796651212871 (2026-12-07, TMPDIR=/var/tmp/r, npm test --test-concurrency=6) failed checks on 1 of 6697 tests: test/direct/merge-gate.test.mjs:374 asserts Date.now()-started < 5000 for 'approve --no-wait with the trunk's merge slot held fails at once'. The test took 13.5 s in total under load, so the wall-clock bound measures machine load, not whether the refusal waited. One flaky timing bound blocks every release.

# Done when

The test proves that a no-wait refusal does not wait without depending on wall-clock time under load (for example by asserting that no wait or retry path ran, or by comparing against the configured wait ceiling), and a full release check passes it under the release recipe's concurrency.

# Notes

Raised by the supervisor wake of 2026-12-07 21:11 together with coordination-help on release:c-1384952-1796651212871. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-1384952-1796651212871.log line 6577. The umbrella plan 261207-1719-speed-stability-umbrella may take it.
