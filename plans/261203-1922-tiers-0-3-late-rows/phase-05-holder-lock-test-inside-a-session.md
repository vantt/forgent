# Phase 5: The holder-lock status test passes inside a session

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-eizmugbkd7`.

## Inputs

- `plan.md` Outcome 5, criterion 6; the row (Done when).
- `packages/holder-lock/rust/src/status.rs:1183`
  `a_holder_that_is_not_a_fgos_process_is_a_problem_and_a_free_file_is_not` holds the lock from the test process;
  `origin.rs:71` `own_origin` classes a holder with `FGOS_STATE_ROOT` in its environment as an fgOS host, so inside a
  session (every worker and gate) the test sees 0 problems, not 1.

## Files it may write

`packages/holder-lock/rust/src/status.rs`, and its report.

## Steps

1. Hold the lock from a child process started with `FGOS_STATE_ROOT` removed from its environment; the test asserts
   what it asserts today. The production rule in `origin.rs` stays.

## Verify

`cargo test -p fgos-holder-lock`, once with `FGOS_STATE_ROOT` set and once with `env -u FGOS_STATE_ROOT`. Pass
condition: criterion 6.

## Rollback

Revert the phase's merge commit.
