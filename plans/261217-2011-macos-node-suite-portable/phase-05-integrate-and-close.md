# Phase 5: integrate, read the macOS runs, close

## Inputs
The merged plan branch `macos-node-suite-portable/plan`, the phase reports, and `domains/coding/AGENTS.md`, "Pre-land
verification".

## Files it may write
`reports/integration.md`, `reports/macos-leg-after.md` and `reports/closing.md` in the plan directory.
The land refresh (`phase-05-slices.json`) also writes the six paths changed on both main and the plan branch since merge base 1f5c1277a6 (`.github/workflows/ci.yml`, `docs/platform/packaging-distribution/spec.md`, `docs/platform/process/spec.md`, `scripts/run-rust-dev-host.mjs`, `test/distribution/native-addon.test.mjs`, `packages/git/contracts/mutation-census.v1.json`) and `test/helpers/macos-gaps.mjs` with its test: the git-wal gap retires (row p-l3hszu75mw is done) and the event-store gap moves to the open row p-zsy3fmbcpd (p-udfc3pk6f2 is done, but the Event Store still refuses on macOS).

## Steps
1. Run the pre-land verification of the coding doctrine on the merged branch, ending with
   `fgos release check --worktree <plan-branch worktree>`. Record the result in `reports/integration.md`.
2. On the pushed plan branch, read the `crates (macos-latest)` job of `holder-lock-cross-platform` and quote the
   `macos_scan` test lines in the same report (criterion 2). The job stays red for other crates; that is not this plan's.
3. Land with `fgos land macos-node-suite-portable/plan`.
4. Write `reports/closing.md`. Ask the secretary to add to each of the three gap rows still open (p-zsy3fmbcpd, p-ciwn2xwl4i, p-gl243nld2h): "when this lands, delete its line
   in `test/helpers/macos-gaps.mjs`". Record criterion 7 as the one named follow-up, owned by this plan's lead. It does
   not hold the plan.
5. When the first CI run of `main` with this plan has finished its `cross-os (macos-latest)` job, read the job log and
   write `reports/macos-leg-after.md`: whether `npm test` ran to its end, its counts, and each remaining failure with
   its cause and owning row. A failure in a test this plan changed is this plan's to fix. A failure with no row gets one.

## Verify
Criteria 1 to 6 each have a line of evidence in `reports/integration.md`; the closing gate shows no new red.

## Rollback
`git revert` of the land commit.
