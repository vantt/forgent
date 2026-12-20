# Phase 9: Make Windows bind the release and close

Capability: `code:implement`. Wave 3.

## Inputs

- `plan.md` criteria 1, 2, 4 and 5; every earlier phase report.
- `.github/workflows/ci.yml` `cross-os-windows` (the `--exclude` list, `continue-on-error`, `timeout-minutes: 60`);
  `.github/workflows/release.yml` (`is_windows`, `is_windows_build`, `is_windows_suite`, the `windows` output);
  `test/repo/ci-workflow-advisory-legs.test.mjs`; `test/scripts/release-packaging.test.mjs`;
  `docs/platform/packaging-distribution/spec.md` (the "macOS leg is required, the Windows leg is advisory" paragraph and the
  Proof paragraph); `plans/261220-1049-macos-ci-green/phase-04-macos-binds-release.md` and its report as the template.

## Files it may write

`.github/workflows/ci.yml`, `.github/workflows/release.yml`, `test/repo/ci-workflow-advisory-legs.test.mjs`,
`test/scripts/release-packaging.test.mjs`, `docs/platform/packaging-distribution/spec.md`,
`changelog.d/261220-1626-windows-ci-green.md`, and `plans/261220-1626-windows-ci-green/reports/**`. A remaining red in
another directory goes back to the phase that owns it; this phase does not fix it.

## Steps

1. Run the whole Windows leg once on a scratch branch (cargo test of the whole workspace with an empty exclude list, then
   `npm test`): any red goes back to its owning phase by directory. Measure the leg's wall time. The leg now needs more
   than the 60 minutes the job has; split `npm test` into shards like the Linux job (a matrix whose size the measured
   time sets) and give the `cargo test` and `npm test` steps their own limits like the macOS leg.
2. In `ci.yml` `cross-os-windows`: empty the `--exclude` loop (and its comment), compile the host first
   (`cargo build --locked -p fgos --bin fgos`, as macOS does), remove `continue-on-error: true`, keep `needs` and
   `if: ${{ !cancelled() }}`, and rewrite the comment above the step. A crate added later runs by default.
3. In `release.yml`: make every Windows job (build and suite) a deciding job like a Linux job, remove the
   `windows=drop` path and the "published although its test leg is not green" note, and keep the later steps that read the
   `windows` output working. A red Windows job refuses a release candidate and a release alike.
4. Update the two tests that pin the advisory shape: `ci-workflow-advisory-legs.test.mjs` (no leg is advisory, none gates
   another job) and the publish-gate cases of `release-packaging.test.mjs` (a red, cancelled or skipped Windows job
   refuses).
5. Update the packaging-distribution spec paragraphs (the leg table and Proof) and add a changelog fragment.
6. Push to main; read the `cross-os (windows-latest)` jobs of two successive main runs (the leg must be green twice before
   it is counted green) and the `Release` gate logic on a red and a green job list. If Windows is red for a cause outside
   this plan, do not bind it: leave it advisory and record the cause in the closing report.
7. Write the closing report: what is green, what is not, the gaps and their rows, and the exact commands that restore the
   advisory state.

## Validation

Latest two main CI runs: `cross-os (windows-latest)` green. `test/repo/ci-workflow-advisory-legs.test.mjs` and
`test/scripts/release-packaging.test.mjs` green on Linux.

## Risk and rollback

Binding Windows blocks releases when Windows flakes. Rollback is reverting the `ci.yml` and `release.yml` edits in one
commit: `continue-on-error: true`, the `--exclude` list and the `is_windows` filter come back together.
