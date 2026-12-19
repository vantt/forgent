# Phase 4: integrate, re-measure, closing gate

## Inputs

- The plan branch with phases 1 to 3 merged.
- `reports/planner-261218-1525-land-gate-failed-causes.md`, section "Baseline for the re-measure".
- `reports/phase-01-stress.md`, `reports/phase-02-stress.md`, `reports/phase-02-left.md`, `reports/phase-03-cause.md`.

## Footprint

`plans/261218-1525-land-gate-failure-causes/reports/**`, and phase 1's two fgctl sites the lead assigned here:
`apps/fgctl/Cargo.toml` (feature `test-support` on the `fgos-process` dev-dependency),
`apps/fgctl/tests/uninstall_surface.rs`, `apps/fgctl/tests/git_wal_activation_gate.rs`.

## Steps

1. On the combined tree, run the stress proofs of phases 1 and 2 once more, both at the same time, with the phase 3
   reproduction running beside them. 0 failures.
2. Pre-land verification per `domains/coding/AGENTS.md`: rebase on the target, `verify.regenerate.run`,
   `fgos coding verify --base <target>`, then `fgos release check --worktree <path>` (no new red against the branch
   point).
3. Write `reports/lead-<date>-closing-report.md`: the four groups with what each one now has (fixed here, owned by
   which row or plan, or retired by the land split); the stress counts; the sites phase 2 left; group B's remainder `p-754tnyv3e3` (`store_lock_multiprocess`, lock timing, kept on
   its row); and the re-measure
   method for the follow-up (below).
4. Name the live re-measure as the plan's one follow-up (criterion 6): seven days after the land, count red
   `fgos coding verify` records whose failing tests pass alone, and the friction classes `test-flake-under-load`
   and `verify-addon-digest-race`, with the same query as the baseline. Ask the secretary to open the row.

## Verify

`fgos release check --worktree <plan worktree>`: no new red against the branch point.

## Rollback

Revert the plan's merge commit on main.
