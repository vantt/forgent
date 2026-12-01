# Phase 3 report: admission doors settle a proven-dead writer's chain

## What changed

- `publication.rs` `admit_pending`: before the borrow check, `settled_dead_writer_chain` settles an unfinished chain of
  ANOTHER writer on the bound ref through `incidents::writer_proven_dead` then `settle_pending_chain` (recorder = the
  caller's writer). The publication authority holds no Identity proof, so the identity half is `|_| false` and the
  process half alone decides. Not settled, so refused as before: the caller's own writer, a chain with an outcome, a
  `PublicationCas` (settled only by the port's own `recover`), an `Alive`/`Unknown`/foreign-host judgement, a chain with
  no recorded writer process, a failed settle.
- `refs.rs` `change_ref`: `settle_dead_writer_chains` runs before the worktree-admin lock (the recovery takes it
  itself) and settles unfinished RefUpdate/RefDelete/RemoteFetch/RemotePush chains on the ref the same way, skipping any
  chain whose `git-operation` lock is held (`operation_live`). Admission then answers as before: a live chain is still
  `resource-recovery-required`, a held lock still `resource-busy`.

## Writer string the event store passes

`packages/git/node-addon/src/git.rs` `GitPublication::new` takes `writer: String` and hands it to
`HolderAuthority::new` (about line 87-95). It is the JS caller's `writer` option; `src/git/inspect.mjs` `gitWriter()`
supplies `String(resolveWriterIdentity().id)`, the session's Identity id. So it is per session, not a constant: another
session's chain is "another writer" and the process proof applies; the event store's own earlier chains are not.

## Tests (owning proofs)

- `tests/publication.rs`: `a_publication_settles_a_dead_writers_transfer_chain_and_refuses_a_live_writers`,
  `a_publication_never_settles_its_own_writers_transfer_chain_even_with_a_dead_recorded_process`.
- `tests/refs_remote.rs`: `ref_admission_settles_a_dead_writers_chain_and_keeps_refusing_a_live_one`.
- `cargo test -p fgos-git` (whole crate) passes.

## Findings the plan text did not foresee

1. A live OTHER writer's chain meeting a publication refuses with `publication-borrow-unavailable` (code Refused), not
   `operation-recovery-required`: `validate_publication_borrow` rejects a foreign writer first, as before this change.
   `operation-recovery-required` is what the caller's own attempted non-publication chain gets. Both stay unsettled;
   the test asserts each real code. Criterion 2's wording "live writer's chain still refuses operation-recovery-required"
   holds for the own-writer shape only.
2. The settle's recorder is not stored for a RemoteFetch/RemotePush: `remote.rs` `recover_transfer` takes only
   `authority.authority` and ignores `recorder`, so the chain history does not name the settling writer for transfers
   (step 3 holds for what `settle_pending_chain` already records, not for transfers). Fix needs `remote.rs` (out of scope).

## Needs writes outside the scope

- `packages/git/rust/src/remote.rs`: record the recorder in `recover_transfer` (finding 2).
- Ref admission via `refs::admission` / `admission_land` called from `restore.rs`, `worktree.rs`, `scoped_commit.rs`,
  `sync.rs`, `land.rs`, `remote.rs` takes no driver or caller writer, so those doors still refuse
  `resource-recovery-required` for a dead writer's chain (the land catch-up already settles; `change_ref` now does).
  Extending them means threading the driver, repo and writer through those callers.
