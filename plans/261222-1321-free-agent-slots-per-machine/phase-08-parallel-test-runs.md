# Phase 8: Measure parallel test runs

Find how many standard test runs at once give the most finished work per hour, and keep or change `CARGO_SLOTS` by it.
Criterion 8 (`debt-ok`). Decision D1; `DISCUSSION.md` section 3, "Phép thử". No LLM takes part in the runs.

## Inputs

- `domains/coding/rust/src/test/run.rs`: `CARGO_SLOTS` (3), `cargo_build_jobs`, and the queue it sizes.
- The pressure facts of phase 2.

## Files this phase may write

`reports/parallel-test-runs.sh` and `reports/phase-08-parallel-test-runs.md` in this plan directory; and, only when the
result calls for it, `domains/coding/rust/src/test/run.rs` and `domains/coding/rust/tests/test_run.rs`.

## Steps

1. Check the machine is fg-server (`fgos identity machine`). On another machine, stop: write in the report that the
   measurement was not made and why; the lead records criterion 8 as named debt.
2. Write the script: for N in 1, 2, 3, 4, twice each, start N copies of one fixed `cargo test -p <crate set>` at the
   same time, each with its own target directory under the run's temp directory and with the job count `CARGO_SLOTS = N`
   would give; record wall time, CPU seconds, disk pressure and exit code of each copy. Pick the crate set so one
   copy alone takes 3 to 6 minutes. A sandbox builds offline, so use only crates already in the cargo cache, and the same
   commit throughout. Run each N as its own unit, so none passes the project's 35-minute limit; five units in all.
3. Before each level, wait until disk pressure is below 20 %, at most 15 minutes; note the level as disturbed when it
   never is, or when the seats held changed during it. Never start a level while RAM or disk is below the floors of
   `supervisor.*`. Stop after 2 hours in all, keeping finished levels.
4. Remove only the target directories the script itself created, by their exact recorded paths.
5. Write the report: the table, finished runs per hour at each N, the slowest copy against N = 1 (D1's limit is 1.5
   times), what was disturbed, and one conclusion.
6. Change `CARGO_SLOTS` only when another N gives at least 10 % more runs per hour in both repeats and stays within the
   1.5 limit; otherwise keep 3 and say so.

## Verify

```bash
cargo test -p fgos-coding test_run
fgos coding test run --base <branch point>
```

Pass: green, and the report has a row for every N measured. A missing or disturbed level is stated, never filled in.

## Rollback

Revert the constant; the report stays as history.
