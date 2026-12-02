# Phase 5 result

## Step 1: one workspace shim path
- `packages/host-runtime/rust/src/activation.rs`: added `WORKSPACE_SHIM_RELATIVE` and `workspace_shim_path(root)`.
- `packages/herdr-fgos-common/rust/src/fgos.rs`: deleted `shim_path`; `resolve_fgos` calls `fgos_host_runtime::activation::workspace_shim_path`. `Cargo.toml` now depends on `fgos-host-runtime`.
- `packages/distribution/rust/src/shim.rs`: `PROJECT_SHIM_RELATIVE` is the host-runtime constant and `project_shim_path` delegates to `workspace_shim_path`. No literal left.
- `Cargo.lock` updated for the new dependency edge.

## Step 2: empty-slug refusal
- `operations.rs` message is now `invalid-slug: --slug is empty after normalization (it needs at least one letter or digit)`.
- Golden file: existing case updated; added case "invalid slug for a discussion path" (kind `discussion`, slug `***`).
- Not done: the backlog row's other half (the discussion rule's directory) is outside this phase's steps.

## Verify
- `cargo test -p herdr-fgos-common -p fgos-convention -p fgos-distribution -p fgos-host-runtime`: all pass, 0 failed.
- `cargo metadata --locked`: passes.
