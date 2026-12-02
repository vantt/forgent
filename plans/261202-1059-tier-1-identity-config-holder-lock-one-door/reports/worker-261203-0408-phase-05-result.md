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

## Fix round

Changed:
- `packages/host-runtime/rust/src/activation.rs`: new `installation_root(project_root)`; `activation_record_path` and `workspace_shim_path` build on it.
- `packages/herdr-fgos-common/rust/src/fgos.rs`: `resolve_fgos` and the four tests call `fgos_host_runtime::activation::installation_root`; no `"installation"` literal remains.
- `packages/convention/rust/src/operations.rs`: `parse_id_and_slug` keeps `invalid-slug` (names `--slug`) for a slug that is empty after normalization; a non-empty slug without an id now returns new `missing-id`, which names passing the id as `--type` (ds-xxxxxxxxxx / p-xxxxxxxxxx) or starting the slug with it.
- `convention.golden.v1.json`: added "discussion with an empty slug names --slug" and "discussion slug without an id names the missing id". A discussion-with-id path case already existed (`discussion path`, `ds-4f2a7qzb3x-x` -> `plans/discussions/...`). `golden.rs` needed no change.

Commands:
- `rg '"installation"' packages/herdr-fgos-common`: no matches.
- `cargo test -p herdr-fgos-common -p fgos-convention -p fgos-distribution -p fgos-host-runtime`: every `test result` line ok, 0 failed.
- `cargo metadata --locked --no-deps`: succeeded.
