# Phase 8 report: macOS and Windows stage in CI

ci: run macOS and Windows as an advisory stage after the Linux suite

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

`gh api repos/vantt/forgent/branches/main/protection` answers 404 "Branch not protected", so no check is
required and these legs cannot block a merge.

## Validation

- `actionlint` is not installed; no `yaml` or `js-yaml` package is resolvable from the worktree or the main checkout, and the sandbox denied python3 and ruby. A full YAML parse was therefore not run.
- Text-level checks on the file (node, regex per job block) passed: no tab characters; both new jobs carry `needs: [test, rust-workspace]`, `continue-on-error: true` and the pinned rust-cache SHA; jobs `test` and `rust-workspace` exist, so the `needs` targets resolve; every line in the new blocks has a plain key/list/comment shape.
- The new jobs copy the indentation of the existing jobs. Parser-level validity is still unconfirmed; the first CI run is the real check.

## Left for the lead after CI runs

- The first-run URL.
- The per-leg failure list (which of macOS and Windows fail, and at which step).

## Notes

- `npm test` is unsharded on these legs, so its runtime on a cold cache is unknown. The 60-minute timeout is a guess.
