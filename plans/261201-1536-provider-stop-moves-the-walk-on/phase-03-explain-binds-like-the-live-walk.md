# Phase 3: explain binds like the live walk

Capability: `code:implement`. Acceptance criterion 3 of `plan.md`.

## Inputs

- `plan.md` of this plan (Outcome item 3, Authority map row "explain and the live walk share one account view").
- `packages/execution/rust/src/explain.rs`: `explain_capability` (unit with `"writes": []`, `walk: &NULL`,
  `account_state: None`), `explain_seat`, `accounts_of` (disabled or no login store).
- `packages/execution/rust/src/accounts.rs` `account_view` (lease overlay `quarantinedUntil`, CLIs with a login
  store), used by `bind.rs` `bind_step`.
- `apps/fgos/src/wiring/unit_run_host/accounts.rs` (the host's `LeaseOverlay` and how it is passed to `bind`).
- `apps/fgos/src/wiring/dispatch_decide.rs` `explain_flow`.
- `packages/execution/engine/src/planning/bind_facade.rs` and `tests/planning.rs`
  `bind_facade_explains_a_seat_with_its_walk`.
- `apps/fgos/tests/cli_tests.rs` `dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node`.
- Evidence: backlog row p-2gucjbaqev (unit run `unit-run-1796002866479-9373ed91`, attempts `1`, `1-fb1`, `1-fb2`).

## Files it may write

- `packages/execution/rust/src/explain.rs`
- `packages/execution/rust/src/accounts.rs`
- `packages/execution/engine/src/planning/bind_facade.rs`
- `packages/execution/engine/tests/planning.rs`
- `apps/fgos/src/wiring/dispatch_decide.rs`
- `apps/fgos/src/wiring/unit_run_host/accounts.rs`
- `apps/fgos/tests/cli_tests.rs`

## Steps

1. Write the failing test first in `tests/planning.rs`: a runner config with three candidates for one capability,
   the second pool's only account quarantined in the lease overlay. Expect explain to mark that pool unusable and
   name the third candidate next, and a live bind with the same overlay after the first candidate's provider
   limit to bind the third candidate.
2. Give explain the live overlay: `explain_flow` builds the same `LeaseOverlay` the unit-run host builds (move
   its builder to one function in `unit_run_host/accounts.rs` that both wiring paths call; no copy) and passes it
   as `account_state`.
3. Make explain judge accounts with `account_view` and delete `accounts_of`; its fields that callers print
   (disabled, no login store) come from `account_view` or are dropped if `account_view` does not know them.
4. Posture: measure whether `"writes": []` (read-only) changes the candidate order for `code:implement` against a
   writing unit. If it does, explain binds a write capability (`code:implement`) as a writing seat, the posture its
   live seats use; otherwise leave the posture alone. Record the measurement in the phase's commit summary.
5. Update `cli_tests` `dispatch_explain_...` to the new output; explain still starts no Node.

## Verify

`cargo test -p fgos-execution-engine --test planning`, `cargo test -p fgos --test cli_tests dispatch_explain`
and `cargo test -p fgos-execution --test golden_bind` pass; `rg -n "fn accounts_of" packages/execution` prints
nothing.

## Rollback

`git revert <sha>` of this phase's squash commit.
