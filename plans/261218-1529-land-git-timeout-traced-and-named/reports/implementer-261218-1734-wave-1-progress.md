# Wave 1 progress: phases 2 and 4

Progress note, not the closing report. Branch `plan/gt15`, worktree `forgent-worktrees/gt15`, base `origin/main`.
Plan status unchanged (`draft`).

## Phase 4: a retry settles its own dead run's chain (done on the branch)

- `packages/git/rust/src/land.rs` `catch_up_main_checkout_settling`: a pending Land chain of the caller's own writer
  is settled once `wal::writer_process_dead` judges its recorded process dead (Identity is not asked: the caller is
  that writer); another writer's chain keeps `incidents::writer_proven_dead`. The settle still goes through
  `settle_pending_chain` (direct authority for an own chain); every other condition is unchanged.
- Proof, extending the two owning tests in `packages/git/rust/tests/land_push_catch_up.rs`:
  `catch_up_settles_a_pending_land_of_a_writer_proven_dead_and_lands` (own chain, recorded pid that never runs:
  settled, outcome written, main fast-forwarded) and
  `catch_up_keeps_refusing_a_pending_land_of_a_writer_not_proven_dead` (own chain, recorded process is the live
  test process, Identity proof answering true for everyone: still `resource-recovery-required`, pins kept).
  Red before the change: `OperationError { cause: "resource-recovery-required", operation_id: Some("own-dead-land") }`
  at the dead case's `unwrap`.
- `docs/platform/git/spec.md`: the catch-up row, the recovery rule and one decision-history line (2026-12-18).
- The plan's proof command `cargo test -p fgos-git --test land_push_catch_up` names a test target that does not
  exist: the file is a module of the aggregate `all` binary. The command that runs it is
  `cargo test -p fgos-git --test all -- land_push_catch_up::` (and `incidents::`).
- `set_writer_process_pid` and `NEVER_A_PID` are a narrowed copy of the `incidents.rs` helper, put in
  `land_push_catch_up.rs` to stay inside the footprint; folding both into `tests/support/land.rs` is a follow-up for
  phase 3 (the support file is included by eight test files, so the move needs a `dead_code` decision there).

## Phase 2: trace (done)

`reports/trace-land-git-timeout.md`. In short: at load 20 to 35 no Git argv passed its deadline (closest: the
scoped commit's `ls-files --others` at 16.8 s against 120 s, cold). Most of a land's wall time is host time with
no Git alive (fsync of durable writes, CPU wait), multiplied by the spawn count, which grows with linked worktrees
(3.9 per worktree for a paths land or checkpoint, 17 for a branch land) through `refs.rs` `checkouts`. The slowest
whole-checkout read is `scoped_commit.rs` `dirty_paths`, which is outside the plan's footprint.

## Left for phases 1 and 3

- Phase 1 (after the Iron Law plan lands): refusal names step and Git command (land crate, host wiring,
  observe-kinds).
- Phase 3: change the reads the trace names (`checkouts` per-worktree spawns; catch-up dirty check to the move's
  paths), decide whether `scoped_commit.rs` joins the footprint, the land spec and changelog, and the closing gate on
  the combined tree. The trace did not reach a load where a call passed its deadline, so criterion 4 rests on spawn
  count and read scope, not on a measured timeout; the lead judges whether that is the plan's Risk 1.
