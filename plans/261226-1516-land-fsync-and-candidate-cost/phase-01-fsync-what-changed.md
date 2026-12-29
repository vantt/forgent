# Phase 1: Fsync only what the step wrote

Capability: code:implement. Decisions: D1, D3, D4. Criteria: 1, 2, 3.

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design, "Fsyncs".
- `packages/git/rust/src/remote.rs`: the fetch branch that calls `sync_downloaded_objects`, and that function.
- `packages/git/rust/src/publication.rs`: `sync_all_objects`, `sync_refs`, `append_after_ref_durable`.
- `packages/git/rust/src/objects.rs`: `sync_loose_objects` and its memo.
- `packages/git/rust/src/refs.rs`: `ref_dirs`, `sync_ref_dirs`, `sync_refs`, `install_pin`.
- `packages/git/rust/src/wal.rs`: `DURABLE_DIRECTORIES`, `durable_identity`, and the comment that says why a directory
  synced once needs no second fsync.
- `docs/platform/git/spec.md`, section 10, "Directory durability is Git's own job".

## Files

The footprint of phase 1 in `plan.md`.

## Steps

1. Write the tests of criteria 2 and 3 first and see the counting ones fail on today's code.
2. In `objects.rs`, add one function that syncs every object directory, and let `remote.rs` and `publication.rs` call it
   in place of their two copies. It keeps the refusal of a symlink (`untrusted-object-directory`).
3. In `objects.rs`, add the fetch rule: list the objects with `rev-list --objects <new tips> --not <old tips>`, pass
   them to `sync_loose_objects(.., false)`, then sync `objects/pack` and `objects/`. Use step 2's full sweep when no old
   tip exists, the list cannot be read whole, or `sync_loose_objects` answers `object-file-corrupt`,
   `untrusted-object-file` or `NotFound`. Any other error, a failed fsync above all, stops the fetch: a second fsync may
   answer ok although the data is lost. Still look at every entry of
   `objects/` and refuse a symlink. The memo of `sync_loose_objects` records whether the file itself was synced: an entry
   made with `false` never satisfies a call with `true`. Call it from the fetch branch of `remote.rs`. The event store's fetch in
   `publication.rs` keeps the full sweep.
4. In `refs.rs`, `sync_ref_dirs` syncs from the ref's own directory up to and including the first directory whose name
   this process already made durable, and always the common directory, because deleting a ref can rewrite `packed-refs`
   there. Reuse the memo in `wal.rs`; do not add a second one. Read a directory's identity before its fsync, and record
   it only after every fsync of the call succeeded. A directory without a readable identity is never recorded.
5. Make `sync_ref_dirs` always concurrent and delete its `concurrent` parameter. The one-by-one retry after `NotFound`
   stays. After the syncs, read the identity of the directory where the chain stopped again; if it is missing or changed,
   read the chain anew with `ref_dirs` and sync all of it, and record nothing in the memo before this look. Test it by pruning between reading the chain and syncing it.
6. `install_pin` calls `sync_loose_objects` for its commit with `false`, instead of syncing the fan-out and
   `objects/` itself.

## Verify

`cargo test -p fgos-git -p fgos-land -p fgos-durable-file`, then
`fgos coding test run --base 261226-1516-land-fsync-and-candidate-cost/plan`. Pass: both green.

## Rollback

Revert the phase's commits. Nothing on disk changes form.
