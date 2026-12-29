# Phase 2: Clean up each worktree's directories

Capability: `code:implement`. Implements Approach 6, criterion 5 and the caged scene of criterion 3.

## Inputs

- `plan.md` (Approach 1 and 6); the name function of phase 1.
- `packages/distribution/rust/src/targets.rs`: `list`, `reap`, `free_builds`, `lane_is_open`, `rebuildable_dirs`.
- `apps/fgos/src/wiring/worktree.rs`: `trim_land_target`, `run_targets`, `cargo_clean`; `supervision.rs`:
  `over_budget_caches`, `sweep_targets`.

## Files

The footprint of phase 2 in `plan.md`.

## Steps

1. A `lane` directory whose worktree is open is reaped when idle for the idle age (outcome `build-recent` before that); one
   whose worktree is gone goes at once, as today. A `gate-<name>` directory belongs to the worktree `<name>`. The old
   `seat` directory is reaped by the idle rule.
2. `free_builds` frees both directories of a finished role's worktrees.
3. A directory that holds nothing but `CACHEDIR.TAG` is removed without cargo. A project whose main checkout has no root
   `Cargo.toml` cannot run `cargo clean`: there, remove the directory itself, only when it is a real directory with cargo's
   mark at a declared place, and no process uses it.
4. `trim_land_target` caps each lane directory at its own budget after it let go of the merge slot, outside the budgets of
   `trim_by_filesystem`, and answers `laneTargets` in place of `seatTarget`. Its early return counts lane directories. Move
   both readers in `supervision.rs`; an event names the worktree.
5. Texts: `seatTargetBudgetGb` and `ttlDays` in the standard and the schema, and `worktree targets` in
   `command-manifest.json`.
6. Tests: the cases of criterion 5, 30 directories beside the release checks' budget, a project without a root
   `Cargo.toml`, and the caged lead scene at its new place.

## Verify

`cargo test -p fgos-distribution --test all targets`, `cargo test -p fgos over_budget`,
`cargo test -p fgos --test supervision_verbs`, then `fgos coding test run --base <plan branch>`. Pass: green, no new red
against the plan branch. A case that skips itself inside a cage is run on the host by the pre-land verify; name each in
the report.

## Rollback

Revert the phase commits. What was removed is rebuilt by cargo.
