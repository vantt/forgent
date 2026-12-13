# Phase 4c: runner, e2e and workflow slow files

## Inputs
- `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/reports/p4a-profile.md`: the files assigned to this phase.
- plan.md, "Rules for every batch" and "Phase 3" (the per-file method).

## Footprint
- `test/runner/**`, `test/e2e/**`, `test/workflow/**`
- `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/reports/p4c-runner-e2e-workflow.md`

## Steps
1. Quote the `suite:` line and run `node scripts/test-affected.mjs plan --base main --json` on the untouched branch; keep both.
2. For each assigned file, slowest first: Find the use-case function each file drives (`src/runner/*`, `src/workflow/*`); move cases that repeat a lower-layer proof into that lower test file; an e2e file keeps one end-to-end path per behaviour. Cut per-case repository setup to one shared fixture per file where cases only read it.
3. Before retiring a test, run `git log -S'<title words>'`; a test born in a fix commit moves into its owner.
4. Write each retired test with its new owner (`file:test`) or "behaviour removed" in the report.
5. Re-measure each changed file alone (wall and CPU) and write before and after in the report.

Rules of every batch: the "Rules for every batch" section of plan.md (one owning proof, `git log -S` before retiring, every retired test names its owner or "behaviour removed", delete never `skip`, no test-only env switch).

## Verify
`npm test` and `cargo test --workspace` show no new red against the branch point; every changed source file still selects a test in `node scripts/test-affected.mjs plan --base main --json`; the report has an owner for every retired test.

## Rollback
One commit per area; `git revert` brings the tests back.
