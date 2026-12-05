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

## First run (lead, after the land)

Landed on main at `be14cec3c3`. First run: https://github.com/vantt/forgent/actions/runs/47496882529

- Order holds: `rust-workspace` finished 08:10:29 and `test` 08:25:38 (UTC); both legs started 08:25:40.
- Both legs failed at `cargo test` (compile), after about two minutes.
- The run's result was `failure`, decided by Linux jobs that failed independently of this phase: `shell-lint`,
  `cargo (workspace)` (clippy in `fgos-observe`), `cargo test --locked (herdr-dashboard)` (lock file), and the Windows
  addon-reproducibility builds. So this run proves the order but cannot show on its own that a failing leg leaves the
  result alone. That half rests on job-level `continue-on-error: true` (parsed and checked above). At phase 11 the lead
  reads the first main run whose Linux jobs pass; its result settles it.

## Per-leg failures (one backlog row each, asked of the secretary)

1. macOS: `fgos-run-supervisor` does not compile. `head_request.rs:2268` calls `Command::pre_exec`, but
   `use std::os::unix::process::CommandExt` is gated `#[cfg(target_os = "linux")]` (line 18). Lines date from
   2026-11-25, not this plan.
2. Windows: `fgos-git` does not compile. It uses Unix-only APIs without a cfg gate: `std::os::unix::fs::MetadataExt`
   in `wal.rs` `same_entry` (lines 3567-3570), and `libc::EACCES`/`libc::EROFS` in `driver.rs:1771`. Lines date from
   2026-11-29 and 2026-12-03, not this plan.

## Notes

- `npm test` is unsharded on these legs, so its runtime on a cold cache is unknown. The 60-minute timeout is a guess.
