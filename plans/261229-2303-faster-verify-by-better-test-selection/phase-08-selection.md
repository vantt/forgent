# Phase 8: selection, reasons and the end of the old map

Capability: `code:implement`. Implements D11, D16, D21, F4. Criteria 1, 3, 8, 14 and the selection half of 11.

## Inputs

- Plan, "Approach" 2, 3 and 4. The store of phase 7.

## Files

As in the phase table.

## Steps

1. Choose by the union of adapter reach, compile inputs and every kept list. A test with no complete list, or for
   which no complete list was recorded with the same inputs as the merge base (code, content of files read, names in listed
   directories), always runs. Any matching list will do:
   a later run of another branch never makes it out of date. Test the case of a file that
   another machine added to a directory the test reads whole. Print and record each reason, also
   "nothing lists this path".
2. No change against the base runs everything. Name the test after the two callers that count on it: the release checks and
   `scripts/nightly-full-suite.mjs`, both with `--base HEAD`.
3. Second question: a test could have been skipped when a green run's inputs are all unchanged and that fingerprint was never
   red or flaky. Record it with the test's time; run the test anyway.
4. `--scope`: `own` is changed tests and tests of the package a changed file is in, or `affected` where no package is known;
   `affected`; `all`. A comparison that hands over red identities runs only the adapters that own one, and there only the
   crates the branch chose.
5. Metrics: reasons, the five counts, would-skip time, number of tests run for want of a current list. `report` gives the four
   numbers of criterion 9.
6. After a whole run, name each red that the selection against the last green trunk run would have left out. This replaces
   the audit.
7. Delete `depmap.rs`, `refresh`, `--record`, the `test-deps-map` lock row and their tests, and correct the one-door
   declarations by hand. Say which test now owns each behaviour.

## Verification

`cargo test -p fgos-coding --test all selection`, `cargo test -p fgos-holder-lock`, then `fgos coding test run --base <plan branch>`. Pass: green with more than
zero tests. A reviewer and a red team read this phase; the red team replays 20 past changes from the metrics file and names
any test the old rules chose and the new ones do not.

## Rollback

Revert the phase merge, later phases first.
