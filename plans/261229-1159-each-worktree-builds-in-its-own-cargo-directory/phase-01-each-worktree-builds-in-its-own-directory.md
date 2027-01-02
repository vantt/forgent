# Phase 1: Each worktree builds in its own directory

Capability: `code:implement`. Implements Approach 1 to 4, criteria 1, 2 and 3.

## Inputs

- `plan.md` (Facts, Approach).
- `packages/convention/contracts/convention.rules.v1.json`: `buildDirectories`; `rust/src/rules.rs`.
- `packages/execution/engine/src/confinement/policy/resolver.rs`: `seat_target_resource`, `linked_worktree_paths`,
  `head_cargo_target_resource` and where each is pushed.
- `packages/execution/checkout/src/provision.rs`: `point_cargo_at_seat_target`.
- `apps/fgos/src/wiring/unit_run_host/verify.rs`: `verify`, `Offer`, `borrowed`.
- `packages/execution/engine/src/unit_run/verify.rs` (`run_argv`, `child_env`) and `job.rs` (`run_job`).

## Files

The footprint of phase 1 in `plan.md`.

## Steps

1. Convention: a pure function answers the two `lane` names of a worktree path under a given worktrees directory
   (Approach 1). It touches no file. `lane` gains the `budgetKey` `cleanup.seatTargetBudgetGb`; `seat` keeps its place,
   loses its budget and is described as a leftover. Test a worktree called `head-x`, `gate-x`, and one elsewhere.
2. Resolver: `seat_target_resource` binds that directory for the workspace of a write seat, or for the one path of the
   `linked-worktree` grant of a head with the build grant. Make it as `head_cargo_target_resource` does: component by
   component, through no link, outside every forbidden root, marked with `CACHEDIR.TAG`, its time refreshed. No linked
   worktree, or the setting off: no such resource, and a head falls back to its own directory as today.
3. Checkout: `point_cargo_at_seat_target` writes the worktree's own directory; rename it and its three tests to what they
   now say. A line an older release wrote, naming the old shared place, is not rewritten: the variable wins over it.
4. Host: one helper sets `CARGO_TARGET_DIR` after the inherited values for a unit's verify, borrowed or not, and for a tool
   job. In a main checkout nothing is set.
5. `create.rs`: creating a worktree under the `targets` directory beside the worktrees is refused by name, for every caller.
6. Texts: `seatTarget` in the standard and the schema and the description in `head-permissions.v1.json` say what is now
   true.
7. Tests: extend the owning ones named in the acceptance criteria. New: small trees with real cargo, A filling the old
   shared directory first, B's own output from B's verify and job, alone and beside A's. The caged lead scene of
   `supervision_verbs.rs` expects the new place: change that one expectation here.

## Verify

`cargo test -p fgos-convention`, `cargo test -p fgos-execution-engine --test all confinement_policy`,
`cargo test -p fgos-execution-engine --test unit_run`, `cargo test -p fgos-checkout`, `cargo test -p fgos unit_run_host`, `cargo test -p fgos --test supervision_verbs`,
then `fgos coding test run --base <plan branch>`. Pass: each command ran the tests of the file it names, all green, no
new red against the plan branch. The caged lead scene skips itself inside a cage and runs in the unit's verify on the host.

## Rollback

Revert the phase commits. Older releases already reap the directories left behind.
