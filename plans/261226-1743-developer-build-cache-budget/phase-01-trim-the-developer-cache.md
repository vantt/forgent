# Phase 1: Trim the developer cache

Capability: `code:implement`. Implements D1, D2, D3 and criteria 1, 2, 3 and 5.

## Inputs

- `plan.md` (Facts, Approach).
- `packages/distribution/rust/src/targets.rs`: `list`, `reap`, `trim_to_budget_and_floor`, `effective_budgets`.
- `apps/fgos/src/wiring/worktree.rs`: `trim_land_target`, `trim_json`, `run_targets`, `cleanup_gib`, `worktrees_dir`.
- `apps/fgos/src/wiring/supervision.rs`: `over_budget_caches`, `sweep_targets`.
- Commit ad42b4e146, which added the head budget with the same file set.

## Files

The footprint of phase 1 in `plan.md`.

## Steps

1. `targets.rs`: a pure function that takes the variable's value and the main checkout and answers the developer cache's
   path or none (Approach 1, criterion 3). The caller reads the environment; the function does not. Phase 2 uses it too,
   so it does not require the directory to exist.
2. `targets.rs`: a separate check that a directory is a cargo cache (real directory, `CACHEDIR.TAG`, `.rustc_info.json`),
   asked before any trim of this cache. Never pass this cache to `trim_shared_to_budget_and_floor`, which marks.
3. `targets.rs`: kind `Developer`; `list` takes the optional directory; `reap` answers `Kept("developer-target")`.
4. `cleanup.developerTargetBudgetGb` in the standard (default 0) and the schema (minimum 0). The text says: the directory
   `CARGO_TARGET_DIR` names in the trimming process, outside fgOS's own; 0 leaves it alone also below the floor; every
   project that shares the directory trims it, so the smallest budget wins. Update the two config fixtures.
5. `trim_land_target`: with a budget above 0 and a cache by steps 1 and 2, add the budget to the `effective_budgets` input,
   and after the shared trims call `trim_to_budget_and_floor` with the free disk plus what they freed. Put the state
   under `developerTarget` (`null` when there is none, `kept: not a cargo cache` when step 2 says no). The early
   `null` answer must not hide a project whose only cache is this one. Keep every existing key of the answer.
6. `supervision.rs`: the over-budget event and the failed-trim check cover `developerTarget`.
7. Tests in `packages/distribution/rust/tests/targets.rs`: trimmed oldest first to the budget and for the floor; kept while
   in use; untagged, without `.rustc_info.json`, or a symlink: nothing written and nothing removed; each value criterion
   3 refuses; listed as `developer` and never removed whole. One case in `apps/fgos/tests/supervision_verbs.rs`: a keeper
   run with the variable set trims the cache when the key is set and leaves it alone when the key is 0, with the floor
   far above the free disk in both.

## Verify

`cargo test -p fgos-distribution --test targets`, `cargo test -p fgos-config` and
`cargo test -p fgos --test supervision_verbs`, then `fgos coding test run --base <plan branch>`. Pass: green, with no new
red against the plan branch. A supervision case that skips itself inside a cage is run on the host by the pre-land verify.

## Rollback

Revert the phase commits. With the key at 0 nothing on disk was touched.
