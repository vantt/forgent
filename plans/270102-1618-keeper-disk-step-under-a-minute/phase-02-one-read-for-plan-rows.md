# Phase 2: One read for the rows done plans left open

Capability: `code:implement`

## Inputs

- `plan.md` of this directory: Cause 3 (a cost that arrives with the next release), criterion 4.
- `apps/fgos/src/wiring/supervision/tidy.rs`: `rows`.
- `apps/fgos/src/wiring/backlog_host.rs`: `rows_left_open`, `plan_at_tip`, `close_row_left_open`, `view`; and the other
  caller of `plan_at_tip` (the plan's own close).
- `apps/fgos/src/wiring/branch_refresh.rs`: `trunk_commit` (read only).

## Files it may write

The phase's row in the phase table.

## Steps

1. Write the failing test first: several done plans with open rows, one record read and one fetch.
2. Split `plan_at_tip` into three: find origin's tip, read which rows the plan cites at this tip, and find the files of
   those rows. The plan's own close uses all three, as today. The keeper uses the first two, so it no longer lists the
   backlog directories for each plan.
3. Make `rows_left_open` answer for a list of plans from the caller's record view and one tip. Take both reads as
   arguments or injected functions, so the test counts them. Resolve the tip only when some
   plan needs it. A plan that cannot be read is that plan's failure and does not stop the others.
4. In `tidy::rows`, drop a row from the remaining plans only when the door's answer names it in `closed`, and treat the door's `nothing-to-set` as closed:
   neither raises an event.
5. Move `tidy::rows` and the existing test to the new form and delete the one-plan form.

## Cases to prove

- No done plan has an open cited row: origin is never asked.
- A row under `keepOpen` stays open.
- Two done plans cite the same row: closed once, no failure raised for the second.
- Origin cannot be reached: the last fetched tip is read, as today.
- One plan is missing on the trunk: it is reported and the other plan's rows close.

## Verify

`cargo test -p fgos --test backlog_door`, `cargo test -p fgos --test all backlog_door_schema`, `cargo test -p fgos --test supervision_verbs a_keeper_run_closes_the_rows`,
and `fgos coding test run --base <branch point>`. Pass: all green, no existing assertion weakened.

## Rollback

Revert the phase's commits; no stored data changes.
