# Phase 3g: Workflow bindings rows: sentinel and pointer

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T6 Workflow. Size: 0.5 agent session(s). Depends on: 3f. Wave 20.

Retires: bridged doctor rows −2.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §4 W3b
- src/setup/workflow-case-checks.mjs
- docs/platform/packaging-distribution/contracts/setup-doctor-registry.md §3

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `apps/fgos/src/wiring/doctor/workflow.rs`
- `packages/distribution/contracts/doctor-registry.v1.json`
- `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`
- `src/setup/workflow-case-checks.mjs`
- `src/setup/registrations.mjs`
- `test/setup/workflow-case-checks.test.mjs`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-3g.md`

## Steps

1. Port the bindings sentinel row; make `workflow-case-bindings` a pointer row (`pointer: true`, warns, ≤ 250 ms, names `fgos workflow status <case>`).
2. Delete the Node file and its registrations lines; the pointer test asserts the warning; update the row catalogue in `setup-doctor-registry.md`; one `changelog.d/261214-2000-harden-<phase>.md` fragment (the row now warns and points at `fgos workflow status`).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos`
- `grep -c "bridge:S6b" packages/distribution/contracts/doctor-registry.v1.json` prints 0

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
