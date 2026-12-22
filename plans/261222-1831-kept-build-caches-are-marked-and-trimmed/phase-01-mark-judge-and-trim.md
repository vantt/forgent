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
- `packages/execution/checkout/src/provision.rs`: `point_cargo_at_seat_target`, which points cargo in a unit worktree at
  the seat cache through `.cargo/config.toml`, without the variable. Read only.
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
   its budget. A size that cannot be read answers `Trim::Failed`, as the other paths do. For a directory that is itself a
   symlink, measure the directory it points to, not the link: `size_of` on the link answers a few bytes, and the cache
   would then never be named as over budget.
4. Extend `in_use_by_process`. After the two existing probes, call `scan` once with `env_keys: ["CARGO_TARGET_DIR"]`. The
   cache is in use when a process:
   - runs an executable named `cargo` and its `CARGO_TARGET_DIR` is this directory. Compare canonical paths. A relative
     value is joined to that process's own `ProcView.cwd` first, never to the working directory of the keeper;
   - runs an executable named `cargo` without that variable, and the nearest `.cargo/config.toml` that names a
     `target-dir`, looking from its `cwd` upwards, names this directory by its absolute path. This is how a cargo started
     by hand in a unit worktree uses the seat cache, and its doc-test step can last minutes with no lock held. Match the
     `target-dir` line the way `point_cargo_at_seat_target` writes it (a JSON string); add no TOML parser;
   - runs an executable that lies inside this directory.

   `Scan::Unsupported` counts as in use. Skip a process whose executable or environment cannot be read, as `file_users`
   does. A readable `cargo` whose directory cannot be settled counts as in use: its `cwd` is needed and unreadable, or
   resolving its path fails for any reason other than the path not existing. A path that does not exist is not this cache.
   Update the doc comment: it must say why the lock file is not enough. The non-Unix version stays as it is: it keeps
   every cache, and phase 2 names one that stays over budget.
5. In `worktree.rs`, let `trim_json` also take the directory's configured budget (`Option<u64>`, before the clamp to the
   disk size). When the size left (`bytes` or `after`) is above that budget, add `"overBudget": true` and
   `"budget": <bytes>`, and make sure the size left is in the state. Without a budget add neither. Existing fields and
   state texts stay as they are.
6. Tests in `tests/targets.rs`, except the last one below. Extend the existing proofs where one already owns the
   behaviour:
   - an unmarked, filled cache over its budget is marked with `CACHEDIR_TAG_SIGNATURE` and trimmed to its budget by the
     shared trim; an empty unmarked one is marked and otherwise unchanged;
   - an absent cache is not created, and a symlinked one gets no tag and loses nothing, also when its target already
     carries the tag and free disk is below the floor; its answer carries the size of the directory it points to;
   - `trim_to_budget` called directly still leaves an unmarked directory alone, and now reports its size;
   - a live process named `cargo` with `CARGO_TARGET_DIR` set to the cache makes it in use; the same program under another
     name, with the same variable, does not; a program running from inside the cache does;
   - a `cargo` with a relative `CARGO_TARGET_DIR` and a working directory other than the test's makes the cache it really
     names in use, and does not make in use a cache that the same text would name from the test's own directory;
   - a `cargo` without the variable, started below a directory whose `.cargo/config.toml` names the cache, makes it in
     use; one whose file names another directory does not;
   - a `cargo` whose needed `cwd` is unreadable makes the cache in use. Prove this on a private function that judges one
     `ProcView`, with a view built by hand, because a live process cannot be made to hide only its `cwd`. This one test
     goes in a `#[cfg(test)]` module inside `src/targets.rs`: `tests/targets.rs` is a separate crate and cannot call a
     private function. Do not make the function public for it.

   For the live processes, copy a small system program into the scratch directory. Gate these tests to Linux if macOS
   hides the environment of such a copy, and say so in the gate's comment.
7. In the packaging-distribution spec, paragraph "Closed-lane cargo targets": every kept cache is marked before it is
   trimmed, and what counts as in use. Add one line to the section's decision history with the reason.

## Verify

`cargo test -p fgos-distribution targets::` (unit and integration tests), `cargo check -p fgos --all-targets` (the first
command does not compile `apps/fgos/src/wiring/worktree.rs`), then
`fgos coding test run --base <commit before this phase>`. Pass: both green, except drift of the mutation census, which
phase 2 regenerates.

## Rollback

Revert the phase commit.
