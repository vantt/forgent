# Phase 1: Live pulse check and baseline report

## Files this phase may write

The footprint of `plan.md`.

## Steps

1. Read the unit, the doctor row, the journal and `fgos scheduler jobs` on the activated release; write `reports/live-pulse-check.md`.
2. Run the startup-tokens definition on the activated release; write `baseline-startup-tokens.md` in the startup-tokens plan's reports.

## Verify

both reports state what was and was not measured.

## Rollback

Revert the land commit.
