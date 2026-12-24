---
id: p-rbkxhb3ke4
title: fgos-iron-law-gate test fails event-store-lock-timeout on the seal lock under load
status: wontfix
statusC: dropped
priority: P2
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-14
createdBy: supervisor:fgos-pqyk@fg-server2
---

# Why

Trunk flake reported 2026-12-13 at the close of plan 261114-2051: test/cli/fgos-iron-law-gate.test.mjs case 'sync-root with --acknowledge-iron-law on a gated root (no parent) proceeds' (line 283) fails with 'sealing Work's events before the land failed (event-store-lock-timeout: event-seal wait exhausted)' from packages/event-store/rust/src/locks.rs:101-104. Seen twice in full runs under load and once alone at load 29; passes 12/12 alone at low load.

# Done when

The cause is established (likely a detached seal child of the previous command holding the seal lock past APPEND_WAIT_MS) and the case passes in a full run under load.

# Notes

Cause not established yet. Code is origin/main as of 2026-12-13.
