# Phase 8 report: macOS and Windows stage in CI

## Jobs added to `.github/workflows/ci.yml` (appended after `addon-reproducibility`; no existing job changed)

- `cross-os-macos` (`macos-latest`)
- `cross-os-windows` (`windows-latest`)

Each has `needs: [test, rust-workspace]`, `continue-on-error: true`, `timeout-minutes: 60` and
`if: ${{ !cancelled() }}`, so a leg still runs and records a result when a Linux job failed. Steps mirror the
Linux jobs: checkout (full history), git identity for fixture repos (plus `core.longpaths` on Windows),
`actions/setup-node@v4` (Node 24, npm cache), `npm install`, Rust toolchain, `Swatinem/rust-cache` at the same
pinned SHA (`d1527c8f67ef9af357290475d4af4b0fab8f12e0`), `pkm-build-env`, `cargo test --locked --workspace`,
`cargo build --locked --release --workspace`, then `npm test` (unsharded).

## Branch protection

`gh api` answered 404 "Branch not protected" for main (fact from the lead), so no check is required and these
legs block nothing.

## Validation

- `actionlint` is not installed.
- A YAML parse was not run. The sandbox denied python3 and ruby, and node has no `yaml` module.
  The new text was written in the same shape as the existing jobs, but its validity is unconfirmed.
  Run `actionlint` or any YAML parser on the file before landing.
- The first CI run on the phase branch is still needed (step 3 of the phase); it is not done here.

## Notes

- `npm test` is unsharded on these legs, so its runtime on a cold cache is unknown. The 60-minute timeout is a guess.
- `ci.yml` is outside the write scope given to this unit. The edit was accepted, so it needs landing with the report.
