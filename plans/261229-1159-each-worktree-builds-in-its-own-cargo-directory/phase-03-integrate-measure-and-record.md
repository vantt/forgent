# Phase 3: Integrate, measure and record

Capability: `code:implement`. Implements criteria 6 and 7, prepares criterion 8.

## Inputs

- `plan.md`; the plan branch with phases 1 and 2 merged.
- `docs/platform/agent-confinement/spec.md` 9.5 and 9.6, `docs/platform/packaging-distribution/spec.md` ("Closed-lane
  cargo targets", "Where the build directories are"), `docs/platform/run-supervisor/spec.md` ("Shared Cargo target",
  "A ticketed pack verb uses the same seat and build directory").

## Files

The footprint of phase 3 in `plan.md`.

## Steps

1. Update the three specs in place through the documentation door, each with a line in its decision history: why the
   shared directory went (this fault) and what kept its reason (on disk, never the cage's `/tmp`).
2. Add the changelog fragment (`Fixed`).
3. Measure in two linked worktrees with the variable a seat gets, with the command named under Facts: cold, no change,
   one leaf crate touched, and the size of each directory, with the machine's load. Write them beside the figures of
   `plan.md` in `reports/`.
4. Census: fill the old shared directory from worktree A, whose `fgos-git` has an extra public function. In worktree B,
   with a missing addon stage and B's own directory, run `node scripts/git-one-door-scan.mjs --root .`, and record that
   the cargo output names only paths of B.
5. Run the pre-land verify on the plan branch and land.
6. Closing report. It names the live proof (criterion 8), its owner, the supervisor, and a backlog row due 24 hours
   after the release is active.

## Verify

`fgos coding verify --base main --worktree <plan-branch worktree>`. Pass: `passed`, with no new red.

## Rollback

Revert the merge; see `plan.md`.
