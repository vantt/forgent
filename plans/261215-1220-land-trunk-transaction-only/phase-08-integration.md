# Phase 8 — Integration and two-step rollout

Wave 3. Depends on phases 1-7. Owner: the plan's lead (or one implementer), in the integration worktree.

<!-- Updated: Red Team Session 1 - two-step rollout (step A code, activation, step B config + doctrine); Cargo.lock and census regenerated here; routes test runs here; rollback per step -->

## Overview
Merge the seven branches, make the `fgos` crate compile, regenerate once, prove every acceptance criterion, and land
in two steps. Step A lands the code while the repo config still carries `land:` (the activated old binary keeps
landing). After the new release is activated, step B lands the config and doctrine that only the new binary
understands. This plan's own step-A land goes through the old door, so its gates run once more.

<!-- Updated: Rebase on harden-next-round 2026-12-15 - census path; no command-selectors step; protected-path and routing invariants proven here; precondition re-check -->

## Steps
0. (Before wave 1, by the lead.) Harden-next-round is on main; the collision re-check of plan.md "Rebased on
   harden-next-round" ran against main and the phase files were updated from it. Q8 settled by whether harden 5f is on main.
1. Merge phases 1-5, then 6 and 7. `apps/fgos/src/wiring/mod.rs` is phase 7's alone. `Cargo.lock`: take either side,
   then `cargo check --workspace` rewrites it. Generated files: take any side; step 3 regenerates.
2. `cargo check -p fgos`, then the phase 6 and phase 7 verify blocks; the cross-phase proofs:
   `cargo test -p fgos-session-host --test permissions` (`every_command_sensitive_config_key_is_a_protected_config_path`
   needs phase 3's schema and phase 4's table), `cargo test -p fgos --lib -- routing::` (verb data invariants, phase 4's
   hand edits), `node scripts/run-tests.mjs test/rust-host/command-routes.test.mjs`.
3. Run the repo's `land.regenerate.run` (still in the config at step A; read it with `fgos config show`, do not copy)
   from the integration worktree; commit drift as `chore: regenerate`. This refreshes `packages/git/contracts/mutation-census.v1.json`
   after phases 1 and 2 moved code (the verb manifest and route table are hand-edited data since harden, never regenerated).
4. Old-path sweep (AC7), case-sensitive on purpose (`LAND_CARGO_TARGET` and `verify.regenerate` stay; the pool is
   named in both cases):
   ```
   git grep -nE "run_gates|\bRegenerate\b|gate_candidate|GateCandidate|TARGET_POOL|target_pool|fn land_cargo_target|changed_crates|BacklogPort|CheckpointPort|land_gates_empty|fgos_supervision::land|\"land-target\"|land-gates-configured" -- apps packages src scripts test
   git grep -nE "land --test|--test <path>|land\.gates" -- core domains docs/platform docs/how-to packages/supervision test/scripts/fixtures
   ```
   Both empty outside history sections and `CHANGELOG.md`. (`land.regenerate` and doctrine strings still appear in
   step A by design: they go in step B.)
5. Dependency proof (AC3): `cargo tree -p fgos-land --depth 1` names neither `fgos-work-item` nor `fgos-supervision`;
   `npm run fgos:dev -- authority check --all` green with `land` owning `packages/land/` (AC4).
6. Tests:
   ```
   cargo test -p fgos-land -p fgos-git -p fgos-supervision -p fgos-holder-lock -p fgos-config -p fgos-execution-engine -p fgos-run-supervisor -p fgos-session-host -p fgos-distribution
   cargo test -p fgos
   node scripts/test-affected.mjs run --base origin/main
   ```
7. Closing gate: `fgos release check --worktree <integration worktree>`; no new red against the branch point (AC8).
8. **Step A land**: the branch minus the step-B files (doctrine sources and their rendered copies from phase 5, which
   stay on a follow-up branch `plan/land-trunk-transaction-only-step-b`), `fgos land <integration branch>` through the
   old door. Then `fgos backlog set plan:261215-1220-land-trunk-transaction-only#phase-<n> --status done` for 1-7.
9. Activation: the release owner builds, stages and activates a release that carries step A (the project's release
   recipe; not run by this plan). Check `fgos doctor` row `active-release-matches-checkout`.
10. **Step B land** (on the activated new binary): apply `step-b-config.patch` (delete `land:`, add `verify:`) on the
    step-B branch, run pre-land verification by the new doctrine, `fgos land plan/land-trunk-transaction-only-step-b`.
    Then the AC1-live measurement, `fgos backlog set plan:<dir> --status done`, and the supervisor's
    `fgos backlog checkpoint` renders and lands it.
11. Follow-ups (lead's closing report; secretary opens the rows): AC1-live result; AC9 evidence-hash check at land
    (pair with `p-ch3ylgdvwj`); removal of `LandRequest.files` and the WAL `files` field one release after step A;
    `pending.rs` ownership (work-item pending files and supervision widens live in the supervision crate);
    watcher-driven `backlog checkpoint` if renders lag (Q6). `p-d6wynl7pgu` closes as superseded.

## Success Criteria
AC1-AC8 in `plan.md` proven by the named tests and commands; AC1-live and AC9 recorded as named follow-ups.

## Rollback
- Step A: one revert of the step-A merge commit on main. The repo config was never changed, so the old binary lands
  the revert. No store or remote state is written by the new code before activation.
- After activation, before step B: re-activate the previous release (the release recipe keeps it); the config still
  holds `land:`, which the old binary needs.
- Step B: one revert; the new binary reads either config shape.
- Other projects whose config the migrate path rewrote keep a backup under `.fgos/runtime/config-migrate` (existing).
