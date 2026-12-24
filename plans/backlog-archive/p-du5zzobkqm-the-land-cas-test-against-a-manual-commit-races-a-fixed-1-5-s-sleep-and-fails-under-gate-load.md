---
id: p-du5zzobkqm
title: The land CAS test against a manual commit races a fixed 1.5 s sleep and fails under gate load
status: wontfix
statusC: dropped
priority: P2
area: runner
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-10
createdBy: lead:fgos-lkru@fg-server2
---

# Why

test/runner/land-vs-manual-commit.test.mjs 'without the hook (raw git outside fgOS), a manual commit that slips in before the land is detected by the CAS' commits after sleep(1500) and expects the land to have read the trunk tip first. In the full gate ticket c-1063-1796870563500 (2026-12-10, tip 01fe354d1e, a docs-only branch) it failed twice with 'Missing expected rejection' at 10.9 s and 5.0 s, against about 1.75 s in the 20 earlier passing gates; no land-path code changed between them. Under load the land reads the tip after the manual commit, sees no change and merges, so a docs-only branch's full gate goes red.

# Done when

The test orders the manual commit after the land has read the trunk tip by an observable signal (not a wall-clock sleep), and passes under the full gate at --test-concurrency=6 on a loaded machine.

# Notes

Found by the heads-records-and-doctor lead while closing phase 6. Gate log: .fgos/runtime/head-tickets/lead-forgent-261209-0854-heads-ece48/c-1063-1796870563500.log.
