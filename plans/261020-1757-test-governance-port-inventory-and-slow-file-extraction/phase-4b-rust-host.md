# Phase 4b: rust-host slow files

## Inputs
- `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/reports/p4a-profile.md`: the files assigned to this phase.
- plan.md, "Rules for every batch" and "Phase 3" (the per-file method).

## Footprint
- `test/rust-host/**`, `apps/fgctl/tests/**`
- `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/reports/p4b-rust-host.md`

## Steps
1. Quote the `suite:` line and run `node scripts/test-affected.mjs plan --base main --json` on the untouched branch; keep both.
2. For each assigned file, slowest first: Cases that prove `fgctl` behaviour (init, download sources, activation, release tree) move into the `fgctl` crate tests under `apps/fgctl/tests/` when the crate can observe them; the Node file keeps one wiring proof per entry. Where many cases each run their own `fgctl init`, stage one init per file and let the cases read it (S-3). First check whether backlog row `p-5ltd7wkj7v` (intermittent `closing-block` case) is claimed; if it is, agree the change with its owner before touching the file.
3. Before retiring a test, run `git log -S'<title words>'`; a test born in a fix commit moves into its owner.
4. Write each retired test with its new owner (`file:test`) or "behaviour removed" in the report.
5. Re-measure each changed file alone (wall and CPU) and write before and after in the report.

Rules of every batch: the "Rules for every batch" section of plan.md (one owning proof, `git log -S` before retiring, every retired test names its owner or "behaviour removed", delete never `skip`, no test-only env switch).

## Verify
`npm test` and `cargo test --workspace` show no new red against the branch point; every changed source file still selects a test in `node scripts/test-affected.mjs plan --base main --json`; the report has an owner for every retired test.

## Rollback
One commit per area; `git revert` brings the tests back.
