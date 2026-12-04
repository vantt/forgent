# Phase 13: A re-logged-in account leaves quarantine by itself

Capability: `code:implement`. Wave 1. Row: `p-5tgrsqevy3` (seat-binding; fix site T5, the account door's state;
added 2026-12-04 at the supervisor's request).

## Inputs

- `plan.md` Outcome 12, criterion 13; the row's Done when; related rows p-aotskcx4ys, p-njgws5wsex, p-ufgicxjfij
  (different causes, not in scope).
- `packages/execution/engine/src/accounts/state.rs`: `is_quarantined` near 184-200 (a `manual-clear` quarantine holds
  until cleared by hand), `read_account_states` near 559-611 (quarantine `probe`, `kind`, `reasonCode`), the state lock
  (`with_state_lock`); `credential_store_dir` near 99 (the login store).
- Callers that record a probe result (`apps/fgos/src/wiring/dispatch_subs/probes.rs`, `apps/fgos/src/wiring/unit_run_host/accounts.rs`;
  read only: tier-9 phase 7 writes `probes.rs`).
- `packages/execution/engine/tests/accounts.rs`.

## Files it may write

`packages/execution/engine/src/accounts/state.rs`, `packages/execution/engine/tests/accounts.rs`, its report.

## Steps

1. In the account door, under the state lock: a passing probe result recorded for a quarantined account clears its
   provider-capacity quarantine; a login store whose modification is newer than the quarantine's start clears it at the
   next read. A failing probe keeps it. No caller changes: callers already record through the door; if one bypasses it,
   say so in the report.
2. Tests: cleared after a passing probe; cleared after a fresh login; kept after a failing probe; a quarantine of
   another kind than provider capacity is untouched.

## Verify

`cargo test -p fgos-execution-engine --test accounts`. Pass condition: criterion 13.

## Rollback

Revert the phase's merge commit; quarantines are again cleared by hand.
