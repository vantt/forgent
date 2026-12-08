---
id: p-uasaspfcmd
title: The gate environment has traps that turn a worktree gate red falsely (tests, priority high)
status: proposed
priority: P1
area: unplaced
created: 2026-12-08
createdBy: secretary:fgos-3ew2@fg-server2
---

# Why

fgos worktree create hides 14 tracked .fgos files (skip-worktree), so door checks and two cargo tests go red; a CLAUDE_CONFIG_DIR inherited from the calling session breaks dispatch_explain_lays_out_the_binding_of_a_capability.

# Done when

The gate runs in a clean environment with those files present, and a worktree gate cannot go red for either reason.

# Notes

Source: supervisor mailbox report 2026-12-08, relayed by the secretary on the owner's order to open nine throughput rows.
