# Phase 2: Bring the mailbox, execution-engine and run-supervisor crates back to macOS

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md` criterion 2; rows p-hjqlw76umc and p-kvujumakn7.
- `.github/workflows/ci.yml` `cross-os-macos` exclusion list and its comments.

## Files it may write

`packages/mailbox/**`, `packages/execution-engine/**`, `packages/run-supervisor/**`. It does not edit `ci.yml`; it proves each crate with a throwaway `workflow_dispatch` run or a temporary job in its own branch and hands the exclusion edit to phase 4.

## Steps

1. For each crate run `cargo test -p <crate> --no-fail-fast` on a macOS runner (a dispatch of a scratch workflow on the phase branch) and list each failing test with its error line.
2. Group failures by cause. Fix each cause once in the crate that owns it (path spelling `/var` vs `/private/var`, `/proc` assumptions, a Linux-only syscall). Never skip a test to pass.
3. Re-run until the crate is green, and write the list of green crates into `reports/` for phase 4.

## Validation

`cargo test -p <crate>` passes on Linux and on a macOS runner for each crate.

## Risk and rollback

Production fixes in three crates; each fix is a separate commit so one can be reverted alone.
