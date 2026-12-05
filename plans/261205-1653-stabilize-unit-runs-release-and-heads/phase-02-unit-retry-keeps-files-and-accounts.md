# Phase 2: A unit retry keeps its files, its candidate's accounts and one runner config

Capability: `code:implement`. Rows: `p-pkznweczr4`, `p-2bkxg66zki`, `p-wqmjucpx44`.

## Facts

- p-pkznweczr4: `finish_pending_commit` in `packages/execution/engine/src/unit_run/run.rs` commits a retried round
  through `commit_pins` / `without_pinned`. With no settled run result on disk it leaves out every inherited in-scope
  file silently. `261204-2320` phase 6 fixed only the settlement side (`pre_existing_dirt_of`); its report
  `plans/261204-2320-stabilize-land-heads-units/reports/phase-06-resumed-unit-commits-inherited.md` names this half.
- p-2bkxg66zki: the lease-conflict rebind in `unit_run/provider_limit.rs` passes
  `tried_bindings_of(ask.attempts, ask.attempt_no + 1)` (`accounts/rotation.rs`), which marks every binding of the
  conflicted candidate tried, so its remaining healthy accounts are dropped. A direct fix can disagree with the replay
  legality check on resume (`assignment_runner/legality.rs`; see
  `plans/261204-1134-tiers-0-8-late-rows/reports/phase-17-fix-a-report.md`).
- p-wqmjucpx44: `bind_with` in `unit_run/run.rs` (about :1300, also :1582 and :1896) passes `self.snapshot_runner()`
  without `with_default_executor` (`packages/execution/rust/src/executor_model.rs`), while decide and execute read
  the mounted config, so a legacy `runner.executor` binds differently.

## Files

`packages/execution/engine/src/unit_run/run.rs`, `unit_run/provider_limit.rs`, `accounts/rotation.rs`,
`assignment_runner/legality.rs`, `packages/execution/engine/tests/unit_run.rs`,
`packages/execution/engine/tests/accounts.rs`.

## Steps

1. In `finish_pending_commit`: when no run result is settled and the round has inherited in-scope files, refuse with
   `PRE_EXISTING_DIRT_UNRECORDED` naming the paths before `commit_round`. Test with the existing
   `settle_inherited_round` helper.
2. One helper in `rotation.rs` that leaves out the conflicted attempt's own candidate bindings when they came from a
   same-candidate rotation or a lost-brief retry; the live rebind and `walk_state_of` both call it, so a resume
   replays the same walk. Tests next to `a_lease_conflict_rebind_carries_what_the_seat_already_tried` and in
   `tests/accounts.rs`.
3. Every bind site in `run.rs` reads `with_default_executor(snapshot)`; one test binds a config with a legacy
   `runner.executor` and gets the executor decide names.

## Verify

`cargo test -p fgos-execution-engine --test unit_run --test accounts` passes; each new case fails on the old code.

## Rollback

Revert the phase commit.
