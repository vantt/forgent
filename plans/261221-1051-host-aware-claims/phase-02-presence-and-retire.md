# Phase 02 — Machine presence and retire

Discussion task T3 (§7 `#task-presence`) and the retire part of T4; design §6 components 3 and 4; decisions D2, D3.
Criteria 4 (the record and the staleness rule) and 5 (retire).

## Inputs

- `plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md` §3 V14, V15, S1-S11 and the proposal P3, P4.
- `docs/platform/identity/spec.md` §5 (no daemon, publish never on a timer of its own; machine keys).
- `packages/identity/rust/src/machine.rs`, `pins.rs`, `signing.rs`, `provider.rs`.
- `apps/fgos/src/wiring/backlog_door.rs` `GitClaims` as the pattern for publishing a ref through the git
  Publication/Remote ports.
- `packages/identity/contracts/identity.read.v1.json`, `identity.write.v1.json`; `apps/fgos/src/cli_projector.rs`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. `packages/identity/rust/src/presence.rs`: the presence record `{machine, handle, seq, at, sig}` (signed with the
   machine key) and a pure staleness judge: given the value last read, the observer's own record of
   `(value, first_seen_local)` and the observer's `now`, the presence is stale when the value is unchanged for at
   least T since `first_seen_local`. Never compare the record's `at` with the observer's clock.
2. The observer's memory of `(machine, value, first_seen_local)` lives under the machine's state root (one small
   file per observed machine, written atomically through the identity crate's existing write helper).
3. `apps/fgos/src/wiring/presence.rs`: `publish()` writes `refs/fgos/presence/<machine-id>` on origin (bump `seq`,
   push without force, a rejected push re-reads and retries once); `read_all()` fetches the presence refs and
   updates the observer memory. Not called by any timer yet (phase 05 wires it into the watcher tick).
4. Add `refs/fgos/presence/` to the git publication port's allowed own-ref namespaces and its fetch refspecs
   (`packages/git/rust/src/publication.rs`, today events, local-events, branch-events, mail-bodies and claims
   only), with a test in `packages/git/rust/tests/publication.rs`.
5. `fgos identity presence [--json]`: read verb listing each machine's presence and `stale`/`fresh` with the age on
   the observer's clock, and `unknown` for a machine whose presence ref never existed; `fgos identity machine retire <id> --reason <text>`: write verb that records a signed
   retirement (`refs/fgos/presence/<id>` replaced by a retired marker), after which the judge answers `retired` and
   claims of that machine are takeable at once. Refuse retiring this machine itself (`retire-self-refused`).
6. Register both verbs in the identity read/write contracts, the CLI projector and the command manifest (regenerate
   the manifest if it is generated).
7. Tests in `packages/identity/rust/tests/presence.rs`: two observers with clocks skewed by hours reach the same
   verdict; a value change resets the age; a retired machine is `retired`; signature mismatch is refused.

## Verify

`fgos coding test run --base <branch point>`; pass when the affected tests and the new tests above are green.

## Rollback

Revert the phase commit; the presence refs it may have pushed in tests live only in test repositories.
