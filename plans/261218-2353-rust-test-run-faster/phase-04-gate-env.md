# Phase 4: Gate-only cargo compile environment, decided by measurement

## Inputs
- `domains/coding/rust/src/test/run.rs` (`env: Vec::new(), scrub: true`), root `Cargo.toml` profile (line 70), the phase 1 baseline.
- One-crate result: `CARGO_INCREMENTAL=0` -13% CPU, -43% target dir; `line-tables-only` on workspace crates halves test binary size at about equal CPU.

## Files it may write
`domains/coding/rust/src/test/run.rs`, `domains/coding/rust/tests/`, `Cargo.toml` (only if the measurement says the workspace-wide setting wins).

## Steps
1. Measure on the full workspace with the protocol, three arms: baseline, `CARGO_INCREMENTAL=0`, `CARGO_INCREMENTAL=0` plus `CARGO_PROFILE_DEV_DEBUG=line-tables-only`.
2. Measure alternation: a dev run then a gate run in the same target dir, and the reverse; count recompiled workspace crates (cache split).
3. Check that no test asserts on panic text carrying debuginfo (`rg 'RUST_BACKTRACE|backtrace'` in tests) before choosing the debug arm.
4. Decide: adopt through the spawn port `env` (gate only) if CPU-s falls and alternation costs less than it saves; if only a root `Cargo.toml` setting avoids the cache split, ask the single batched owner question (plan, Beyond the rule) and park this phase only; otherwise drop with the numbers recorded.
5. Prove one behaviour: the spawn spec carries the chosen env on the cargo child.

## Verify
Its own test plus `fgos coding test run --base <branch point>`. Pass: criterion 6.

## Rollback
Revert the commit.
