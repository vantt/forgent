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

## Fix round

Status: DONE_WITH_CONCERNS (item 1 landed; one test fails on the sandbox, not on the change)

Done:
- Item 4: `verify_unit` (run.rs) digests the tree before and after `host.verify`, and records `testedDigest` only when both are equal.
- Item 5: `cargo fmt -p fgos-execution-engine` run.
- Item 2: `readCaseProjection` now also computes the current digest of each achieved delivery milestone's subject (`deliverySubjectDigests` in case-projection.mjs). It reads the achieving settle's reservation (`writes`, `worktree`, already on the ledger, so nothing new is recorded) and uses `digestSubject({ tree })`. No digest when the subject has a mid-path pattern or the worktree is gone. The port test now gets `stale` from `readCaseProjection` on the edited tree.
- Item 3: the passing-gate test asserts the receipt digest equals `digestSubject({ tree: ['README.md'] })` and that an edit after the gate reads back `stale`. It still fails until item 1 lands.
- `case-verbs.test.mjs` fixtures `builtCase`/`closedPlannedCase` used made-up digests (`sha256:child`); they now use the real tree digest, which the real reader compares.

Item 1 (landed): `custody` in `apps/fgos/src/wiring/execution_routes.rs` digests `admit.writes` with the engine's `tested_tree_digest` before and after `verify::verify`, and puts `testedDigest` on the verify answer only on a pass where both digests match. `verify_seat_result` (`packages/execution/rust/src/loops/verify.rs`) copies it onto the pass result, so `evaluationsOf` carries it. Item 3's tests no longer fail.

Test output (after `cargo fmt`):
- `cargo test -p fgos-execution-engine --test unit_run`: 58 passed, 0 failed.
- `cargo test -p fgos-execution`: all suites ok, 0 failed.
- `cargo build -p fgos`: finished.
- `node scripts/run-tests.mjs test/workflow/case-admission-port.test.mjs test/workflow/case-verbs.test.mjs`: 38 pass, 1 fail.
  - `close: refused while a consent gate is parked...` (case-verbs.test.mjs:129) fails because this sandbox cannot start the unit: `bwrap: No permissions to create a new namespace` makes the confinement probes fail, so the playbook unit ends `execution-failure` and the case `failed` instead of `parked`. It touches no delivery milestone and no code of this change; it needs a host that allows user namespaces.

## Second fix round

Status: DONE_WITH_CONCERNS (the one failure is the sandbox-only case noted above)

- `deliverySubjectDigests` (case-projection.mjs) no longer reads the subject from every settle that lists the milestone in `achieved`. The fold's `achieve` now records the `reservationId` of the settle it accepted on the milestone, and `readCaseProjection` takes the subject (writes, worktree) from that reservation, using the fold's own acceptance rather than a second rule. A refused settle (outcome findings, receipt-missing) names no subject.
- New case in case-admission-port.test.mjs: an accepted settle, then a refused settle (`findings`) with a different write scope; the fold records one refused achievement and the milestone stays `achieved`.
- Noted for the record: after a land removes the worktree, the milestone is no longer checked for staleness (outcome 2 as written is met).

Test output: `node scripts/run-tests.mjs test/workflow/case-admission-port.test.mjs test/workflow/case-verbs.test.mjs test/workflow/case-projection.test.mjs`: 55 tests, 54 pass, 1 fail. The failure is `close: refused while a consent gate is parked...` (`bwrap: No permissions to create a new namespace`), unrelated to delivery milestones.
