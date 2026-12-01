# Phase 3: Admission doors settle a proven-dead writer's chain

Capability: `code:implement`. Wave 2, after phase 1. Row: `p-dgsxugpdgd`.

## Inputs

- `plan.md` Outcome 3 and criteria 1-2; phase 1's `writer_proven_dead` and its report.
- `packages/git/rust/src/publication.rs`: `admit_pending` (about 253-290; refuses any attempted non-publication chain
  on the ref with `operation-recovery-required`), `transfer_id` (1373-1384, mints `remote-<pid>-<nanos>-<n>`), the
  writer from `authority.writer` (about 1425).
- `packages/git/rust/src/refs.rs` 150-168 (`operation_live`, then `resource-busy` or `resource-recovery-required`).
- How the event store passes its writer: `packages/git/node-addon/src/git.rs` about 87 (`HolderAuthority::new`), read
  only. Note what writer string it passes in the phase report.
- Owning tests: `packages/git/rust/tests/publication.rs`, `packages/git/rust/tests/refs_remote.rs`.

## Files it may write

`packages/git/rust/src/publication.rs`, `packages/git/rust/src/refs.rs`, `packages/git/rust/tests/publication.rs`,
`packages/git/rust/tests/refs_remote.rs`.

## Steps

1. In `admit_pending`, for another writer's attempted chain on the ref: settle it through `settle_pending_chain` when
   `writer_proven_dead` holds, then admit; otherwise refuse with the current code. The identity half comes from the
   caller's authority as it does for recover; a caller with no identity proof passes the process half alone.
2. In ref admission (`refs.rs`), do the same before answering `resource-recovery-required`. A held lock stays
   `resource-busy`.
3. The settle records the settling writer, as recover does, so the chain's history says who settled it and why.
4. Tests: a publication that meets a dead writer's RemoteTransfer chain settles it and publishes; a live writer's
   chain still refuses `operation-recovery-required`; ref admission settles a dead writer's chain and still answers
   `resource-busy` for a live one.

## Verify

`cargo test -p fgos-git --test publication --test refs_remote` passes. Pass condition: criterion 2 and the admission
half of criterion 1.

## Rollback

Revert the phase's merge commit; the doors refuse again and recover remains the only path.
