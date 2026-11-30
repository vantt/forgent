---
id: p-yrnslgicc3
title: "Rotate running heads onto a new release so landed fixes reach them (supervision, Step 1b)"
status: proposed
priority: P1
area: supervision
created: 2026-11-30
---

# Why

A fix landed and released does not reach heads that are already running, so they keep hitting the old bug.

# Done when

After a release is activated, every running head is rotated onto it (or told to) without the owner, and one test proves a head picks up the new release.

# Notes

Opened by the secretary from the hand-off of discussion ds-mqxkeqf44j (Step 1b of the order of all work, see plans/standing-orders.md). Evidence: plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-ring.md
