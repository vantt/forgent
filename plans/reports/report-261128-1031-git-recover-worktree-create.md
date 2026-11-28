# git recover settles a dead-writer worktree operation

Branch `git-recover-worktree-create`. Not landed.

## Cause
`fgos git recover` (`recover_git_operations`, `packages/git/rust/src/incidents.rs`) only passed
`Land`, `ScopedCommit`, `RemoteTransfer` and main-checkout catch-up chains to the driver's
`reconcile_operation` (the `RECOVERABLE_KINDS` filter). A pending `WorktreeCreate` was therefore never
looked at, although `reconcile_operation` already routes the three worktree kinds to the record-only
`repair_worktree_registration`. The chain stayed open, so `fgctl upgrade` (`git_gate::check_wal`) refused.

## Fix
- `WorktreeCreate`, `WorktreeMove`, `WorktreeRemove` join the recoverable kinds (one door, no new mechanism).
- The worktree repair has no writer check, so a chain of another writer is settled only when `writer_is_dead`
  proves it; otherwise it is kept with cause `worktree-writer-not-proven-dead` and its writer named (the
  existing `--confirm-writer-dead` text applies).
- The repair itself is unchanged: a create whose registration and path are absent is closed as not observed;
  a registered, complete checkout is finished; a half-made one is only unlocked and left for inspection. It
  deletes no worktree.

## Proof
`packages/git/rust/tests/incidents.rs`:
`a_worktree_create_of_a_dead_writer_is_settled_by_recover_and_stops_blocking_the_operation_scan`
(kept while the writer is not proven dead; settled once it is; the scan's unresolved count and status
pendingCount drop to 0; no checkout is made). `cargo test -p fgos-git --test incidents` 17/17,
`--test recovery_matrix` and `--lib incidents` green.

## Also changed
Spec `docs/platform/git/spec.md` (recovery bullet), changelog fragment, mutation census regenerated.
The command description strings in the registry/manifests still say "Land, ScopedCommit and
remote-transfer"; left as is (generated contracts).

## Live finding (dev host against the main repository)
The live op is `worktree-ef8cca90f0351e345f508291de639873`: a create of
`/home/vantt/projects/forgent-worktrees/261127-1535-plan-claim-who-and-where-p05` (branch
`plan-claim-who-and-where/p05`), registered and complete. With the first fix alone, `recover` reached it and kept it
with `worktree-create-strip-incomplete`: the checkout still has `.fgos` (the create was killed before its strip step
and a lead has worked in it since). The repair now records such a create as not completed and leaves the checkout
alone (test `a_dead_writers_registered_create_with_worker_state_is_settled_and_its_checkout_kept`, red before the
change). The final run of the live `recover` with this change was not done; run it after landing.
