# Mark, judge and trim

## Inputs

- `packages/distribution/rust/src/targets.rs`: `mark_head_dir`, `trim_to_budget`, `trim_to_budget_and_floor`,
  `trim_shared_to_budget_and_floor`, `Trim`, `in_use_by_process`.
- `packages/distribution/rust/tests/targets.rs`: `filled_land_target`,
  `two_idle_targets_together_free_only_the_floor_shortfall`,
  `a_target_with_an_open_cargo_lock_is_kept_as_in_use_through_the_process_facts`.
- `apps/fgos/src/wiring/worktree.rs`: `trim_json`, `trim_land_target`.
- `packages/process/rust/src/facts.rs`: `scan`, `ScanFilter`, `ProcView`, `Scan`. Read only.
- `packages/git/rust/src/land.rs`: `write_cachedir_tag`. Read only.
- `plan.md`: the facts and criteria 1 and 2.

## Files it may write

`packages/distribution/rust/src/targets.rs`, `packages/distribution/rust/tests/targets.rs`,
`apps/fgos/src/wiring/worktree.rs`, `docs/platform/packaging-distribution/spec.md`.

## Steps

1. In `targets.rs`, take the part of `mark_head_dir` that checks for a real directory and writes the tag into one private
   function. `mark_head_dir` keeps its name checks and calls it.
2. Call that function for each directory in `trim_shared_to_budget_and_floor`, before its trim. An absent directory stays
   absent. If the tag cannot be written, go on: the trim then answers `Unmarked`. A directory that is itself a symlink is
   never trimmed, even when its target carries the tag: `trim_to_budget` and `trim_to_budget_and_floor` answer `Unmarked`
   for it (today, below the disk floor, `size_of` measures the link, the budget becomes 0 and entries go through the link). `trim_to_budget` keeps its tag check.
   Say in the doc comment that callers pass only fgOS's own cargo caches, because the function marks them.
3. Give `Trim::Unmarked` a `bytes` field with the measured size, so a cache that could not be marked can be compared with
   its budget. A size that cannot be read answers `Trim::Failed`, as the other paths do.
4. Extend `in_use_by_process`. After the two existing probes, call `scan` once with `env_keys: ["CARGO_TARGET_DIR"]`. The
   cache is in use when a process:
   - runs an executable named `cargo` and its `CARGO_TARGET_DIR` is this directory (compare canonical paths), or
   - runs an executable that lies inside this directory.

   `Scan::Unsupported` counts as in use. Skip a process whose facts cannot be read, as `file_users` does. Update the doc
   comment: it must say why the lock file is not enough.
5. In `worktree.rs`, let `trim_json` also take the directory's configured budget (`Option<u64>`, before the clamp to the
   disk size). When the size left (`bytes` or `after`) is above that budget, add `"overBudget": true` and
   `"budget": <bytes>`, and make sure the size left is in the state. Without a budget add neither. Existing fields and
   state texts stay as they are.
6. Tests in `tests/targets.rs`. Extend the existing proofs where one already owns the behaviour:
   - an unmarked, filled cache over its budget is marked with `CACHEDIR_TAG_SIGNATURE` and trimmed to its budget by the
     shared trim; an empty unmarked one is marked and otherwise unchanged;
   - an absent cache is not created, and a symlinked one gets no tag and loses nothing, also when its target already
     carries the tag and free disk is below the floor;
   - `trim_to_budget` called directly still leaves an unmarked directory alone, and now reports its size;
   - a live process named `cargo` with `CARGO_TARGET_DIR` set to the cache makes it in use; the same program under another
     name, with the same variable, does not; a program running from inside the cache does. Copy a small system program
     into the scratch directory for this. Gate the test to Linux if macOS hides the environment of such a copy, and say so
     in the gate's comment.
7. In the packaging-distribution spec, paragraph "Closed-lane cargo targets": every kept cache is marked before it is
   trimmed, and what counts as in use. Add one line to the section's decision history with the reason.

## Verify

`cargo test -p fgos-distribution --test all targets::`, then
`fgos coding test run --base <commit before this phase>`. Pass: both green, except drift of the mutation census, which
phase 2 regenerates.

## Rollback

Revert the phase commit.
