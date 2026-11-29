# Phase 1: Name busy apart from broken

Serves D3 and acceptance criterion 1. Capability: `code:implement`.

## Inputs

- `plans/discussions/ds-7zo4bszuq7-confined-heads-locks/DISCUSSION.md` §6 shape item 1, evidence E7, E10.
- `packages/holder-lock/rust/src/scope.rs` (`ScopeError::Acquire`, its `Display` writing `lock-acquire-unavailable: {a:?}`).
- `packages/holder-lock/rust/src/port.rs` (`Acquire::{Held, Timeout, Unavailable}`, `HeldReason`, `UnavailableReason`).
- Every matcher of `ScopeError::Acquire`: `rg -n "ScopeError::Acquire" -g '*.rs'` (gateway_control.rs, dispatch_subs/recover.rs,
  config locks.rs, git refs.rs and land.rs `acquire_or_busy`, mailbox record/mod.rs, engine accounts/state.rs).
- The one text consumer: `src/runner/merge.mjs` (`cause.startsWith('lock-acquire-unavailable')`).
- `docs/platform/holder-lock/spec.md`.

## Files it may write

packages/holder-lock/rust/src/scope.rs, packages/holder-lock/rust/tests/scope_rank.rs,
packages/holder-lock/contracts/holder-lock.port.v1.json, apps/fgos/src/wiring/gateway_control.rs,
apps/fgos/src/wiring/dispatch_subs/recover.rs, packages/config/rust/src/locks.rs, packages/git/rust/src/refs.rs,
packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, packages/mailbox/rust/store/src/record/mod.rs,
packages/execution/engine/src/accounts/state.rs, src/runner/merge.mjs, test/runner/merge.test.mjs,
test/git/land-recovery.test.mjs, docs/platform/holder-lock/spec.md.

## Steps

1. Run impact analysis on `ScopeError` (`fgos dispatch decide --for impact-analysis --json` first; GitNexus
   `impact` upstream when full) and cross-check with `rg`. Record the callers in the commit message body.
2. Make the scope error carry the lock name, and print two codes: `lock-busy` for `Held` and `Timeout` (lock name,
   waited ms, holder pid and holder verb when the predecessor record or the lock status gives them) and
   `lock-unavailable` for `Unavailable` (lock name, named reason, detail, e.g. read-only). Keep `Registry`,
   `InvalidHandle` and `Order` as they are.
3. Move every matcher to the new shape in the same change (L10). `acquire_or_busy` keeps its busy class and its
   specific busy code (`merge-slot-busy` stays the land's code); it only reads the new variant.
4. `merge.mjs`: replace the `lock-acquire-unavailable` prefix match with the two codes: `lock-busy` maps to the
   existing retryable lock-held error, `lock-unavailable` maps to a non-retryable error carrying the reason.
5. Update the port contract and the holder-lock spec to name the two codes; retire the catch-all text everywhere.
6. Extend the owning proofs: `scope_rank.rs` (a held lock prints `lock-busy` with the lock name; an unavailable one
   prints `lock-unavailable` with its reason), the merge test's lock-held route, and the land-recovery assertion.

## Verify

```bash
cargo test -p fgos-holder-lock
cargo test -p fgos-git --test land
node --test test/runner/merge.test.mjs test/git/land-recovery.test.mjs
rg -n "lock-acquire-unavailable" --glob '!plans/**'
```

Pass: tests green, and the `rg` returns nothing.

## Rollback

Revert the phase's commit; nothing outside the code changes.
