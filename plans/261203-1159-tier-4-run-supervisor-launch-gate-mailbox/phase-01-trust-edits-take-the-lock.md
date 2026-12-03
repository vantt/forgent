# Phase 1: Trust edits take their lock

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-dlnzf4fqru`.

## Inputs

- `plan.md` Outcome 1, criterion 1; the row (Done when).
- `packages/run-supervisor/rust/src/controller/trust_store.rs`: `seed_trust` (698-747) takes the
  `agent-trust-store` lock and refuses `store-busy`; `seed_codex_trust` (947), `remove_codex_trust` (996),
  `seed_agy_trust` (1360) and `remove_agy_trust` (1418) take none. `seed_codex_hook_trust` (1190) writes a private
  config and needs no shared lock.
- Callers, unchanged: `packages/execution/engine/src/steps/cleanup_trust.rs:37-38`,
  `packages/execution/engine/src/transport_round/round.rs:499,508`.
- Contract `packages/run-supervisor/contracts/controller/trust-store.v1.json` (read only; edit only if it names
  the lock per function).
- Test `packages/run-supervisor/rust/tests/controller_trust_store.rs`.

## Files it may write

`packages/run-supervisor/rust/src/controller/trust_store.rs`,
`packages/run-supervisor/rust/tests/controller_trust_store.rs`, and its report.

## Steps

1. Lift the lock body of `seed_trust` into one private helper that takes the store path and a closure; make the
   five shared-store edits (`seed_trust` and the four) run through it. Same lock name, same `store-busy` refusal.
2. Extend the owning test: with the lock held, each of the four edits is refused `store-busy` and the store bytes are
   unchanged; with it free, each succeeds.

## Verify

`cargo test -p fgos-run-supervisor --test controller_trust_store`; `cargo test -p fgos-run-supervisor -p
fgos-execution-engine`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
