# Phase 3 report: worktrees build into the one land target

Status: DONE_WITH_CONCERNS

## What changed

- `packages/execution/checkout/src/create.rs`: after `create()` provisions (`Provision::Full`), it calls
  `point_cargo_at_land_target`. That writes `[build] target-dir` into the worktree's `.cargo/config.toml`. The value is
  `repo_root.join(fgos_git::LAND_CARGO_TARGET)`: the same constant and trusted main root the land door
  (`supervision/land.rs` ~1419) and the release gate (`head_request.rs` ~2220) use. No second path.
- `packages/execution/checkout/tests/checkout.rs`: two tests.
  - `worktrees_made_through_the_door_build_into_the_one_land_target_and_stay_clean`: two worktrees resolve the same
    target, equal to the land target. Both are `git status` clean, the record names the file, and remove succeeds.
  - `a_tracked_cargo_config_gains_the_land_target_and_stays_clean`: a repo-tracked `.cargo/config.toml` keeps its keys,
    gains the target, and stays clean.

## Carrier

The worktree's own `.cargo/config.toml`. The door hands no environment to a unit's builds, and cargo reads this file
for every build started in the worktree. This repo tracks `.cargo/config.toml`, so:

- tracked file: the `[build]` key is added and the file is marked `skip-worktree`, which keeps the checkout clean;
- no such file: it is created, git-excluded through `info/exclude`, and recorded as placed so remove takes it back;
- a file that already names a `target-dir` is left alone, as the land door keeps a caller's own target.

## Verify

`cargo test -p fgos-checkout`: all suites pass (checkout.rs 23, work.rs 23, record.rs 6, unit 1).

## Concerns (need writes outside scope)

1. **The unit and phase worktrees do not go through `create()`.** `packages/execution/checkout/src/work_create.rs`
   (lines ~190 and ~275) calls `provision::provision` directly, so `create_worktree`, `create_dispatch_worktree` and
   `create_verify_checkout` are NOT yet covered. Next step: make `point_cargo_at_land_target` `pub(crate)` and call it
   after `provision::provision` in those places (or move the call into `provision::provision`, which would cover every
   caller). Both files are outside this phase's write scope: listed in `needsWrites`. Criterion 3 as written (two
   worktrees through the door) is met by `create()`; the live unit worktrees need that follow-up.
2. A `skip-worktree` tracked config could make a later `git reset --hard` / resync conflict if upstream changes
   `.cargo/config.toml`. The resync suite still passes; the case is not tested.
3. `info/exclude` is the repo's shared file, so the `/.cargo/config.toml` entry applies to all worktrees of that repo.
   It is harmless for tracked files.
