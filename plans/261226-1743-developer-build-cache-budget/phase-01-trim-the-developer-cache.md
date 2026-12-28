# Phase 1: Trim the developer cache

Capability: `code:implement`. Implements D1, D2, D3 and criteria 1, 2, 3, 5 and 6, and the addon part of 4.

## Inputs

- `plan.md` (Facts, Approach).
- `packages/distribution/rust/src/targets.rs`: `list`, `reap`, `trim_to_budget_and_floor`, `effective_budgets`.
- `apps/fgos/src/wiring/worktree.rs`: `trim_land_target`, `trim_json`, `run_targets`, `cleanup_gib`, `worktrees_dir`.
- `apps/fgos/src/wiring/supervision.rs`: `over_budget_caches`, `sweep_targets`.
- `apps/fgos/src/wiring/supervision/addon.rs`: how the rebuild is started.
- Commit ad42b4e146, which added the head budget with the same file set.

## Files

The footprint of phase 1 in `plan.md`.

## Steps

1. `targets.rs`: a function that takes the variable's value and the main checkout and answers the developer cache's
   path or none (Approach 1, criterion 3). The caller reads the environment; the function does not. Phase 2 uses it too.
2. `targets.rs`: a separate check that a directory is a cargo cache (real directory, `CACHEDIR.TAG`, `.rustc_info.json`),
   asked before any trim of this cache. Never pass this cache to `trim_shared_to_budget_and_floor`, which marks.
3. `targets.rs`: kind `Developer`; `list` takes the optional directory; `reap` answers `Kept("developer-target")`. In
   `trim_to_budget`, ask `in_use` again after every 5 GiB removed and stop with what was trimmed so far; an entry that is
   gone counts as removed (Approach 3).
4. `cleanup.developerTargetBudgetGb` in the standard (default 0) and the schema (minimum 0). The text says: the directory
   `CARGO_TARGET_DIR` names in the trimming process, outside fgOS's own; 0 leaves it alone also below the floor; every
   project that shares the directory trims it, so the smallest budget wins. Update the two config fixtures.
5. `trim_land_target`: with a budget above 0 and a cache by step 1, follow Approach 2. Put the state under
   `developerTarget`: `null` when there is none; `kept: not a cargo cache`, with its size and `overBudget`, when step 2
   says no. It is present also when the merge slot was busy or this is the project's only cache. Keep every existing key.
6. `supervision.rs`: the event and the failed-trim check below the floor cover `developerTarget`. The regular
   `reap-targets` step reads the trim's answer and raises for this cache alone, by Approach 4; with no linked worktree it
   runs the trim without the reap. `addon.rs`: the rebuild starts without `CARGO_TARGET_DIR`.
7. Tests in `packages/distribution/rust/tests/targets.rs`: trimmed oldest first to the budget and for the floor; kept while
   in use; untagged, without `.rustc_info.json`, or a symlink: nothing written and nothing removed; each value criterion
   3 refuses, a link with a trailing slash among them; listed as `developer` and never removed whole; a trim stops when the
   cache becomes used; an entry removed by another process does not fail it. Extend the unit tests of the event in
   `supervision.rs` with each case of Approach 4 (their names keep `over_budget`), and those of `addon.rs`. One case in `apps/fgos/tests/supervision_verbs.rs`: a keeper
   run with the variable set trims the cache when the key is set and leaves it alone when the key is 0, with the floor
   far above the free disk in both.

## Verify

`cargo test -p fgos-distribution --test targets`, `cargo test -p fgos-config`, `cargo test -p fgos over_budget`,
`cargo test -p fgos addon` and
`cargo test -p fgos --test supervision_verbs`, then `fgos coding test run --base <plan branch>`. Pass: green, with no new
red against the plan branch. A supervision case that skips itself inside a cage is run on the host by the pre-land verify.

## Rollback

Revert the phase commits. With the key at 0 nothing on disk was touched.
