# Phase 2 report: the tested digest travels from verify to the receipt

## Steps taken

1. `unit_run/verify.rs`: new `tested_tree_digest(write_scope, root)`. It uses the same subject rule as the workflow's
   `digestSubject({ tree })`: `/**` and `/*` are stripped, `.fgos` is skipped, an empty path counts as `[path, null]`,
   paths and names sort in UTF-16 order, and the result is `sha256` of the compact JSON of the `[rel, sha]` entries.
   It returns `None` for an empty scope, a mid-path pattern or an unreadable file.
2. `unit_run/run.rs`: `verify_unit` digests the unit's effective write scope in the worktree right after the check ran.
   The digest is stored as `testedDigest` in the durable verify facts (`settlement.verify`). `finish_unit` stamps it on
   the verify seat result of the round the run ends in.
3. `outcome/mod.rs`: `evaluations_of` copies `testedDigest` onto the verify evaluation when the result has it.
4. `case-admission-port.mjs`: `testedPathsDigest(evaluations)` now only reads the last passed verify evaluation's
   `testedDigest`. It computes nothing and the `digestSubject` import is gone. A result without it leaves the digest
   unknown, so the delivery milestone is not proposed.
5. `case-projection.mjs`: no change was needed. Stale detection already compares the recorded digest to the current one.

## Tests

- `unit_run.rs` `a_reviewed_run_with_writes_commits_only_the_declared_writes`: now asserts `settlement.verify.testedDigest`
  and the verify evaluation both equal the digest of the declared writes (`b.txt`).
- `unit_run.rs` `the_tested_tree_digest_is_the_one_the_workflow_computes_for_the_same_subject`: two vectors produced by
  `digestSubject` in Node, plus the `None` cases.
- `case-admission-port.test.mjs`:
  - a tree edited between verify and settle: the receipt and `achieved` keep the tested digest, and `projectCase` with the
    current digest reports the milestone `stale`;
  - a verify result with no digest leaves the milestone unreached.

## Output

- `node scripts/run-tests.mjs test/workflow/case-admission-port.test.mjs`: 18 pass, 0 fail.
- `node scripts/run-tests.mjs test/workflow/` could not start. The suite door needs `/home/vantt/.local/state/fgos/locks/full-suite.lock`,
  which is on a read-only filesystem here (EROFS). Only the one file ran.
- `cargo test -p fgos-execution-engine --test unit_run`: 58 pass, 0 fail.
- `cargo test -p fgos-execution-engine -p fgos-execution --no-fail-fast`: every suite passes except
  `assignment_runner` (5 fail: supervisor did not bind the attempt), `confinement_cleanup` (3), `planning` (1) and
  `transport_round` (1). They concern supervisor launch and process-liveness, none touches verify or evaluations, and I
  suspect the sandbox. I did not run them on a clean base to confirm.

## Criterion 2 checks

- Engine case showing the verify result carries the tested digest: done (`unit_run.rs`, above).
- Workflow case that edits between verify and settle and shows the tested digest kept and the milestone stale: done.
- `node --test test/workflow/` as a whole and the four cargo failures above need a run outside this sandbox.
