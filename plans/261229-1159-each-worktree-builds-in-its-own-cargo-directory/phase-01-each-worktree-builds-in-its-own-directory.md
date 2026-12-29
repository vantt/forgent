# Phase 1: Each worktree builds in its own directory

Capability: `code:implement`. Implements Approach 1 to 4 and 6, criteria 1, 2, 3 and 5.

## Inputs

- `plan.md` (Facts, Approach).
- `packages/convention/contracts/convention.rules.v1.json`: `buildDirectories`; `rust/src/rules.rs`.
- `packages/execution/engine/src/confinement/policy/resolver.rs`: `seat_target_resource`, `linked_worktree_paths`,
  `head_cargo_target_resource` and where each is pushed.
- `packages/execution/checkout/src/provision.rs`: `point_cargo_at_seat_target`.
- `apps/fgos/src/wiring/unit_run_host/verify.rs`: `verify`, `Offer`, `borrowed`.
- `packages/execution/engine/src/unit_run/verify.rs` (`run_argv`, `child_env`) and `job.rs` (`run_job`).
- `packages/distribution/rust/src/targets.rs`: `list`, `reap`, `free_builds`, `lane_is_open`, `rebuildable_dirs`.
- `apps/fgos/src/wiring/worktree.rs`: `trim_land_target`, `run_targets`, `declared_dir`; `supervision.rs`:
  `over_budget_caches`, `sweep_targets`.

## Files

The footprint of phase 1 in `plan.md`.

## Steps

1. Convention: a pure function answers the `lane` name of a worktree path under a given worktrees directory (Approach 1).
   It touches no file. `lane` gains the `budgetKey` `cleanup.seatTargetBudgetGb`; `seat` keeps its place, loses its
   budget and is described as a leftover.
2. Resolver: `seat_target_resource` binds that directory for the workspace of a write seat, or for the one path of the
   `linked-worktree` grant of a head with the build grant. Make it as `head_cargo_target_resource` does: component by
   component, through no link, outside every forbidden root, marked with `CACHEDIR.TAG`, its time refreshed. No linked
   worktree, or the setting off: no such resource, and a head falls back to its own directory as today.
3. Checkout: `point_cargo_at_seat_target` writes the worktree's own directory; rename it and its three tests to what they
   now say. A line an older release wrote, naming the old shared place, is not rewritten: the variable wins over it.
4. Host: one helper sets `CARGO_TARGET_DIR` after the inherited values for a unit's verify, borrowed or not, and for a tool
   job. In a main checkout nothing is set.
5. Targets: a `lane` directory whose worktree is open is reaped when idle for the idle age (outcome `build-recent` before
   that); one whose worktree is gone goes at once, as today. `free_builds` frees the lane directories of a finished role's
   worktrees. An empty directory is removed without cargo, so a project without Rust never fails here. The old `seat`
   directory is reaped by the idle rule.
6. Wiring: `trim_land_target` caps each lane directory at its own budget after it let go of the merge slot, outside
   `trim_by_filesystem`'s budgets, and answers `laneTargets` in place of `seatTarget`. Move both readers in
   `supervision.rs`; an event names the worktree.
7. Texts: the four config files, `command-manifest.json` (`worktree targets`) and the description in
   `head-permissions.v1.json` say what is now true.
8. Tests: extend the owning ones named in the acceptance criteria. New: small trees with real cargo, A filling the old
   shared directory first, B's own output from B's verify and job, alone and beside A's.

## Verify

`cargo test -p fgos-convention`, `cargo test -p fgos-execution-engine --test all confinement_policy`,
`cargo test -p fgos-execution-engine --test all unit_run`, `cargo test -p fgos-checkout`,
`cargo test -p fgos-distribution --test all targets`, `cargo test -p fgos unit_run_host`, `cargo test -p fgos over_budget`,
`cargo test -p fgos --test supervision_verbs`, then `fgos coding test run --base <plan branch>`. Pass: each command ran
at least one test, all green, no new red against the plan branch. A case that skips itself inside a cage is run on the
host by the pre-land verify; name each in the report.

## Rollback

Revert the phase commits. Older releases already reap the directories left behind.
