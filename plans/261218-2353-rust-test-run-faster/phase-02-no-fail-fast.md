# Phase 2: A red cargo run reports every red binary

## Inputs
- `domains/coding/rust/src/test/run.rs` cargo child (~505-520) and the run line; `.github/workflows/ci.yml` lines 296-297 and 417-430.
- `changelog.d/README.md` (fragment scheme).

## Files it may write
`domains/coding/rust/src/test/run.rs`, `domains/coding/rust/tests/`, `.github/workflows/ci.yml`,
`changelog.d/261219-0900-cargo-test-reports-every-red-target.md` (set the timestamp to the change's own clock).

## Steps
1. Put `--no-fail-fast` in the cargo args the runner builds (right after `test`); the selector's own args stay untouched.
2. Record the failed binaries on the run line (from cargo's `error: test failed, to rerun pass ...` lines if the spawn port captures output; if it captures nothing, record the count only and say so).
3. CI linux leg: `cargo test --locked --workspace --no-fail-fast`.
4. Prove one behaviour in the run.rs test over the spawn port: the argv carries `--no-fail-fast`. No retry is added (plan Non-goals).
5. Changelog fragment: `- Changed:` a red Rust run reports every red test binary.

## Verify
Its own test plus `fgos coding test run --base <branch point>` green. Pass: criterion 3.

## Rollback
Revert the commit.
