# Phase 5: integrate, read the macOS runs, close

Parked: the refresh needs skip-worktree cleared on `.fgos/instructions/effective/rules.json` and `.fgos/config.yaml` in the plan worktree (main changed both, so git refuses the merge), plus the owner's approval of the case frame (`fgos workflow propose` works again as of 2026-12-19); lifts: q-2rr2cdk4og

## Inputs
The merged plan branch `macos-node-suite-portable/plan`, the phase reports, and `domains/coding/AGENTS.md`, "Pre-land
verification".

## Files it may write
`reports/integration.md`, `reports/macos-leg-after.md` and `reports/closing.md` in the plan directory.

## Steps
1. Run the pre-land verification of the coding doctrine on the merged branch, ending with
   `fgos release check --worktree <plan-branch worktree>`. Record the result in `reports/integration.md`.
2. On the pushed plan branch, read the `crates (macos-latest)` job of `holder-lock-cross-platform` and quote the
   `macos_scan` test lines in the same report (criterion 2). The job stays red for other crates; that is not this plan's.
3. Land with `fgos land macos-node-suite-portable/plan`.
4. Write `reports/closing.md`. Ask the secretary to add to each of the four gap rows: "when this lands, delete its line
   in `test/helpers/macos-gaps.mjs`". Record criterion 7 as the one named follow-up, owned by this plan's lead. It does
   not hold the plan.
5. When the first CI run of `main` with this plan has finished its `cross-os (macos-latest)` job, read the job log and
   write `reports/macos-leg-after.md`: whether `npm test` ran to its end, its counts, and each remaining failure with
   its cause and owning row. A failure in a test this plan changed is this plan's to fix. A failure with no row gets one.

## Verify
Criteria 1 to 6 each have a line of evidence in `reports/integration.md`; the closing gate shows no new red.

## Rollback
`git revert` of the land commit.
