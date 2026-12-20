# Phase 3: Bring fgos, distribution and workflow back to macOS

Capability: `code:implement`. Wave 2.

## Inputs

- `plan.md` criterion 2; rows p-hjqlw76umc and p-kvujumakn7.
- `.github/workflows/ci.yml` `cross-os-macos` exclusion list and its comments.

## Files it may write

`apps/fgos/**`, `packages/distribution/**`, `packages/workflow/**`. It does not edit `ci.yml`; it proves each crate with a throwaway `workflow_dispatch` run or a temporary job in its own branch and hands the exclusion edit to phase 4.

## Steps

1. For each crate run `cargo test -p <crate> --no-fail-fast` on a macOS runner (a dispatch of a scratch workflow on the phase branch) and list each failing test with its error line.
2. Group failures by cause. Fix each cause once in the crate that owns it (path spelling `/var` vs `/private/var`, `/proc` assumptions, a Linux-only syscall). Never skip a test to pass.
3. Re-run until the crate is green, and write the list of green crates into `reports/` for phase 4.

## Validation

`cargo test -p <crate>` passes on Linux and on a macOS runner for each crate.

## Risk and rollback

Production fixes in three components; each fix is a separate commit so one can be reverted alone.

Note: `fgos-distribution` is listed as not stable on macOS. Run it at least five times and fix the cause of the instability, or record the measured failure rate in a row if the cause is the runner.
