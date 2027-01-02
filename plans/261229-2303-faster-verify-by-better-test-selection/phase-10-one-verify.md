# Phase 10: one verify for every moment

Capability: `code:implement`. Implements D2, D4, D12, D15, P4, P5, P14. Criteria 5, 10, 11, 13.

## Inputs

- The report line of phase 2, the store of phase 7. `verify.rs`, `checks.rs`, `release.rs` (`mark_origins`),
  `head_request.rs` (`HostRelease`), `unit_run_host/verify.rs`.

## Files

As in the phase table.

## Steps

1. Moments `after-unit`, `after-phase`, `before-land`, `before-release`, each with a pack default order; `--moment` defaults
   to `before-land`. A configuration that has `land` and no `before-land` is read as `before-land`, and the answer says the
   name is old.
2. `FGOS_VERIFY_MOMENT` carries the moment. The old scope variable is still set and read, so a supervisor or a runner from
   the other release takes the right seat.
3. `--dirty`, for `after-unit` and `after-phase` only: the changed-files list includes uncommitted paths, the closing check
   compares the tree with what it was at the start, and evidence goes to a place of its own named by the content, never
   under the committed tree. For these two moments evidence or a branch-point checkout that cannot be made is a note, so a
   worker in its sandbox gets an answer.
4. One report file per check; verify adds the totals to the report it was handed. The same port gives `release run` and
   `release check` a file per check, side-by-side checks included. A check that writes none is red without names.
5. Judge reds from those reports by full identity, with no cap of 20. Delete `failing_tests`, `has_unnamed_failure` and the
   sentence for unnamed failures, but keep both
   printers of that sentence, the pack's and `run-tests.mjs`, until follow-up step 4: the active release reads it from logs.
6. When the tree is clean and the commit is its own merge base, every red counts; an uncommitted tree is compared with that
   commit. Write that test first with a red `before-release` run: today it
   answers passed.
7. At the branch point: a flaky or missing test there never makes a branch red "trunk red". A stored result is used only when
   it was recorded on a clean tree at that very commit; a result of this verify's own branch run never is.
8. Evidence names the skipped, deferred, flaky and missing tests. Empty the list of `core_is_language_neutral`.

## Verification

`cargo test -p fgos-coding -p fgos-session-host -p fgos-run-supervisor -p fgos-host-runtime`,
`node --test test/scripts/run-tests.test.mjs`, then `fgos coding test run --base <plan branch>`. Pass: green. `release_mix_` runs the reader of the active release,
kept as a fixture, against the new runner and report, and the new code against a tree with the old runner, including one file with test `a`
red at the branch point and test `b` red on the branch, which must fail. A reviewer and a
red team read this phase.

## Rollback

Revert the phase merge, later phases first.
