# Phase 6: one verify for every moment

Capability: `code:implement`. Implements D2, D4, D12, D15, P4, P5, P14. Criteria 5, 10, 11, 13.

## Inputs

- The report contract (phase 1) and results (phase 5). `verify.rs`, `checks.rs`, `release.rs` (`mark_origins`),
  `head_request.rs` (`ticketed_run`, `HostRelease`), `unit_run_host/verify.rs`.

## Files

As in the phase table. `test/**` of the pack belongs to phase 7 in this wave.

## Steps

1. Moments `after-unit`, `after-phase`, `before-land`, `before-release`, each with a pack default order in `checks.yaml`;
   `--moment` defaults to `before-land`. A project that writes `verify.moments.land` and no `before-land` is refused with
   the new name in the message, never run in another order.
2. `FGOS_VERIFY_SCOPE` becomes `FGOS_VERIFY_MOMENT` with the moment's name, in every reader and writer at once. Only
   `before-release`, or no moment, takes the suite seat.
3. `--dirty` for a unit's tree: checks run on the working tree as it is, and the evidence says the tree was not committed.
   `before-land` and `before-release` refuse it.
4. Judge reds from the check report. `CheckResult.failing` holds full identities with no cap of 20. Delete `failing_tests`,
   `has_unnamed_failure` and the printed sentence that marked an unnamed failure. `release check` and `release run` hand
   their checks a report file through the same port.
5. When the commit and its merge base are the same there is no branch to compare, so every red counts. Test it with a red
   `before-release` run first: today it answers passed.
6. A flaky or missing test at the branch point never makes a branch red "trunk red". A result already stored for the
   branch point with the same fingerprint is used instead of a new run.
7. Evidence lists skipped, deferred, flaky and missing tests with their names.
8. A verify ticket for `after-unit` or `after-phase` takes no gate seat: compile and test seats already bound its load, and
   the single gate seat would put parallel phases in a line. The pack's permission row says which moments.

## Verification

`cargo test -p fgos-coding -p fgos-session-host -p fgos-run-supervisor -p fgos-host-runtime`, then
`fgos coding test run --base <plan branch>`. Pass: green, and the grep of criterion 10 finds nothing in the files of this
phase. Reviewed by a reviewer and a red team.

## Rollback

Revert the phase merge.
