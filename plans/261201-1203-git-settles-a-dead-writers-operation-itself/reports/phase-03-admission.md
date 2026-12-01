# Phase 3 report: admission doors settle a proven-dead writer's chain

## What changed

- One step, one door: `refs.rs` `settle_dead_writer_chains(settle, wal, id, resources)` settles every unfinished chain on
  the admitted resources whose writer is another writer than the caller's and is proven dead
  (`incidents::writer_proven_dead`, process half; no Identity proof at these doors), through
  `incidents::settle_pending_chain` with the caller as recorder. Never settled: the caller's own writer, a chain with an
  outcome, a chain whose `git-operation` lock is held (`operation_live`, so admission still answers `resource-busy`),
  an Alive/Unknown/foreign-host judgement, a Land chain (a land's own catch-up settles it), a publication CAS, a
  worktree chain. `Settle { driver, repo, held, writer }` carries what the recovery needs.
- Every ref-admission caller uses it: `change_ref` (its private copy is deleted), `admission_land` (land.rs twice),
  `catch_up_once`, `transfer_refs_with` (remote.rs), `restore.rs` apply, and `scoped_commit.rs` `admit_checkout`
  (which sync.rs and both scoped-commit doors call first, so the later plain `admission` calls in those doors only
  re-check after the settle).
- `refs::admission` (no settle) remains only for `worktree.rs`, which cannot recover another writer's ref chain (it
  holds worktree-admin).

## Choices

- Lock order (publication): the event-seal (58) is taken by the caller before the port exists, so settle-before-seal is
  impossible. The settle takes worktree-admin with `Wait::Ms(0)` and lends that held handle to the recovery
  (`acquire_admin` reuses a lent worktree-admin instead of acquiring it again), so nothing waits on worktree-admin
  while the seal is held. A busy worktree-admin skips the settle and the refusal reports it
  (`worktree-admin busy`). Only worktree-admin is lent, never the seal.
- One door for the filter: `refs::dead_writer_chains` picks the due chains (one `wal.active` read) and
  `refs::settle_chains` settles them; `settle_dead_writer_chains` is the two together. Publication calls the two
  halves (it must probe worktree-admin only when a chain is due); its own copy of the filter is deleted. The shared
  filter already excludes a publication CAS, a Land and a worktree chain, and an empty writer.
- `transfer_refs_with` validates the request first (scope, empty writer, mappings, target) and settles after, lending
  the scope's locks; an invalid request or empty writer never settles.
- Recorder: `recover_transfer` writes `recovered by <recorder>` into the transfer outcome; `inspect_sync` and
  `recover_restore` take the full authority and add `recovered by <recorder>` to the result warnings; a ref recovery
  adds `recoveredBy` to the receipt (the journaled ref outcomes have no free-text field, and changing the log schema
  was out of scope). `RecoveryAuthority` also converts from `(chain writer, recorder)`.
- Cost: each admission reads `wal.active` once more for the settle pass; the scan is bounded in practice by
  compaction, and no mechanism was added for it.
- Doors that hold worktree-admin themselves settle before taking it (`change_ref`, `catch_up_once`, `transfer_refs_with`
  settle ahead of their scope); checkout doors lend their checkout lock to the recovery.
- A failed settle is kept (`Settled`) and attached as `detail.diagnostic` ("settling the dead writer's chain failed:
  ...") to the refusal the same chain then causes, in refs admission, `admit_checkout` and publication.
- `remote.rs` `recover_transfer` now takes `impl Into<RecoveryAuthority>` and records `recovered by <recorder>` in
  the `Outcome::Transfer` details of an attempted chain. A not-yet-attempted chain ends `AbandonedBeforeAttempt`,
  which has no field for a recorder.

## Tests (owning proofs)

- `tests/refs_remote.rs`: `ref_admission_settles_a_dead_writers_chain_and_keeps_refusing_a_live_one`,
  `ref_admission_refuses_busy_and_does_not_settle_while_a_dead_writers_operation_lock_is_held`,
  `a_transfer_settles_a_dead_writers_transfer_chain_on_its_destination_before_admission`.
- `tests/publication.rs`: the two publication tests from the earlier round, unchanged, plus
  `a_failed_settle_of_a_dead_writers_chain_is_named_on_the_refusal` (worktree-admin held by another holder: the
  refusal carries "settling the dead writer's chain failed: worktree-admin busy").
- `tests/refs_remote.rs` `a_ref_chain_settled_for_a_dead_writer_records_the_settling_writer_on_the_receipt` and
  `tests/scoped_commit_sync.rs` `a_sync_chain_settled_for_a_dead_writer_records_the_settling_writer`. The restore
  recorder is not asserted: its fixture lives in `tests/safe_restore.rs`, outside this round's scope.
- `tests/pending_op_liveness.rs`
  `a_live_writers_pending_operation_answers_busy_and_a_killed_ones_chain_is_settled_on_meet`: a catch-up beside a
  live writer's pending push answers busy; once the writer is killed the catch-up settles its chain (the chain gets
  an outcome) and is admitted.
- `tests/scoped_commit_sync.rs`:
  `a_scoped_commit_settles_a_dead_writers_pending_chain_on_meet_and_still_refuses_a_live_one` and
  `a_sync_settles_a_dead_writers_pending_chain_on_meet_and_still_refuses_a_live_one`.
- `recovery.rs` passes the full authority (recorder included) to `recover_transfer`; the transfer settle test in
  `tests/refs_remote.rs` asserts `recovered by other` reaches the transfer outcome.
- `cargo test -p fgos-git` (whole crate) passes; `cargo fmt --all --check` is clean.

## Notes

- `packages/git/rust/src/worktree.rs` still calls the unsettled `admission`; it is correct as is.
