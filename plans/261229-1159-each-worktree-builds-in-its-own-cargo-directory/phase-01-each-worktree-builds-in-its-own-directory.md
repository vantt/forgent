# Phase 1: Each worktree builds in its own directory

Capability: `code:implement`. Implements Approach 1 to 4 and 6, criteria 1, 2, 3 and 5.

## Inputs

- `plan.md` (Facts, Approach).
- `packages/convention/contracts/convention.rules.v1.json`: `buildDirectories`.
- `packages/execution/engine/src/confinement/policy/resolver.rs`: `seat_target_resource`, `linked_worktree_paths`,
  `head_cargo_target_resource` and where each is pushed.
- `packages/execution/checkout/src/provision.rs`: `point_cargo_at_seat_target`.
- `apps/fgos/src/wiring/unit_run_host/verify.rs`: `verify`, `Offer`, `borrowed`.
- `packages/distribution/rust/src/targets.rs`: `list`, `reap`, `worktree_builds`, `rebuildable_dirs`.
- `apps/fgos/src/wiring/worktree.rs`: `trim_land_target`, `run_targets`, `declared_dir`; `supervision.rs`:
  `over_budget_caches`, `sweep_targets`.

## Files

The footprint of phase 1 in `plan.md`.

## Steps

1. Convention: `seat` becomes root `worktree`, path `.fgos/runtime/cargo-target`, with its `budgetKey`. Add
   `seat-shared`, root `checkout`, path `.fgos/runtime/seat/cargo-target`, without a budget.
2. Resolver: the directory is the declared path under the workspace of a write seat, or under the one path of the
   `linked-worktree` grant for a head with the build grant. Create it component by component through no link. Push the
   mount after the read-only `.fgos` of the worktree. No worktree, a link on the way, or the setting off: no such
   resource, and a head falls back to its own directory as today.
3. Checkout: delete `point_cargo_at_seat_target`, the helpers that lose their last caller, and its three tests; one test
   says a new worktree has no `target-dir` line and is clean. A worktree made by an older release keeps its line; its
   removal must still work, since the record of placed files names it.
4. Host verify: the environment of the command, borrowed or not, carries `CARGO_TARGET_DIR` at the declared path under
   the worktree, set after the inherited values. In a main checkout (no linked worktree) nothing is set.
5. Targets: drop `TargetKind::Seat` and the `seat_target` argument of `list`. `seat-shared` is listed as `Build`, with
   the same idle rule, and is part of `rebuildable_dirs`. Nothing in the module spells a path.
6. Wiring: `trim_land_target` gives each worktree's directory the budget of `seat`, the way heads get theirs, and answers
   `seatTargets`, a list with `dir`, in place of `seatTarget`. A directory with a budget is not trimmed a second time as
   a rebuildable one. Move both readers in `supervision.rs`; an event names the worktree, not only `cargo-target`.
7. Texts of `seatTargetBudgetGb`, `ttlDays` and `seatTarget` in the standard and the schema say what is now true.
8. Tests: extend the owning ones named in the acceptance criteria. The new one, two small trees with real cargo, fills
   the old shared directory from A first and shows B's output from B's verify, alone and with A's verify running.

## Verify

`cargo test -p fgos-convention`, `cargo test -p fgos-execution-engine --test confinement_policy`,
`cargo test -p fgos-checkout`, `cargo test -p fgos-distribution --test targets`, `cargo test -p fgos unit_run_host`,
`cargo test -p fgos over_budget`, `cargo test -p fgos --test supervision_verbs`, then
`fgos coding test run --base <plan branch>`. Pass: green, with no new red against the plan branch. A case that skips
itself inside a cage is run on the host by the pre-land verify; name each in the report.

## Rollback

Revert the phase commits. Build output is the only thing left behind, and cleanup removes it.
