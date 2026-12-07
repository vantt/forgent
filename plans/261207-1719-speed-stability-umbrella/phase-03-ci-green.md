# Phase 3: Main CI green on Linux

Row: p-sr2f5prpnl. Discussion §3 row 23. Capability: `code:implement`.

## Inputs
- Failed jobs of main CI run 47786565196 (shell-lint, cargo workspace, herdr-dashboard `cargo test --locked`):
  `gh run view 47786565196 --log-failed`, or the latest failed run on main from `gh run list --branch main --workflow ci.yml`.
- `.github/workflows/ci.yml`, `herdr-dashboard/Cargo.toml`, `herdr-dashboard/Cargo.lock`,
  `packages/observe/rust/` (clippy), the shell scripts shellcheck flags.
- Row notes: check whether plan 261204-1306 already covers shell-lint.

## Footprint
`.github/workflows/ci.yml`, `herdr-dashboard/Cargo.toml`, `herdr-dashboard/Cargo.lock`, `scripts/**/*.sh`,
`packages/observe/**`, `plans/261207-1719-speed-stability-umbrella/reports/m0-ci.md`.

## Steps
1. Read the failed-job logs; list each failure with its file in `reports/m0-ci.md`. A flagged file outside this
   footprint is added with `fgos supervisor widen` before editing.
2. Fix the code each job names (shellcheck findings, clippy findings, regenerate `herdr-dashboard/Cargo.lock` with
   `cargo update -w` inside `herdr-dashboard/`). Never disable a lint or drop `--locked`.
3. Reproduce locally: `shellcheck` on the flagged scripts, `cargo clippy --workspace --all-targets -- -D warnings`,
   `(cd herdr-dashboard && cargo test --locked)`.

## Verify
The three local commands of step 3 pass. The first CI run on main after the land is recorded in phase 6.

## Rollback
`git revert` the phase commit.
