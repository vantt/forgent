# Phase 4a: fresh profile and the top-20 list

## Inputs
- plan.md, sections "Revision 2026-12-12" and "Rules for every batch".
- `test/suite-baseline.json` and `.fgos/runtime/test-suite-last-run.json` (the 12-10 run).

## Footprint
- `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/reports/p4a-profile.md` (read-only run otherwise).

## Steps
1. Check the machine is quiet: `uptime` load average below 2 and no other full suite running; record it.
2. Run `node scripts/test-timing.mjs profile` on the plan's base (or main if newer) and keep its per-file data.
3. Rank files by CPU and by wall; write the top 20 with their CPU, wall and test count, and assign each to 4b (`test/rust-host/**`), 4c (`test/runner/**`, `test/e2e/**`, `test/workflow/**`) or 4d (`test/cli/**`, `test/direct/**`, `test/intake/**`, `test/architecture.test.mjs`). A file outside every footprint goes in a "not assigned" list with the reason.
4. Re-measure `test/intake/plan.test.mjs` (F14c) and one verb's start cost (`fgos --help` and `fgos list`, 10 runs, median) for S-5.
5. Note whether one file alone holds the suite's tail (H2 trigger).

## Verify
The report exists, lists 20 files with numbers and a phase each, and names the commit profiled.

## Rollback
Delete the report.
