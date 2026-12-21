---
id: p-vie6so2ytc
title: Retire the Rust-host parity helpers now that verb-parity.test.mjs is gone
status: proposed
priority: P3
area: packaging-distribution
workType: task
discoveredFrom: p-zbv4rdykvd
goal: p-fu4fk62u5v
ceiling: execute
created: 2026-12-19
createdBy: lead:fgos-gwyk@fg-server2
---

# Why

With test/rust-host/verb-parity.test.mjs deleted (p-zbv4rdykvd), the parity exports of test/rust-host/harness.mjs (PARITY_CASES_DIR, parityBaseEntrySpec, loadParityTable, lines 30-31, 45, 180-200) have no consumer except harness.test.mjs tests of the helpers themselves, and the recipe comment describes a flow that no longer exists. Found by the independent review of commit dd8c2eb892.

# Done when

The parity helpers and the harness.test.mjs cases that test only them are removed in one change (L10), and nothing else references them.

# Notes

Out of the 6-file footprint of plan 261218-2326-fast-p-zbv4rdykvd, so not done there.
