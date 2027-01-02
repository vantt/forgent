# Phase 2: One read for the rows done plans left open

Capability: `code:implement`

## Inputs

- `plan.md` of this directory: Cause 3, criterion 4.
- `apps/fgos/src/wiring/supervision/tidy.rs`: `rows`.
- `apps/fgos/src/wiring/backlog_host.rs`: `rows_left_open`, `plan_at_tip`, `close_row_left_open`, `view`; and the other
  caller of `plan_at_tip` (the plan's own close).
- `apps/fgos/src/wiring/branch_refresh.rs`: `trunk_commit` (read only).

## Files it may write

The phase's row in the phase table.

## Steps

1. Write the failing test first: several done plans with open rows, one record read and one fetch.
2. Split `plan_at_tip` into "find origin's tip" and "read the plan at this tip". The plan's own close calls both, as
   today.
3. Make `rows_left_open` answer for a list of plans from one record view and one tip. Resolve the tip only when some
   plan needs it. A plan that cannot be read is that plan's failure and does not stop the others.
4. Move `tidy::rows` and the existing test to the new form and delete the one-plan form.

## Cases to prove

- No done plan has an open cited row: origin is never asked.
- A row under `keepOpen` stays open.
- Two done plans cite the same row: closed once, no failure raised for the second.
- Origin cannot be reached: the last fetched tip is read, as today.
- One plan is missing on the trunk: it is reported and the other plan's rows close.

## Verify

`cargo test -p fgos --test backlog_door`, `cargo test -p fgos --test all supervision_verbs::a_keeper_run_closes_the_rows`,
and `fgos coding test run --base <branch point>`. Pass: all green, no existing assertion weakened.

## Rollback

Revert the phase's commits; no stored data changes.
