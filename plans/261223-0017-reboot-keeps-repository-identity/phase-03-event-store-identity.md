# Phase 3: The event store uses the same identity

Capability: code:implement

## Inputs

- `plan.md`, section Design and acceptance criteria 1, 2 and 3.
- `packages/git/rust/src/common_dir_identity.rs` from phase 1.
- `packages/event-store/rust/src/identity.rs`; `packages/event-store/rust/tests/registry_identity_layout.rs`.
- `docs/platform/event-store/spec.md` section 8, the paragraph "Moving a clone", and section 5.

## Files

`packages/event-store/rust/**`, `docs/platform/event-store/spec.md`.

## Steps

1. Delete the Linux `dev_ino`. On Linux a new store writes the form phase 1 builds. The macOS and Windows functions stay.
2. On Linux, `StoreIdentity::open` accepts what `accepts` allows; the machine id check stays first and strict.
   `store.json` is never rewritten.
3. `initialize_under_append_lock`, which every append calls, also calls `ensure` once the store is accepted, so a
   repository that only appends events is protected before the next reboot. The read path writes nothing.
4. When the inode matches but the device is unknown, the refusal keeps the code `event-store-store-moved` and says that the
   disk was renumbered and which doctor fix repairs it. For another inode the present text stays.
5. Add a reader that answers the recorded machine id and common directory identity without judging them; the doctor needs
   both for a store that is refused.
6. Extend `registry_identity_layout.rs`: a store with an alias device opens and appends with `store.json` unchanged; the
   same store without the record is refused with the new text; a copy that carries the record is refused; an old store
   gains the record at its next append.
7. Update the spec paragraph and section 5, and add a dated clarification.

## Verify

`cargo test -p fgos-event-store --test all registry_identity_layout` passes, then
`fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit.
