# Phase 5: selection, outcomes and the result store

Capability: `code:implement`. Implements D7, D11, D16, D21, F1 to F4, F8, P9, P10. Criteria 1, 3 to 8, 13, 14.

## Inputs

- The three adapters. Discussion section 6: "Dấu đầu vào", "Kết quả test", "Kho dữ liệu của bộ chọn".

## Files

`domains/coding/rust/src/test/**`, `cli.rs`, `domains/coding/rust/tests/**`, the lock registry.

## Steps

1. **Outcomes.** Read JUnit with suite, classname, file, time, `flakyFailure`. Compare with the list taken before the run:
   no result is missing. Missing or cut file, duplicate identity, or a nonzero exit over an all-green file is a red
   without all its names. Red then green on rerun is flaky.
2. **Fingerprint.** Hash of the inputs' content, the names in listed directories, probed paths that do not exist, the
   command, the choice of compile group, the tools and runner really used, the fgOS release, the system, the declared
   environment, and `{base}` when used. Committed files take git's hash; edited or untracked files are hashed from disk.
   An adapter that cannot name an input makes the fingerprint absent, and the test always runs.
3. **Store.** `.fgos/runtime/coding/test-results.db` in the main checkout, WAL, one transaction at the end of a run, rows
   only added, equal input lists stored once, rows older than `resultDays` removed. Each result keeps the list of its own
   run. A write or read that fails is one printed line and no change to the answer.
4. **Selection.** A test is affected when a changed path is in any kept list of it, or an adapter's `reach` names it. Print
   and record the reason, also for "nothing lists this path".
5. **Second question.** A test could have been skipped when some green run's inputs are all unchanged and that fingerprint
   was never red or flaky. Record it with the test's time; run the test anyway.
6. **Scope.** `own`: changed tests and tests of the package a changed file is in (no package known: `affected`).
   `affected`. `all`. When a comparison hands over red identities, run only the adapters that own one (criterion 11).
7. **Metrics and report.** Put reasons, counts of the five kinds and the would-skip time in the metrics line. `report` gives
   the four numbers of criterion 9. After a whole run, name each red the selection against the last green trunk run would
   have left out; this replaces `audit`.
8. Delete `depmap.rs`, `refresh`, `--record`, the `test-deps-map` lock row and their tests, naming the test that now owns
   each behaviour.

## Verification

`cargo test -p fgos-coding --test all`, then `fgos coding test run --base <plan branch>`. Pass: green, with the kill,
20-writer and damaged-file cases using real processes. Reviewed by a reviewer and a red team.

## Rollback

Revert the phase merge. The database file is ignored by git and can be deleted.
