---
phase: 13
title: "Re-measure, classify the rows added since the P10 close, close the plan"
status: pending
depends_on: [09, 11, 12]
owning_lane: "HARDEN (DOC)"
effort: "0.25d"
net_size: "0 / 0 / 0 (docs), unless a misplaced row is moved"
---

# Phase 13 — Re-measure, classify new rows, close

## Requirements

1. **Measure** on the activated release after P11 and P12: 3 runs of `/usr/bin/time -f %e fgos doctor --json </dev/null` in the main checkout at load ≤ 2, the load average, each row's `elapsedMs` and the 10 slowest rows. Also run the scratch non-fgOS repo case (wall time, and no `.fgos` afterwards).
2. **Classify every row added since `f87c02e287`.** List them by comparing the row ids in `doctor-registry.v1.json` at that commit and today; the expanded config group comes from `packages/config/contracts/doctor-rows.v1.json`. Mark each one readiness or pointer. A row that is neither (a repo rule or a failing incident) is moved to its test or verb in this phase if the move is one row, and otherwise gets a backlog row naming its owner (ask the secretary; no head writes `plans/backlog.md`).
3. **Closing report** under `reports/` (name from `fgos convention name --slug doctor-p13-closing --json`). It contains the measure table, the classification table, and a `## Named debt` section: ≤ 12 s if not met, pointing at S6b (seat rows) and S7 (Work rows), plus any row from step 2 left with its owner.
4. Set the plan status to `done` once the `[core]` criteria hold.

## Validation

`fgos release check --worktree <path>` if step 2 moved a row; otherwise docs only.

## Done when

The report has landed and the plan is `done`.
