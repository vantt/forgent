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

## Fix round 2

Changed:
- `packages/convention/rust/src/operations.rs`: rustfmt applied (invalid-slug attribute wrapped); a discussion or backlog slug that is only an id (optionally followed by `-`) now returns `invalid-slug` instead of `missing-id`.
- `convention.rules.v1.json`: `missing-id` added to `errorCodes`.
- `docs/platform/convention/spec.md` section 6: `missing-id` row added; `invalid-slug` row narrowed to the empty-after-normalization case (including an id-only slug).
- `convention.golden.v1.json`: the empty-slug discussion case is now operation `path`; added a `backlog-item` slug-without-id case (`missing-id`, path) and a discussion id-only slug case (`invalid-slug`, path). The `backlog` alias kind is not a name-template rule on the path route, so the golden case uses the real `backlog-item` kind.
- `changelog.d/261202-1059-convention-slug-refusal.md` written.

Commands:
- `cargo fmt -p fgos-convention -p fgos-host-runtime -p herdr-fgos-common -p fgos-distribution`: only operations.rs changed.
- `cargo test -p herdr-fgos-common -p fgos-convention -p fgos-distribution -p fgos-host-runtime`: all test results ok, 0 failed (first run failed on the `backlog` alias kind; fixed, rerun green).
- `cargo fmt --all -- --check`: no output, passes.
- `rg -n '"installation"' packages/herdr-fgos-common`: empty.

## Fix round 3

Door row `installation shim and activation record location`: shim.rs count 8 -> 6, host-runtime activation.rs count 2 -> 3 (reason: the one place the installation root, the shim and the record are named), herdr `fgos.rs` debt entry deleted, `installation shim and activation record location` removed from NAMED_DOOR_DEBT in test/architecture.test.mjs.
Deviation: `retiredBy` could not be deleted outright. The guard requires one on any row that allows both .mjs and .rs files (the Node reader host-bin-path.mjs still does). It is kept, reworded to name only the Node reader's retirement with the Node payload (S7); no herdr debt remains.
Verify: `node scripts/run-tests.mjs test/architecture.test.mjs` -> 102 pass, 0 fail.
Owner named: `retiredBy` of the installation shim row now starts with `261124-1026-harden-next-round#T7`.
