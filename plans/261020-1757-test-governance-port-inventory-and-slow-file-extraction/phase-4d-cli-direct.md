# Phase 4d: cli and direct slow files

## Inputs
- `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/reports/p4a-profile.md`: the files assigned to this phase.
- plan.md, "Rules for every batch" and "Phase 3" (the per-file method).

## Footprint
- `test/cli/**`, `test/direct/**`, `test/intake/**`, `test/architecture.test.mjs`
- `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/reports/p4d-cli-direct.md`

## Steps
1. Quote the `suite:` line and run `node scripts/test-affected.mjs plan --base main --json` on the untouched branch; keep both.
2. For each assigned file, slowest first: Move business cases of a CLI file into `test/direct/<verb>.test.mjs` through the verb's use-case function; keep one CLI parity test per verb (argv, exit code, JSON envelope). `add`, `submit`, `cleanup`, `take` and `return` have no use-case function (inline `case` in `bin/fgos.mjs`): do not add a seam; list each with its line in the report and ask the secretary for a backlog row "extract the Work verb use cases" (`fgos supervisor raise --kind coordination-help --ref plan:plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction --reason "..."`). F14c applies here when 4a measured `test/intake/plan.test.mjs` above 30 s.
3. Before retiring a test, run `git log -S'<title words>'`; a test born in a fix commit moves into its owner.
4. Write each retired test with its new owner (`file:test`) or "behaviour removed" in the report.
5. Re-measure each changed file alone (wall and CPU) and write before and after in the report.

Rules of every batch: the "Rules for every batch" section of plan.md (one owning proof, `git log -S` before retiring, every retired test names its owner or "behaviour removed", delete never `skip`, no test-only env switch).

## Verify
`npm test` and `cargo test --workspace` show no new red against the branch point; every changed source file still selects a test in `node scripts/test-affected.mjs plan --base main --json`; the report has an owner for every retired test.

## Rollback
One commit per area; `git revert` brings the tests back.
