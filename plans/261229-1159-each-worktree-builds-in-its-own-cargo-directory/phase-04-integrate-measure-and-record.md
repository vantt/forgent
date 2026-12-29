# Phase 4: Integrate, measure and record

Capability: `code:implement`. Implements criteria 6 and 7, prepares criterion 8.

## Inputs

- `plan.md`; the plan branch with phases 1 to 3 merged.
- `docs/platform/agent-confinement/spec.md` 9.5 and 9.6, `docs/platform/packaging-distribution/spec.md` ("Closed-lane
  cargo targets", "Where the build directories are"), `docs/platform/run-supervisor/spec.md` ("Shared Cargo target",
  "A ticketed pack verb uses the same seat and build directory"), `docs/platform/supervision/spec.md` (PS-24),
  `docs/platform/convention/spec.md` 3.4,
  `docs/platform/session-host/spec.md` (what `session stop` frees).

## Files

The footprint of phase 4 in `plan.md`.

## Steps

1. Update the six specs of the footprint in place through the documentation door, each with a line in its decision history: why the
   shared directory went (this fault) and what kept its reason (on disk, never the cage's `/tmp`).
2. Add the changelog fragment (`Fixed`).
3. Measure with the command named under Facts, each time with the machine's load: no change and one leaf crate touched in
   the old shared directory (before), then cold, no change and one leaf crate touched in two worktrees' own directories
   (after), and the size of each. Write them beside the figures of `plan.md` in `reports/`.
4. Census: fill the old shared directory from worktree A, whose `fgos-git` has an extra public function. In worktree B,
   with a missing addon stage and B's own directory in the variable, run `node scripts/git-one-door-scan.mjs --root .`, and record that
   the cargo output names only paths of B.
5. Steps 3 and 4 run on the host: each is the `--verify` command of a unit, with `CARGO_TARGET_DIR` set inside the command,
   because the cage of the release that is active now does not bind the new places.
6. Run the pre-land verify on the plan branch and land.
7. Closing report. It names the live proof (criterion 8), its owner, the supervisor, and a backlog row due 24 hours
   after the release is active.

## Verify

`fgos coding verify --base main --worktree <plan-branch worktree>`. Pass: `passed`, with no new red.

## Rollback

Revert the merge; see `plan.md`.
