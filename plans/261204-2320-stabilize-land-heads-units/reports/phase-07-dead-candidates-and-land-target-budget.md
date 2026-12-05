land: trim the land target after each land and harden candidate reclaim

# Phase 7 report

## What changed per step

1. **Refused candidates** (`packages/git/rust/src/incidents.rs`, `worktree.rs`). `free_retained_land` still tries the normal release. When the refusal names `worktree-dirty-preserved`, `worktree-delivery-unproven` or `resource-recovery-required`, it calls `GitDriver::reclaim_refused_land_candidate`. `land.rs` in supervision already prints the kept notes, so it needed no edit.
2. **Land target budget** (`packages/distribution/rust/src/targets.rs`, `apps/fgos/src/wiring/worktree.rs`, `apps/fgos/src/wiring/supervision.rs`). `trim_to_budget` is the one trim function. `trim_land_target` (now `pub(crate)`, not copied) runs from `fgos worktree remove`, `fgos worktree targets` and, new in this round, from the land verb's result after the land settles. The result is reported as `landTarget`. A trim failure is carried in that value and never fails the land.
3. **Tests.** `packages/git/rust/tests/incidents.rs`, `packages/distribution/rust/tests/targets.rs`.

## Fix round, per item

1. Doc line for `cleanup.landTargetBudgetGb` in `core/config-standard/cleanup.yaml` is now the exact render of its schema node (description, `Minimum: 0.`, `Default: 60.`); wording lives in the schema description only (`core/config-schema/cleanup.schema.yaml`).
2. `landTargetBudgetGb: 60` added to `defaults.cleanup` in `packages/config/contracts/fixtures/registry-defaults.v1.json`.
3. Default is **60 GiB**. Basis, measured by the lead on 2026-12-05: the shared land target holds about one full build, 266 distinct test binaries (257 in one copy) totalling 31.7 GB in `debug/deps`, 37 GB of `debug/deps` overall, 16 GB of `debug/incremental`, 1.7 GB release, 55 GB in all; its peak was 70 GB. A budget below one build would make every land trim and rebuild everything. The changelog fragment carries the number.
4. The trim runs after each land (`run_land`), reusing `trim_land_target`.
5. `reclaim_refused_land_candidate` takes the destination's merge slot (`acquire_merge_slot(.., 0)`) and passes its lent handle to `remove_land_candidate`, as a land's own release does. A busy slot keeps the candidate with a note.
6. `worktree_not_live` and the custody check now run before any file is rewritten, and the settling runs under the worktree-admin scope (adopted from the merge slot). The scope is dropped before the removal door takes its own.
7. The removal id now hashes `(land id, "delivered", destination oid, writer)`, the same inputs as the evidence digest and `delivered_to`, so a retry after the destination moved opens a new removal instead of an `operation-id-conflict`.
8. `trim_to_budget`: (a) each profile output directory is checked with `symlink_metadata(..).is_dir()` before `read_dir`, so a symlinked directory is never followed (test: `a_symlinked_output_directory_is_never_followed_by_a_trim`); (b) resolved by the merge slot, not a lock of the trim's own. A raw `libc::flock` on `.cargo-lock` was refused by the kernel-lock-primitive door (a kernel lock is taken only inside the holder-lock drivers), so `lock_profile` and its held-lock test are removed. Every land gate builds into the land target while the destination branch's merge slot is held (`LandSession`, prepare through publish), so `trim_land_target` (apps/fgos/src/wiring/worktree.rs, shared by `fgos worktree remove`, `fgos worktree targets` and the land verb) takes that slot through `acquire_merge_slot` with wait 0 for the duration of the trim; the branch is the project trunk, as a land with no explicit target resolves it. A busy slot reports `kept: land in progress`; an unknown trunk reports `kept: land target unknown`. `trim_to_budget` stays a pure function of `(dir, budget, in_use)`. The removed held-lock test has no replacement in the trim: the slot's exclusion is owned by the merge-slot tests in packages/git/rust/tests/land.rs.
9. Every Kept note names the candidate path and `git -C <path> status`, including the early returns (path cannot be resolved, destination cannot be read).
10. Dirt judging is now `dirt_against_destination`: a change of the executable bit that the destination does not hold is not delivered; a staged file equal to the destination gets its own label ("staged file(s) equal to the destination but still staged", with the `git -C <path> restore --staged` verb) instead of "the destination does not hold".
11. Tests: the vacuous freed half is gone. `a_delivered_dead_writers_candidate_holding_an_untracked_file_the_destination_lacks_is_kept` covers the kept note. `a_candidate_delivered_by_tree_equality_with_dirt_the_destination_holds_is_reclaimed` makes the tip a non-ancestor whose tree equals a destination commit, with a dirty tracked `b` whose bytes equal the destination's blob; only the reclaim can free it, and the test asserts it is freed and removed.

## Trim rules

- Only `deps`, `build`, `incremental` and `.fingerprint` entries are removed, oldest first, until the target is under budget.
- The directory must carry `CACHEDIR.TAG`; symlinks are never followed; a target in use, or one whose branch's merge slot a land holds, is not trimmed.

## Results

All commands ran with `--jobs 2`, one crate at a time, with `--target-dir .fgos/runtime/tmp/cargo-target` (the default target is read-only here).

- `cargo test -p fgos-git --test incidents`: 30 passed.
- `cargo test -p fgos-distribution --test targets`: 10 passed.
- `cargo test -p fgos-supervision --test land`: 125 passed.
- `cargo test -p fgos-config --test registry_defaults`: 3 passed.
- `cargo build -p fgos`: ok.
- `cargo fmt --all --check` from the worktree root: clean.
- `cargo clippy -p <crate> --all-targets --no-deps -- -D warnings`: clean for `fgos-git`, `fgos-distribution`, `fgos-supervision`.

## Notes

- A land's worktree removal through the land verb already trims inside `worktree::run`, and the land now trims once more after it settles; the second pass finds the target within budget and only measures it.
- The scratch target directory `.fgos/runtime/tmp/cargo-target` in this worktree is ignored and goes with the worktree's removal.
