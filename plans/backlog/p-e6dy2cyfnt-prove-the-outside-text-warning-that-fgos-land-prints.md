---
id: p-e6dy2cyfnt
title: Prove the outside-text warning that fgos land prints
status: proposed
priority: P2
area: packaging-distribution
created: 2026-12-11
createdBy: secretary:fgos-utxo@fg-server2
---

# Why

fgos land prints one warning per changed outside-text unit, but no test covers it. The plan that built it left this as named debt (criterion A6).

# Done when

One case in apps/fgos/tests/supervision_verbs.rs lands a branch whose fixture carries a changed outside unit, and asserts the land succeeds and prints one warning line per changed unit (tool, file, bytes, digest).

# Notes

Source: plans/261201-1234-outside-tool-instructions-held-and-selected/reports/closing.md. The lead's own backlog add timed out.
