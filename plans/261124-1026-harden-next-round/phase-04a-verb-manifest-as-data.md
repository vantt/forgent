# Phase 4a: Verb manifest becomes checked-in data

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T9 host surface. Size: 1.5 agent session(s). Depends on: 0. Wave 17.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: Node ~3,950 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §4 T9-1, §6
- src/cli/command-registry.mjs
- scripts/export-command-selectors.mjs
- apps/fgos/src/{routing,help}.rs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/cli/command-registry.mjs`
- `src/cli/flag-check.mjs`
- `scripts/export-command-selectors.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/host-runtime/contracts/command-manifest.json`
- `packages/host-runtime/contracts/command-route-annotations.json`
- `apps/fgos/src/routing.rs`
- `apps/fgos/src/help.rs`
- `.fgos/config.yaml`
- `test/cli/command-registry.test.mjs`
- `test/cli/fgos-manifest.test.mjs`
- `test/rust-host/`
- `docs/platform/host-invocation-routing/spec.md`
- `packages/component-authority/model/doors/verb-manifest-projection.yaml`
- `packages/component-authority/model/doors/render-cli-help-from-the-manifest.yaml`
- `packages/component-authority/model/doors/decide-the-lane-of-an-invocation.yaml`
- `packages/component-authority/model/doors/writer-and-session-id-environment.yaml`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `packages/component-authority/model/contracts.yaml`
- `docs/platform/host-invocation-routing/contracts/command-route-descriptor.md`
- `docs/platform/architecture-map.md`

## Steps

1. Re-read the gate plan's landed route changes first (it adds `gate`, removes `gate-check` and `gate-approve`).
2. From here on every phase that adds, removes or re-lanes a verb edits both JSON files by hand.
3. Make `command-manifest.json` and `command-routes.json` the hand-edited source owned by `host-runtime` (D-R7): fold `command-route-annotations.json` and the retired flags into the routes file.
4. Shrink `command-registry.mjs` to a ~60-line loader over the two files; delete `publicManifest`, `export-command-selectors.mjs`, its `--check` gate (`.fgos/config.yaml:350`) and its regenerate step (`:378`, files `:383-384`); the config change goes to main ahead of the branch (host step `fgos land --paths .fgos/config.yaml`).
5. Retire the contract `host-runtime/command-route-annotations` in `contracts.yaml:1019-1027`; update `command-route-descriptor.md` and `architecture-map.md`.
6. Move the generator invariants into Rust tests beside `routing.rs` and `help.rs` (flags = parameters ∪ {dir, json, help} ∪ retired; native routes carry operation_id and owner_path; no native route lands work; native_subcommands ⊆ sub-verbs).
7. Delete door `verb-manifest-projection`; update `render-cli-help-from-the-manifest` (lasting), `decide-the-lane-of-an-invocation` (until 5q) and `writer-and-session-id-environment`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos routing` and `cargo test -p fgos help`
- run-one `test/cli/command-registry.test.mjs test/cli/unknown-flag-rejection.test.mjs test/rust-host/command-routes.test.mjs test/rust-host/help-routes.test.mjs`
- `npm run fgos:dev -- --help --json` output equals `packages/host-runtime/contracts/command-manifest.json`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
