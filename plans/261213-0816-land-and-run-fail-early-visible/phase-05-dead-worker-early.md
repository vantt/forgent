# Phase 5: A dead worker settles its attempt early

Status: ready. Capability: code:implement. Criterion: 8.

## Inputs
- Audit 1 section 3a: 7 `infra-exec-failed` (135 min) and 3 `infra-no-report` (40 min) runs; each lasted 8 to 35 min.
- The local unit summaries of those runs: `grep -l -E "infra-exec-failed|infra-no-report" .fgos/assignments/*/unit-summary.json`
  (11 present on this machine, 2026-11-26 to 2026-11-28), with their attempt records and supervisor logs beside them.
- `packages/run-result/rust/src/lib.rs` (~:140-175): how `infra-no-report` and `infra-exec-*` are derived.
- `packages/run-supervisor/rust/src/supervise.rs`, `supervise/unix.rs`: the attempt wait loop and what ends it.
- `fgos_process::facts::judge_here` (the process door's liveness judgement), read only.
- `packages/run-supervisor/rust/tests/supervise_crash.rs` (owning tests of a crashing attempt).

## Footprint
- `packages/run-supervisor/rust/src/supervise.rs`, `packages/run-supervisor/rust/src/supervise/unix.rs`,
  `packages/run-supervisor/rust/tests/supervise_crash.rs`,
  `plans/261213-0816-land-and-run-fail-early-visible/reports/infra-failure-measure.md`

## Steps
1. Measure first. For each local infrastructure run, read when the worker process ended (its exit in the attempt
   record or supervisor log) and when the attempt settled, and classify: (a) the worker died and the attempt waited
   on; (b) the worker stayed alive and silent until a ceiling; (c) the worker ended and the harness lost the result.
   Write the table and the time each class cost to `reports/infra-failure-measure.md`.
2. If class (a) holds time: in the attempt wait loop, judge the worker's recorded process identity with the process
   door every 10 s (no new judge, no new heartbeat file); a worker judged dead with no claim and no report ends the
   attempt at once with the existing failure family that derives `infra-exec-failed`, or `no-report` when the process
   exited zero. A live or unjudgeable worker is never touched (design principle 5: decide from the real OS state).
3. If the measure shows the time is class (b) or (c) and not (a), the fix of step 2 still lands only when a test shows
   the loop waits past a dead worker today; otherwise record the finding and the class that holds the time in the
   report, and say so in the commit; the closing report names any remainder as named debt.
4. Test in `supervise_crash.rs`, `a_worker_that_dies_without_a_report_ends_its_attempt_within_a_minute`: start an
   attempt whose fake worker exits (or is killed) without a claim, assert the attempt settles as infrastructure within
   60 s and well before its ceiling. A comment says why no existing crash test proves it.

## Verify
`cargo test -p fgos-run-supervisor --test supervise_crash` passes; `reports/infra-failure-measure.md` classifies every
local run; `cargo clippy -p fgos-run-supervisor -- -D warnings` is clean.

## Rollback
`git revert` the phase commit: the attempt waits as before.
