# Phase 5q: Release ships without Node

Parked: waits for the gate door plan chain (Q-E answered (a) 2026-12-14, `q-robkowdwg2`: schema version 2, release notes tell users to upgrade fgctl first); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (packaging; T9 hand-over F3). Size: 1.5 agent session(s). Depends on: 5p. Wave 37.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §4 F3, §8 (release manifest compatibility)
- packages/distribution/rust/src/manifest.rs
- apps/fgos/src/legacy_exec.rs
- scripts/build-rust-distribution.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/distribution/`
- `packages/host-runtime/`
- `packages/execution/node-addon/`
- `apps/fgos/src/legacy_exec.rs`
- `apps/fgos/src/main.rs`
- `apps/fgctl/`
- `Cargo.toml`
- `Cargo.lock`
- `package.json`
- `scripts/build-rust-distribution.mjs`
- `scripts/lib/`
- `docs/platform/packaging-distribution/`
- `docs/platform/host-invocation-routing/contracts/legacy-payload.md`
- `packages/component-authority/model/doors/no-node-from-native-packaging.yaml`
- `packages/component-authority/model/doors/decide-the-lane-of-an-invocation.yaml`
- `packages/component-authority/model/doors/kernel-lock-primitive.yaml`
- `test/`
- `changelog.d/261214-2000-harden-5q.md`
- `.github/workflows/release-assets.yml`
- `packages/run-supervisor/`
- `apps/fgos/`

## Steps

1. Apply the owner's Q-E answer (a) on the manifest schema: drop `requires.node` and `components.nativeAddon`, rename `components.legacyNode` to a content payload `{root,digest}`, bump the schema version; a manifest must carry exactly one payload entry, digest-verified (negative test for one with none); retire `require_git_addon` (`verify.rs:475-500`); update every Rust user (`rg legacyNode --type rust`: 28 files at `base`, including `run-supervisor/attempt_step.rs:151`, `cli_presenter.rs`, `wiring/agents.rs`, `wiring/doctor/packaging.rs` and their tests) and the release workflow (`.github/workflows/release-assets.yml:141,153,233`); test the older-fgctl direction; the `changelog.d/` fragment tells users to upgrade fgctl first.
2. fgctl: drop the Node version probe. Host: shrink `legacy_exec.rs` to the payload locator; drop the legacy lane from `routing.rs`; delete `decide-the-lane-of-an-invocation`; keep `git_gate.rs` recognising `node … fgos.mjs` predecessors for one release.
3. Builder: stop staging `bin/`, `src/`, production dependencies and the addon; delete `packages/execution/node-addon` and its workspace member; `package.json` drops `bin` and `engines.node`.
4. Doctor `check_legacy_node_payload_present` becomes the content-payload row; close `no-node-from-native-packaging` and `kernel-lock-primitive`; record the decision in the packaging spec; `changelog.d/`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test --workspace`
- `npm test`
- `grep -c "\"legacy-cli\"" packages/host-runtime/contracts/command-routes.json` prints 0

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. fgctl still reads older manifests, so `fgctl repair` can reactivate a previous release.
