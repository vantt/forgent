# Phase 4f: Store entry names in Rust; door rows relabelled

Layer: T9 host and packaging. Size: 0.25 agent session(s). Depends on: 0. Wave 5.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §3, §4 T9-6, §5 H3
- packages/distribution/rust/src/{store,uninstall}.rs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/distribution/rust/src/store.rs`
- `packages/distribution/rust/src/uninstall.rs`
- `packages/distribution/rust/tests/store_entry_names.rs`
- `packages/component-authority/model/doors/no-node-from-native-packaging.yaml`
- `packages/component-authority/model/doors/node-rows-bridge.yaml`
- `packages/component-authority/model/doors/process-control-signal.yaml`
- `packages/component-authority/model/doors/process-facts-proc.yaml`
- `packages/component-authority/model/doors/canonical-json-bytes.yaml`
- `packages/component-authority/model/doors/classify-a-failed-event-store-child.yaml`
- `packages/component-authority/model/doors/release-source-payload-selection.yaml`
- `packages/component-authority/model/doors/shell-rc-fgos-lines.yaml`
- `packages/component-authority/model/doors/locate-and-read-a-project-config-file.yaml`
- `packages/component-authority/model/doors/retired-node-s5-hook-script.yaml`
- `packages/component-authority/model/doors/capability-rows-hold-jobs-and-tool-abilities.yaml`

## Steps

1. Add `is_store_entry_name` (the entry-kind names) to `store.rs` and use it in `uninstall.rs:62-64` (H3).
2. Rewrite `retiredBy` of the lasting rows (`classify-a-failed-event-store-child`, `release-source-payload-selection`, `shell-rc-fgos-lines`, `locate-and-read-a-project-config-file`, `retired-node-s5-hook-script`, `canonical-json-bytes`, `capability-rows-hold-jobs-and-tool-abilities`) to name no step, and of `no-node-from-native-packaging`, `node-rows-bridge`, `process-control-signal`, `process-facts-proc` to their T7 phases (5p, 5q, 5o).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-distribution`
- run-one `test/architecture.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
