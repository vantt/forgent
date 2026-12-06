# Phase 15: seat target report

## Done

- Resolver resource `seat-cargo-target` (`confinement/policy/resolver.rs`): assignment seat with a writable `workspace`
  grant gets `<fgosDir>/runtime/seat/cargo-target` bound read-write, `CARGO_TARGET_DIR` set to it, `replaces` names a
  `/tmp` launch target. Off by `runner.confinement.seatTarget: false` (standard config + schema, default true).
- `point_cargo_at_seat_target` in `checkout/src/provision.rs` points unit worktrees at the seat target.
- Spec section 9.5 states it.
- Tests: `cargo test -p fgos-execution-engine --test confinement_policy` 23 passed (incl. the new seat test) and
  `--lib seat_target` 1 passed.

## Not done / not proven

- Step 1 (prove the dev-host route with `node --test` in a confined round) was **not run**: this sandbox cannot start a
  nested confined round, so the extra dev-host binds (host binary, `FGOS_HOST_BIN`) are not added. Only the seat target
  bind is. The live `fgos run --verify "node --test <file>"` check and its unit run id are therefore missing.
- `bwrap.rs` was not needed for the target bind (resources flow through the generic mount path).
- `packages/execution/checkout/tests/checkout.rs` has 3 tests that still assert the land target
  (`worktrees_made_through_the_door_build_into_the_one_land_target_and_stay_clean`,
  `a_unit_worktree_made_by_the_work_door_also_builds_into_the_land_target_and_stays_clean`,
  `a_tracked_cargo_config_gains_the_land_target_and_stays_clean`); they fail until they assert the seat target. That file
  is outside this phase's write scope.
- The seat constant is duplicated (resolver, provision.rs, `fgos_distribution::targets`) because the engine and checkout
  do not depend on fgos-distribution and `fgos_checkout`'s `provision` module is private.
- Replacement naming reads the host process `CARGO_TARGET_DIR`, since `ResolveInput` has no launch env and `ports.rs`
  builds it by literal.
- The resource applies only when `assignment_launch_context` is set, to keep recorded Node-parity vectors unchanged.
