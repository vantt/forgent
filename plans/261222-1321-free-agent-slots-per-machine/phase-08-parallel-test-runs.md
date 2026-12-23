# Phase 8: Measure parallel test runs

Find how many standard test runs at once give the most finished work per hour, and keep or change `CARGO_SLOTS` by it.
Criterion 8 (`debt-ok`). Decision D1; `DISCUSSION.md` section 3, "Phép thử". No LLM takes part in the runs.

## Inputs

- `domains/coding/rust/src/test/run.rs`: `CARGO_SLOTS` (3), `cargo_build_jobs`, and the queue it sizes.
- The pressure facts of phase 2.

## Files this phase may write

`reports/parallel-test-runs.sh` and `reports/phase-08-parallel-test-runs.md` in this plan directory. Only when the result
calls for another constant: `domains/coding/rust/src/test/run.rs`, `domains/coding/rust/tests/test_run.rs`, the lines of
`docs/how-to/use-fast-test-feedback-commands.md` that state the number, and `changelog.d/261222-1321-cargo-slots.md`.

## Who does what

A worker writes the script (writing run 1). The lead runs it: a worker seat is capped at 8 GiB of memory and 35 minutes,
which would bend the higher levels, and the lead's session has no memory cap. The lead writes the report from the
script's output. Writing run 2 is used only for a change of the constant. The four level runs of the first draft fall away.

## Steps

1. The script stops on a machine other than fg-server (`fgos identity machine`). The lead then records criterion 8 as
   named debt.
2. One command, `parallel-test-runs.sh level <N> <repeat> --work <dir> --out <jsonl file> --copy-gib <G> -- <cargo test args>`,
   does one repeat of one level: N copies started together of the same `cargo test --offline --no-fail-fast <args>` in the
   same checkout, each with `CARGO_BUILD_JOBS` = cores / N (at least 1), `CARGO_INCREMENTAL=0`, and its own new, empty
   `CARGO_TARGET_DIR` and `TMPDIR` made by `mktemp -d` under `--work`. A repeat never reuses a directory. This stands for
   the N builds the queue admits at once; the queue itself is not run, because it would hold a fourth copy back.
3. Before the copies start it waits, at most 15 minutes, for `some avg60` of `/proc/pressure/io` below 20 and a 1-minute
   load below 6; past that it goes on and marks the repeat disturbed. It refuses to start (own exit code, one line saying
   why) unless the disk under `--work` has 20 GiB plus N times `--copy-gib` free and `MemAvailable` is at least 4 GiB.
   While copies run it checks every 5 seconds and stops them all when free disk goes below 20 GiB; that repeat is failed.
4. It appends one JSON line per repeat: commit, args, N, repeat, jobs, start, wall seconds of each copy, exit code of each
   copy, CPU seconds of all copies (user + system of the children), machine CPU seconds in the same window
   (`/proc/stat`, busy fields), stalled share of the window for io, cpu and memory (delta of `some total` over wall), the
   largest size of one target directory, free disk before and at its lowest, `memory.max` of its own cgroup, waited
   seconds, and `disturbed` with reasons. Disturbed also when CPU used by others is above 20 % of the machine CPU seconds.
5. It removes only the directories it made, by the exact paths it recorded when it made them, also on failure or signal,
   and leaves no child running.
6. `parallel-test-runs.sh table <jsonl file>` prints the report's table. Finished runs per hour = 3600 x N / wall of the
   slowest copy. Slowdown = slowest copy / mean slowest copy of N = 1.
7. The lead picks a crate set whose copy alone takes 3 to 6 minutes cold, or the nearest that fits the disk, and measures
   its size with N = 1. Order: 1, 2, 3, 4, then 4, 3, 2, 1. At most 2 hours in all, keeping finished levels. A level the
   disk cannot hold is reported as not measured.
8. `CARGO_SLOTS` changes only to a value of 2 or more (`build_seat` has no seats at 1) that gives at least 10 % more runs
   per hour than N = 3 in both repeats, undisturbed, with slowdown at most 1.5; of two such values take the one with
   more runs per hour. Otherwise it stays 3 and the report says so.
9. The report: the table, what was disturbed or not measured, the crate set and why, that raw `cargo` was measured and not
   the queue, and one conclusion.

## Verify

```bash
bash -n plans/261222-1321-free-agent-slots-per-machine/reports/parallel-test-runs.sh
parallel-test-runs.sh level 2 1 ... -- -p fgos-process   # a small crate, to prove one line, clean-up and exit codes
cargo test -p fgos-coding test_run                         # only when the constant changed
```

Pass: green, and the report has a row for every N measured. A missing or disturbed level is stated, never filled in.

## Rollback

Revert the constant; the report stays as history.
