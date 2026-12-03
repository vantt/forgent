# Phase 2: A unit's attempts end and fall back honestly

Capability: `code:implement`. Wave 2, after phase 1 (`tests/unit_run.rs`, `tests/settlement.rs`). Rows:
`p-3ffeqh36dh`, `p-ppvhyiiwsq`, `p-3zreemu6m3`, `p-vub24ygqlv`.

## Inputs

- `plan.md` Outcome 2, criterion 2; the four rows (Done when; for p-ppvhyiiwsq the Done when is the authority, its
  title reads the other way).
- `packages/execution/engine/src/unit_run/run.rs:363-372`: any error after the agent ran settles `run-error` with no
  text. The exited-with-outbox path in `steps/settle_attempt.rs:283,312` looks right; the row's run directory is the
  regression shape (named in the row).
- `unit_run/run.rs:1525-1530` (`after_attempt`): only `provider-limit` or a lost brief continue the walk; a start
  failure ends the seat. The walk: `unit_run/provider_limit.rs:95`.
- `assignment_runner/legality.rs:416-436` refuses when the recorded binding differs from the recomputed one; the
  fallback attempt carries the old binding (likely `run.rs:1296-1311`, along the lost-brief path).
- Output limit: the receipt outcome `output-limit` (`packages/run-supervisor/rust/src/supervise.rs:75`) falls into
  the catch-all of `raw_result_of` (`settle_attempt.rs` near 320) and settles `infra-exec-failed` with no code. Tier 4
  fixed pi-shaped deltas only; agy's meter needs an agy run record (left as named debt in the row).

## Files it may write

`packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/src/unit_run/provider_limit.rs`,
`packages/execution/engine/src/assignment_runner/legality.rs`, `packages/execution/engine/src/steps/settle_attempt.rs`,
`packages/execution/engine/tests/unit_run.rs`, `packages/execution/engine/tests/settlement.rs`, and its report.

## Steps

1. A clean exit with a valid outbox result settles `done`; any other post-run error carries its concrete text.
2. A failure before the worker starts (`infra-exec-failed` from launch, model rejected, binary missing) is its own
   signal, distinct from a stop after start, and re-binds to the next pool member through the existing walk; the run
   record names both attempts.
3. A fallback after a `not-started` attempt records the binding `executeAssignment` recomputes, so `legality.rs`
   accepts it (or the unit waits for a lane); reproduce first, then fix.
4. `output-limit` settles with a coded cause naming the limit, not the catch-all.
5. One test per behaviour in the files above.

## Verify

`cargo test -p fgos-execution-engine`. Pass condition: criterion 2.

## Rollback

Revert the phase's merge commit.
