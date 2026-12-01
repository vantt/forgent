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
- `cargo test -p fgos-git --no-fail-fast`: everything passes except `tests/pending_op_liveness.rs`
  `a_live_writers_pending_operation_answers_busy_and_a_killed_one_recovery_required`. Its second half asserts that a
  catch-up beside a killed writer's pending push refuses `resource-recovery-required`; that is the behaviour this
  change retires (the catch-up now settles the dead writer's chain and is admitted). The live half stays valid.

## Needs writes outside the scope

- `packages/git/rust/tests/pending_op_liveness.rs`: change the killed-writer half to assert the catch-up settles the
  chain (chain gets an outcome, no `resource-recovery-required`); the live half is unchanged.
- `packages/git/rust/tests/scoped_commit_sync.rs`: one test each proving a scoped commit and a sync settle a dead
  writer's chain on meet (owning file of those doors).
- `packages/git/rust/src/recovery.rs` line ~280: pass `authority` instead of `authority.authority` to
  `recover_transfer`, so the recorder reaches the transfer outcome.
- `packages/git/rust/src/worktree.rs` line ~642: still calls the unsettled `admission`; it is correct as is.
