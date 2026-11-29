---
phase: 13
title: "Integration and close"
status: ready
capability: code:test
---

# Phase 13: Integration and close

## Inputs

- the branches of phases 9, 10 and 12 (if 12 changed repo files); reports of phases 7, 11, 12
- this plan's acceptance criteria

## Files it may write

`plans/261117-0833-standardize-invocation-and-account-config/reports/phase-13-closing.md`

## Steps

1. Integrate the repo branches in one worktree and run `fgos release check --worktree <integrated
   worktree>` (the full gate: `npm test`, `cargo test --workspace`).
2. Re-run on fg-server2 after the last activation: `fgos config check --json`, `fgos dispatch explain
   --for review`, `fgos dispatch explain --for code:implement`.
3. Walk criteria 1-6 and write, for each, pass with its evidence line or, for a `debt-ok` criterion
   not met, the named debt. Criterion 4 (fg-server, design-lap) is debt unless a session on that
   machine ran phases 7 and 11 there; ask the secretary to open the backlog row for any debt (no head
   writes `plans/backlog.md`), naming p-w7ycay7zhm as done when criterion 2 passed.
4. List superseded worktrees and merged branches for the supervisor's `fgos worktree remove
   --delivered-to main`.

## Verify

The gate is green and every `[core]` criterion has an evidence line in the closing report.

## Rollback

None of its own; each phase reverts on its own.
