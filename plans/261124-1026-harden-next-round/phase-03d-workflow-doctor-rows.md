# Phase 3d: Four Workflow doctor rows to Rust

Layer: T6 Workflow. Size: 1 agent session(s). Depends on: 3c. Wave 10.

Retires: bridged doctor rows −4; Node ~680 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §3, §4 W3a
- src/setup/{registrations,seat-binding-checks,blind-steps-proven-pools,workflow-catalog-reader}.mjs
- packages/distribution/contracts/doctor-registry.v1.json

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `apps/fgos/src/wiring/doctor/workflow.rs`
- `apps/fgos/src/wiring/doctor/execution.rs`
- `apps/fgos/src/wiring/doctor/mod.rs`
- `packages/distribution/contracts/doctor-registry.v1.json`
- `src/setup/registrations.mjs`
- `src/setup/seat-binding-checks.mjs`
- `src/setup/blind-steps-proven-pools.mjs`
- `src/setup/workflow-catalog-reader.mjs`
- `test/setup/`
- `packages/component-authority/model/doors/choose-an-executor-from-a-capability-s-prefer-only-in-the-seat-binding-crate-ask-bind.yaml`
- `packages/component-authority/model/doors/node-callers-reach-execution-only-through-its-seam-never-into-the-node-execution-closure.yaml`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`
- `packages/component-authority/model/doors/the-node-bind-facade-has-only-its-named-callers.yaml`
- `packages/component-authority/model/doors/execution-s-node-seam.yaml`

## Steps

1. Port the rows `runner-patterns-config`, `workflow-capabilities-configured`, `seat-binding-dry-bind`, `blind-steps-use-proven-pools` to `apps/fgos/src/wiring/doctor/{workflow,execution}.rs` (owners `rust:workflow`, `rust:execution`), using the 3c kernel.
2. Before deleting the Node bodies, restore the parity runner from history (`git log -S` on the bridged-row parity script) and record that Node and Rust give the same answer for each row on this repo and on a fixture project (hand-off `p-kmjpeyui2e` item 5).
3. Delete their Node bodies and the three setup files; move the tests to `cargo test -p fgos` doctor tests; drop the bridge owners in the registry and the row catalogue in `setup-doctor-registry.md`.
4. Update the door rows that list the deleted files: the two seat-binding rows, `the-node-bind-facade-has-only-its-named-callers.yaml`, `execution-s-node-seam.yaml`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos`
- `npm run fgos:dev -- doctor --json` lists the four rows with Rust owners
- run-one `test/setup/registrations.test.mjs test/architecture.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
