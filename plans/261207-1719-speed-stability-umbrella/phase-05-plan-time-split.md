# Phase 5: Read-only plan time-split report

Row: p-mqxnwwhnf4. D1 (owner answer A). Capability: `code:review` (read only, no code).

## Inputs
- `plans/261205-1653-stabilize-speed-resources-and-flaky-tests/reports/phase-11-measurements.md` (unit runs 15.4 of
  110.7 h over the last five done plans).
- Records already kept: head tickets `.fgos/runtime/head-tickets/**` (land and release verbs, start and end),
  `fgos questions --json` asked/answered times, unit summaries under `.fgos/assignments/`, `git log` of each plan dir.

## Footprint
`plans/261207-1719-speed-stability-umbrella/reports/plan-time-split.md`.

## Steps
1. Take the same five plans as the phase-11 report.
2. For each, sum from the records: unit runs, land and release ticket time, owner wait (asked to answered), and the
   rest (lead and supervisor turns, idle).
3. Name the largest non-unit cause and the share still unexplained. If over 30% stays unexplained, say so and name
   the record that would explain it (D1: a new record is only asked for then, through the secretary).

## Verify
The report exists, lists the five plans with the four sums and names the largest non-unit cause. No file outside the
report changes.

## Rollback
Delete the report.
