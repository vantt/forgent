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
  impossible. The settle now probes worktree-admin with `Wait::Ms(0)` first and skips the settle when it is busy
  (reported on the refusal). Residual: after the probe the recovery takes worktree-admin with its own 5000 ms wait
  (hard-coded in `recovery.rs`/`incidents.rs`, outside this scope); that wait is bounded, not a deadlock.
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
- `tests/publication.rs`: the two publication tests from the earlier round, unchanged.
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
