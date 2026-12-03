# Phase 9 gate fixes

## (2) Cause: blank HOME no longer refused in facade test
Production is correct. `scripts/run-tests.mjs` gives every test process a sandbox home and sets **both** `HOME` and
`USERPROFILE` (observed in the test: `USERPROFILE=/tmp/fgos-test-run-*/fgos-tp-*/home`, `HOME=""`). The one home rule
(`state_root::home_from_os`: blank counts as unset, then HOME, then USERPROFILE) therefore resolves a blank `HOME` to
`USERPROFILE`, as designed. The facade sends both keys, the addon is built from the working tree (fresh), and the cache key
changes with the env, so none of those is involved. Fix: the test removes `USERPROFILE` for its duration and restores it,
so it again proves "blank and unset HOME are refused by id when nothing else names a home". No production change.

## (1) confined_from_os probe
libtest prints the probe line after `test worker_probe ... ` on one line. `report_of` now finds `confined-by-os=` anywhere
in a line and reads the rest of it; all assertions are kept.

## (3) CI
`.github/workflows/process-containment.yml`: added `./.github/actions/pkm-build-env` (with `pkm-read-token`) before the
Linux-only `fgos-identity` step, same shape as `release-assets-check.yml`.

## Results
- `cargo test -p fgos-identity --test confined_from_os`: 2 passed in 0.00s; the proof returned early (skipped by name,
  sandbox is a non-initial namespace), so the parser change is not exercised here.
- `node scripts/run-tests.mjs test/config/facade.test.mjs test/setup/git-mutation-census.test.mjs`: 14 pass, 0 fail
  (no src/*.mjs changed; census not regenerated).
- `cargo test -p fgos-config -p fgos-holder-lock --lib`: fgos-config ok; fgos-holder-lock 74 pass, 1 fail:
  `status::tests::a_holder_that_is_not_a_fgos_process_is_a_problem_and_a_free_file_is_not` (status.rs:1193, expected 1
  problem, got 0). Not touched by these changes; likely sandbox process-table visibility, unverified.
- `cargo fmt --all -- --check`: clean.
