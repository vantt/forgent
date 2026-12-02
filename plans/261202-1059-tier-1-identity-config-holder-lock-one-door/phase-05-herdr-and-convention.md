# Phase 5: Herdr shim path and convention slug refusal

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-rypvkc3kai`, `p-5myxgsdesh`.

## Inputs

- `plan.md` Outcome 5, criterion 6.
- The two rows under `plans/backlog/`.
- `packages/herdr-fgos-common/rust/src/fgos.rs` `shim_path` and `resolve_fgos` (about 373-390); its `Cargo.toml`
  (depends only on `fgos-config`).
- `packages/host-runtime/rust/src/activation.rs` (`activation_record_path`, `activated_host_bin`);
  `packages/distribution/rust/src/shim.rs:14` `PROJECT_SHIM_RELATIVE`.
- `packages/convention/rust/src/operations.rs` (`invalid-slug` at 90, 207), `tests/golden.rs`,
  `contracts/convention.golden.v1.json`.

## Files it may write

`packages/herdr-fgos-common/rust/src/fgos.rs`, `packages/herdr-fgos-common/rust/Cargo.toml`,
`packages/host-runtime/rust/src/activation.rs`, `packages/distribution/rust/src/shim.rs`,
`packages/convention/rust/src/operations.rs`, `packages/convention/rust/tests/golden.rs`,
`packages/convention/contracts/convention.golden.v1.json`, `Cargo.lock`, and its report.

## Steps

1. Add the workspace shim path to `activation.rs` (one function or constant). Make herdr depend on
   `fgos-host-runtime` and use it, and make `shim.rs` use it in place of its literal. Delete herdr's `shim_path`.
2. Make the empty-slug refusal name the flag (`--slug`) and say what was wrong; add a golden case.

## Verify

`cargo test -p herdr-fgos-common -p fgos-convention -p fgos-distribution -p fgos-host-runtime`; `cargo metadata
--locked` passes. Pass condition: criterion 6.

## Rollback

Revert the phase's merge commit.
