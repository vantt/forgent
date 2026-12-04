# Phase 3 report: worktrees build into the one land target

Status: DONE_WITH_CONCERNS

## What changed

- `packages/execution/checkout/src/provision.rs`: `point_cargo_at_land_target` (with `CARGO_CONFIG`, `git_in`) now lives
  here and `provision::provision` calls it once, after the placed record is written. Every caller passes through it:
  `create()`, `create_worktree`, `create_dispatch_worktree` (delegates to `create_worktree`) and `create_verify_checkout`.
  Carrier and behaviour are unchanged: `[build] target-dir` in the worktree's `.cargo/config.toml`, value
  `repo_root.join(fgos_git::LAND_CARGO_TARGET)`; a tracked file is marked skip-worktree, an own file is git-excluded and
  recorded as placed; a file already naming a target is kept.
- `packages/execution/checkout/src/create.rs`: the call and the helper are removed (one call site); imports trimmed.
- `packages/execution/checkout/tests/checkout.rs`: new case
  `a_unit_worktree_made_by_the_work_door_also_builds_into_the_land_target_and_stays_clean` (via `create_worktree`:
  resolves the land target, `git status` clean, record names `.cargo/config.toml`). The two earlier cases are unchanged.

- `packages/execution/checkout/src/orphan.rs`: `relocate_orphaned_checkout` now runs the move inside
  `remove::around_removal`, the same door `remove` uses. What the placed record lists (files verified by digest or
  symlink target, empty placed dirs, regenerable paths) is set aside before the Git port judges the checkout, withdrawn
  with the record on success, and put back on a refusal. Any other ignored byte still reaches the port and is still
  refused with `worktree-ignored-bytes-preserved`. `create_worktree` provisions the moved checkout afresh, which
  re-places `.cargo/config.toml` at the new path.

## One door for Git

- `packages/git/rust/src/worktree.rs`: new public `GitDriver::mark_skip_worktree(repo, held, paths)`. It shares
  `skip_worktree_call` (the `worktree_call` / `update-index --skip-worktree` path) with worktree add, so there is still
  one spawn site. With no held handles it takes the worktree-admin hold itself; a repo without a work tree is refused.
- `packages/git/rust/tests/worktree.rs`: `marking_a_tracked_path_skip_worktree_hides_its_local_edit_and_refuses_an_untracked_one`.
- `provision.rs` now uses the door for all three needs: tracked check via `GitDriver::tracked_paths` (`is_tracked`),
  `info/exclude` via `RepoHandle::common_dir()`, skip-worktree via the new verb. `git_in` is deleted.
  `point_cargo_at_land_target` now returns the crate `Result`.
- `node scripts/git-one-door-scan.mjs --root .`: 0 undeclared sites.

## Verify

`cargo test -p fgos-checkout` (all test files) passes, including work.rs
`an_existing_clean_checkout_of_the_branch_is_moved_to_the_new_directory_never_destroyed`. The refusal for unrecorded
ignored bytes is owned by the Git port's own tests (`packages/git/rust/tests/worktree.rs`) and is untouched.

## Remaining concerns

1. A tracked `.cargo/config.toml` is marked skip-worktree. If upstream changes that file, a later reset, resync or
   branch switch may conflict or hide the change. Not tested; the repo does track `.cargo/config.toml` (since 7c1ae9c09c), so this path is live.

2. `info/exclude` is the repo's shared file, so the `/.cargo/config.toml` entry applies to all worktrees of that repo.
3. No checkout-level test proves relocation still refuses an unrecorded ignored file through this door; the Git port
   owns that behaviour.
