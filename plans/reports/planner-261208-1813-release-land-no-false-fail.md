# Planner report: release-land-no-false-fail

Plan: `plans/261208-1813-release-land-no-false-fail/` (status `draft`, 5 phases, 2 waves). Directory name follows the
task (1813); `fgos convention path` would have produced 1814 from the clock.

## Outcome
One rc closes p-7pkr6ojufv, p-7ww4jlg745, p-em5ihsb2mq, p-mkhfs6wwbx.

## Findings that shaped the plan (prior art)
- p-7pkr6ojufv is already owned by the running plan `261208-1033-full-gate-green-under-load` phase 2 (criterion 3,
  `packages/holder-lock/rust/**`). To keep one door, phase 1 here is verify-only (20 runs under load + record cause) and
  parks until that phase is on main.
- p-7ww4jlg745: step-named `git-timeout` (`365e704852`) and failed-stage cleanup in `buildRustDistribution` already
  exist. Open: a measured cause for the source-set read, and one proof of virgin staging. Phase 2 measures first and
  stops at diagnosis if not reproducible.
- p-em5ihsb2mq: proven cause is not the staging layer (literal pathspecs) but `leftover_reports` in
  `packages/supervision/rust/src/land.rs`, added on purpose by `740e5e206d`; phase 3 retires it with its test and states
  the replacement (name `plans/<dir>/reports/**`).
- p-mkhfs6wwbx: `timer.rs` only skips when the state root differs from the default; a `/var/tmp` project with the
  default root passes. Phase 4 reproduces, then fixes in that one door (criterion debt-ok).

## Overlaps
- `packages/supervision/rust/src/land.rs`, `tests/land.rs`, `docs/platform/supervision/spec.md`: shared with
  `261208-1033` phase 5 and (first two files) `261208-1153-land-gate-blockers-group1` phase 12. Advice only, met at land.
- Umbrella `261207-1719` phase 8 edits `packages/git/rust/src/land.rs`, a different file; that phase is done. No collision.
- `fgos resource-check --portfolio --plan`: accept, 253 units, 0 findings.

## Check output
`node scripts/plan-contract-check.mjs --plan plans/261208-1813-release-land-no-false-fail` printed
`ok 261208-1813-release-land-no-false-fail`, exit 0. No warnings.

## Unresolved questions
- Retiring `leftover_reports` reverses `740e5e206d` (plan-done lands used to carry reports). Decided inside the frame
  (the row's "Done when" says named paths only); leads' skills may still assume the old behaviour (phase 3 step 1 greps; a
  skill edit would be a separate row).
- Scratch-root rule for timers (`/tmp`, `/var/tmp`, `$TMPDIR`) vs removing the timer when its release is gone: phase 4 picks
  by the reproduced cause.
- Phase 1 depends on `261208-1033` phase 2 landing; no `blockedBy` was set (only a parked precondition) so the other three
  phases are not held.
