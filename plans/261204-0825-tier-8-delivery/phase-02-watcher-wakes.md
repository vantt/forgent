# Phase 2: The watcher wakes only when it should

Parked: lane-pool-full, every code:implement unit refused start on 2026-12-04 (event e70b360f6a22eccc); lifts: supervisor

Capability: `code:implement`. Wave 1. Rows: `p-du3gbevrs5`, `p-xpeg4jshiu`, `p-ogziciqtrb` (the written rule).

## Inputs

- `plan.md` Outcome 2, criteria 2-3; the three rows (Done when).
- `packages/supervision/rust/src/watcher.rs` near 535-541 (the fallback skips only `StartReview`), near 26-31 (action
  kinds), near 353-366 (tick pace).
- `core/watcher/pace/watcher-active.query.json` (`where_latest` only `fgos.plan.to = running` or a live lead);
  `core/watcher/definitions/session-no-result.query.json`; `core/watcher/README.md`.
- p-4uqiyjwrtd (a live idle lead raises no event): a true idle lead must still reach the supervisor.
- Test: `packages/supervision/rust/tests/watcher.rs`.

## Files it may write

`packages/supervision/rust/src/watcher.rs`, `packages/supervision/rust/tests/watcher.rs`, `core/watcher/**`, and its
report.

## Steps

1. Make the unhandled-event fallback skip every kind whose action is not `wake-supervisor`. Test: an unhandled
   `session-idle` row with action `none` makes no wake; the idle-lead path of p-4uqiyjwrtd still wakes.
2. Make a plan or discussion status change count as activity for the pace query (or make the next tick full); test
   that the idle interval still holds when nothing changed.
3. Write the `session-no-result` rule (what it means, when it wakes) where its definition lives.
4. Record in the report the exact query to re-measure both counts after activation (criterion 3).

## Verify

`cargo test -p fgos-supervision --test watcher`. Pass condition: criterion 2.

## Rollback

Revert the phase's merge commit.
